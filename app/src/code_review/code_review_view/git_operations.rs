//! Git actions: commit, push, discard.

use super::*;

impl CodeReviewView {
    pub(super) fn discard_file(
        &mut self,
        path: &Path,
        should_stash: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let file_info = self.create_file_status_info(path.to_path_buf());

        let branch_name = match &self.discard_dialog_state.operation_type {
            DiscardOperationType::FileChangesAgainstBranch(None) => {
                Some(self.diff_state_model.as_ref(ctx).get_main_branch_name())
            }
            DiscardOperationType::FileChangesAgainstBranch(Some(branch)) => {
                Some(Some(branch.clone()))
            }
            _ => None,
        };
        self.diff_state_model.update(ctx, |model, ctx| {
            model.discard_files(vec![file_info], should_stash, branch_name.flatten(), ctx);
        });
        self.discard_dialog_state.stash_changes_enabled = false;
    }

    pub(super) fn discard_multiple_files(
        &mut self,
        file_paths: Vec<PathBuf>,
        should_stash: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let file_infos: Vec<FileStatusInfo> = file_paths
            .into_iter()
            .map(|path| self.create_file_status_info(path))
            .collect();

        let branch_name = match &self.discard_dialog_state.operation_type {
            DiscardOperationType::AllChangesAgainstBranch(None) => {
                Some(self.diff_state_model.as_ref(ctx).get_main_branch_name())
            }
            DiscardOperationType::AllChangesAgainstBranch(Some(branch)) => {
                Some(Some(branch.clone()))
            }
            _ => None,
        };
        self.diff_state_model.update(ctx, |model, ctx| {
            model.discard_files(file_infos, should_stash, branch_name.flatten(), ctx);
        });
        self.discard_dialog_state.stash_changes_enabled = false;
    }

    /// Refreshes diffs, metadata, and PR info after a git operation (commit, push, etc.).
    pub(super) fn refresh_after_git_operation(&mut self, ctx: &mut ViewContext<Self>) {
        self.load_diffs_for_active_repo(false, ctx);
        self.diff_state_model.update(ctx, |model, ctx| {
            model.refresh_diff_metadata_for_current_repo(InvalidationBehavior::PromptRefresh, ctx);
            model.refresh_pr_info(ctx);
        });
        ctx.notify();
    }

    /// Returns whether the working tree has uncommitted changes.
    ///
    /// This reads the `against_head` metadata directly rather than the loaded
    /// view state, because the loaded state reflects whatever diff mode the
    /// user currently has selected (e.g. `MainBranch`). In non-`Head` modes
    /// committed changes still appear in the stats, so using them here would
    /// make the button stay on "Commit" after a successful commit.
    pub(super) fn has_uncommitted_changes(&self, app: &AppContext) -> bool {
        self.diff_state_model
            .as_ref(app)
            .get_uncommitted_stats()
            .is_some_and(|stats| !stats.has_no_changes())
    }

    /// Opens a `GitDialog` overlay for the given `kind`. Centralizes the
    /// common guards (single-dialog invariant, git-ops blocked check, repo
    /// + branch lookup), the per-kind dialog construction, and the event
    /// subscription that clears `git_dialog` + refreshes repo state when the
    /// dialog completes. Each dialog mode handles its own success/failure
    /// toasts internally.
    pub(super) fn open_git_dialog(&mut self, kind: GitDialogKind, ctx: &mut ViewContext<Self>) {
        if self.git_dialog.is_some() {
            return;
        }
        if self
            .diff_state_model
            .as_ref(ctx)
            .is_git_operation_blocked(ctx)
        {
            return;
        }
        let Some(repo_path) = self.repo_path().cloned() else {
            return;
        };
        let branch_name = self
            .diff_state_model
            .read(ctx, |model, _| model.get_current_branch_name())
            .unwrap_or_default();

        let dialog = match kind {
            GitDialogKind::Commit => {
                // Hide the "Commit and create PR" intent when it wouldn't make
                // sense: a PR already exists for this branch, or we're on the
                // repo's main branch (creating a PR from main is invalid).
                // `has_upstream` controls the label/icon on the push-chained
                // intent (Commit and push vs Commit and publish).
                let diff_state = self.diff_state_model.as_ref(ctx);
                let allow_create_pr =
                    diff_state.pr_info().is_none() && !diff_state.is_on_main_branch();
                let has_upstream = diff_state.upstream_ref().is_some();
                ctx.add_typed_action_view(|ctx| {
                    GitDialog::new_for_commit(
                        repo_path,
                        branch_name,
                        allow_create_pr,
                        has_upstream,
                        ctx,
                    )
                })
            }
            GitDialogKind::Push { publish } => {
                let commits = self
                    .diff_state_model
                    .read(ctx, |model, _| model.unpushed_commits().to_vec());
                ctx.add_typed_action_view(|ctx| {
                    GitDialog::new_for_push(repo_path, branch_name, publish, commits, ctx)
                })
            }
            GitDialogKind::CreatePr => {
                let base_branch_name = self
                    .diff_state_model
                    .read(ctx, |model, _| model.get_main_branch_name());
                ctx.add_typed_action_view(|ctx| {
                    GitDialog::new_for_pr(repo_path, branch_name, base_branch_name, ctx)
                })
            }
        };

        ctx.subscribe_to_view(&dialog, move |me, _, event, ctx| {
            match event {
                GitDialogEvent::Completed => {
                    me.git_dialog = None;
                    me.refresh_after_git_operation(ctx);
                }
                GitDialogEvent::Cancelled => {
                    me.git_dialog = None;
                }
            }
            ctx.notify();
        });
        self.git_dialog = Some(dialog.clone());
        ctx.focus(&dialog);
        ctx.notify();
    }

    /// Computes the current primary git action from diff stats and the diff state model.
    pub(super) fn primary_git_action_mode(&self, app: &AppContext) -> PrimaryGitActionMode {
        let diff_state = self.diff_state_model.as_ref(app);
        let has_uncommitted_changes = self.has_uncommitted_changes(app);
        let has_upstream = diff_state.upstream_ref().is_some();
        let has_local_commits = !diff_state.unpushed_commits().is_empty();
        // False when upstream == main (e.g. after `git checkout -b feature origin/master`),
        // which means the branch hasn't been pushed to its own remote ref yet.
        let upstream_differs_from_main = diff_state.upstream_differs_from_main();

        if has_uncommitted_changes {
            PrimaryGitActionMode::Commit
        } else if !has_upstream && has_local_commits {
            PrimaryGitActionMode::Publish
        } else if has_local_commits {
            PrimaryGitActionMode::Push
        } else if diff_state.pr_info().is_some() {
            PrimaryGitActionMode::ViewPr
        } else if has_upstream && !diff_state.is_on_main_branch() && upstream_differs_from_main {
            PrimaryGitActionMode::CreatePr
        } else {
            // Nothing actionable — show Commit disabled.
            PrimaryGitActionMode::Commit
        }
    }

    /// Updates the primary git operations button, chevron visibility, and
    /// related state to match the current [`PrimaryGitActionMode`].
    pub(super) fn update_git_operations_ui(&mut self, ctx: &mut ViewContext<Self>) {
        let mode = self.primary_git_action_mode(ctx);

        match mode {
            PrimaryGitActionMode::Commit => {
                let disabled = !self.has_uncommitted_changes(ctx);
                self.git_primary_action_button.update(ctx, |button, ctx| {
                    button.set_label(crate::t!("common-commit"), ctx);
                    button.set_icon(Some(Icon::GitCommit), ctx);
                    button.set_disabled(disabled, ctx);
                    button.set_tooltip(
                        disabled.then_some(crate::t!("code-review-no-changes-to-commit")),
                        ctx,
                    );
                    button.set_on_click(
                        |ctx| ctx.dispatch_typed_action(CodeReviewAction::OpenCommitDialog),
                        ctx,
                    );
                    button.set_adjoined_side(AdjoinedSide::Right, ctx);
                });
                self.git_operations_chevron.update(ctx, |button, ctx| {
                    button.set_disabled(disabled, ctx);
                    button.set_tooltip(
                        disabled.then_some(crate::t!("code-review-no-git-actions-available")),
                        ctx,
                    );
                });
            }
            PrimaryGitActionMode::Push => {
                self.git_primary_action_button.update(ctx, |button, ctx| {
                    button.set_label(crate::t!("common-push"), ctx);
                    button.set_icon(Some(Icon::ArrowUp), ctx);
                    button.set_disabled(false, ctx);
                    button.set_on_click(
                        |ctx| ctx.dispatch_typed_action(CodeReviewAction::OpenPushDialog),
                        ctx,
                    );
                    button.set_adjoined_side(AdjoinedSide::Right, ctx);
                });
                self.git_operations_chevron.update(ctx, |button, ctx| {
                    button.set_disabled(false, ctx);
                });
            }
            PrimaryGitActionMode::CreatePr => {
                self.git_primary_action_button.update(ctx, |button, ctx| {
                    button.set_label(crate::t!("code-review-create-pr"), ctx);
                    button.set_icon(Some(Icon::Github), ctx);
                    button.set_disabled(false, ctx);
                    button.set_on_click(
                        |ctx| ctx.dispatch_typed_action(CodeReviewAction::OpenCreatePrDialog),
                        ctx,
                    );
                    button.clear_adjoined_side(ctx);
                });
            }
            PrimaryGitActionMode::ViewPr => {
                let pr_info = self.diff_state_model.as_ref(ctx).pr_info().cloned();
                if let Some(pr_info) = pr_info {
                    let url = pr_info.url.clone();
                    let number = pr_info.number;
                    let label = format!("PR #{number}");
                    self.git_primary_action_button.update(ctx, |button, ctx| {
                        button.set_label(label, ctx);
                        button.set_icon(Some(Icon::Github), ctx);
                        button.set_disabled(false, ctx);
                        button.set_on_click(
                            move |ctx| {
                                ctx.dispatch_typed_action(CodeReviewAction::ViewPr(url.clone()))
                            },
                            ctx,
                        );
                        button.clear_adjoined_side(ctx);
                    });
                }
            }
            PrimaryGitActionMode::Publish => {
                self.git_primary_action_button.update(ctx, |button, ctx| {
                    button.set_label(crate::t!("common-publish"), ctx);
                    button.set_icon(Some(Icon::UploadCloud), ctx);
                    button.set_disabled(false, ctx);
                    button.set_on_click(
                        |ctx| ctx.dispatch_typed_action(CodeReviewAction::PublishBranch),
                        ctx,
                    );
                    button.clear_adjoined_side(ctx);
                });
            }
        }

        ctx.notify();
    }

    /// Returns the "Commit" dropdown item. Label/icon/action are fixed;
    /// only the disabled state flips across modes (enabled in Commit mode,
    /// disabled in Push mode where there's nothing to commit).
    pub(super) fn commit_menu_item(disabled: bool) -> MenuItem<CodeReviewAction> {
        MenuItemFields::new(crate::t!("common-commit"))
            .with_icon(Icon::GitCommit)
            .with_on_select_action(CodeReviewAction::OpenCommitDialog)
            .with_disabled(disabled)
            .into_item()
    }

    /// Returns the "send commits to remote" dropdown item: `Push` when the
    /// branch already has an upstream, `Publish` otherwise (first push also
    /// sets the upstream).
    pub(super) fn push_or_publish_menu_item(
        has_upstream: bool,
        disabled: bool,
    ) -> MenuItem<CodeReviewAction> {
        if has_upstream {
            MenuItemFields::new(crate::t!("common-push"))
                .with_icon(Icon::ArrowUp)
                .with_on_select_action(CodeReviewAction::OpenPushDialog)
                .with_disabled(disabled)
                .into_item()
        } else {
            MenuItemFields::new(crate::t!("common-publish"))
                .with_icon(Icon::UploadCloud)
                .with_on_select_action(CodeReviewAction::PublishBranch)
                .with_disabled(disabled)
                .into_item()
        }
    }

    /// Returns the PR dropdown item: "PR #N" linking to the existing PR, or
    /// "Create PR" to open the dialog. Create PR is disabled on main, when the
    /// branch has no upstream, or when the upstream is the same ref as main
    /// (e.g. a worktree branch whose tracking was auto-set to origin/master).
    pub(super) fn pr_menu_item(&self, app: &AppContext) -> MenuItem<CodeReviewAction> {
        let diff_state = self.diff_state_model.as_ref(app);
        if let Some(pr_info) = diff_state.pr_info().cloned() {
            MenuItemFields::new(format!("PR #{}", pr_info.number))
                .with_icon(Icon::Github)
                .with_on_select_action(CodeReviewAction::ViewPr(pr_info.url))
                .into_item()
        } else {
            let is_on_main = diff_state.is_on_main_branch();
            let has_upstream = diff_state.upstream_ref().is_some();
            let upstream_differs_from_main = diff_state.upstream_differs_from_main();
            MenuItemFields::new(crate::t!("code-review-create-pr"))
                .with_icon(Icon::Github)
                .with_on_select_action(CodeReviewAction::OpenCreatePrDialog)
                .with_disabled(is_on_main || !has_upstream || !upstream_differs_from_main)
                .into_item()
        }
    }

    /// Items for the git operations dropdown (chevron button). All three
    /// operations (Commit / Push / Create PR) are always listed so the
    /// dropdown shape is stable across modes; the primary mode determines
    /// which are enabled.
    pub(super) fn git_operations_menu_items(
        &self,
        app: &AppContext,
    ) -> Vec<MenuItem<CodeReviewAction>> {
        let diff_state = self.diff_state_model.as_ref(app);
        let has_local_commits = !diff_state.unpushed_commits().is_empty();
        let has_upstream = diff_state.upstream_ref().is_some();
        match self.primary_git_action_mode(app) {
            PrimaryGitActionMode::Commit => vec![
                Self::commit_menu_item(false),
                // Middle item sends existing commits to the remote. Uncommitted
                // changes in the working tree don't block this — only whether
                // there are local commits to send.
                Self::push_or_publish_menu_item(has_upstream, !has_local_commits),
                // PR item handles its own disabled state (main branch, no
                // upstream). Uncommitted changes don't block it: the PR is
                // based on whatever's already been pushed.
                self.pr_menu_item(app),
            ],
            PrimaryGitActionMode::Push => vec![
                Self::commit_menu_item(true),
                Self::push_or_publish_menu_item(has_upstream, false),
                self.pr_menu_item(app),
            ],
            PrimaryGitActionMode::CreatePr
            | PrimaryGitActionMode::ViewPr
            | PrimaryGitActionMode::Publish => {
                // Chevron is hidden in these modes, so the menu is never opened.
                vec![]
            }
        }
    }

    /// Items for the header overflow menu (three-dots button).
    pub(super) fn header_menu_items(
        &self,
        ctx: &mut ViewContext<Self>,
    ) -> Vec<MenuItem<CodeReviewAction>> {
        if FeatureFlag::GitOperationsInCodeReview.is_enabled() {
            self.header_menu_items_new(ctx)
        } else {
            self.header_menu_items_legacy(ctx)
        }
    }

    /// Legacy menu items — gated on FileAndDiffSetComments only.
    pub(super) fn header_menu_items_legacy(
        &self,
        ctx: &mut ViewContext<Self>,
    ) -> Vec<MenuItem<CodeReviewAction>> {
        let mut items = Vec::new();

        if !FeatureFlag::FileAndDiffSetComments.is_enabled() {
            return items;
        }

        let (comment_label, comment_icon) = if self.get_existing_diffset_comment(ctx).is_some() {
            (
                crate::t!("code-review-show-saved-comment"),
                Icon::MessageText,
            )
        } else {
            (
                crate::t!("code-review-add-comment"),
                Icon::MessagePlusSquare,
            )
        };

        items.push(
            MenuItemFields::new(comment_label)
                .with_icon(comment_icon)
                .with_on_select_action(CodeReviewAction::OpenCommentComposerFromHeader)
                .into_item(),
        );

        items
    }

    /// New menu items — individually gated, includes discard and AI check.
    pub(super) fn header_menu_items_new(
        &self,
        ctx: &mut ViewContext<Self>,
    ) -> Vec<MenuItem<CodeReviewAction>> {
        let mut items = Vec::new();

        let has_changes = matches!(self.state(), CodeReviewViewState::Loaded(loaded) if !loaded.to_diff_stats().has_no_changes());

        if FeatureFlag::FileAndDiffSetComments.is_enabled() && has_changes {
            let (comment_label, comment_icon) = if self.get_existing_diffset_comment(ctx).is_some()
            {
                (
                    crate::t!("code-review-show-saved-comment"),
                    Icon::MessageText,
                )
            } else {
                (
                    crate::t!("code-review-add-comment"),
                    Icon::MessagePlusSquare,
                )
            };

            items.push(
                MenuItemFields::new(comment_label)
                    .with_icon(comment_icon)
                    .with_on_select_action(CodeReviewAction::OpenCommentComposerFromHeader)
                    .into_item(),
            );
        }

        if FeatureFlag::DiscardPerFileAndAllChanges.is_enabled() && has_changes {
            items.push(
                MenuItemFields::new(crate::t!("code-review-discard-all"))
                    .with_icon(Icon::ReverseLeft)
                    .with_on_select_action(CodeReviewAction::ShowDiscardConfirmDialog(None))
                    .into_item(),
            );
        }

        items
    }
}
