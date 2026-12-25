//! Opening files, folders and repositories.

use super::*;

impl Workspace {
    #[cfg(not(feature = "local_fs"))]
    pub fn open_file_with_target(
        &mut self,
        _path: PathBuf,
        _target: FileTarget,
        _line_col: Option<LineAndColumnArg>,
        _code_source: CodeSource,
        _ctx: &mut ViewContext<Self>,
    ) {
    }

    #[cfg(feature = "local_fs")]
    pub fn open_file_with_target(
        &mut self,
        path: PathBuf,
        target: FileTarget,
        line_col: Option<LineAndColumnArg>,
        code_source: CodeSource,
        ctx: &mut ViewContext<Self>,
    ) {
        self.open_file_with_target_internal(path, target, line_col, code_source, false, ctx);
    }

    #[cfg(not(feature = "local_fs"))]
    pub(super) fn open_file_with_target_internal(
        &mut self,
        _path: PathBuf,
        _target: FileTarget,
        _line_col: Option<LineAndColumnArg>,
        _code_source: CodeSource,
        _preview: bool,
        _ctx: &mut ViewContext<Self>,
    ) {
    }

    #[cfg(feature = "local_fs")]
    pub(super) fn open_file_with_target_internal(
        &mut self,
        path: PathBuf,
        target: FileTarget,
        line_col: Option<LineAndColumnArg>,
        code_source: CodeSource,
        preview: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        // Handle directories for CodeEditor(NewTab) target by opening a new terminal tab
        if path.is_dir() && matches!(target, FileTarget::CodeEditor(EditorLayout::NewTab)) {
            self.add_tab_with_pane_layout(
                PanesLayout::SingleTerminal(Box::new(NewTerminalOptions {
                    initial_directory: Some(path.clone()),
                    hide_homepage: true,
                    ..Default::default()
                })),
                Arc::new(HashMap::new()),
                None,
                ctx,
            );
            return;
        }

        match target {
            FileTarget::MarkdownViewer(layout) => {
                let session = self.get_active_session(ctx);

                self.open_file_notebook(path.clone(), session, layout, ctx);
            }
            FileTarget::EnvEditor => {
                let editor_value: Option<String> = self
                    .get_active_session(ctx)
                    .and_then(|session| session.editor().map(|s| s.to_string()));

                if let Some(ref editor_env) = editor_value {
                    if let Ok(editor) = Editor::try_from(editor_env.as_str()) {
                        crate::util::file::open_file_path_with_editor(
                            line_col,
                            path.clone(),
                            Some(editor),
                            ctx,
                        );
                        return;
                    }

                    // If we have an editor string but it's not a known Editor, we try to run it in a new pane
                    let new_pane_id =
                        self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
                            pane_group.add_terminal_pane(
                                Direction::Right,
                                None, /*chosen_shell*/
                                ctx,
                            )
                        });

                    if let Some(terminal_view_handle) = self
                        .active_tab_pane_group()
                        .as_ref(ctx)
                        .terminal_view_from_pane_id(new_pane_id, ctx)
                    {
                        let editor_ref = Some(editor_env.as_str());
                        let path_clone = path.clone();
                        terminal_view_handle.update(ctx, |terminal, ctx| {
                            let editor_command =
                                crate::util::file::external_editor::generate_editor_command(
                                    &path_clone,
                                    line_col,
                                    editor_ref,
                                );
                            terminal.set_pending_command(&editor_command, ctx);
                        });
                        return;
                    } else {
                        log::error!(
                            "Could not get terminal view handle for new pane when attempting to open file with $EDITOR."
                        );
                    }
                }

                crate::util::file::open_file_path_in_external_editor(line_col, path.clone(), ctx);
            }
            FileTarget::CodeEditor(layout) => {
                self.open_code(code_source, layout, line_col, preview, &[], ctx);
            }
            FileTarget::ExternalEditor(editor) => {
                crate::util::file::open_file_path_with_editor(
                    line_col,
                    path.clone(),
                    Some(editor),
                    ctx,
                );
            }
            FileTarget::SystemDefault => {
                crate::util::file::open_file_path_with_editor(line_col, path.clone(), None, ctx);
            }
            FileTarget::SystemGeneric => {
                ctx.open_file_path(&path);
            }
        }
    }

    /// 在远端文件树里点击一个文件后,以 buffer-sync 协议打开它。
    ///
    /// 远端文件与本地文件统一走 [`Self::open_code`] / `CodePane` / `CodeView`:
    /// 这样它就和本地文件一样遵守 `open_file_layout`(新 tab / 分屏)以及多文件
    /// 分组开关(多个远端文件并入同一个代码编辑器 pane 的内部 tab)。
    ///
    /// buffer 内容仍由 `GlobalBufferModel` 的 `BufferLocation::Remote` 路径打开
    /// (向 daemon 发 `OpenBuffer`,后续 `BufferEdit` / `BufferUpdatedPush` 同步),
    /// 这一段由 `LocalCodeEditorView::new_with_remote_buffer` 在 `CodeView` 内部
    /// 完成。
    #[cfg(feature = "local_tty")]
    pub fn open_remote_file(
        &mut self,
        remote_path: crate::code::buffer_location::RemotePath,
        ctx: &mut ViewContext<Self>,
    ) {
        self.open_remote_file_with_target(remote_path, None, ctx);
    }

    /// 与 [`Self::open_remote_file`] 相同,但可携带 `line_col`(行:列跳转)。
    /// 终端里 Ctrl/Cmd+点击远端文件路径时使用,把行号一路透传给 `open_code`。
    #[cfg(feature = "local_tty")]
    pub fn open_remote_file_with_target(
        &mut self,
        remote_path: crate::code::buffer_location::RemotePath,
        line_col: Option<LineAndColumnArg>,
        ctx: &mut ViewContext<Self>,
    ) {
        log::info!(
            "Opening remote file: host={host} path={path}",
            host = remote_path.host_id,
            path = remote_path.path.as_str()
        );

        let layout = *EditorSettings::as_ref(ctx).open_file_layout.value();
        self.open_code(
            CodeSource::RemoteFileTree { remote_path },
            layout,
            line_col,
            false, /* preview */
            &[],   /* additional_paths */
            ctx,
        );
    }

    /// Open a file from the given session as a notebook pane.
    #[cfg(feature = "local_fs")]
    pub(super) fn open_file_notebook(
        &mut self,
        path: PathBuf,
        session: Option<Arc<Session>>,
        layout: EditorLayout,
        ctx: &mut ViewContext<Self>,
    ) {
        // TODO(ben): It might be worth managing file-based notebooks via NotebookManager
        //   (e.g. for open-or-switch behavior). See if it overcomplicates things.
        let pane = FilePane::new(
            Some(path),
            session,
            #[cfg(feature = "local_fs")]
            None,
            ctx,
        );

        match layout {
            EditorLayout::NewTab => {
                let new_tab_placement_setting = TabSettings::as_ref(ctx).new_tab_placement;
                let new_idx = match new_tab_placement_setting {
                    NewTabPlacement::AfterAllTabs => self.tab_count(),
                    // Add tab after current tab
                    NewTabPlacement::AfterCurrentTab => self.active_tab_index + 1,
                };
                self.add_tab_from_existing_pane(Box::new(pane), new_idx, ctx);
            }
            EditorLayout::SplitPane => {
                self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
                    pane_group.add_pane_with_direction(
                        Direction::Right,
                        pane,
                        true, /* focus_new_pane */
                        ctx,
                    );
                });
            }
        }
    }

    pub(super) fn cd_to_directory(&mut self, path: PathBuf, ctx: &mut ViewContext<Self>) {
        let Some(input_handle) = self.get_active_input_view_handle(ctx) else {
            log::warn!("No active input view when trying to cd to directory");
            return;
        };

        let Some(path_str) = path.to_str() else {
            log::warn!("Could not convert path to string for cd command");
            return;
        };

        let cd_command = format!("cd {}", shell_words::quote(path_str));
        input_handle.update(ctx, |input_view, ctx| {
            input_view.replace_buffer_content(&cd_command, ctx);
        });
    }

    pub(super) fn open_directory_in_new_tab(&mut self, path: PathBuf, ctx: &mut ViewContext<Self>) {
        let options = NewTerminalOptions::default().with_initial_directory(path);
        self.add_tab_with_pane_layout(
            PanesLayout::SingleTerminal(Box::new(options)),
            Arc::new(HashMap::new()),
            None,
            ctx,
        );
    }

    #[cfg(feature = "local_fs")]
    pub(super) fn open_code(
        &mut self,
        source: CodeSource,
        layout: EditorLayout,
        line_col: Option<LineAndColumnArg>,
        preview: bool,
        additional_paths: &[PathBuf],
        ctx: &mut ViewContext<Self>,
    ) {
        send_telemetry_from_ctx!(
            TelemetryEvent::CodePaneOpened {
                source: source.clone(),
                layout,
                preview
            },
            ctx
        );

        let grouping_on = FeatureFlag::TabbedEditorView.is_enabled()
            && *EditorSettings::as_ref(ctx)
                .prefer_tabbed_editor_view
                .value();

        if grouping_on {
            let code_view = self
                .active_tab_pane_group()
                .as_ref(ctx)
                .code_panes(ctx)
                .find(|(pane_id, _)| {
                    !self
                        .active_tab_pane_group()
                        .as_ref(ctx)
                        .is_pane_hidden_for_close(*pane_id)
                });
            // If the tabbed editor view is enabled and there is an existing CodeView, we should group the newly opened file into this view.
            if let (Some(location), Some((pane_id, code_view))) = (source.location(), code_view) {
                code_view.update(ctx, |code_view, ctx| {
                    if preview {
                        code_view.open_in_preview_or_promote_and_jump(location, line_col, ctx);
                    } else {
                        code_view.open_or_focus_existing(Some(location), line_col, ctx);
                    }
                    for extra in additional_paths {
                        code_view.open_or_focus_existing(
                            Some(crate::code::buffer_location::BufferLocation::Local(
                                extra.clone(),
                            )),
                            None,
                            ctx,
                        );
                    }
                });
                // Only focus the pane for non-preview opens
                if !preview {
                    self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
                        pane_group.focus_pane(pane_id, true, ctx);
                    });
                }
                return;
            }
        } else {
            // When grouping is off, avoid opening duplicate code panes for the same file.
            // Instead, switch to the tab that already shows it, focus the pane and jump.
            if let Some(location) = source.location() {
                if let Some(tab_index) = self.tab_index_showing_file(&location, ctx) {
                    if tab_index != self.active_tab_index {
                        self.activate_tab(tab_index, ctx);
                    }
                }
                let pane_group_id = self.active_tab_pane_group().id();
                let existing_locator = CodeManager::handle(ctx).read(ctx, |manager, _| {
                    manager.get_locator_for_location_in_tab(pane_group_id, &location)
                });

                if let Some(locator) = existing_locator {
                    self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
                        pane_group.focus_pane_by_id(locator.pane_id, ctx);

                        if let Some(code_view) =
                            pane_group.code_view_from_pane_id(locator.pane_id, ctx)
                        {
                            code_view.update(ctx, |code_view, ctx| {
                                if preview {
                                    code_view.open_in_preview_or_promote_and_jump(
                                        location.clone(),
                                        line_col,
                                        ctx,
                                    );
                                } else {
                                    code_view.open_or_focus_existing(
                                        Some(location.clone()),
                                        line_col,
                                        ctx,
                                    );
                                }

                                for extra in additional_paths {
                                    code_view.open_or_focus_existing(
                                        Some(crate::code::buffer_location::BufferLocation::Local(
                                            extra.clone(),
                                        )),
                                        None,
                                        ctx,
                                    );
                                }
                            });
                        }
                    });

                    return;
                }
            }
        }

        // A single-click open replaces the window's existing preview tab instead of adding one.
        let replaced_preview_index = if preview && layout == EditorLayout::NewTab {
            self.preview_tab_index(ctx)
        } else {
            None
        };
        if let Some(index) = replaced_preview_index {
            self.remove_tab_without_undo(index, ctx);
        }

        let pane = if preview {
            CodePane::new_preview(source, ctx)
        } else {
            CodePane::new(source, line_col, ctx)
        };

        match layout {
            EditorLayout::NewTab => {
                let new_tab_placement_setting = TabSettings::as_ref(ctx).new_tab_placement;
                let new_idx = match new_tab_placement_setting {
                    _ if replaced_preview_index.is_some() => replaced_preview_index
                        .unwrap_or_default()
                        .min(self.tab_count()),
                    NewTabPlacement::AfterAllTabs => self.tab_count(),
                    // Add tab after current tab
                    NewTabPlacement::AfterCurrentTab => self.active_tab_index + 1,
                };
                self.add_tab_from_existing_pane(Box::new(pane), new_idx, ctx);
            }
            EditorLayout::SplitPane => {
                self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
                    pane_group.add_pane_with_direction(
                        Direction::Right,
                        pane,
                        !preview, /* focus_new_pane */
                        ctx,
                    );
                });
            }
        }

        // Open any additional paths as tabs in the code view we just created.
        if !additional_paths.is_empty() {
            let code_view_handle = self
                .active_tab_pane_group()
                .as_ref(ctx)
                .code_panes(ctx)
                .find(|(pane_id, _)| {
                    !self
                        .active_tab_pane_group()
                        .as_ref(ctx)
                        .is_pane_hidden_for_close(*pane_id)
                })
                .map(|(_, view)| view);
            if let Some(code_view) = code_view_handle {
                code_view.update(ctx, |code_view, ctx| {
                    for path in additional_paths {
                        code_view.open_or_focus_existing(
                            Some(crate::code::buffer_location::BufferLocation::Local(
                                path.clone(),
                            )),
                            None,
                            ctx,
                        );
                    }
                });
            }
        }
    }

    pub(super) fn open_repository(&mut self, path: Option<&str>, ctx: &mut ViewContext<Self>) {
        match path {
            Some(path) => self.handle_open_repository(path, ctx),
            None => ctx.open_file_picker(
                |result, ctx| match result {
                    Ok(paths) => {
                        let Some(path) = paths.into_iter().next() else {
                            return;
                        };

                        if let Some(handle) = ctx.handle().upgrade(ctx) {
                            handle.update(ctx, |workspace, ctx| {
                                workspace.handle_open_repository(&path, ctx);
                            });
                        }
                    }
                    Err(err) => {
                        let window_id = ctx.window_id();
                        ToastStack::handle(ctx).update(ctx, |toast_stack, ctx| {
                            toast_stack.add_ephemeral_toast(
                                DismissibleToast::error(format!("{err}")),
                                window_id,
                                ctx,
                            );
                        });
                    }
                },
                FilePickerConfiguration::new().folders_only(),
            ),
        }
    }

    pub(super) fn handle_open_repository(&mut self, path: &str, ctx: &mut ViewContext<Self>) {
        let path_buf = PathBuf::from(path);
        ProjectManagementModel::handle(ctx).update(ctx, |projects, ctx| {
            projects.upsert_project(path_buf.clone(), ctx);
        });
        self.add_tab_with_pane_layout(
            PanesLayout::SingleTerminal(Box::new(NewTerminalOptions {
                initial_directory: Some(path_buf.clone()),
                hide_homepage: true,
                ..Default::default()
            })),
            Arc::new(HashMap::new()),
            None,
            ctx,
        );
    }

    pub(crate) fn handle_file_tree_event(
        &mut self,
        pane_group: ViewHandle<PaneGroup>,
        event: &pane_group::Event,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            pane_group::Event::AppStateChanged => {
                ctx.dispatch_global_action("workspace:save_app", ());
                self.refresh_working_directories_for_pane_group(&pane_group, ctx);
                self.update_active_session(ctx);

                if FeatureFlag::DirectoryTabColors.is_enabled() {
                    if let Some(tab) = self
                        .tabs
                        .iter_mut()
                        .find(|t| t.pane_group.id() == pane_group.id())
                    {
                        Self::sync_codebase_tab_color(tab, ctx);
                    }
                }
            }
            pane_group::Event::ActiveSessionChanged => {
                self.update_active_session(ctx);
                // ctx.notify();
            }
            pane_group::Event::Escape => {
                if self.current_workspace_state.is_resource_center_open {
                    self.current_workspace_state.is_resource_center_open = false;
                    ctx.notify()
                }
            }
            pane_group::Event::Exited { add_to_undo_stack } => {
                let tab = self.tabs.iter().position(|t| {
                    t.pane_group.id() == pane_group.id()
                        && t.pane_group.window_id(ctx) == pane_group.window_id(ctx)
                });

                if let Some(tab_index) = tab {
                    self.close_tab(tab_index, true, *add_to_undo_stack, ctx);
                }
            }
            pane_group::Event::PaneTitleUpdated => {
                self.update_window_title(ctx);
                ctx.notify();
            }
            pane_group::Event::ShowCommandSearch(options) => {
                self.show_command_search(options.filter, &options.init_content, ctx);
            }
            pane_group::Event::SendNotification {
                notification,
                pane_id,
            } => {
                // Right now, all notifications are block-specific, but in the future,
                // we might want to serialize a block-agnostic notification context.
                let window_id = ctx.window_id();
                let pane_group_id = pane_group.id();
                let pane_id = *pane_id;
                let notification_data = NotificationContext::BlockOrigin {
                    window_id,
                    pane_group_id,
                    pane_id,
                };

                if let Ok(notification_data_str) = serde_json::to_string(&notification_data) {
                    // Read the notification sound setting from SessionSettings
                    let play_sound = SessionSettings::as_ref(ctx)
                        .notifications
                        .play_notification_sound;

                    ctx.send_desktop_notification(
                        UserNotification::new_with_sound(
                            notification.title.to_string(),
                            notification.body.to_string(),
                            Some(notification_data_str),
                            play_sound,
                        ),
                        move |workspace, notification_error, ctx| {
                            // 未知错误写本地日志,便于排查通知系统问题。
                            if let NotificationSendError::Other { error_message } =
                                &notification_error
                            {
                                log::error!(
                                    "Unknown error when sending notification. error_msg: {error_message}"
                                );
                            }
                            send_telemetry_from_ctx!(
                                TelemetryEvent::NotificationFailedToSend {
                                    error: notification_error.clone()
                                },
                                ctx
                            );

                            // Surface error to user
                            workspace.show_notification_error(
                                notification_error,
                                pane_group_id,
                                pane_id,
                                ctx,
                            );
                        },
                    )
                }
            }
            pane_group::Event::OpenSettings(section) => {
                self.show_settings_with_section(Some(*section), ctx);
            }
            #[cfg(not(target_family = "wasm"))]
            pane_group::Event::OpenPluginInstructionsPane(agent, kind) => {
                self.open_plugin_instructions_pane(*agent, *kind, ctx);
            }
            pane_group::Event::SyncInput(input_type) => {
                self.process_sync_event_for_all_synced_pane_groups(input_type, ctx);
            }
            pane_group::Event::TerminalViewStateChanged => {
                self.update_active_session(ctx);
                ctx.notify();
            }
            pane_group::Event::ExecuteCommand(_) => {}
            pane_group::Event::OpenPromptEditor => {
                self.open_prompt_editor(PromptEditorOpenSource::InputContextMenu, ctx);
            }
            #[cfg_attr(not(feature = "local_fs"), allow(unused_variables))]
            pane_group::Event::OpenFileInWarp { path, session } => {
                #[cfg(feature = "local_fs")]
                {
                    let layout = *EditorSettings::as_ref(ctx).open_file_layout.value();
                    self.open_file_notebook(path.clone(), Some(session.clone()), layout, ctx);
                }
            }
            #[cfg(feature = "local_fs")]
            pane_group::Event::OpenCodeInWarp {
                source,
                layout,
                line_col,
            } => {
                self.open_code(source.clone(), *layout, *line_col, false, &[], ctx);
            }
            #[cfg(feature = "local_fs")]
            pane_group::Event::PreviewCodeInWarp { source } => {
                self.open_code(
                    source.clone(),
                    EditorLayout::SplitPane, // preview always uses split pane
                    None,                    // no line/column for preview
                    true,                    // preview
                    &[],
                    ctx,
                );
            }
            pane_group::Event::CDToDirectory { path } => {
                self.cd_to_directory(path.clone(), ctx);
            }
            pane_group::Event::OpenDirectoryInNewTab { path } => {
                self.open_directory_in_new_tab(path.clone(), ctx);
            }
            pane_group::Event::ToggleCodeReviewPane(_) => {
                self.toggle_right_panel(&pane_group, ctx);
            }
            pane_group::Event::OpenCodeReviewPane(arg) => {
                self.open_code_review_panel_from_arg(arg, pane_group.clone(), ctx);
            }
            pane_group::Event::RunCommand(command) => {
                self.insert_in_input(command.trim(), true, true, ctx);
                ctx.notify();
            }
            pane_group::Event::MaximizePaneToggled | pane_group::Event::CursorMoved => {
                ctx.notify();
            }
            pane_group::Event::FocusPaneGroup => {
                for (index, tab) in self.tabs.iter().enumerate() {
                    if tab.pane_group.id() == pane_group.id() {
                        self.activate_tab(index, ctx);
                        break;
                    }
                }
            }
            pane_group::Event::FocusPane { pane_to_focus } => {
                let Some(tab_index_to_focus) = self
                    .tabs
                    .iter()
                    .position(|tab| tab.pane_group.as_ref(ctx).has_pane_id(*pane_to_focus))
                else {
                    log::warn!("Could not find tab to focus pane");
                    return;
                };

                self.activate_tab(tab_index_to_focus, ctx);

                // TODO(CODE-266): This should focus the correct pane in the tab,
                // but for some reason application focus is not being moved to
                // the correct pane.
                if let Some(tab) = self.tabs.get_mut(tab_index_to_focus) {
                    tab.pane_group.update(ctx, |pane_group, ctx| {
                        if let Some(pane) = pane_group.pane_by_id(*pane_to_focus) {
                            pane.focus(ctx);
                        }
                    });
                }
            }
            pane_group::Event::FocusPaneInWorkspace { locator } => {
                // Focus an existing pane by its locator (used when avoiding duplicate file panes during undo close pane)
                self.focus_pane(*locator, ctx);
            }
            pane_group::Event::PaneFocused => {
                self.current_workspace_state.close_all_modals();

                // Re-evaluate which region is focused and update pane dimming accordingly.
                self.update_pane_dimming_for_current_focus_region(ctx);

                #[cfg(feature = "local_fs")]
                if self
                    .active_tab_pane_group()
                    .as_ref(ctx)
                    .active_session_view(ctx)
                    .is_some()
                    && self.active_tab_pane_group().as_ref(ctx).right_panel_open
                {
                    self.setup_code_review_panel(None, ctx);
                }
            }
            pane_group::Event::RepoChanged => {
                self.refresh_working_directories_for_pane_group(&pane_group, ctx);
                #[cfg(feature = "local_fs")]
                if self.active_tab_pane_group().as_ref(ctx).right_panel_open {
                    self.setup_code_review_panel(None, ctx);
                }

                if FeatureFlag::DirectoryTabColors.is_enabled() {
                    if let Some(tab) = self
                        .tabs
                        .iter_mut()
                        .find(|t| t.pane_group.id() == pane_group.id())
                    {
                        Self::sync_codebase_tab_color(tab, ctx);
                    }
                }
            }
            #[cfg(feature = "local_fs")]
            pane_group::Event::RemoteRepoNavigated {
                host_id,
                indexed_path,
            } => {
                use warp_util::standardized_path::StandardizedPath;

                if let Ok(std_path) = StandardizedPath::try_new(indexed_path) {
                    let remote_id = RemoteRepositoryIdentifier::new(host_id.clone(), std_path);
                    let pane_group_id = pane_group.id();
                    if let Some(file_tree_view) = self
                        .working_directories_model
                        .as_ref(ctx)
                        .get_file_tree_view(pane_group_id)
                    {
                        file_tree_view.update(ctx, |view, ctx| {
                            view.set_remote_root_directories(std::slice::from_ref(&remote_id), ctx);
                        });
                    }
                }
            }
            #[cfg(not(feature = "local_fs"))]
            pane_group::Event::RemoteRepoNavigated { .. } => {}
            pane_group::Event::DroppedOnTabBar { origin, pane_id } => {
                if let Some(hovered_tab_index) = self.hovered_tab_index {
                    match hovered_tab_index {
                        TabBarHoverIndex::BeforeTab(workspace_tab_index) => {
                            // If an editor tab is dropped into a new position in the workspace tab group,
                            // create a new pane and insert it into the group.
                            let pane = if let ActionOrigin::EditorTab(editor_tab_index) = origin {
                                pane_group.update(ctx, |pane_group, ctx| {
                                    pane_group.remove_editor_tab_for_move(
                                        *pane_id,
                                        *editor_tab_index,
                                        ctx,
                                    )
                                })
                            } else {
                                // Otherwise, move the existing pane's contents into the workspace tab group.
                                pane_group.update(ctx, |pane_group, ctx| {
                                    pane_group.remove_pane_for_move(pane_id, ctx)
                                })
                            };

                            if let Some(pane) = pane {
                                self.add_tab_from_existing_pane(pane, workspace_tab_index, ctx);

                                // If the setting is enabled, preserve the color of the original pane's
                                // tab for the newly created tab.
                                if *TabSettings::as_ref(ctx).preserve_active_tab_color.value() {
                                    if let Some(source_tab) = self
                                        .tabs
                                        .iter()
                                        .find(|t| t.pane_group.id() == pane_group.id())
                                    {
                                        let selected = source_tab.selected_color;
                                        let default = source_tab.default_directory_color;
                                        self.tabs[self.active_tab_index].selected_color = selected;
                                        self.tabs[self.active_tab_index].default_directory_color =
                                            default;
                                    }
                                }
                            }
                        }
                        #[cfg_attr(target_family = "wasm", allow(unused_variables))]
                        TabBarHoverIndex::OverTab(workspace_tab_index) => {
                            #[cfg(not(target_family = "wasm"))]
                            {
                                let prefers_tabbed_editor_view = FeatureFlag::TabbedEditorView
                                    .is_enabled()
                                    && *EditorSettings::as_ref(ctx)
                                        .prefer_tabbed_editor_view
                                        .value();

                                let target_pane_group =
                                    self.get_pane_group_view(workspace_tab_index);
                                let target_code_view = target_pane_group.and_then(|pane_group| {
                                    pane_group
                                        .as_ref(ctx)
                                        .code_panes(ctx)
                                        .next()
                                        .map(|(_, view)| view)
                                });

                                if let ActionOrigin::EditorTab(editor_tab_index) = origin {
                                    // If the target pane group has an existing editor view, we want to open the dragged file as a tab in it.
                                    if let Some(target_code_view) = target_code_view {
                                        // If an editor tab is dropped onto its originating workspace tab, ensure that tab becomes the active editor within that workspace tab.
                                        if self.active_tab_index() == workspace_tab_index {
                                            target_code_view.update(ctx, |view, ctx| {
                                                view.set_active_tab_index(*editor_tab_index, ctx);
                                            });
                                            return;
                                        }

                                        let moved_file_location =
                                            pane_group.update(ctx, |pane_group, ctx| {
                                                pane_group.code_pane_by_id(*pane_id).and_then(
                                                    |pane| {
                                                        pane.file_view(ctx).update(
                                                            ctx,
                                                            |file_view, ctx| {
                                                                let moved_file_location = file_view
                                                                    .tab_at(*editor_tab_index)
                                                                    .and_then(|t| {
                                                                        t.location().cloned()
                                                                    });

                                                                file_view.remove_tab_for_move(
                                                                    *editor_tab_index,
                                                                    ctx,
                                                                );

                                                                moved_file_location
                                                            },
                                                        )
                                                    },
                                                )
                                            });

                                        // After removing the file from the origin's editor, we want to open it in the target's editor.
                                        if let Some(location) = moved_file_location {
                                            target_code_view.update(ctx, |view, ctx| {
                                                view.open_or_focus_existing(
                                                    Some(location),
                                                    None,
                                                    ctx,
                                                );
                                            });
                                        }
                                        return;
                                    } else if let Some(target_pane_group) = target_pane_group {
                                        // Otherwise, we want to open the dragged file in a new editor pane in the hovered tab's pane group.
                                        pane_group.update(ctx, |pane_group, ctx| {
                                            pane_group
                                                .code_pane_by_id(*pane_id)
                                                .and_then(|pane| {
                                                    pane.file_view(ctx).update(
                                                        ctx,
                                                        |file_view, ctx| {
                                                            file_view.remove_tab_for_move(
                                                                *editor_tab_index,
                                                                ctx,
                                                            )
                                                        },
                                                    )
                                                })
                                                .map(|new_pane| {
                                                    target_pane_group.update(
                                                        ctx,
                                                        |pane_group, ctx| {
                                                            pane_group.add_pane_with_direction(
                                                                Direction::Right,
                                                                new_pane,
                                                                true, /* focus_new_pane */
                                                                ctx,
                                                            );
                                                        },
                                                    );
                                                })
                                        });
                                    }

                                    self.set_active_tab_index(workspace_tab_index, ctx);
                                    return;
                                } else if prefers_tabbed_editor_view
                                    && pane_id.is_code_pane()
                                    && target_code_view.is_some()
                                    && self.active_tab_index() != workspace_tab_index
                                {
                                    // If a CodePane is dropped onto a tab with another CodePane and grouping is enabled, we want to merge them.
                                    if let Some(target_code_view) = target_code_view.as_ref() {
                                        pane_group.update(ctx, |pane_group, ctx| {
                                            if let Some(pane) = pane_group.code_pane_by_id(*pane_id)
                                            {
                                                pane.file_view(ctx).update(
                                                    ctx,
                                                    |source_file_view, ctx| {
                                                        target_code_view.update(
                                                            ctx,
                                                            |target_code_view, ctx| {
                                                                target_code_view.merge_tabs(
                                                                    source_file_view,
                                                                    ctx,
                                                                );
                                                            },
                                                        );
                                                    },
                                                );
                                                pane_group.remove_pane_for_move(pane_id, ctx);
                                            }
                                        });
                                    }
                                    self.set_active_tab_index(workspace_tab_index, ctx);
                                    return;
                                }
                            }

                            #[allow(unreachable_code)]
                            // Otherwise, we want to perform a left split on the root.
                            pane_group.update(ctx, |pane_group, ctx| {
                                pane_group.move_pane_with_root_split(
                                    *pane_id,
                                    Direction::Left,
                                    ctx,
                                );
                            });
                        }
                    }
                }
            }
            pane_group::Event::SwitchTabFocusAndMovePane {
                tab_idx,
                pane_id,
                hidden_pane_preview_direction,
            } => {
                #[cfg(feature = "local_fs")]
                let prefers_tabbed_editor_view = FeatureFlag::TabbedEditorView.is_enabled()
                    && *EditorSettings::as_ref(ctx)
                        .prefer_tabbed_editor_view
                        .value();

                #[cfg(not(feature = "local_fs"))]
                let prefers_tabbed_editor_view = false;

                // If a code pane is being dragged over a workspace tab with an existing code pane,
                // we don't allow it to be placed freely. Instead, it should be merged into the existing
                // code pane in the target tab (handled above in the OverTab case).
                let should_not_move_pane = prefers_tabbed_editor_view
                    && pane_id.is_code_pane()
                    && self
                        .get_pane_group_view(*tab_idx)
                        .map(|target_pane_group| {
                            target_pane_group.read(ctx, |pane_group, _| pane_group.has_code_panes())
                        })
                        .unwrap_or(false);

                // If we are already on this tab, then we should just make sure the pane is hidden.
                if self.active_tab_index() == *tab_idx || should_not_move_pane {
                    pane_group.update(ctx, |pane_group, ctx| {
                        pane_group.hide_pane_for_move(*pane_id, ctx)
                    });
                    return;
                };

                if let Some(pane) = pane_group.update(ctx, |pane_group, ctx| {
                    pane_group.remove_pane_for_move(pane_id, ctx)
                }) {
                    self.set_active_tab_index(*tab_idx, ctx);
                    self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
                        pane_group.add_pane_as_hidden(pane, *hidden_pane_preview_direction, ctx)
                    });
                }
            }
            pane_group::Event::UpdateHoveredTabIndex { tab_hover_index } => {
                self.hovered_tab_index = Some(*tab_hover_index);
                ctx.notify();
            }
            pane_group::Event::ClearHoveredTabIndex => self.hovered_tab_index = None,
            pane_group::Event::OpenPalette {
                mode,
                source,
                query,
            } => self.open_palette_action(*mode, *source, query.as_deref(), ctx),
            pane_group::Event::FileUploadCommand {
                upload_id,
                command: _,
                remote_pane_id,
                local_pane_id,
            } => {
                self.file_upload_sessions
                    .local_to_remote_map
                    .insert(*local_pane_id, *remote_pane_id);
                self.file_upload_sessions
                    .local_to_upload_id_map
                    .insert(*local_pane_id, (*remote_pane_id, *upload_id));
                self.file_upload_sessions
                    .upload_id_to_local_map
                    .insert((*remote_pane_id, *upload_id), *local_pane_id);
            }
            pane_group::Event::FileUploadPasswordPending { local_pane_id } => {
                if let Some(remote_pane_id) = self
                    .file_upload_sessions
                    .local_to_remote_map
                    .get(local_pane_id)
                {
                    let (_, upload_id) = self
                        .file_upload_sessions
                        .local_to_upload_id_map
                        .get(local_pane_id)
                        .expect("Local session should map to upload ID");

                    let terminal_view =
                        self.active_tab_pane_group().read(ctx, |pane_group, ctx| {
                            pane_group
                                .terminal_view_from_pane_id(*remote_pane_id, ctx)
                                .expect("PaneGroup should find remote pane ID")
                        });
                    terminal_view.update(ctx, |terminal_view, ctx| {
                        terminal_view
                            .ssh_file_upload()
                            .update(ctx, |file_upload, ctx| {
                                file_upload.prompt_for_file_upload_password(*upload_id, ctx);
                            });
                    });
                }
            }
            pane_group::Event::FileUploadFinished {
                local_pane_id,
                exit_code,
            } => {
                if let Some(remote_pane_id) = self
                    .file_upload_sessions
                    .local_to_remote_map
                    .get(local_pane_id)
                {
                    let (_, upload_id) = self
                        .file_upload_sessions
                        .local_to_upload_id_map
                        .get(local_pane_id)
                        .expect("Local session should map to upload ID");

                    let terminal_view =
                        self.active_tab_pane_group().read(ctx, |pane_group, ctx| {
                            pane_group
                                .terminal_view_from_pane_id(*remote_pane_id, ctx)
                                .expect("PaneGroup should find remote pane ID")
                        });

                    terminal_view.update(ctx, |terminal_view, ctx| {
                        terminal_view
                            .ssh_file_upload()
                            .update(ctx, |file_upload, ctx| {
                                file_upload.file_upload_finished(*upload_id, exit_code, ctx);
                            });
                    });
                }
            }
            pane_group::Event::OpenFileUploadSession {
                remote_pane_id,
                upload_id,
            } => {
                // Find the local pane handling the upload.
                let local_pane_id = *self
                    .file_upload_sessions
                    .upload_id_to_local_map
                    .get(&(*remote_pane_id, *upload_id))
                    .expect("Upload ID should map to a local session");

                // Toggle the visibility of the local pane.
                let local_pane_open =
                    self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
                        pane_group.toggle_pane_visibility_for_job(local_pane_id.into(), ctx)
                    });

                // Inform the remote pane of the state of the local pane.
                let terminal_view = self.active_tab_pane_group().read(ctx, |pane_group, ctx| {
                    pane_group
                        .terminal_view_from_pane_id(*remote_pane_id, ctx)
                        .expect("PaneGroup should find remote pane ID")
                });
                terminal_view.update(ctx, |terminal_view, ctx| {
                    terminal_view
                        .ssh_file_upload()
                        .update(ctx, |file_upload, ctx| {
                            file_upload.local_session_state_changed(
                                *upload_id,
                                local_pane_open,
                                ctx,
                            );
                        });
                });
            }
            pane_group::Event::TerminateFileUploadSession {
                remote_pane_id,
                upload_id,
            } => {
                // Find the local pane handling the upload.
                let local_pane_id = *self
                    .file_upload_sessions
                    .upload_id_to_local_map
                    .get(&(*remote_pane_id, *upload_id))
                    .expect("Upload ID should map to a local session");

                // Close the local pane.
                self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
                    pane_group.close_pane(local_pane_id.into(), ctx);
                });
            }
            pane_group::Event::ShowToast {
                message,
                flavor,
                pane_id,
            } => {
                let pane_group_id = pane_group.id();
                self.toast_stack.update(ctx, |toast_stack, ctx| {
                    let mut toast = DismissibleToast::new(message.clone(), *flavor);
                    if let Some(pane_id) = pane_id {
                        let locator = PaneViewLocator {
                            pane_group_id,
                            pane_id: *pane_id,
                        };
                        toast = toast.with_on_body_click(move |ctx| {
                            ctx.dispatch_typed_action(&WorkspaceAction::FocusPane(locator));
                        });
                    }
                    toast_stack.add_ephemeral_toast(toast, ctx);
                });
            }
            pane_group::Event::OpenThemeChooser => {
                self.show_theme_chooser_for_custom_theme(ctx);
            }
            pane_group::Event::OpenFilesPalette { source } => {
                self.open_palette_action(PaletteMode::Files, *source, None, ctx);
            }
            pane_group::Event::ToggleLeftPanel {
                target_view,
                force_open,
            } => {
                let is_target_active =
                    self.left_panel_view
                        .read(ctx, |left_panel, _| match target_view {
                            LeftPanelTargetView::FileTree => left_panel.is_file_tree_active(),
                        });

                if self.active_tab_pane_group().as_ref(ctx).left_panel_open && is_target_active {
                    // No-op if we are forcing the target to open when it is already active.
                    if !*force_open {
                        self.toggle_left_panel(ctx);
                    }
                } else {
                    if !self.active_tab_pane_group().as_ref(ctx).left_panel_open {
                        self.toggle_left_panel(ctx);
                    }
                    self.left_panel_view.update(ctx, |left_panel, ctx| {
                        let action = match target_view {
                            LeftPanelTargetView::FileTree => LeftPanelAction::ProjectExplorer,
                        };
                        left_panel.handle_action_with_force_open(&action, *force_open, ctx);
                    });
                }
            }
            #[cfg(feature = "local_fs")]
            pane_group::Event::OpenFileWithTarget {
                path,
                target,
                line_col,
            } => {
                self.open_file_with_target(
                    path.clone(),
                    target.clone(),
                    *line_col,
                    CodeSource::Link {
                        path: path.clone(),
                        range_start: None,
                        range_end: None,
                    },
                    ctx,
                );
            }
            // Zap:终端里 Ctrl/Cmd+点击远端 SSH 文件路径,走 buffer-sync 协议打开。
            #[cfg(all(feature = "local_tty", feature = "local_fs"))]
            pane_group::Event::OpenRemoteFileFromTerminal {
                remote_path,
                line_col,
            } => {
                self.open_remote_file_with_target(remote_path.clone(), *line_col, ctx);
            }
            #[cfg(feature = "local_fs")]
            pane_group::Event::FileRenamed { old_path, new_path } => {
                self.rename_tabs_with_file_path(old_path, new_path, ctx);
            }
            #[cfg(feature = "local_fs")]
            pane_group::Event::FileDeleted { path } => {
                self.close_tabs_with_file_path(path, ctx);
            }
            // Zap Wave 7-3:`pane_group::Event::OpenEnvironmentManagementPane` handler 随
            // ambient-agent UI 子系统物理删。
            pane_group::Event::LeftPanelToggled { is_open } => {
                // Only handle visibility changes from the active pane group.
                if pane_group.id() == self.active_tab_pane_group().id() {
                    self.left_panel_open = *is_open;
                    self.left_panel_view.update(ctx, |left_panel, ctx| {
                        left_panel.on_left_panel_visibility_changed(ctx);
                    });
                }
            }
            pane_group::Event::InsertCodeReviewComments {
                repo_path,
                comments,
                diff_mode,
                open_code_review,
            } => {
                if let Some(open_code_review) = open_code_review {
                    self.open_code_review_panel_from_arg(open_code_review, pane_group.clone(), ctx);
                }

                self.working_directories_model
                    .update(ctx, |working_directories, ctx| {
                        working_directories.insert_code_review_comments(
                            pane_group.id(),
                            repo_path.as_path(),
                            comments,
                            diff_mode,
                            ctx,
                        )
                    });
            }
            pane_group::Event::OpenCodeReviewPaneAndScrollToComment {
                open_code_review,
                comment,
                diff_mode,
            } => {
                self.open_code_review_panel_from_arg(open_code_review, pane_group.clone(), ctx);

                let Some(repo_path) = &open_code_review.repo_path else {
                    return;
                };
                self.working_directories_model
                    .update(ctx, |working_directories, ctx| {
                        working_directories.upsert_flattened_code_review_comments(
                            repo_path,
                            vec![comment.clone()],
                            ctx,
                        );
                    });

                let Some(code_review_view) = self
                    .working_directories_model
                    .as_ref(ctx)
                    .get_code_review_view(pane_group.id(), repo_path)
                else {
                    return;
                };
                code_review_view.update(ctx, |code_review, ctx| {
                    code_review.navigate_to_imported_comment(comment.id, diff_mode.clone(), ctx);
                });
            }
            pane_group::Event::ImportAllCodeReviewComments {
                comments,
                diff_mode,
                open_code_review,
            } => {
                self.open_code_review_panel_from_arg(open_code_review, pane_group.clone(), ctx);

                let Some(repo_path) = &open_code_review.repo_path else {
                    return;
                };
                self.working_directories_model
                    .update(ctx, |working_directories, ctx| {
                        working_directories.upsert_flattened_code_review_comments(
                            repo_path,
                            comments.clone(),
                            ctx,
                        );
                    });

                if let Some(code_review_view) = self
                    .working_directories_model
                    .as_ref(ctx)
                    .get_code_review_view(pane_group.id(), repo_path.as_path())
                {
                    code_review_view.update(ctx, |code_review_view, ctx| {
                        code_review_view.set_diff_base(diff_mode.clone(), ctx);
                        code_review_view.expand_comment_list(ctx);
                    });
                }
            }
        }
    }

    /// Opens a given URL in the desktop Zap app if installed, or redirects to download page.
    #[cfg(target_family = "wasm")]
    pub(super) fn open_link_on_desktop(&mut self, url: &Url, ctx: &mut ViewContext<Self>) {
        use crate::settings::app_installation_detection::{
            UserAppInstallDetectionSettings, UserAppInstallStatus,
        };

        // Check if the desktop app is installed
        let is_app_installed = *UserAppInstallDetectionSettings::as_ref(ctx)
            .user_app_installation_detected
            .value()
            == UserAppInstallStatus::Detected;

        if !is_app_installed {
            // App not installed - redirect to download page
            ctx.open_url("https://warp.dev/download");
            // In webapp code we cannot distinguish between
            // the localhost:9277/install_detection endpoint not running (not installed) vs
            // the browser blocking Local Network Access which results in CORS error;
            // the browser intentionally obscures the error root cause for privacy reasons.
            // Many users' browser settings will block Local Network Access so this will end up redirecting to download page,
            // even if they have the app installed.
            let toast_message = format!(
                "Have Zap installed but redirecting to download page?\nEnable Local Network Access for the Zap web launcher in your browser."
            );
            self.toast_stack.update(ctx, |toast_stack, ctx| {
                toast_stack.add_persistent_toast(DismissibleToast::default(toast_message), ctx)
            });
            // Still try to open the url on desktop below
        }

        // Open the URL on desktop. This does nothing if the app isn't installed.
        crate::uri::web_intent_parser::open_url_on_desktop(url);
    }
}
