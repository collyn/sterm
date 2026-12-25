//! Links, file paths and secrets in the grid.

use super::*;

impl TerminalView {
    pub fn hovered_block_index(&self) -> Option<BlockIndex> {
        self.hovered_block_index
    }

    #[cfg(feature = "integration_tests")]
    pub fn is_secret_tooltip_open(&self) -> bool {
        self.open_secret_tool_tip.is_some()
    }

    pub(super) fn click_on_grid(
        &mut self,
        position: &WithinModel<Point>,
        modifiers: &ModifiersState,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.terminal_is_selecting(&self.model.lock(), ctx) {
            return;
        }

        let handle = {
            let model = self.model.lock();
            model.secret_at_point(position).map(|(handle, _)| handle)
        };
        if let Some(handle) = handle {
            self.open_secret_tool_tip = Some(SecretTooltip::Grid {
                is_agent_mode: false,
                tooltip: position.replace_inner(handle),
            });
            self.focus_terminal(ctx);
        }

        let should_directly_open_link = should_directly_open_link(modifiers);
        if *GeneralSettings::as_ref(ctx).link_tooltip
            && !should_directly_open_link
            && self.highlighted_link.is_some()
        {
            self.open_grid_link_tool_tip = self.highlighted_link.clone_inner();
            self.focus_terminal(ctx);
        } else {
            self.open_grid_link_tool_tip = None;
        }

        if should_directly_open_link {
            self.maybe_open_link(LinkOpenMethod::CmdClick, position, ctx);
        }
    }

    /// Zap:把终端文件链接里已解析出的绝对路径当作远端路径,构造 `RemotePath`。
    /// 远端 SSH 主机均为 Unix,路径字符串由 shell-integration 上报的远端 cwd 拼接而来。
    #[cfg(all(feature = "local_tty", feature = "local_fs"))]
    pub(super) fn remote_path_from_terminal_path(
        host_id: warp_core::HostId,
        path: &std::path::Path,
    ) -> Option<crate::code::buffer_location::RemotePath> {
        let path_str = path.to_str()?;
        let standardized = warp_util::standardized_path::StandardizedPath::try_new(path_str)
            .map_err(|e| {
                log::warn!("无法将终端文件路径转换为远端路径 {path_str:?}: {e}");
            })
            .ok()?;
        Some(crate::code::buffer_location::RemotePath::new(
            host_id,
            standardized,
        ))
    }

    /// Zap:判断终端文件链接里的远端路径是否指向目录。
    ///
    /// 依据是缓存下来的远端 cwd 目录列表(由 `link_detection.rs` 拉取并写入)。
    /// 未缓存或非目录返回 `false`(按文件处理)。
    #[cfg(all(
        feature = "local_tty",
        feature = "local_fs",
        not(target_family = "wasm")
    ))]
    pub(super) fn remote_clicked_path_is_dir(
        &self,
        session_id: warp_core::SessionId,
        path: &std::path::Path,
    ) -> bool {
        path.parent().is_some_and(|parent| {
            self.remote_dir_listing_cache
                .get(&(session_id, parent.to_path_buf()))
                .and_then(|entry| entry.as_ref())
                .is_some_and(|listing| crate::util::file::remote_path_is_dir(path, listing))
        })
    }

    /// Zap:在当前(远端)终端会话里 `cd` 进指定目录。
    ///
    /// 与本地点击目录链接的行为对齐 —— 远端目录无法在编辑器里打开,改为
    /// 在该远端 shell 会话中执行 `cd <dir>`。
    #[cfg(all(feature = "local_tty", feature = "local_fs"))]
    pub(super) fn cd_into_remote_directory(
        &mut self,
        path: &std::path::Path,
        ctx: &mut ViewContext<Self>,
    ) {
        // 对路径做 shell 转义,防止包含 `"`、`$(...)`、反引号等字符时被远端 shell 执行注入命令。
        let quoted_dir = shell_words::quote(&path.to_string_lossy()).into_owned();
        self.input.update(ctx, |input, ctx| {
            input.try_execute_command(format!("cd -- {quoted_dir}").as_str(), ctx);
        });
    }

    #[cfg(feature = "local_fs")]
    pub(super) fn open_file_path(
        &mut self,
        path: PathBuf,
        line_and_column_num: Option<LineAndColumnArg>,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.notify();

        // Zap:远端 SSH 会话走 buffer-sync 协议打开远端文件。
        #[cfg(all(feature = "local_tty", feature = "local_fs"))]
        if let Some(host_id) = self.active_session_remote_host_id(ctx) {
            // 远端目录点击:不在编辑器里打开,改为在该远端会话里 `cd` 进去。
            #[cfg(not(target_family = "wasm"))]
            if let Some(session_id) = self.active_block_session_id() {
                if self.remote_clicked_path_is_dir(session_id, &path) {
                    self.cd_into_remote_directory(&path, ctx);
                    return;
                }
            }
            if let Some(remote_path) = Self::remote_path_from_terminal_path(host_id, &path) {
                ctx.emit(Event::OpenRemoteFileFromTerminal {
                    remote_path,
                    line_col: line_and_column_num,
                });
            }
            return;
        }

        let settings = EditorSettings::as_ref(ctx);
        let target = resolve_file_target(&path, settings, None);

        ctx.emit(Event::OpenFileWithTarget {
            path,
            target,
            line_col: line_and_column_num,
        });
    }

    #[cfg(feature = "local_fs")]
    pub(super) fn open_file_path_with_target(
        &mut self,
        path: PathBuf,
        target: FileTarget,
        line_and_column_num: Option<LineAndColumnArg>,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.notify();

        // Zap:远端 SSH 会话走 buffer-sync 协议打开远端文件。
        // 远端文件统一在内嵌代码编辑器打开,忽略 `target`(外部编辑器无法访问远端文件)。
        #[cfg(all(feature = "local_tty", feature = "local_fs"))]
        if let Some(host_id) = self.active_session_remote_host_id(ctx) {
            // 远端目录点击:不在编辑器里打开,改为在该远端会话里 `cd` 进去。
            #[cfg(not(target_family = "wasm"))]
            if let Some(session_id) = self.active_block_session_id() {
                if self.remote_clicked_path_is_dir(session_id, &path) {
                    self.cd_into_remote_directory(&path, ctx);
                    return;
                }
            }
            if let Some(remote_path) = Self::remote_path_from_terminal_path(host_id, &path) {
                ctx.emit(Event::OpenRemoteFileFromTerminal {
                    remote_path,
                    line_col: line_and_column_num,
                });
            }
            return;
        }

        ctx.emit(Event::OpenFileWithTarget {
            path,
            target,
            line_col: line_and_column_num,
        });
    }

    pub(super) fn maybe_open_link(
        &mut self,
        link_open_method: LinkOpenMethod,
        position: &WithinModel<Point>,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(link) = self.highlighted_link.as_ref() else {
            return;
        };
        send_telemetry_from_ctx!(
            TelemetryEvent::OpenLink {
                link: link.clone(),
                open_with: link_open_method
            },
            ctx
        );

        match link {
            #[cfg(feature = "local_fs")]
            GridHighlightedLink::File(link) if link.contains(position) => {
                let link = link.get_inner();
                if let Some(path) = link.absolute_path() {
                    self.open_file_path(path, link.line_and_column_num, ctx);
                }
            }
            GridHighlightedLink::Url(url) if url.contains(position) => {
                let model = self.model.lock();
                ctx.notify();
                ctx.open_url(&model.link_at_range(url, RespectObfuscatedSecrets::No));
            }
            _ => (),
        }

        if self.highlighted_link.take(&mut self.model.lock()).is_some() {
            ctx.reset_cursor();
            ctx.notify();
        }
    }

    /// Tell the pane group to open a file within Zap.
    pub(super) fn open_file_in_warp(&mut self, path: PathBuf, ctx: &mut ViewContext<Self>) {
        if let Some(session) = self
            .active_block_session_id()
            .and_then(|session_id| self.sessions.as_ref(ctx).get(session_id))
        {
            ctx.emit(Event::OpenFileInWarp { path, session })
        }
    }

    #[cfg(feature = "local_fs")]
    pub(super) fn open_code_in_warp(
        &mut self,
        source: CodeSource,
        layout: EditorLayout,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.emit(Event::OpenCodeInWarp { source, layout })
    }

    pub(super) fn toggle_grid_secret(
        &mut self,
        secret_handle: &WithinModel<SecretHandle>,
        show_secret: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if show_secret && self.model.lock().unobfuscate_secret(secret_handle).is_err() {
            log::warn!(
                "Failed to reveal secret with id {}",
                secret_handle.get_inner().id()
            );
        } else if !show_secret && self.model.lock().obfuscate_secret(secret_handle).is_err() {
            log::warn!(
                "Failed to obfuscate secret with id {}",
                secret_handle.get_inner().id()
            );
        }
        self.dismiss_tooltips(ctx);
        send_telemetry_from_ctx!(
            TelemetryEvent::ToggleObfuscateSecret {
                interaction: if show_secret {
                    SecretInteraction::RevealSecret
                } else {
                    SecretInteraction::HideSecret
                }
            },
            ctx
        );
        ctx.notify();
    }

    pub(super) fn toggle_rich_content_secret(
        &mut self,
        _tooltip_info: RichContentSecretTooltipInfo,
        show_secret: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.dismiss_tooltips(ctx);
        send_telemetry_from_ctx!(
            TelemetryEvent::ToggleObfuscateSecret {
                interaction: if show_secret {
                    SecretInteraction::RevealSecret
                } else {
                    SecretInteraction::HideSecret
                }
            },
            ctx
        );
        ctx.notify();
    }

    pub(super) fn maybe_hover_secret(
        &mut self,
        secret_handle: Option<SecretHandle>,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.hovered_secret != secret_handle {
            self.hovered_secret = secret_handle;
            if secret_handle.is_some() {
                ctx.set_cursor_shape(Cursor::PointingHand);
            } else {
                ctx.reset_cursor();
            }
            ctx.notify();
        }
    }

    pub(super) fn block_hover(&mut self, arg: &BlockHoverAction, ctx: &mut ViewContext<Self>) {
        if self.context_menu_state.is_none() {
            match arg {
                BlockHoverAction::Begin { block_index, .. } => {
                    if let Some(hovered_index) = self.hovered_block_index {
                        if *block_index != hovered_index {
                            self.hovered_block_index = Some(*block_index);
                            ctx.notify();
                        }
                    } else {
                        self.hovered_block_index = Some(*block_index);
                        ctx.notify();
                    }
                }
                BlockHoverAction::Clear => {
                    if self.hovered_block_index.is_some()
                        // Don't clear if the user has moved the mouse over the jump to bottom of block button.
                        // This button needs special handling because it's rendered on top of the block list,
                        // not as part of it.
                        && !self.is_jump_to_bottom_of_block_element_hovered()
                    {
                        self.hovered_block_index = None;
                        ctx.notify();
                    }
                }
            }
        }
    }

    pub(super) fn block_snackbar_hover(&mut self, _is_hovered: bool, ctx: &mut ViewContext<Self>) {
        ctx.notify()
    }

    pub(super) fn block_near_snackbar_hover(
        &mut self,
        is_hovered: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.hover_near_snackbar_area = is_hovered;
        ctx.notify()
    }
}
