//! Context menus.

use super::*;

impl TerminalView {
    pub fn is_context_menu_open(&self) -> bool {
        self.context_menu_state.is_some()
    }

    pub(super) fn context_menu_items(
        &self,
        menu_source: &BlockListMenuSource,
        ctx: &mut ViewContext<Self>,
    ) -> Vec<MenuItem<TerminalAction>> {
        let model = self.model.lock();

        let mut items = match (
            menu_source,
            self.highlighted_link.as_ref(),
            self.selected_blocks.is_empty(),
        ) {
            (
                BlockListMenuSource::RegularBlockRightClick { .. }
                | BlockListMenuSource::RichContentBlockRightClick { .. },
                Some(highlighted_link),
                _,
            ) => {
                match highlighted_link {
                    GridHighlightedLink::Url(url) => {
                        let url_content =
                            Some(model.link_at_range(url, RespectObfuscatedSecrets::Yes));
                        url_content
                            .map(|url_content| {
                                vec![MenuItemFields::new(crate::t!("menu-block-copy-url"))
                                    .with_on_select_action(TerminalAction::ContextMenu(
                                        ContextMenuAction::CopyUrl { url_content },
                                    ))
                                    .into_item()]
                            })
                            .unwrap_or_default()
                    }
                    #[cfg(feature = "local_fs")]
                    GridHighlightedLink::File(file_link) => {
                        let path = file_link.get_inner().absolute_path();
                        let show_in_file_explorer_menu_item_label = if cfg!(target_os = "macos") {
                            crate::t!("menu-block-show-in-finder")
                        } else {
                            crate::t!("menu-block-show-containing-folder")
                        };
                        path.map(|path| {
                            let mut items = vec![
                                MenuItemFields::new(crate::t!("menu-block-copy-path"))
                                    .with_on_select_action(TerminalAction::ContextMenu(
                                        ContextMenuAction::CopyUrl {
                                            url_content: path.to_string_lossy().into(),
                                        },
                                    ))
                                    .into_item(),
                                MenuItemFields::new(show_in_file_explorer_menu_item_label)
                                    .with_on_select_action(TerminalAction::ShowInFileExplorer(
                                        path.clone(),
                                    ))
                                    .into_item(),
                            ];

                            if is_markdown_file(&path) {
                                items.push(
                                    MenuItemFields::new(crate::t!("menu-block-open-in-warp"))
                                        .with_on_select_action(TerminalAction::OpenFileInWarp(path))
                                        .into_item(),
                                );
                                // Because the default for cmd-click is to open in Zap, we also
                                // have an open-in-editor option.
                                items.push(
                                    MenuItemFields::new(crate::t!("menu-block-open-in-editor"))
                                        .with_on_select_action(TerminalAction::OpenGridLink(
                                            highlighted_link.clone(),
                                        ))
                                        .into_item(),
                                );
                            }

                            items
                        })
                        .unwrap_or_default()
                    }
                }
            }
            (
                BlockListMenuSource::RegularTextRightClick { .. }
                | BlockListMenuSource::RichContentTextRightClick { .. },
                None,
                true,
            ) => {
                vec![
                    MenuItemFields::new(crate::t!("menu-block-copy"))
                        .with_on_select_action(TerminalAction::ContextMenu(
                            ContextMenuAction::CopySelectedText,
                        ))
                        .with_key_shortcut_label(keybinding_name_to_display_string(
                            "terminal:copy",
                            ctx,
                        ))
                        .into_item(),
                    MenuItemFields::new(crate::t!("menu-block-insert-into-input"))
                        .with_on_select_action(TerminalAction::ContextMenu(
                            ContextMenuAction::InsertSelectedText,
                        ))
                        .into_item(),
                ]
            }
            (
                BlockListMenuSource::BlockOverflowButton { .. }
                | BlockListMenuSource::BlockKeybinding { .. }
                | BlockListMenuSource::RegularBlockRightClick { .. }
                | BlockListMenuSource::RichContentBlockRightClick { .. }
                | BlockListMenuSource::OutsideBlockRightClick { .. },
                None,
                false,
            ) => {
                let tail_block_index = self
                    .selected_blocks
                    .tail()
                    .expect("Expected at least one block to be selected.");

                let tail_block = match model.block_list().block_at(tail_block_index) {
                    None => return vec![],
                    Some(block) => block,
                };

                let is_single_selection = self.selected_blocks.is_singleton();
                let is_active_block_selected = self
                    .selected_blocks
                    .is_selected(model.block_list().active_block_index());
                let is_active_block_running = model
                    .block_list()
                    .active_block()
                    .is_active_and_long_running();

                let copy_commands_str = if is_single_selection {
                    crate::t!("menu-block-copy-command")
                } else {
                    crate::t!("menu-block-copy-commands")
                };
                let copy_str = crate::t!("menu-block-copy");
                let find_str = if is_single_selection {
                    crate::t!("menu-block-find-within-block")
                } else {
                    crate::t!("menu-block-find-within-blocks")
                };
                let scroll_to_top_str = if is_single_selection {
                    crate::t!("menu-block-scroll-to-top-of-block")
                } else {
                    crate::t!("menu-block-scroll-to-top-of-blocks")
                };
                let scroll_to_bottom_str = if is_single_selection {
                    crate::t!("menu-block-scroll-to-bottom-of-block")
                } else {
                    crate::t!("menu-block-scroll-to-bottom-of-blocks")
                };

                // currently, we don't support share for multi selections
                let is_share_disabled =
                    !is_single_selection || (is_active_block_selected && is_active_block_running);

                let is_copy_commands_disabled =
                    is_single_selection && tail_block.command_to_string().trim().is_empty();
                let is_copy_both_disabled =
                    is_copy_commands_disabled && tail_block.output_to_string().trim().is_empty();

                // Zap:删除 "Share block..." / "Share session..." 入口(云端依赖)
                let _ = is_share_disabled;

                let mut items = vec![
                    MenuItemFields::new(copy_str)
                        .with_on_select_action(TerminalAction::ContextMenu(
                            ContextMenuAction::CopyBlocks,
                        ))
                        .with_key_shortcut_label(keybinding_name_to_display_string(
                            "terminal:copy",
                            ctx,
                        ))
                        .with_disabled(is_copy_both_disabled)
                        .into_item(),
                    MenuItemFields::new(copy_commands_str)
                        .with_on_select_action(TerminalAction::ContextMenu(
                            ContextMenuAction::CopyBlockCommands,
                        ))
                        .with_key_shortcut_label(keybinding_name_to_display_string(
                            "terminal:copy_commands",
                            ctx,
                        ))
                        .with_disabled(is_copy_commands_disabled)
                        .into_item(),
                ];

                if is_single_selection {
                    let mut copy_output_menu_item =
                        MenuItemFields::new(crate::t!("menu-block-copy-output"))
                            .with_on_select_action(TerminalAction::ContextMenu(
                                ContextMenuAction::CopyBlockOutputs,
                            ))
                            .with_disabled(tail_block.output_grid().is_empty());

                    // If there is an active filter on a block, then we want to display a
                    // Copy filtered output option and assign the "terminal:copy_outputs" keybinding to it.
                    if tail_block.has_active_filter() {
                        items.insert(
                            1,
                            MenuItemFields::new(crate::t!("menu-block-copy-filtered-output"))
                                .with_on_select_action(TerminalAction::ContextMenu(
                                    ContextMenuAction::CopyBlockFilteredOutputs,
                                ))
                                .with_key_shortcut_label(keybinding_name_to_display_string(
                                    "terminal:copy_outputs",
                                    ctx,
                                ))
                                .into_item(),
                        );
                        items.insert(2, copy_output_menu_item.into_item());
                    } else {
                        copy_output_menu_item = copy_output_menu_item.with_key_shortcut_label(
                            keybinding_name_to_display_string("terminal:copy_outputs", ctx),
                        );
                        items.insert(2, copy_output_menu_item.into_item());
                    }

                    let mut prompt_items = self.copy_prompt_menu_items(
                        self.input_is_on_git_branch(&model),
                        self.is_rprompt_shown(&model),
                        PromptPosition::Block(tail_block_index),
                    );
                    items.push(MenuItem::Separator);
                    items.append(&mut prompt_items);
                }

                items.append(&mut vec![
                    MenuItem::Separator,
                    MenuItemFields::new(find_str)
                        .with_on_select_action(TerminalAction::ContextMenu(
                            ContextMenuAction::FindWithinBlock,
                        ))
                        .with_key_shortcut_label(keybinding_name_to_display_string(
                            "terminal:find",
                            ctx,
                        ))
                        .into_item(),
                ]);
                items.append(&mut vec![MenuItemFields::new(crate::t!(
                    "menu-block-toggle-block-filter"
                ))
                .with_on_select_action(TerminalAction::ToggleBlockFilterOnSelectedOrLastBlock(
                    ToggleBlockFilterSource::ContextMenu,
                ))
                .with_key_shortcut_label(keybinding_name_to_display_string(
                    TOGGLE_BLOCK_FILTER_KEYBINDING,
                    ctx,
                ))
                .into_item()]);
                items.append(&mut vec![MenuItemFields::new(crate::t!(
                    "menu-block-toggle-bookmark"
                ))
                .with_on_select_action(TerminalAction::ContextMenu(
                    ContextMenuAction::ToggleBookmark,
                ))
                .with_key_shortcut_label(keybinding_name_to_display_string(
                    "terminal:bookmark_selected_block",
                    ctx,
                ))
                .into_item()]);

                items.append(&mut vec![
                    MenuItem::Separator,
                    MenuItemFields::new(scroll_to_top_str)
                        .with_on_select_action(TerminalAction::ContextMenu(
                            ContextMenuAction::ScrollToTopOfBlock,
                        ))
                        .with_key_shortcut_label(keybinding_name_to_display_string(
                            "terminal:scroll_to_top_of_selected_block",
                            ctx,
                        ))
                        .into_item(),
                ]);
                items.append(&mut vec![MenuItemFields::new(scroll_to_bottom_str)
                    .with_on_select_action(TerminalAction::ContextMenu(
                        ContextMenuAction::ScrollToBottomOfBlock,
                    ))
                    .with_key_shortcut_label(keybinding_name_to_display_string(
                        "terminal:scroll_to_bottom_of_selected_block",
                        ctx,
                    ))
                    .into_item()]);

                items
            }
            (
                BlockListMenuSource::RichContentBlockRightClick { .. }
                | BlockListMenuSource::OutsideBlockRightClick { .. },
                None,
                true,
            ) => {
                // If selection is empty, only show non-block related options
                let items: Vec<MenuItem<TerminalAction>> = Vec::new();
                items
            }
            _ => vec![],
        };

        if matches!(
            menu_source,
            BlockListMenuSource::RegularBlockRightClick { .. }
                | BlockListMenuSource::RegularTextRightClick { .. }
                | BlockListMenuSource::RichContentBlockRightClick { .. }
                | BlockListMenuSource::RichContentTextRightClick { .. }
                | BlockListMenuSource::OutsideBlockRightClick { .. }
        ) {
            let current_shell = model.shell_launch_state().available_shell();
            let pane_context_menu_items = self.pane_context_menu_items(current_shell, ctx);
            // Only add the separator if there's something before and after it.
            if !items.is_empty() && !pane_context_menu_items.is_empty() {
                items.push(MenuItem::Separator);
            }
            if !pane_context_menu_items.is_empty() {
                items.extend(pane_context_menu_items);
            }
        }

        items
    }

    pub(super) fn copy_prompt_menu_items(
        &self,
        is_on_git_branch: bool,
        is_rprompt_shown: bool,
        position: PromptPosition,
    ) -> Vec<MenuItem<TerminalAction>> {
        let mut items = vec![MenuItemFields::new(crate::t!("menu-block-copy-prompt"))
            .with_on_select_action(TerminalAction::ContextMenu(ContextMenuAction::CopyPrompt {
                position,
                part: PromptPart::EntirePrompt,
            }))
            .into_item()];

        if is_rprompt_shown {
            items.push(
                MenuItemFields::new(crate::t!("menu-block-copy-right-prompt"))
                    .with_on_select_action(TerminalAction::ContextMenu(
                        ContextMenuAction::CopyRprompt,
                    ))
                    .into_item(),
            );
        }

        items.push(
            MenuItemFields::new(crate::t!("menu-block-copy-working-directory"))
                .with_on_select_action(TerminalAction::ContextMenu(ContextMenuAction::CopyPrompt {
                    position,
                    part: PromptPart::Pwd,
                }))
                .into_item(),
        );

        if is_on_git_branch {
            items.push(
                MenuItemFields::new(crate::t!("menu-block-copy-git-branch"))
                    .with_on_select_action(TerminalAction::ContextMenu(
                        ContextMenuAction::CopyPrompt {
                            position,
                            part: PromptPart::GitBranch,
                        },
                    ))
                    .into_item(),
            )
        }
        items
    }

    pub(super) fn pane_context_menu_items(
        &self,
        shell: Option<AvailableShell>,
        ctx: &mut ViewContext<Self>,
    ) -> Vec<MenuItem<TerminalAction>> {
        let mut items = vec![];

        if ContextFlag::CreateNewSession.is_enabled() {
            items.extend(vec![
                MenuItemFields::new(crate::t!("menu-block-split-pane-right"))
                    .with_on_select_action(TerminalAction::SplitRight(shell.clone()))
                    .with_key_shortcut_label(keybinding_name_to_display_string(
                        "pane_group:add_right",
                        ctx,
                    ))
                    .into_item(),
                MenuItemFields::new(crate::t!("menu-block-split-pane-left"))
                    .with_on_select_action(TerminalAction::SplitLeft(shell.clone()))
                    .with_key_shortcut_label(keybinding_name_to_display_string(
                        "pane_group:add_left",
                        ctx,
                    ))
                    .into_item(),
                MenuItemFields::new(crate::t!("menu-block-split-pane-down"))
                    .with_on_select_action(TerminalAction::SplitDown(shell.clone()))
                    .with_key_shortcut_label(keybinding_name_to_display_string(
                        "pane_group:add_down",
                        ctx,
                    ))
                    .into_item(),
                MenuItemFields::new(crate::t!("menu-block-split-pane-up"))
                    .with_on_select_action(TerminalAction::SplitUp(shell))
                    .with_key_shortcut_label(keybinding_name_to_display_string(
                        "pane_group:add_up",
                        ctx,
                    ))
                    .into_item(),
            ]);
        }

        let pane_state = self.split_pane_state(ctx);
        if pane_state.is_in_split_pane() {
            let is_maximized = pane_state.is_maximized();
            items.push(
                MenuItemFields::toggle_pane_action(is_maximized)
                    .with_on_select_action(TerminalAction::ToggleMaximizePane)
                    .with_key_shortcut_label(keybinding_name_to_display_string(
                        "pane_group:toggle_maximize_pane",
                        ctx,
                    ))
                    .into_item(),
            );

            items.push(
                MenuItemFields::new(crate::t!("menu-block-close-pane"))
                    .with_on_select_action(TerminalAction::Close)
                    .with_key_shortcut_label(
                        custom_tag_to_keystroke(CustomAction::CloseCurrentSession.into())
                            .map(|keystroke| keystroke.displayed()),
                    )
                    .into_item(),
            );
        }

        items
    }

    pub(super) fn prompt_context_menu_items(
        &self,
        ctx: &AppContext,
    ) -> Vec<MenuItem<TerminalAction>> {
        let copy_prompt = MenuItemFields::new(crate::t!("menu-block-copy-prompt"))
            .with_on_select_action(TerminalAction::ContextMenu(ContextMenuAction::CopyPrompt {
                position: PromptPosition::Input,
                part: PromptPart::EntirePrompt,
            }))
            .into_item();

        let edit_menu_item = Some(
            MenuItemFields::new(crate::t!("menu-block-edit-prompt"))
                .with_on_select_action(TerminalAction::ContextMenu(ContextMenuAction::EditPrompt))
                .into_item(),
        );

        if *SessionSettings::as_ref(ctx).honor_ps1 {
            let mut items = vec![copy_prompt];
            if self.is_rprompt_shown(&self.model.lock()) {
                items.push(
                    MenuItemFields::new(crate::t!("menu-block-copy-right-prompt"))
                        .with_on_select_action(TerminalAction::ContextMenu(
                            ContextMenuAction::CopyRprompt,
                        ))
                        .into_item(),
                );
            }
            if let Some(edit_menu_item) = edit_menu_item {
                items.extend([MenuItem::Separator, edit_menu_item]);
            }
            items
        } else {
            let mut items = vec![copy_prompt];
            let current_prompt_menu_items = self
                .current_prompt
                .as_ref(ctx)
                .copy_menu_items(PromptPosition::Input, ctx);
            if !current_prompt_menu_items.is_empty() {
                items.push(MenuItem::Separator);
                items.extend(current_prompt_menu_items);
            }
            if let Some(edit_menu_item) = edit_menu_item {
                items.extend([MenuItem::Separator, edit_menu_item]);
            }
            items
        }
    }

    pub(super) fn show_prompt_context_menu(
        &mut self,
        position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        let items = self.prompt_context_menu_items(ctx);
        self.show_context_menu(
            ContextMenuState {
                menu_type: ContextMenuType::Prompt { position },
            },
            items,
            ctx,
        );
    }

    pub(super) fn input_context_menu_items(
        &self,
        ctx: &mut ViewContext<Self>,
    ) -> Vec<MenuItem<TerminalAction>> {
        let model = self.model.lock();
        let mut items = Vec::new();

        // Input editor is not available for read-only viewers in a shared session,
        // so certain menu items are disabled/removed
        let is_editor_disabled = false;

        // Section 1: Cut, Copy, Copy All, Paste, Share Session
        let (all_current_input_text, selected_input_text) = self.input.read(ctx, |input, ctx| {
            input.editor().read(ctx, |editor, ctx| {
                (editor.buffer_text(ctx), editor.selected_text(ctx))
            })
        });

        if !selected_input_text.is_empty() {
            items.extend([
                MenuItemFields::new(crate::t!("menu-input-cut"))
                    .with_on_select_action(TerminalAction::InputContextMenuItem(
                        InputContextMenuAction::CutSelectedText,
                    ))
                    .into_item(),
                MenuItemFields::new(crate::t!("menu-input-copy"))
                    .with_on_select_action(TerminalAction::InputContextMenuItem(
                        InputContextMenuAction::CopySelectedText,
                    ))
                    .with_key_shortcut_label(keybinding_name_to_display_string(
                        "terminal:copy",
                        ctx,
                    ))
                    .into_item(),
            ]);
        }

        if !all_current_input_text.is_empty() & selected_input_text.is_empty() {
            items.push(
                MenuItemFields::new(crate::t!("menu-input-select-all"))
                    .with_on_select_action(TerminalAction::InputContextMenuItem(
                        InputContextMenuAction::SelectAll,
                    ))
                    .with_key_shortcut_label(keybinding_name_to_display_string(
                        "editor_view:select_all",
                        ctx,
                    ))
                    .with_disabled(is_editor_disabled)
                    .into_item(),
            );
        }

        items.push(
            MenuItemFields::new(crate::t!("menu-input-paste"))
                .with_on_select_action(TerminalAction::InputContextMenuItem(
                    InputContextMenuAction::Paste,
                ))
                .with_key_shortcut_label(keybinding_name_to_display_string("terminal:paste", ctx))
                .with_disabled(is_editor_disabled)
                .into_item(),
        );

        // Section 2: AI Command Search, Ask Zap AI
        items.extend([
            MenuItem::Separator,
            MenuItemFields::new(crate::t!("menu-input-command-search"))
                .with_on_select_action(TerminalAction::InputContextMenuItem(
                    InputContextMenuAction::ShowCommandSearch,
                ))
                .with_key_shortcut_label(keybinding_name_to_display_string(
                    "workspace:show_command_search",
                    ctx,
                ))
                .with_disabled(is_editor_disabled)
                .into_item(),
        ]);

        // Section 4: input hint text toggle
        if !is_editor_disabled {
            let input_settings = InputSettings::as_ref(ctx);
            let toggle_hint_text_label = if *input_settings.show_hint_text {
                crate::t!("menu-input-hide-hint-text")
            } else {
                crate::t!("menu-input-show-hint-text")
            };
            items.push(MenuItem::Separator);
            items.push(
                MenuItemFields::new(toggle_hint_text_label)
                    .with_on_select_action(TerminalAction::InputContextMenuItem(
                        InputContextMenuAction::ToggleInputHintText,
                    ))
                    .into_item(),
            );
        }
        // Section 5: All Pane related
        let current_shell = model.shell_launch_state().available_shell();
        let pane_context_menu_items = self.pane_context_menu_items(current_shell, ctx);
        if !pane_context_menu_items.is_empty() {
            items.push(MenuItem::Separator);
            items.extend(pane_context_menu_items);
        }

        items
    }

    pub(super) fn show_input_context_menu(
        &mut self,
        position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        let items = self.input_context_menu_items(ctx);

        self.show_context_menu(
            ContextMenuState {
                menu_type: ContextMenuType::Input { position },
            },
            items,
            ctx,
        );

        send_telemetry_from_ctx!(TelemetryEvent::OpenInputContextMenu, ctx);
    }

    /// Helper method to build alt screen context menu items.
    /// Used both when opening the menu and when rebuilding it (e.g., on pane state changes).
    pub(super) fn rebuild_alt_screen_context_menu_items(
        &self,
        ctx: &mut ViewContext<Self>,
    ) -> Vec<MenuItem<TerminalAction>> {
        let mut menu_items = Vec::new();
        let model = self.model.lock();

        let semantic_selection = SemanticSelection::as_ref(ctx);
        let selection_string =
            model.selection_to_string(semantic_selection, self.is_inverted_blocklist(ctx), ctx);
        if selection_string.is_some() {
            menu_items.push(
                MenuItemFields::new(crate::t!("menu-block-copy"))
                    .with_on_select_action(TerminalAction::ContextMenu(
                        ContextMenuAction::CopySelectedText,
                    ))
                    .with_key_shortcut_label(Some("⌘-C"))
                    .into_item(),
            );
        }

        let current_shell = model.shell_launch_state().available_shell();
        let mut pane_context_menu_items = self.pane_context_menu_items(current_shell, ctx);
        if !menu_items.is_empty() && !pane_context_menu_items.is_empty() {
            menu_items.push(MenuItem::Separator);
        }
        if !pane_context_menu_items.is_empty() {
            menu_items.append(&mut pane_context_menu_items);
        }
        menu_items
    }

    pub(super) fn alt_screen_context_menu(
        &mut self,
        position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        let menu_items = self.rebuild_alt_screen_context_menu_items(ctx);
        self.show_context_menu(
            ContextMenuState {
                menu_type: ContextMenuType::AltScreen { position },
            },
            menu_items,
            ctx,
        );
    }

    pub(super) fn block_list_context_menu(
        &mut self,
        menu_source: &BlockListMenuSource,
        ctx: &mut ViewContext<Self>,
    ) {
        match menu_source {
            BlockListMenuSource::BlockOverflowButton { block_index }
            | BlockListMenuSource::RegularBlockRightClick { block_index, .. } => {
                if !self.selected_blocks.is_selected(*block_index) {
                    // If the context menu is already open, we just want to close
                    // the context menu for the existing selections instead of changing
                    // the selections
                    // TODO(INT-922): It doesn't look like this code is actually being reached. Is this behavior intended?
                    if self.is_context_menu_open() {
                        self.close_context_menu(ctx, true);
                        return;
                    }
                    self.reset_selection_to_single_block(*block_index, ctx);
                }
            }

            BlockListMenuSource::BlockKeybinding { .. } => {
                // If the context menu is already open, we just want to close
                // the context menu for the existing selections instead of changing
                // the selections
                if self.is_context_menu_open() {
                    self.close_context_menu(ctx, true);
                    return;
                }
            }

            BlockListMenuSource::RichContentBlockRightClick { .. }
            | BlockListMenuSource::OutsideBlockRightClick { .. } => {
                // Existing text selections should be deselected when opening a context menu
                // elsewhere. This is already done automatically for RegularBlockRightClick,
                // since block selections clear selected text.
                self.clear_selected_text(ctx);
            }

            BlockListMenuSource::RegularTextRightClick { .. }
            | BlockListMenuSource::RichContentTextRightClick { .. } => {}
        }

        let items = self.context_menu_items(menu_source, ctx);
        if !items.is_empty() {
            self.show_context_menu(
                ContextMenuState {
                    menu_type: ContextMenuType::BlockList {
                        menu_source: *menu_source,
                    },
                },
                items,
                ctx,
            );
        }
    }

    pub(super) fn show_context_menu(
        &mut self,
        menu_state: ContextMenuState,
        items: Vec<MenuItem<TerminalAction>>,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.update_view(&self.context_menu, |context_menu, view_ctx| {
            context_menu.set_origin(menu_state.menu_type.origin());
            let width = match menu_state.menu_type {
                ContextMenuType::BlockList { .. }
                | ContextMenuType::AltScreen { .. }
                | ContextMenuType::Prompt { .. }
                | ContextMenuType::Input { .. } => CONTEXT_MENU_WIDTH,
            };
            context_menu.set_width(width);
            // This will also reset the selection.
            context_menu.set_items(items, view_ctx);
        });

        self.context_menu_state = Some(menu_state);
        ctx.focus(&self.context_menu);
        ctx.notify();

        send_telemetry_from_ctx!(
            TelemetryEvent::OpenContextMenu {
                context_menu_info: ContextMenuInfo {
                    menu_type: menu_state.menu_type,
                }
            },
            ctx
        );
    }

    pub(super) fn close_context_menu(
        &mut self,
        ctx: &mut ViewContext<Self>,
        should_redetermine_focus: bool,
    ) {
        if self.context_menu_state.take().is_some() {
            ctx.notify();
            if should_redetermine_focus {
                self.redetermine_global_focus(ctx);
            }
        }
    }

    pub(super) fn context_menu_insert_selected_text(&mut self, ctx: &mut ViewContext<Self>) {
        {
            send_telemetry_from_ctx!(TelemetryEvent::ContextMenuInsertSelectedText, ctx);
            let semantic_selection = SemanticSelection::as_ref(ctx);
            // Note: we purposely separate this expression here, to avoid locking the TerminalModel for the duration of the `if let`
            // block, since downstream functions may need the lock (`Input::insert_internal`).
            let selected_text = self.model.lock().selection_to_string(
                semantic_selection,
                self.is_inverted_blocklist(ctx),
                ctx,
            );
            if let Some(selected_text) = selected_text {
                // We put everything from the selection into the input box, even
                // if it includes non-printable characters. Note that this is
                // important to handle new lines appropriately.
                self.input.update(ctx, |input, ctx| {
                    input.system_insert(&selected_text, ctx);
                    ctx.focus_self();
                })
            }
        }
        self.close_context_menu(ctx, true);
    }

    pub(super) fn context_menu_copy_blocks(&mut self, ctx: &mut ViewContext<Self>) {
        self.copy_blocks(BlockEntity::CommandAndOutput, ctx);
    }

    pub(super) fn context_menu_copy_block_commands(&mut self, ctx: &mut ViewContext<Self>) {
        self.copy_blocks(BlockEntity::Command, ctx);
    }

    pub(super) fn context_menu_copy_block_outputs(&mut self, ctx: &mut ViewContext<Self>) {
        self.copy_blocks(BlockEntity::Output, ctx);
    }

    pub(super) fn context_menu_copy_filtered_block_outputs(&mut self, ctx: &mut ViewContext<Self>) {
        self.copy_blocks(BlockEntity::FilteredOutput, ctx);
    }

    pub(super) fn context_menu_copy_url(&mut self, url_content: &str, ctx: &mut ViewContext<Self>) {
        ctx.clipboard()
            .write(ClipboardContent::plain_text(url_content.to_string()));
        self.close_context_menu(ctx, true);
    }

    pub(super) fn context_menu_copy_selected_text(&mut self, ctx: &mut ViewContext<Self>) {
        send_telemetry_from_ctx!(TelemetryEvent::ContextMenuCopySelectedText, ctx);

        {
            let semantic_selection = SemanticSelection::as_ref(ctx);
            let model = self.model.lock();
            if let Some(selected_text) =
                model.selection_to_string(semantic_selection, self.is_inverted_blocklist(ctx), ctx)
            {
                ctx.clipboard()
                    .write(ClipboardContent::plain_text(selected_text));
            }
        }
        self.close_context_menu(ctx, true);
    }

    pub(super) fn handle_menu_event(&mut self, event: &MenuEvent, ctx: &mut ViewContext<Self>) {
        if let MenuEvent::Close { via_select_item } = event {
            self.close_context_menu(ctx, !*via_select_item);
        }
    }

    pub(super) fn open_block_list_context_menu_via_keybinding(
        &mut self,
        ctx: &mut ViewContext<Self>,
    ) {
        if let Some(block_index) = self.selected_blocks.tail() {
            // We are manually putting the selected block in the hover state
            // before we open the context menu since
            // 1. The buttons need to be visible when the context menu is open
            // 2. We need to use the saved position of the overflow button
            // to know where to open up the context menu, which is only saved
            // using the position ID that includes the block index when a block
            // is hovered. Otherwise, we will have a panic.
            self.hovered_block_index = Some(block_index);
            self.scroll_to_if_not_visible(block_index, ctx);
            self.block_list_context_menu(
                &BlockListMenuSource::BlockKeybinding { block_index },
                ctx,
            );
            ctx.notify();
        }
    }

    pub(super) fn context_menu_action(
        &mut self,
        action: &ContextMenuAction,
        ctx: &mut ViewContext<Self>,
    ) {
        use ContextMenuAction::*;

        match action {
            InsertSelectedText => self.context_menu_insert_selected_text(ctx),
            CopySelectedText => self.context_menu_copy_selected_text(ctx),
            CopyUrl { url_content } => self.context_menu_copy_url(url_content, ctx),
            CopyBlocks => self.context_menu_copy_blocks(ctx),
            CopyBlockCommands => self.context_menu_copy_block_commands(ctx),
            CopyBlockOutputs => self.context_menu_copy_block_outputs(ctx),
            FindWithinBlock => self.find_within_block(ctx),
            ScrollToBottomOfBlock => self.scroll_to_bottom_of_bottommost_selected_block(ctx),
            ScrollToTopOfBlock => self.scroll_to_top_of_topmost_selected_block(ctx),
            ToggleBookmark => self.bookmark_selected_block(ctx),
            CopyPrompt { position, part } => self.copy_prompt(position, part, ctx),
            CopyRprompt => self.copy_rprompt(ctx),
            EditPrompt => self.edit_prompt(ctx),
            CopyBlockFilteredOutputs => self.context_menu_copy_filtered_block_outputs(ctx),
        }
    }

    pub(super) fn handle_input_context_menu_action(
        &mut self,
        action: &InputContextMenuAction,
        ctx: &mut ViewContext<Self>,
    ) {
        use InputContextMenuAction::*;

        match action {
            CutSelectedText => self.cut_selected_text_from_input(ctx),
            CopySelectedText => self.copy_selected_text_from_input(ctx),
            SelectAll => self.select_all_text_from_input(ctx),
            Paste => self.paste_in_input(ctx),
            ShowCommandSearch => self.command_search_from_input(ctx),
            ToggleInputHintText => self.toggle_input_hint_text(ctx),
        }
        self.close_context_menu(ctx, false);
    }
}
