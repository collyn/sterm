//! Loading and refreshing diffs.

use super::*;

impl CodeReviewView {
    pub fn diff_state_model(&self) -> &ModelHandle<DiffStateModel> {
        &self.diff_state_model
    }

    /// Prepares for a full invalidation by aborting in-flight file invalidation
    /// tasks and marking that a full reload is pending.
    pub(super) fn queue_full_invalidation(&mut self) {
        if let Some(repo) = self.active_repo.as_mut() {
            repo.file_invalidation.cancel_all();
            repo.file_invalidation.invalidate_all_pending = true;
        }
    }

    /// Cancels in-flight file invalidation tasks and triggers a full diff
    /// reload for the active repository.
    pub(super) fn load_diffs_for_active_repo(
        &mut self,
        fetch_base: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.queue_full_invalidation();
        self.diff_state_model.update(ctx, |model, ctx| {
            model.load_diffs_for_current_repo(fetch_base, ctx);
        });
    }

    pub(super) fn fetch_branches_and_setup_dropdown(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(repo_path) = self.repo_path().cloned() else {
            return;
        };
        let fetched_repo_path = repo_path.clone();
        ctx.spawn(
            async move {
                DiffStateModel::get_all_branches(&repo_path, None, false /* include_remotes */)
                    .await
            },
            move |me, branches_result, ctx| {
                // If the active repo changed while branches were being fetched,
                // discard the stale result.
                if me.repo_path() != Some(&fetched_repo_path) {
                    return;
                }
                match branches_result {
                    Ok(branches) => {
                        if let Some(repo) = me.active_repo.as_mut() {
                            let branch_count = branches.len();
                            let repo_path = &repo.repo_path;
                            safe_info!(
                                safe: ("Code Review: Set available_branches with {} branches", branch_count),
                                full: (
                                    "Code Review: Set available_branches for repo {:?} with {} branches",
                                    repo_path,
                                    branch_count
                                )
                            );
                            repo.available_branches = branches;
                        }
                        me.update_diff_selector_selection(ctx);
                    }
                    Err(err) => {
                        log::warn!("Failed to fetch branches: {err}");
                        // Fallback to default dropdown with just uncommitted changes and main branch
                        if let Some(repo) = me.active_repo.as_mut() {
                            let repo_path = &repo.repo_path;
                            safe_info!(
                                safe: ("Code Review: Set available_branches to empty (fallback after error)"),
                                full: (
                                    "Code Review: Set available_branches to empty for repo {:?} (fallback after error)",
                                    repo_path
                                )
                            );
                            repo.available_branches = vec![];
                        }
                        me.update_diff_selector_selection(ctx);
                    }
                }
            },
        );
    }

    pub(crate) fn build_diff_targets(&self, ctx: &ViewContext<Self>) -> Vec<DiffTarget> {
        let Some(repo) = self.active_repo.as_ref() else {
            return Vec::new();
        };

        let (current_mode, current_branch_name) = self.diff_state_model.read(ctx, |model, _| {
            (model.diff_mode(), model.get_current_branch_name())
        });

        let mut targets = Vec::new();

        // 1. Always add "Uncommitted changes" first.
        targets.push(DiffTarget::new(
            "Uncommitted changes",
            DiffMode::Head,
            matches!(current_mode, DiffMode::Head),
        ));

        // 2. If the current mode targets a branch not in the local branch
        // list, add it after "Uncommitted changes".
        if let DiffMode::OtherBranch(ref branch_name) = current_mode {
            let already_present = repo
                .available_branches
                .iter()
                .any(|(name, _)| name == branch_name);
            if !already_present {
                targets.push(DiffTarget::new(
                    branch_name.clone(),
                    DiffMode::OtherBranch(branch_name.clone()),
                    true,
                ));
            }
        }

        // 3. Main branch, if known.
        let main_branch = repo.available_branches.iter().find(|(_, is_main)| *is_main);
        if let Some((main_branch_name, _)) = main_branch {
            targets.push(DiffTarget::new(
                main_branch_name.clone(),
                DiffMode::MainBranch,
                matches!(current_mode, DiffMode::MainBranch),
            ));
        }

        // 4. Other branches, filtered to exclude main and the currently
        // checked-out branch (the latter is functionally the same as
        // "Uncommitted changes").
        for (branch_name, is_main) in repo.available_branches.iter() {
            if *is_main {
                continue;
            }
            if let Some(current_name) = &current_branch_name {
                if branch_name == current_name {
                    continue;
                }
            }
            let is_selected = match &current_mode {
                DiffMode::OtherBranch(name) => name == branch_name,
                DiffMode::Head | DiffMode::MainBranch => false,
            };
            targets.push(DiffTarget::new(
                branch_name.clone(),
                DiffMode::OtherBranch(branch_name.clone()),
                is_selected,
            ));
        }

        targets
    }

    pub(super) fn update_diff_selector_selection(&mut self, ctx: &mut ViewContext<Self>) {
        let targets = self.build_diff_targets(ctx);
        let selector = self.diff_selector.clone();
        selector.update(ctx, |selector, ctx| {
            selector.set_targets(targets, ctx);
        });
    }

    pub(super) fn handle_diff_selector_event(
        &mut self,
        event: &DiffSelectorEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            DiffSelectorEvent::SelectMode(mode) => {
                // Dispatching a typed action from this view's own event callback
                // would bubble past `CodeReviewView` instead of re-entering
                // `handle_action`, so call the shared helper directly.
                self.apply_diff_mode(mode.clone(), ctx);
            }
        }
    }

    /// Shared body for `CodeReviewAction::SetDiffMode` and
    /// `DiffSelectorEvent::SelectMode`: sends a telemetry event for the
    /// mode change and updates the diff state model.
    pub(super) fn apply_diff_mode(&mut self, mode: DiffMode, ctx: &mut ViewContext<Self>) {
        if self
            .diff_state_model
            .read(ctx, |model, _| model.diff_mode())
            == mode
        {
            return;
        }

        send_telemetry_from_ctx!(
            CodeReviewTelemetryEvent::BaseChanged { mode: mode.clone() },
            ctx
        );

        self.diff_state_model.update(ctx, |model, ctx| {
            model.set_diff_mode(mode, false, ctx);
        });
    }

    pub(super) fn handle_diff_state_model_event(
        &mut self,
        diff_state_model: ModelHandle<DiffStateModel>,
        event: &DiffStateModelEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            DiffStateModelEvent::RepositoryChanged => {
                let old_path = self.repo_path().cloned();
                let repo_path =
                    diff_state_model.read(ctx, |model, _| model.active_repository_path(ctx));

                safe_info!(
                    safe: ("Code Review: Repository changed. Branch list cleared."),
                    full: (
                        "Code Review: Repository changed event - old path: {:?}, new path: {:?}",
                        old_path,
                        repo_path
                    )
                );

                // Abort in-flight file invalidation tasks on the old repo before
                // it is potentially replaced.
                self.queue_full_invalidation();

                if self.repo_path() != repo_path.as_ref() {
                    self.update_current_repo(repo_path.clone(), ctx);
                }

                // update_current_repo replaces active_repo with a fresh
                // RepositoryState, discarding the invalidate_all_pending flag
                // that queue_full_invalidation just set. Re-apply it so the
                // new repo also defers file invalidations until the full reload
                // completes. (state == None covers this today, but the explicit
                // flag makes the invariant resilient to future changes.)
                if let Some(repo) = self.active_repo.as_mut() {
                    repo.file_invalidation.invalidate_all_pending = true;
                }

                let repo_path_for_list = repo_path.clone().unwrap_or_default();
                self.comment_list_view.update(ctx, |view, ctx| {
                    // TODO(alokedesai): Update how we model repo path so that it's optional.
                    // There are no guarantees that CodeReviewView is within a repo.
                    view.set_repo_path(repo_path_for_list.clone(), ctx);
                });

                self.invalidate_all(None, ctx);
            }
            DiffStateModelEvent::DiffMetadataChanged(InvalidationBehavior::All(source)) => {
                // If the invalidation is an index lock change AND we don't have an already pending invalidation,
                // don't eagerly reload all of the diffs.
                if matches!(source, InvalidationSource::IndexLockChange) {
                    if let Some(repo) = self.active_repo.as_mut() {
                        if !repo.file_invalidation.invalidate_all_pending {
                            return;
                        }
                    }
                }
                self.fetch_branches_and_setup_dropdown(ctx);
                self.load_diffs_for_active_repo(false, ctx);
                self.update_aggregate_stats(ctx);
                if FeatureFlag::GitOperationsInCodeReview.is_enabled() {
                    self.update_git_operations_ui(ctx);
                }
            }
            DiffStateModelEvent::DiffMetadataChanged(InvalidationBehavior::AllLockedIndex) => {
                // The git index is locked (e.g. during pull/merge). Cancel
                // in-flight work and mark a full invalidation pending, but skip
                // the diff reload — the data would be stale. When the lock
                // clears, the watcher will fire a normal `All` event.
                self.queue_full_invalidation();
            }
            DiffStateModelEvent::DiffMetadataChanged(InvalidationBehavior::Files(files)) => {
                self.invalidate_files(files.clone(), ctx);
                self.update_aggregate_stats(ctx);
                if FeatureFlag::GitOperationsInCodeReview.is_enabled() {
                    self.update_git_operations_ui(ctx);
                }
            }
            DiffStateModelEvent::DiffMetadataChanged(InvalidationBehavior::PromptRefresh) => {
                self.update_aggregate_stats(ctx);
                if FeatureFlag::GitOperationsInCodeReview.is_enabled() {
                    self.update_git_operations_ui(ctx);
                }
            }
            DiffStateModelEvent::CurrentBranchChanged => {
                self.update_diff_selector_selection(ctx);
            }
            DiffStateModelEvent::DiffModeChanged { should_fetch_base } => {
                // Update the dropdown selection to reflect the new mode
                let should_fetch_base = *should_fetch_base;
                self.update_diff_selector_selection(ctx);

                self.load_diffs_for_active_repo(should_fetch_base, ctx);
                self.invalidate_all(None, ctx);
                ctx.notify();
            }
            DiffStateModelEvent::NewDiffsComputed(diffs) => {
                self.invalidate_all(diffs.as_ref(), ctx);
                // After the view state is refreshed with fresh diffs, re-evaluate
                // the git operations button (Commit / Push / Create PR) so that
                // e.g. committing shows "Push" instead of staying on "Commit".
                if FeatureFlag::GitOperationsInCodeReview.is_enabled() {
                    self.update_git_operations_ui(ctx);
                }
            }
        }
    }

    pub(super) fn invalidate_files(&mut self, files: Vec<PathBuf>, ctx: &mut ViewContext<Self>) {
        let diff_mode = self.diff_state_model.as_ref(ctx).diff_mode();

        // TODO: Remove pending file invalidations — pause the queue instead.
        // Defer file invalidation if a full reload is in-flight or the diff is still loading.
        {
            let Some(repo) = self.active_repo.as_mut() else {
                return;
            };
            if repo.file_invalidation.invalidate_all_pending
                || matches!(repo.state, CodeReviewViewState::None)
            {
                match &mut repo.pending_file_updates {
                    Some(pending_file_update) => {
                        pending_file_update
                            .update_with_file_invalidation(repo.repo_path.clone(), files);
                    }
                    None => {
                        repo.pending_file_updates = Some(PendingFileUpdate {
                            repo_path: repo.repo_path.clone(),
                            pending_file_edits: HashSet::from_iter(files),
                        });
                    }
                }
                return;
            }
        }

        let Some(repo) = self.active_repo.as_ref() else {
            return;
        };
        let repo_path = repo.repo_path.clone();
        let merge_base = repo.file_invalidation.merge_base.clone();
        self.enqueue_file_invalidations(files, diff_mode, merge_base, repo_path);
    }

    /// Processes any pending file invalidations that occurred during a full refresh.
    pub(super) fn flush_pending_invalidations(&mut self, ctx: &mut ViewContext<Self>) {
        let pending = self.active_repo.as_mut().and_then(|repo| {
            repo.file_invalidation.invalidate_all_pending = false;
            repo.pending_file_updates
                .take()
                .filter(|p| p.repo_path == repo.repo_path)
        });
        if let Some(pending) = pending {
            self.invalidate_files(pending.pending_file_edits.into_iter().collect(), ctx);
        }
    }

    /// Starts the streaming listener that receives broadcast results from the
    /// file invalidation queue.
    pub(super) fn start_streaming_listener(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(repo) = self.active_repo.as_ref() else {
            return;
        };
        let rx = repo.file_invalidation.queue.subscribe();

        ctx.spawn_stream_local(
            rx,
            |me, broadcast_result, ctx| {
                let queue_active = me
                    .active_repo
                    .as_ref()
                    .is_some_and(|repo| !repo.file_invalidation.invalidate_all_pending);
                if queue_active {
                    let anyhow_result = match broadcast_result {
                        Ok(arc_value) => Arc::try_unwrap(arc_value).map_err(|_| {
                            anyhow::anyhow!("broadcast result has multiple owners, cannot unwrap")
                        }),
                        Err(arc_error) => Err(anyhow::anyhow!("{arc_error}")),
                    };
                    me.update_from_single_file_diff_result(anyhow_result, ctx);
                }
            },
            |_, _| {},
        );
    }

    /// Enqueues individual file invalidation tasks into the [`SyncQueue`],
    /// skipping files that are already queued.
    pub(super) fn enqueue_file_invalidations(
        &mut self,
        files: Vec<PathBuf>,
        mode: DiffMode,
        merge_base: Option<String>,
        repo_path: PathBuf,
    ) {
        let Some(repo) = self.active_repo.as_ref() else {
            return;
        };
        let queue = repo.file_invalidation.queue.clone();
        for file in files {
            let task = FileInvalidationTask {
                file,
                repo_path: repo_path.clone(),
                mode: mode.clone(),
                merge_base: merge_base.clone(),
            };

            queue.enqueue(task, None, "file-invalidation");
        }
    }

    /// Updates the code review view with the diff result for a single updated
    /// file from the queue-based invalidation path.
    pub(super) fn update_from_single_file_diff_result(
        &mut self,
        result: anyhow::Result<(PathBuf, Option<FileDiffAndContent>)>,
        ctx: &mut ViewContext<Self>,
    ) {
        match result {
            Ok((file_path, updated_diff)) => {
                let mut diff_data = {
                    let Some(repo) = self.active_repo.as_mut() else {
                        return;
                    };
                    match repo.pop_loaded_state() {
                        Some(data) => data,
                        None => return,
                    }
                };

                let existing_index = diff_data.file_states.get_index_of(&file_path);

                match (existing_index, updated_diff) {
                    (Some(index), Some(diff)) => {
                        let status_changed = file_status_changed_deleted_state(
                            &diff_data.file_states[index].file_diff.status,
                            &diff.file_diff.status,
                        );

                        if status_changed {
                            diff_data.file_states.shift_remove_index(index);
                            self.viewported_list_state.remove(index);
                            let new_states = self
                                .build_view_state_for_file_diffs(std::slice::from_ref(&diff), ctx);
                            diff_data.file_states.extend(
                                new_states
                                    .into_iter()
                                    .map(|state| (state.file_diff.file_path.clone(), state)),
                            );
                        } else {
                            let current = &mut diff_data.file_states[index];
                            let should_apply = current
                                .editor_state
                                .as_ref()
                                .map(|es| !es.has_unsaved_changes(ctx))
                                .unwrap_or(true);
                            if should_apply {
                                current.file_diff = diff.file_diff;
                            }
                            self.viewported_list_state
                                .invalidate_height_for_index(index);
                        }
                    }
                    (Some(index), None) => {
                        diff_data.file_states.shift_remove_index(index);
                        self.viewported_list_state.remove(index);
                    }
                    (None, Some(diff)) => {
                        let new_states =
                            self.build_view_state_for_file_diffs(std::slice::from_ref(&diff), ctx);
                        diff_data.file_states.extend(
                            new_states
                                .into_iter()
                                .map(|state| (state.file_diff.file_path.clone(), state)),
                        );
                    }
                    (None, None) => {}
                }

                if let Some(repo) = self.active_repo.as_mut() {
                    repo.state = CodeReviewViewState::Loaded(diff_data);
                }

                self.update_editor_comment_markers(ctx);
                GlobalBufferModel::handle(ctx).update(ctx, |model, ctx| {
                    model.remove_deallocated_buffers(ctx);
                });
                ctx.notify();
            }
            Err(e) => {
                if ChannelState::enable_debug_features() {
                    log::error!("Failed to retrieve diff state for single file: {e}. Retrying...");
                }

                send_telemetry_from_ctx!(
                    CodeReviewTelemetryEvent::LoadDiffFailed {
                        error: e.to_string(),
                    },
                    ctx
                );

                self.load_diffs_for_active_repo(false, ctx);
            }
        }
    }

    pub(super) fn update_aggregate_stats(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(diff_stats) = self
            .diff_state_model
            .as_ref(ctx)
            .get_stats_for_current_mode()
        else {
            return;
        };

        let Some(CodeReviewViewState::Loaded(loaded_state)) = self.state_mut() else {
            return;
        };

        loaded_state.total_additions = diff_stats.total_additions;
        loaded_state.total_deletions = diff_stats.total_deletions;
        loaded_state.files_changed = diff_stats.files_changed;

        ctx.notify();
    }

    /// Updates state for the view when new git diffs come in.
    pub(super) fn invalidate_all(
        &mut self,
        diff_data: Option<&GitDiffWithBaseContent>,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.active_repo.is_none() {
            return;
        };

        match self.diff_state(ctx) {
            DiffState::Loading => {
                if let Some(repo) = self.active_repo.as_mut() {
                    log::info!(
                        "Code Review Panel: Setting state to loading after receiving 'loading' message."
                    );
                    repo.state = CodeReviewViewState::None;
                }
                ctx.notify();
                return;
            }
            DiffState::NotInRepository => {
                if let Some(repo) = self.active_repo.as_mut() {
                    if repo.repo_path.as_os_str().is_empty() {
                        repo.state = CodeReviewViewState::NoRepoFound;
                    } else {
                        log::info!(
                            "Code Review Panel: Setting state to loading after receiving 'not in repository' message."
                        );
                        repo.state = CodeReviewViewState::None;
                    }
                }
                ctx.notify();
                return;
            }
            DiffState::Error(err) => {
                if let Some(repo) = self.active_repo.as_mut() {
                    repo.state = CodeReviewViewState::Error(err);
                }
                ctx.notify();
                return;
            }
            DiffState::Loaded(_) => (),
        };

        let Some(diff_data) = diff_data else {
            log::warn!("Trying to reload diff but there is no git diff base");
            return;
        };

        // Deallocate global buffers that are going to be invalidated.
        if let Some(repo) = self.active_repo.as_mut() {
            repo.state = CodeReviewViewState::None;
            GlobalBufferModel::handle(ctx).update(ctx, |model, ctx| {
                model.remove_deallocated_buffers(ctx);
            });
        }

        // Create a new list state for this update
        self.viewported_list_state = Self::create_list_state(ctx);

        let file_states_vec = self.build_view_state_for_file_diffs(&diff_data.files, ctx);

        if let Some(repo) = self.active_repo.as_mut() {
            repo.state = CodeReviewViewState::Loaded(LoadedState {
                file_states: file_states_vec
                    .into_iter()
                    .map(|fs| (fs.file_diff.file_path.clone(), fs))
                    .collect(),
                total_additions: diff_data.total_additions,
                total_deletions: diff_data.total_deletions,
                files_changed: diff_data.files_changed,
            });
        }

        self.recompute_merge_base_and_flush(ctx);

        if self.all_editors_loaded() {
            let diff_mode = self.diff_state_model.as_ref(ctx).diff_mode();
            self.reposition_comments_in_file(&diff_mode, ctx);
        }

        self.update_editor_comment_markers(ctx);

        if let Some(comment_id) = self.pending_jump_to_comment.take() {
            self.handle_jump_to_comment_location(&comment_id, ctx);
        }

        ctx.notify();
    }

    /// Recomputes the merge base commit for the current diff mode after a full
    /// reload, then flushes any file invalidations that were deferred while the
    /// reload was in-flight.
    ///
    /// We cache the merge base on [`FileInvalidationState`] so that individual
    /// file invalidations (triggered by the file watcher) can diff against the
    /// correct base without re-running `git merge-base` on every file change.
    /// The cache is invalidated by [`FileInvalidationState::cancel_all`] at the
    /// start of every full reload, so it is always fresh by the time
    /// watcher-driven invalidations resume.
    ///
    /// For non-Head diff modes the computation is async (it shells out to git),
    /// so we keep the `invalidate_all_pending` flag set until it completes.
    /// This ensures watcher-driven file invalidations are deferred rather than
    /// enqueued without a merge base.
    pub(super) fn recompute_merge_base_and_flush(&mut self, ctx: &mut ViewContext<Self>) {
        let diff_mode = self.diff_state_model.as_ref(ctx).diff_mode();
        if !matches!(diff_mode, DiffMode::Head) {
            if let Some(repo) = self.active_repo.as_ref() {
                let repo_path = repo.repo_path.clone();
                let handle = ctx.spawn(
                    async move { DiffStateModel::compute_merge_base(&repo_path, &diff_mode).await },
                    |me, result, ctx| {
                        if let Some(repo) = me.active_repo.as_mut() {
                            repo.file_invalidation.merge_base_handle = None;
                        }
                        match &result {
                            Ok(merge_base) => {
                                if let Some(repo) = me.active_repo.as_mut() {
                                    repo.file_invalidation.merge_base = Some(merge_base.clone());
                                }
                            }
                            Err(e) => {
                                log::error!("Failed to compute merge base: {e}");
                            }
                        }
                        me.flush_pending_invalidations(ctx);
                    },
                );
                if let Some(repo) = self.active_repo.as_mut() {
                    repo.file_invalidation.merge_base_handle = Some(handle);
                }
            }
        } else {
            self.flush_pending_invalidations(ctx);
        }
    }

    /// Builds view state for the given file diffs, returning the list of newly created file states.
    pub(super) fn build_view_state_for_file_diffs(
        &self,
        files: &[FileDiffAndContent],
        ctx: &mut ViewContext<Self>,
    ) -> Vec<FileState> {
        let git_operation_blocked = self
            .diff_state_model
            .as_ref(ctx)
            .is_git_operation_blocked(ctx);
        let discard_tooltip_text = if git_operation_blocked {
            get_discard_button_disabled_tooltip(git_operation_blocked)
        } else {
            "Discard changes".to_string()
        };

        let mut file_states = vec![];
        for file in files {
            let editor_state = {
                #[cfg(not(target_family = "wasm"))]
                {
                    self.create_code_review_model_with_global_buffer(file, ctx)
                }
                #[cfg(target_family = "wasm")]
                {
                    self.create_code_review_model(file, ctx)
                }
            };
            let is_expanded = self.should_auto_expand_file(&file.file_diff);

            let file_path = file.file_diff.file_path.clone();
            let file_line = file_line_for_open(&file.file_diff);

            let chevron_path = file_path.clone();
            let initial_icon = if is_expanded {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            };
            let chevron_button = ctx.add_typed_action_view(move |_ctx| {
                ActionButton::new("", NakedTheme)
                    .with_icon(initial_icon)
                    .with_size(ButtonSize::InlineActionHeader)
                    .on_click(move |ctx| {
                        ctx.dispatch_typed_action(CodeReviewAction::ToggleFileExpanded(
                            chevron_path.clone(),
                        ))
                    })
            });

            let open_tab_path = file_path.clone();
            let open_in_tab_button = ctx.add_typed_action_view(move |_ctx| {
                ActionButton::new("", NakedTheme)
                    .with_icon(Icon::LinkExternal)
                    .with_size(ButtonSize::InlineActionHeader)
                    .with_tooltip(crate::t!("code-review-open-file"))
                    .on_click(move |ctx| {
                        ctx.dispatch_typed_action(CodeReviewAction::OpenInNewTab {
                            path: open_tab_path.clone(),
                            line_and_column: file_line.map(|line| LineAndColumnArg {
                                line_num: line,
                                column_num: None,
                            }),
                        })
                    })
            });

            let discard_path = file.file_diff.file_path.clone();
            let discard_tooltip = discard_tooltip_text.clone();
            let discard_button = ctx.add_typed_action_view(move |ctx| {
                let mut button = ActionButton::new("", NakedTheme)
                    .with_icon(Icon::ReverseLeft)
                    .with_size(ButtonSize::InlineActionHeader)
                    .with_tooltip(discard_tooltip);

                if git_operation_blocked {
                    button.set_disabled(true, ctx);
                } else {
                    button = button.on_click(move |ctx| {
                        ctx.dispatch_typed_action(CodeReviewAction::ShowDiscardConfirmDialog(Some(
                            discard_path.clone(),
                        )))
                    });
                }
                button
            });

            let copy_path = file.file_diff.file_path.clone();
            let copy_path_button = ctx.add_typed_action_view(move |_ctx| {
                ActionButton::new("", NakedTheme)
                    .with_icon(Icon::Copy)
                    .with_size(ButtonSize::InlineActionHeader)
                    .with_tooltip(crate::t!("code-review-copy-file-path"))
                    .on_click(move |ctx| {
                        ctx.dispatch_typed_action(CodeReviewAction::CopyFilePath(copy_path.clone()))
                    })
            });

            file_states.push(FileState {
                file_diff: file.file_diff.clone(),
                editor_state,
                is_expanded,
                chevron_button,
                open_in_tab_button,
                discard_button,
                copy_path_button,
                sidebar_mouse_state: MouseStateHandle::default(),
                header_mouse_state: MouseStateHandle::default(),
            })
        }

        // Populate the viewported list with file diffs
        for _ in file_states.iter() {
            self.viewported_list_state.add_item();
        }
        file_states
    }

    pub(super) fn diff_state(&self, app: &AppContext) -> DiffState {
        self.diff_state_model.read(app, |model, _| model.get())
    }

    /// Converts GitDiffData hunks to DiffDelta format for CodeEditorView.apply_diffs
    pub(super) fn convert_hunks_to_diff_deltas(
        hunks: &[DiffHunk],
    ) -> Vec<ai::diff_validation::DiffDelta> {
        let mut diff_deltas = Vec::new();

        for hunk in hunks {
            let mut current_replacement_start: Option<usize> = None;
            let mut current_insertion = String::new();
            let mut has_removals = false;
            let mut old_line = hunk.old_start_line;

            for line in &hunk.lines {
                match line.line_type {
                    DiffLineType::Add => {
                        if current_replacement_start.is_none() {
                            current_replacement_start = Some(old_line);
                        }

                        current_insertion.push_str(&line.text);
                        current_insertion.push('\n');
                    }
                    DiffLineType::Delete => {
                        if current_replacement_start.is_none() {
                            current_replacement_start = Some(old_line);
                        }
                        has_removals = true;
                        old_line += 1;
                    }
                    DiffLineType::Context => {
                        if let Some(start) = current_replacement_start.take() {
                            let end = if has_removals { old_line } else { start };

                            diff_deltas.push(ai::diff_validation::DiffDelta {
                                replacement_line_range: start..end,
                                insertion: current_insertion.clone(),
                            });
                            current_insertion.clear();
                            has_removals = false;
                        }
                        old_line += 1;
                    }
                    DiffLineType::HunkHeader => {
                        continue;
                    }
                }
            }

            if let Some(start) = current_replacement_start.take() {
                let end = if has_removals { old_line } else { start };
                diff_deltas.push(ai::diff_validation::DiffDelta {
                    replacement_line_range: start..end,
                    insertion: current_insertion,
                });
            }
        }

        diff_deltas
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn create_code_review_model_with_global_buffer(
        &self,
        file: &FileDiffAndContent,
        ctx: &mut ViewContext<Self>,
    ) -> Option<CodeReviewEditorState> {
        let repo_path = self.repo_path()?;
        // Skip editor creation for binary files or files without content (e.g., pure renames)
        if file.file_diff.is_binary || file.content_at_head.is_none() {
            None
        } else if matches!(file.file_diff.status, GitFileStatus::Deleted) {
            // For deleted files, the file doesn't exist on disk anymore, so we can't use
            // GlobalBufferModel. Instead, use the non-global buffer approach which directly
            // populates the editor with content_at_head.
            self.create_code_review_model(file, ctx)
        } else {
            let self_handle = ctx.handle();
            let full_file_path = repo_path.join(&file.file_diff.file_path);

            let local_code_view = ctx.add_typed_action_view(|ctx| {
                let editor = LocalCodeEditorView::new_with_global_buffer(
                    &full_file_path,
                    |buffer_state, ctx| {
                        ctx.add_typed_action_view(|ctx| {
                            let mut editor_view = CodeEditorView::new(
                                None,
                                Some(buffer_state.buffer),
                                CodeEditorRenderOptions::new(
                                    VerticalExpansionBehavior::InfiniteHeight,
                                )
                                .lazy_layout()
                                .line_height_override(CODE_REVIEW_EDITOR_LINE_HEIGHT_RATIO)
                                .with_show_comment_editor_provider(ShowCommentEditor {
                                    comment_list_save_position_id: self
                                        .code_review_list_position_id
                                        .clone(),
                                    window_id: ctx.window_id(),
                                }),
                                ctx,
                            )
                            .with_add_context_button() // Enable add context button for code review
                            .with_revert_diff_hunk_button() // Enable revert diff button for code review
                            .with_comment_button() // Enable comment button for code review
                            .with_collapsible_diffs(false) // Disable collapsible diffs
                            .disable_diff_indicator_expansion_on_hover()
                            .with_gutter_hover_target(GutterHoverTarget::Line) // Show gutter element when hovering the line.
                            .disable_find_and_replace(); // Disable find and replace since parts of the file are hidden from view

                            editor_view.set_show_nav_bar(false);

                            // Now we hand off hidden lines calculation to the editor model itself.
                            editor_view.hide_lines_outside_of_active_diff(4, ctx);
                            editor_view
                        })
                    },
                    false,
                    None,
                    ctx,
                )
                .with_selection_as_context(Box::new(move |_, app| {
                    self_handle.upgrade(app).and_then(|code_review_view| {
                        code_review_view.as_ref(app).terminal_view(app)
                    })
                }));

                editor
            });

            let inner_editor = local_code_view.as_ref(ctx).editor().clone();
            ctx.subscribe_to_view(&inner_editor, {
                let file_path = file.file_diff.file_path.clone();
                move |this, editor, event, ctx| {
                    this.handle_code_editor_event(file_path.clone(), editor, event, ctx);
                }
            });

            Self::apply_diff_to_code_editor(
                &local_code_view,
                file,
                true,
                &self.comment_line_numbers_for_file(&file.file_diff.file_path, ctx),
                ctx,
            );

            ctx.subscribe_to_view(&local_code_view, {
                let diff_file_path = file.file_diff.file_path.clone();
                move |me, editor, event, ctx| {
                    me.handle_local_code_editor_events(
                        editor,
                        event,
                        &full_file_path,
                        &diff_file_path,
                        ctx,
                    );
                }
            });

            Some(CodeReviewEditorState::new(local_code_view))
        }
    }

    /// Creates CodeReviewModel for each file, containing the CodeEditorView and file data
    pub(super) fn create_code_review_model(
        &self,
        file: &FileDiffAndContent,
        ctx: &mut ViewContext<Self>,
    ) -> Option<CodeReviewEditorState> {
        let repo_path = self.repo_path()?;

        if file.file_diff.is_binary {
            None
        } else {
            let self_handle = ctx.handle();
            let code_editor_view = ctx.add_typed_action_view(|ctx| {
                let mut editor_view = CodeEditorView::new(
                    None,
                    None,
                    CodeEditorRenderOptions::new(VerticalExpansionBehavior::InfiniteHeight)
                        .lazy_layout()
                        .line_height_override(CODE_REVIEW_EDITOR_LINE_HEIGHT_RATIO)
                        .with_show_comment_editor_provider(ShowCommentEditor {
                            comment_list_save_position_id: self
                                .code_review_list_position_id
                                .clone(),
                            window_id: ctx.window_id(),
                        }),
                    ctx,
                )
                .with_add_context_button() // Enable add context button for code review
                .with_revert_diff_hunk_button() // Enable revert diff button for code review
                .with_comment_button() // Enable comment button for code review
                .with_collapsible_diffs(false) // Disable collapsible diffs
                .disable_diff_indicator_expansion_on_hover()
                .with_gutter_hover_target(GutterHoverTarget::Line) // Show gutter element when hovering the line.
                .disable_find_and_replace(); // Disable find and replace since parts of the file are hidden from view

                editor_view.set_show_nav_bar(false);
                editor_view
            });

            let full_file_path = repo_path.join(&file.file_diff.file_path);
            code_editor_view.update(ctx, |editor, ctx| {
                editor.set_language_with_path(&full_file_path, ctx);
            });

            ctx.subscribe_to_view(&code_editor_view, {
                let file_path = file.file_diff.file_path.clone();
                move |this, editor, event, ctx| {
                    this.handle_code_editor_event(file_path.clone(), editor, event, ctx);
                }
            });

            let local_code_view = ctx.add_typed_action_view(|ctx| {
                let mut local_code_view =
                    LocalCodeEditorView::new(code_editor_view, None, false, None, ctx);
                if FeatureFlag::HoaCodeReview.is_enabled() {
                    local_code_view =
                        local_code_view.with_selection_as_context(Box::new(move |_, app| {
                            self_handle.upgrade(app).and_then(|code_review_view| {
                                code_review_view.as_ref(app).terminal_view(app)
                            })
                        }));
                }
                // Deleted files have no file backing — no FileModel, no GlobalBufferModel.
                // file_id() will be None for these editors; no downstream code in code_review
                // relies on file_id for deleted entries (save/conflict flows early-return on None).
                // Content is populated via reset_with_state in apply_diff_to_code_editor.
                local_code_view
            });

            let comment_line_numbers =
                self.comment_line_numbers_for_file(&file.file_diff.file_path, ctx);

            Self::apply_diff_to_code_editor(
                &local_code_view,
                file,
                true,
                &comment_line_numbers,
                ctx,
            );

            ctx.subscribe_to_view(&local_code_view, {
                let diff_file_path = file.file_diff.file_path.clone();
                move |me, editor, event, ctx| {
                    me.handle_local_code_editor_events(
                        editor,
                        event,
                        &full_file_path,
                        &diff_file_path,
                        ctx,
                    );
                }
            });

            // For non-global buffer mode, content is loaded synchronously via apply_diff_to_code_editor,
            // so mark as loaded immediately.
            Some(CodeReviewEditorState::new_loaded(local_code_view))
        }
    }

    /// Marks the editor for the given file path as loaded.
    /// This is called when LocalCodeEditorEvent::DelayedRenderingFlushed or FailedToLoad fires.
    pub(super) fn mark_editor_loaded_for_file(
        &mut self,
        file_path: &Path,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(repo) = self.active_repo.as_mut() else {
            return;
        };

        let CodeReviewViewState::Loaded(loaded_state) = &mut repo.state else {
            return;
        };

        if let Some(file_state) = loaded_state.file_states.get_mut(file_path) {
            if let Some(editor_state) = &mut file_state.editor_state {
                editor_state.set_loaded();
            }
        }

        if self.all_editors_loaded() {
            let diff_mode = self.diff_state_model.as_ref(ctx).diff_mode();
            self.reposition_comments_in_file(&diff_mode, ctx);
        }
    }

    /// Returns true if all editors with editor_state have finished loading their buffer content.
    /// For global buffer mode, this checks the is_loaded flag on each CodeReviewEditorState.
    /// Returns true if there are no file states or if global buffer is not enabled.
    pub(super) fn all_editors_loaded(&self) -> bool {
        let Some(repo) = self.active_repo.as_ref() else {
            return true;
        };

        let CodeReviewViewState::Loaded(loaded_state) = &repo.state else {
            return true;
        };

        // Check if all editors with editor_state are loaded
        loaded_state
            .file_states
            .values()
            .filter_map(|file_state| file_state.editor_state.as_ref())
            .all(|editor_state| editor_state.is_loaded())
    }

    pub(super) fn apply_diff_to_code_editor(
        code_editor_view: &ViewHandle<LocalCodeEditorView>,
        file: &FileDiffAndContent,
        is_initial_setup: bool,
        comment_line_numbers: &[LineCount],
        ctx: &mut ViewContext<Self>,
    ) {
        if let Some(file_content) = &file.content_at_head {
            let version = ContentVersion::new();
            let diff_deltas = Self::convert_hunks_to_diff_deltas(&file.file_diff.hunks);

            // For deleted files, we need to populate the buffer directly since the file
            // doesn't exist on disk and can't be loaded via GlobalBufferModel.
            let is_deleted_file = matches!(file.file_diff.status, GitFileStatus::Deleted);

            code_editor_view.update(ctx, |local_editor, ctx| {
                // Preserve cursor position for non-initial setups (when refreshing diffs)
                let saved_selections = if !is_initial_setup {
                    Some(Self::capture_cursor_position(
                        local_editor.editor().as_ref(ctx),
                        ctx,
                    ))
                } else {
                    None
                };

                let mut range = None;

                // When global buffer is enabled (and file is not deleted), we only need to set the base to the content at HEAD.
                // For deleted files or when global buffer is disabled, we need to populate the buffer directly.
                if is_deleted_file {
                    let line_count = file_content.lines().count();
                    range = Some(calculate_hidden_lines(
                        &diff_deltas,
                        line_count,
                        comment_line_numbers,
                    ));
                    let state = InitialBufferState::plain_text(file_content).with_version(version);
                    // Reset editor state with incoming content.
                    local_editor.reset_with_state(state, ctx);
                }
                #[cfg(not(target_family = "wasm"))]
                if !is_deleted_file {
                    // We only want to recompute diff is the file is loaded. If not, we can rely on the file load event
                    // for diff computation.
                    let file_loaded = local_editor.file_loaded(ctx);

                    local_editor.editor().update(ctx, |editor, ctx| {
                        editor.set_base(file_content, file_loaded, ctx);
                    });
                }

                local_editor.editor().update(ctx, |editor, ctx| {
                    // When global buffer is enabled (and file is not deleted), hidden line configuration is handed off to the model itself.
                    if is_deleted_file {
                        if let Some(range) = range {
                            editor.model.update(ctx, |model, ctx| {
                                model.set_hidden_lines(range, ctx);
                            });
                        }

                        if !diff_deltas.is_empty() {
                            editor.apply_diffs(diff_deltas, ctx);
                        }
                    }
                    editor.expand_diffs(ctx);

                    // Restore cursor position if it was saved
                    if let Some(selections) = saved_selections {
                        Self::restore_cursor_position(editor, selections, ctx);
                    }

                    if is_initial_setup {
                        if FeatureFlag::CodeReviewSaveChanges.is_enabled() {
                            editor.set_interaction_state(InteractionState::Editable, ctx);
                        } else {
                            editor.set_interaction_state(InteractionState::Selectable, ctx);
                        }
                    }
                });
            });
        }
    }

    pub(super) fn get_file_stats(
        file_path: &PathBuf,
        loaded: &LoadedState,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        if let Some(file_state) = loaded.file_states.get(file_path) {
            let additions = file_state.file_diff.additions();
            let deletions = file_state.file_diff.deletions();
            let file_diff_stats = DiffStats {
                files_changed: 1,
                total_additions: additions,
                total_deletions: deletions,
            };
            Self::render_additions_and_deletions(&file_diff_stats, appearance, 1.).finish()
        } else {
            Self::render_stats_fallback(appearance)
        }
    }

    pub(crate) fn set_diff_base(&mut self, diff_mode: DiffMode, ctx: &mut ViewContext<Self>) {
        self.diff_state_model.update(ctx, |diff_state_model, ctx| {
            diff_state_model.set_diff_mode_and_fetch_base(diff_mode, ctx);
        })
    }

    /// Returns the diff stats from the loaded state — the same source used by
    /// the inner `CodeReviewHeader`. Returns `None` if diffs haven't loaded yet.
    pub fn loaded_diff_stats(&self) -> Option<DiffStats> {
        if let CodeReviewViewState::Loaded(loaded_state) = self.state() {
            Some(loaded_state.to_diff_stats())
        } else {
            None
        }
    }
}
