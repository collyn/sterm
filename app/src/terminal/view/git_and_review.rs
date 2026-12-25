//! Git status and code review.

use super::*;

impl TerminalView {
    /// Returns the path to the current repository, if any.
    pub fn current_repo_path(&self) -> Option<&PathBuf> {
        self.current_repo_path.as_ref()
    }

    #[cfg(feature = "local_fs")]
    pub(super) fn handle_git_repo_status_event(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some(deferred) = self.deferred_code_review_open.take() {
            self.toggle_code_review_pane(
                deferred.git_delta_preference,
                CodeReviewPaneEntrypoint::Other,
                None,
                deferred.focus_new_pane,
                ctx,
            );
        }
        self.refresh_pane_header(ctx);
        ctx.emit(Event::TerminalViewStateChanged);
        ctx.notify();
    }

    /// Drop the per-repo git status subscription without clearing the input's
    /// repo path. Use this when unsubscribing because the subscription is no
    /// longer needed (e.g. the git chip was removed) but the user is still in
    /// the same repository.
    #[cfg(feature = "local_fs")]
    pub(super) fn clear_git_repo_status_subscription(&mut self, ctx: &mut ViewContext<Self>) {
        self.git_repo_status = None;
        self.deferred_code_review_open = None;

        self.current_prompt.update(ctx, |prompt_type, ctx| {
            if let PromptType::Dynamic { prompt } = prompt_type {
                prompt.update(ctx, |current_prompt, ctx| {
                    current_prompt.set_git_repo_status(None, ctx);
                });
            }
        });
    }

    /// Fully clear the per-repo git status handle, including the input's repo
    /// path. Use this when navigating out of a git repository.
    #[cfg(feature = "local_fs")]
    pub(super) fn clear_git_repo_status(&mut self, ctx: &mut ViewContext<Self>) {
        self.clear_git_repo_status_subscription(ctx);
        self.input.update(ctx, |input, ctx| {
            input.update_repo_path(None, ctx);
        });
    }

    /// Helper to read metadata from the per-repo sub-model.
    #[cfg(feature = "local_fs")]
    pub(super) fn git_status_metadata<'a>(
        &'a self,
        ctx: &'a AppContext,
    ) -> Option<&'a GitStatusMetadata> {
        self.git_repo_status
            .as_ref()
            .and_then(|h| h.as_ref(ctx).metadata())
    }

    /// Returns whether this terminal view should subscribe to git status
    /// updates. We subscribe when:
    /// 1. Agent mode is active and its chip list includes `GitDiffStats`, or
    /// 2. Terminal mode with the Zap prompt enabled and the git stats chip
    ///    configured.
    #[cfg(feature = "local_fs")]
    pub(super) fn should_subscribe_to_git_status(&self, ctx: &AppContext) -> bool {
        // Terminal prompt path: the Zap prompt is active when honor_ps1 is
        // off, or when UDI overrides PS1. GitDiffStats must also be in the
        // configured chip list.
        let is_using_warp_prompt = !*SessionSettings::as_ref(ctx).honor_ps1
            || InputSettings::as_ref(ctx).is_universal_developer_input_enabled(ctx);
        is_using_warp_prompt
            && Prompt::as_ref(ctx)
                .chip_kinds()
                .contains(&ContextChipKind::GitDiffStats)
    }

    /// No-op when the `local_fs` feature is disabled – git status is not
    /// available so there is nothing to subscribe to.
    #[cfg(not(feature = "local_fs"))]
    pub(super) fn update_git_status_subscription(&mut self, _ctx: &mut ViewContext<Self>) {}

    /// Re-evaluate whether this terminal view should be subscribed to git
    /// status updates and subscribe/unsubscribe accordingly.
    #[cfg(feature = "local_fs")]
    pub(super) fn update_git_status_subscription(&mut self, ctx: &mut ViewContext<Self>) {
        let should_subscribe = self.should_subscribe_to_git_status(ctx);
        if should_subscribe {
            // Subscribe if we have a repo path but no active subscription.
            if self.git_repo_status.is_none() {
                if let Some(repo_path) = self.current_repo_path.clone() {
                    let result = GitStatusUpdateModel::handle(ctx)
                        .update(ctx, |model, ctx| model.subscribe(&repo_path, ctx));
                    match result {
                        Ok(handle) => {
                            ctx.subscribe_to_model(&handle, |me, _, _, ctx| {
                                me.handle_git_repo_status_event(ctx);
                            });
                            let weak_for_prompt = handle.downgrade();
                            self.git_repo_status = Some(handle);
                            self.current_prompt.update(ctx, |prompt_type, ctx| {
                                if let PromptType::Dynamic { prompt } = prompt_type {
                                    prompt.update(ctx, |current_prompt, ctx| {
                                        current_prompt
                                            .set_git_repo_status(Some(weak_for_prompt), ctx);
                                    });
                                }
                            });
                        }
                        Err(err) => {
                            log::warn!("GitStatusUpdateModel subscribe failed: {err}");
                        }
                    }
                }
            }
        } else if self.git_repo_status.is_some() {
            self.clear_git_repo_status_subscription(ctx);
        }
    }

    pub(super) fn toggle_or_open_code_review_pane(
        &mut self,
        delta_pref: GitDeltaPreference,
        entrypoint: CodeReviewPaneEntrypoint,
        cli_agent: Option<super::super::CLIAgent>,
        focus_new_pane: bool,
        event_constructor: impl Fn(CodeReviewPanelArg) -> Event,
        ctx: &mut ViewContext<Self>,
    ) {
        let arg = CodeReviewPanelArg {
            terminal_view: self.view_handle.clone(),
            entrypoint,
            focus_new_pane,
            cli_agent,
            repo_path: self.current_repo_path.clone(),
        };

        match delta_pref {
            GitDeltaPreference::Always => {
                ctx.emit(event_constructor(arg));
            }
            GitDeltaPreference::OnlyDirty => {
                // Check if repo has uncommitted changes via the per-repo sub-model.
                #[cfg(feature = "local_fs")]
                {
                    let is_dirty = self
                        .git_status_metadata(ctx)
                        .map(|m| !m.stats_against_head.has_no_changes());
                    match is_dirty {
                        Some(true) => ctx.emit(event_constructor(arg)),
                        // Metadata not loaded yet — defer until the next
                        // git repo status update delivers it.
                        None => {
                            self.deferred_code_review_open = Some(DeferredCodeReviewOpen {
                                git_delta_preference: delta_pref,
                                focus_new_pane,
                            });
                        }
                        Some(false) => {}
                    }
                }
            }
        }
    }

    pub fn toggle_code_review_pane(
        &mut self,
        delta_pref: GitDeltaPreference,
        entrypoint: CodeReviewPaneEntrypoint,
        cli_agent: Option<super::super::CLIAgent>,
        focus_new_pane: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.toggle_or_open_code_review_pane(
            delta_pref,
            entrypoint,
            cli_agent,
            focus_new_pane,
            Event::ToggleCodeReviewPane,
            ctx,
        )
    }

    pub fn open_code_review_pane(
        &mut self,
        delta_pref: GitDeltaPreference,
        entrypoint: CodeReviewPaneEntrypoint,
        cli_agent: Option<super::super::CLIAgent>,
        focus_new_pane: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.toggle_or_open_code_review_pane(
            delta_pref,
            entrypoint,
            cli_agent,
            focus_new_pane,
            Event::OpenCodeReviewPane,
            ctx,
        )
    }

    /// Opens a folder that the user may or may not have opened in the past
    pub fn open_repo_folder(&mut self, path: String, ctx: &mut ViewContext<Self>) {
        self.input.update(ctx, |input, ctx| {
            input.try_execute_command(format!("cd \"{path}\"").as_str(), ctx);
        });

        self.toggle_left_panel_file_tree(true, ctx);
    }

    /// Sends a diff hunk location to a running CLI agent, routing to the
    /// rich input when open or the PTY when closed.
    pub fn send_diff_hunk_to_cli_agent_or_rich_input(
        &mut self,
        file_path: &Path,
        start_line: usize,
        end_line: usize,
        lines_added: u32,
        lines_removed: u32,
        ctx: &mut ViewContext<Self>,
    ) -> Option<CliAgentRouting> {
        let text = cli_agent::build_diff_hunk_prompt(
            file_path,
            start_line,
            end_line,
            lines_added,
            lines_removed,
        );
        self.try_send_text_to_cli_agent_or_rich_input(text, ctx)
    }
}
