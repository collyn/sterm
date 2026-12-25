//! Logs, debug output and CLI install.

use super::*;

impl Workspace {
    #[cfg(not(target_family = "wasm"))]
    pub(super) fn view_logs(&mut self, ctx: &mut ViewContext<Self>) {
        // 在调用线程同步采集诊断信息(版本、平台、channel、执行模式、MCP/更新日志路径等),
        // 真正的 zip 打包在阻塞线程上完成,避免读取 `AppContext` 全局状态时跨线程。
        let extras = Self::collect_log_bundle_extras(ctx);
        ctx.spawn(
            async move {
                tokio::task::spawn_blocking(move || warp_logging::create_log_bundle_zip(extras))
                    .await
            },
            |me, result, ctx| match result {
                Ok(Ok(path)) => {
                    ctx.open_file_path_in_explorer(&path);
                }
                Ok(Err(err)) => {
                    let error_message = format!("Failed to create log bundle: {err}");
                    log::error!("{error_message}");
                    me.toast_stack.update(ctx, |toast_stack, ctx| {
                        let toast = DismissibleToast::error(error_message);
                        toast_stack.add_persistent_toast(toast, ctx);
                    });
                }
                Err(err) => {
                    let error_message = format!("Failed to create log bundle: {err}");
                    log::error!("{error_message}");
                    me.toast_stack.update(ctx, |toast_stack, ctx| {
                        let toast = DismissibleToast::error(error_message);
                        toast_stack.add_persistent_toast(toast, ctx);
                    });
                }
            },
        );
    }

    /// 与 `view_logs` 不同:让用户通过系统原生 save-file 对话框选择保存位置,
    /// 然后把日志包直接写到该位置。打包内容与 `view_logs` 完全一致。
    ///
    /// 失败 / 成功都通过 `toast_stack` 反馈,以便在设置页这种没有自己 toast
    /// 区域的视图也能看到结果。
    #[cfg(not(target_family = "wasm"))]
    pub(super) fn export_logs_to_path(&mut self, ctx: &mut ViewContext<Self>) {
        use warpui::platform::SaveFilePickerConfiguration;

        // 在调用线程同步采集 extras(读取 AppContext 全局状态),保存对话框
        // 与实际写盘都在后续异步流程中。
        let extras = Self::collect_log_bundle_extras(ctx);
        let default_filename = warp_logging::default_log_bundle_filename();
        let default_directory = dirs::download_dir().or_else(dirs::home_dir);

        let mut config = SaveFilePickerConfiguration::new().with_default_filename(default_filename);
        if let Some(directory) = default_directory {
            config = config.with_default_directory(directory);
        }

        ctx.open_save_file_picker(
            move |path_opt, _me, ctx| {
                let Some(path_string) = path_opt else {
                    // 用户取消,不打扰用户。
                    return;
                };
                let output_path = std::path::PathBuf::from(path_string);
                ctx.spawn(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            warp_logging::write_log_bundle_zip_to(&output_path, extras)
                                .map(|()| output_path)
                        })
                        .await
                    },
                    |me, result, ctx| match result {
                        Ok(Ok(path)) => {
                            // i18n_embed_fl::fl! 要求位置参数活到 macro 展开结束,
                            // 故先 `let` 绑定到本作用域的 String,再借用其 &str。
                            let path_str = path.display().to_string();
                            let message = crate::t!(
                                "settings-about-export-logs-success",
                                path = path_str.as_str()
                            );
                            me.toast_stack.update(ctx, |toast_stack, ctx| {
                                let toast = DismissibleToast::success(message);
                                toast_stack.add_persistent_toast(toast, ctx);
                            });
                        }
                        Ok(Err(err)) => {
                            log::error!("Failed to export log bundle: {err}");
                            let error_str = format!("{err}");
                            let message = crate::t!(
                                "settings-about-export-logs-failure",
                                error = error_str.as_str()
                            );
                            me.toast_stack.update(ctx, |toast_stack, ctx| {
                                let toast = DismissibleToast::error(message);
                                toast_stack.add_persistent_toast(toast, ctx);
                            });
                        }
                        Err(err) => {
                            log::error!("Failed to export log bundle: {err}");
                            let error_str = format!("{err}");
                            let message = crate::t!(
                                "settings-about-export-logs-failure",
                                error = error_str.as_str()
                            );
                            me.toast_stack.update(ctx, |toast_stack, ctx| {
                                let toast = DismissibleToast::error(message);
                                toast_stack.add_persistent_toast(toast, ctx);
                            });
                        }
                    },
                );
            },
            config,
        );
    }

    /// 收集本次"导出日志"要附加进 zip 的诊断材料:
    ///
    /// - `manifest.txt`:版本 / channel / 平台 / arch / 执行模式 / 生成时间戳;
    /// - 其它子系统日志(MCP server stderr、Windows 自动更新器、minidump 服务进程),
    ///   仅当文件实际存在时才会进入 zip。
    ///
    /// 故意**不**打包的内容(权衡):
    /// - `.dmp` minidump 二进制(可能极大,需要单独按需上传);
    /// - `zap.prompt_chips.log`(含命令 stdout/stderr,仅在 debug channel 生成,默认隐私风险);
    /// - profiling 产物(`dhat-heap.json` / `profile.pb`,仅特殊 cargo feature 启用)。
    #[cfg(not(target_family = "wasm"))]
    pub(super) fn collect_log_bundle_extras(ctx: &AppContext) -> warp_logging::LogBundleExtras {
        use std::path::{Path, PathBuf};
        use warp_core::channel::ChannelState;
        use warp_core::execution_mode::AppExecutionMode;
        use warp_logging::{ExtraFile, InlineFile, LogBundleExtras};

        let log_dir = warp_logging::log_directory().ok();

        // 1) manifest.txt:可读的诊断摘要,排查问题时第一眼看的内容。
        // 日志目录用 `home_relative_path` 脱敏(在 Unix 下把 `$HOME` 替换为 `~`),
        // 避免分享 zip 给排查人员时泄露用户名 / 真实家目录路径。
        let manifest = {
            let version = ChannelState::app_version().unwrap_or("Dev");
            let channel = ChannelState::channel();
            let execution_mode = AppExecutionMode::as_ref(ctx);
            let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S %z");
            let log_dir_str = log_dir
                .as_ref()
                .map(|p| warp_core::paths::home_relative_path(p))
                .unwrap_or_else(|| "<unknown>".to_string());

            format!(
                "Zap 日志导出\n\
                 生成时间: {now}\n\
                 版本: {version}\n\
                 channel: {channel}\n\
                 执行模式: {execution_mode:?}\n\
                 OS: {os}\n\
                 ARCH: {arch}\n\
                 日志目录: {log_dir_str}\n",
                os = std::env::consts::OS,
                arch = std::env::consts::ARCH,
            )
        };

        let mut extras = LogBundleExtras {
            inline_files: vec![InlineFile {
                entry_name: "manifest.txt".to_string(),
                contents: manifest,
            }],
            ..Default::default()
        };

        // 2) 同目录下其它产物:同 channel 的 minidump 服务进程日志、Windows 更新器日志。
        if let Some(dir) = log_dir.as_ref() {
            let candidates: &[&str] = &[
                "warp-minidump.log", // Linux/Windows minidump 服务进程
                "warp_update.log",   // Windows 自动更新器(Inno Setup)
            ];
            for name in candidates {
                let path = dir.join(name);
                if path.is_file() {
                    extras.extra_files.push(ExtraFile {
                        source_path: path,
                        entry_name: (*name).to_string(),
                    });
                }
            }
        }

        // 3) MCP server 当前会话 stderr(`purge_on_startup: true`,只在运行期间存在)。
        // 路径通过 `simple_logger::manager::resolve_log_path` 间接得到:取一个虚拟文件名
        // 再 `parent()` 得到 namespace 目录,避免暴露 `log_directory_path` 私有 API。
        let mcp_probe = simple_logger::manager::resolve_log_path("mcp", Path::new("_probe"));
        if let Some(mcp_dir) = mcp_probe.parent() {
            if let Ok(read_dir) = std::fs::read_dir(mcp_dir) {
                for entry in read_dir.flatten() {
                    let path: PathBuf = entry.path();
                    let is_log = path
                        .extension()
                        .and_then(|s| s.to_str())
                        .map(|ext| ext.eq_ignore_ascii_case("log"))
                        .unwrap_or(false);
                    if path.is_file() && is_log {
                        if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                            extras.extra_files.push(ExtraFile {
                                source_path: path.clone(),
                                entry_name: format!("mcp/{file_name}"),
                            });
                        }
                    }
                }
            }
        }

        extras
    }

    pub(super) fn copy_version(&mut self, version: &str, ctx: &mut ViewContext<Self>) {
        ctx.clipboard()
            .write(ClipboardContent::plain_text(version.to_string()));
    }

    /// Find an active session and pre-fill the input editor the Zap executable with the
    /// [`warp_cli::Command::DumpDebugInfo`] subcommand.
    pub(super) fn dump_debug_info(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some(exec) = std::env::current_exe()
            .ok()
            .map(|path| path.to_string_lossy().into_owned())
        {
            let command = format!("{exec} {}", warp_cli::dump_debug_info_flag());
            // Get the active session for this tab if it exists.
            let mut active_session_handle = self
                .active_tab_pane_group()
                .read(ctx, |pane_group_view, ctx| {
                    pane_group_view.active_session_view(ctx)
                });
            // A tab may not have any active session, say if it only contains notebook(s). If
            // that's the case, create a new tab.
            if active_session_handle.is_none() {
                self.add_new_session_tab_with_default_mode(
                    NewSessionSource::Tab,
                    None,
                    None,
                    false,
                    ctx,
                );
            }
            active_session_handle = self
                .active_tab_pane_group()
                .read(ctx, |pane_group_view, ctx| {
                    pane_group_view.active_session_view(ctx)
                });
            if let Some(terminal_view_handle) = active_session_handle {
                terminal_view_handle.update(ctx, |terminal_view, ctx| {
                    terminal_view.set_pending_command(&command, ctx);
                });
            }
        }
    }

    /// Install the Zap CLI by creating a symlink in /usr/local/bin
    #[cfg(target_os = "macos")]
    pub(super) fn install_cli(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.spawn(async { cli_install::install_cli() }, |view, result, ctx| {
            match result {
                Ok(_) => {
                    let command_name = ChannelState::channel().cli_command_name();
                    let message = format!("Successfully installed the Oz CLI! You can now run '{command_name}' from the command line.");
                    view.toast_stack.update(ctx, |toast_stack, ctx| {
                        let toast = DismissibleToast::success(message.to_string())
                            .with_link(
                                ToastLink::new(crate::t!("common-learn-more")).with_href(
                                    "".to_string(),
                                ),
                            );
                        toast_stack.add_ephemeral_toast(toast, ctx);
                    });
                }
                Err(error) => {
                    let error_message = format!("Failed to install Oz command: {error}");
                    log::error!("{error_message}");
                    view.toast_stack.update(ctx, |toast_stack, ctx| {
                        let toast = DismissibleToast::error(error_message);
                        toast_stack.add_persistent_toast(toast, ctx);
                    });
                }
            }
        });
    }

    /// Uninstall the Zap CLI by removing the symlink from /usr/local/bin
    #[cfg(target_os = "macos")]
    pub(super) fn uninstall_cli(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.spawn(
            async { cli_install::uninstall_cli() },
            |view, result, ctx| match result {
                Ok(_) => {
                    let message = "Successfully uninstalled the Oz command.";
                    view.toast_stack.update(ctx, |toast_stack, ctx| {
                        let toast = DismissibleToast::success(message.to_string());
                        toast_stack.add_ephemeral_toast(toast, ctx);
                    });
                }
                Err(error) => {
                    let error_message = format!("Failed to uninstall Oz command: {error}");
                    log::error!("{error_message}");
                    view.toast_stack.update(ctx, |toast_stack, ctx| {
                        let toast = DismissibleToast::error(error_message);
                        toast_stack.add_persistent_toast(toast, ctx);
                    });
                }
            },
        );
    }

    pub(super) fn toggle_recording_mode(&self, ctx: &mut ViewContext<Self>) {
        DebugSettings::handle(ctx).update(ctx, |debug_settings, settings_ctx| {
            report_if_error!(debug_settings
                .recording_mode
                .toggle_and_save_value(settings_ctx));
        });
    }

    pub(super) fn toggle_in_band_generators(&self, ctx: &mut ViewContext<Self>) {
        DebugSettings::handle(ctx).update(ctx, |debug_settings, settings_ctx| {
            report_if_error!(debug_settings
                .are_in_band_generators_for_all_sessions_enabled
                .toggle_and_save_value(settings_ctx));
        });
    }

    pub(super) fn toggle_debug_network_status(&self, ctx: &mut ViewContext<Self>) {
        NetworkStatus::handle(ctx).update(ctx, |network_status, network_ctx| {
            let is_reachable = network_status.is_online();
            let new_is_reachable = !is_reachable;
            if new_is_reachable {
                log::info!("Manually toggled network status to be reachable");
            } else {
                log::info!("Manually toggled network status to be not reachable");
            }
            network_status.reachability_changed(new_is_reachable, network_ctx);
        });
    }

    pub(super) fn toggle_show_memory_stats(&self, ctx: &mut ViewContext<Self>) {
        DebugSettings::handle(ctx).update(ctx, |debug_settings, ctx| {
            report_if_error!(debug_settings.show_memory_stats.toggle_and_save_value(ctx));
        })
    }

    pub fn handle_network_status_event(
        &mut self,
        _handle: ModelHandle<NetworkStatus>,
        _event: &NetworkStatusEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.notify();
    }
}
