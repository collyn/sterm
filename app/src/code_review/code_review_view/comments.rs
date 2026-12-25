//! Review comments.

use super::*;

impl CodeReviewView {
    pub(super) fn set_active_repo_comment_model(
        &mut self,
        new_handle: Option<ModelHandle<ReviewCommentBatch>>,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.active_comment_model == new_handle {
            return;
        }

        if let Some(old_model) = &self.active_comment_model {
            ctx.unsubscribe_to_model(old_model);
        }

        self.active_comment_model = new_handle.clone();

        if let Some(new_model) = new_handle.clone() {
            ctx.subscribe_to_model(&new_model, Self::handle_comment_model_event);
        }

        self.comment_list_view.update(ctx, |view, ctx| {
            view.set_comment_model(new_handle, ctx);
        });

        self.update_editor_comment_markers(ctx);
    }

    pub(super) fn handle_comment_model_event(
        &mut self,
        model: ModelHandle<ReviewCommentBatch>,
        event: &ReviewCommentBatchEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.active_comment_model.as_ref() != Some(&model) {
            return;
        }

        self.update_editor_comment_markers(ctx);

        if let ReviewCommentBatchEvent::Changed {
            should_reposition_comments: true,
        } = event
        {
            if self.all_editors_loaded() {
                let diff_mode = self.diff_state_model.as_ref(ctx).diff_mode();
                self.reposition_comments_in_file(&diff_mode, ctx);
            }
        }
    }

    pub(super) fn clear_comment_locations(
        &self,
        editor_file_paths: &[(ViewHandle<LocalCodeEditorView>, PathBuf)],
        ctx: &mut ViewContext<Self>,
    ) {
        for (editor, _) in editor_file_paths {
            editor.update(ctx, |local_editor, ctx| {
                local_editor.editor().update(ctx, |code_editor, ctx| {
                    code_editor.clear_comment_locations(ctx);
                });
            });
        }
    }

    pub(super) fn collect_comments_by_file(
        &self,
        model: &ModelHandle<ReviewCommentBatch>,
        editor_file_paths: &[(ViewHandle<LocalCodeEditorView>, PathBuf)],
        ctx: &mut ViewContext<Self>,
    ) -> HashMap<PathBuf, Vec<EditorReviewComment>> {
        model.read(ctx, |batch, _| {
            editor_file_paths
                .iter()
                .map(|(_, file_path)| {
                    (file_path.clone(), batch.editor_comments_for_file(file_path))
                })
                .collect::<HashMap<_, _>>()
        })
    }

    pub(super) fn update_editor_comment_markers(&mut self, ctx: &mut ViewContext<Self>) {
        let CodeReviewViewState::Loaded(state) = self.state() else {
            return;
        };

        let Some(repo_path) = self.repo_path().cloned() else {
            return;
        };

        let editor_file_paths = state.editor_absolute_file_paths(&repo_path);

        let Some(model) = self.active_comment_model.as_ref() else {
            self.clear_comment_locations(&editor_file_paths, ctx);
            return;
        };

        let comments_by_file = self.collect_comments_by_file(model, &editor_file_paths, ctx);

        for (editor, file_path) in editor_file_paths {
            let comments = comments_by_file
                .get(&file_path)
                .cloned()
                .unwrap_or_default();

            editor.update(ctx, |local_editor, ctx| {
                local_editor.editor().update(ctx, |code_editor, ctx| {
                    code_editor.set_comment_locations(comments.into_iter(), ctx);
                });
            });
        }
    }

    pub(super) fn handle_comment_list_event(
        &mut self,
        event: &CommentListEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            CommentListEvent::Cancelled => {
                self.clear_review_comments(ctx);
                ctx.notify();
            }
            CommentListEvent::DeleteComment { comment_id } => {
                self.delete_comment_by_id(*comment_id, ctx);
            }
            CommentListEvent::EditComment(comment_id) => {
                self.handle_edit_comment(comment_id, ctx);
                ctx.notify();
            }
            CommentListEvent::JumpToCommentLocation(comment_id) => {
                self.handle_jump_to_comment_location(comment_id, ctx);
                ctx.notify();
            }
        }
    }

    pub(super) fn open_review_comment_composer(
        &mut self,
        existing_comment: Option<AttachedReviewComment>,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.comment_composer.is_some() {
            return;
        }

        let comment_model = ctx.add_model(EditorCommentsModel::new);
        let comment_model_handle = comment_model.clone();

        let composer = ctx.add_typed_action_view(move |ctx| {
            CommentEditor::new(ctx, comment_model_handle.clone())
        });

        if let Some(comment) = &existing_comment {
            composer.update(ctx, |editor, ctx| {
                editor.reopen_saved_comment(
                    &comment.id,
                    None,
                    &comment.content,
                    &comment.origin,
                    ctx,
                );
            });
        }

        ctx.subscribe_to_view(&composer, |me, _, event, ctx| match event {
            CommentEditorEvent::CommentSaved {
                id, comment_text, ..
            } => {
                if let Some(id) = id {
                    if let Some(comment) = me.get_comment_by_id(*id, ctx) {
                        let mut updated = comment;
                        updated.content = comment_text.clone();
                        updated.last_update_time = chrono::Local::now();
                        me.update_review_comment(updated, ctx);
                    }
                } else {
                    let new_comment = AttachedReviewComment {
                        id: CommentId::new(),
                        content: comment_text.clone(),
                        target: AttachedReviewCommentTarget::General,
                        last_update_time: chrono::Local::now(),
                        outdated: false,
                        origin: CommentOrigin::Native,
                    };

                    me.update_review_comment(new_comment, ctx);
                }
            }
            CommentEditorEvent::DeleteComment { id } => {
                me.delete_comment_by_id(*id, ctx);
                me.comment_composer = None;
                me.update_header_dropdown_active_state(ctx);
                ctx.notify();
            }
            CommentEditorEvent::CloseEditor => {
                me.comment_composer = None;
                me.update_header_dropdown_active_state(ctx);
                ctx.notify();
            }
            _ => {}
        });

        self.comment_composer = Some(composer.clone());

        // Focus the comment editor when the composer opens
        ctx.focus(&composer);

        self.update_header_dropdown_active_state(ctx);
        ctx.notify();
    }

    pub(super) fn handle_edit_comment(
        &mut self,
        comment_id: &CommentId,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(comment) = self.get_comment_by_id(*comment_id, ctx) else {
            log::error!("Couldn't find code review comment by ID");
            return;
        };

        let CodeReviewViewState::Loaded(state) = self.state() else {
            return;
        };
        match &comment.target {
            AttachedReviewCommentTarget::Line {
                absolute_file_path,
                line,
                ..
            } => {
                let Some((editor_index, file_state)) = Self::editor_for_comment(&comment, state)
                else {
                    log::warn!("Couldn't find editor for file: {absolute_file_path:?}");
                    return;
                };

                let Some(editor_state) = &file_state.editor_state.as_ref() else {
                    log::error!(
                        "CodeReviewView could not fetch editor for file {:?}",
                        file_state.file_diff.file_path
                    );
                    return;
                };

                editor_state.editor().update(ctx, |local_editor, ctx| {
                    local_editor.editor().update(ctx, |editor, ctx| {
                        editor.open_existing_comment(
                            &comment.id,
                            line,
                            &comment.content,
                            comment.origin(),
                            ctx,
                        );
                    });
                });

                self.scroll_to_line(editor_index, line, COMMENT_EDITOR_SCROLL_BUFFER, ctx);
            }
            AttachedReviewCommentTarget::General => {
                self.open_review_comment_composer(Some(comment), ctx);
            }
            AttachedReviewCommentTarget::File { .. } => {
                log::error!(
                    "Attempted to edit a file-level comment; file-level comments are not editable"
                );
            }
        }
    }

    pub fn handle_jump_to_comment_location(
        &mut self,
        comment_id: &CommentId,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(comment) = self.get_comment_by_id(*comment_id, ctx) else {
            if !matches!(self.state(), CodeReviewViewState::Loaded(_)) {
                self.pending_jump_to_comment = Some(*comment_id);
            } else {
                log::warn!("CodeReviewView couldn't find code review comment by ID");
            }
            return;
        };

        self.comment_list_view.update(ctx, |comment_list, ctx| {
            comment_list.scroll_to_comment(*comment_id, ctx);
        });

        let CodeReviewViewState::Loaded(state) = &self.state() else {
            self.pending_jump_to_comment = Some(*comment_id);
            return;
        };

        match &comment.target {
            AttachedReviewCommentTarget::Line {
                absolute_file_path, ..
            }
            | AttachedReviewCommentTarget::File { absolute_file_path } => {
                let Some((editor_index, _file_state)) = Self::editor_for_comment(&comment, state)
                else {
                    log::warn!("Couldn't find editor for file: {absolute_file_path:?}");
                    return;
                };

                if let AttachedReviewCommentTarget::Line { line, .. } = &comment.target {
                    self.scroll_to_line(editor_index, line, 0.0, ctx);
                } else {
                    self.viewported_list_state
                        .scroll_to_with_offset(editor_index, Pixels::new(0.0));
                }
            }
            AttachedReviewCommentTarget::General => {
                // Review-level comments only need to be scrolled into view in the comment list.
            }
        }
    }

    pub(super) fn editor_for_comment<'a>(
        comment: &AttachedReviewComment,
        state: &'a LoadedState,
    ) -> Option<(usize, &'a FileState)> {
        let file_path = match &comment.target {
            AttachedReviewCommentTarget::Line {
                absolute_file_path, ..
            }
            | AttachedReviewCommentTarget::File { absolute_file_path } => absolute_file_path,
            AttachedReviewCommentTarget::General => return None,
        };

        state
            .file_states
            .values()
            .enumerate()
            .find(|(_, file_state)| {
                let editor_filepath = &file_state.file_diff.file_path;
                // Editor file paths are relative, while comment filepaths are absolute.
                file_path.ends_with(editor_filepath)
            })
    }

    pub(super) fn get_existing_diffset_comment(
        &self,
        app: &AppContext,
    ) -> Option<AttachedReviewComment> {
        self.active_comment_model
            .as_ref()
            .and_then(|model| model.read(app, |batch, _| batch.diffset_comment().cloned()))
    }

    /// Updates or adds a review comment.
    pub(super) fn update_review_comment(
        &mut self,
        comment: AttachedReviewComment,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(model) = self.active_comment_model.clone() else {
            return;
        };

        let is_existing = model.read(ctx, |batch, _| {
            batch.get_review_comment_by_id(comment.id).is_some()
        });

        model.update(ctx, move |batch, ctx| {
            batch.upsert_comment(comment.clone(), ctx);
        });

        // Telemetry: record whether this was a new comment or an edit.
        if is_existing {
            send_telemetry_from_ctx!(CodeReviewTelemetryEvent::CommentEdited, ctx);
        } else {
            send_telemetry_from_ctx!(CodeReviewTelemetryEvent::CommentAdded, ctx);
        }
    }

    /// Clears all review comments.
    pub(super) fn clear_review_comments(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some(model) = self.active_comment_model.clone() {
            model.update(ctx, |batch, ctx| {
                batch.clear_all(ctx);
            });
        }
    }

    pub(super) fn delete_comment_by_id(&mut self, id: CommentId, ctx: &mut ViewContext<Self>) {
        if let Some(model) = self.active_comment_model.clone() {
            let is_imported = model
                .read(ctx, |batch, _| {
                    batch
                        .get_review_comment_by_id(id)
                        .map(|c| c.origin.is_imported_from_github())
                })
                .unwrap_or(false);

            model.update(ctx, |batch, ctx| {
                batch.delete_comment(id, ctx);
            });

            send_telemetry_from_ctx!(
                CodeReviewTelemetryEvent::CommentDeleted { is_imported },
                ctx
            );
        }
    }

    pub(super) fn get_comment_by_id(
        &self,
        id: CommentId,
        app: &AppContext,
    ) -> Option<AttachedReviewComment> {
        self.active_comment_model.as_ref().and_then(|model| {
            model.read(app, |batch, _| batch.get_review_comment_by_id(id).cloned())
        })
    }

    pub(super) fn comment_line_numbers_for_file(
        &self,
        file_path: &Path,
        app: &AppContext,
    ) -> Vec<LineCount> {
        self.active_comment_model
            .as_ref()
            .map(|model| {
                model.read(app, |batch, _| {
                    batch.comment_line_numbers_for_file(file_path).collect_vec()
                })
            })
            .unwrap_or_default()
    }

    /// Relocates comments by updating their line locations based on the current state of editors.
    ///
    /// This is a pure function that takes comments and returns updated comments without mutation.
    /// For each `Line` comment, it finds the matching editor via file path and computes the new
    /// target location. Comments without matching editors or without matching line content are
    /// marked as outdated.
    ///
    /// Returns a tuple of (all_comments_with_updated_targets, fallback_count).
    pub(super) fn relocate_comments(
        comments: impl IntoIterator<Item = AttachedReviewComment>,
        state: &LoadedState,
        repo_path: &Path,
        ctx: &mut ViewContext<Self>,
    ) -> RelocateCommentsResult {
        let mut fallback_count = 0;
        let editor_file_paths = state.editor_absolute_file_paths(repo_path);

        let relocated_comments = comments
            .into_iter()
            .map(|mut comment| {
                if comment.target.absolute_file_path().is_none() {
                    // General comments pass through unchanged.
                    return comment;
                };

                let matching_editor = match &comment.target {
                    AttachedReviewCommentTarget::Line {
                        absolute_file_path, ..
                    }
                    | AttachedReviewCommentTarget::File { absolute_file_path } => editor_file_paths
                        .iter()
                        .find(|(_, editor_path)| editor_path == absolute_file_path)
                        .map(|(editor, _)| editor),
                    AttachedReviewCommentTarget::General => None,
                };

                let Some(editor_view) = matching_editor else {
                    // If there's no matching editor, mark the comment as outdated.
                    // The comment retains its original content so it can still be displayed.
                    if FeatureFlag::PRCommentsSlashCommand.is_enabled() {
                        comment.outdated = true;
                    }
                    return comment;
                };

                let AttachedReviewCommentTarget::Line {
                    absolute_file_path,
                    line,
                    content,
                } = &comment.target
                else {
                    // File-level comments with matching editors pass through unchanged.
                    return comment;
                };

                let (new_location, new_content, used_fallback) =
                    editor_view.update(ctx, |local_editor, ctx| {
                        local_editor.editor().update(ctx, |editor, ctx| {
                            editor.model.update(ctx, |model, ctx| {
                                model.get_new_line_location(line, content.original_text(), ctx)
                            })
                        })
                    });

                if used_fallback {
                    fallback_count += 1;
                    if FeatureFlag::PRCommentsSlashCommand.is_enabled() {
                        comment.outdated = true;
                    }
                } else {
                    comment.outdated = false;
                    comment.target = AttachedReviewCommentTarget::Line {
                        absolute_file_path: absolute_file_path.to_path_buf(),
                        line: new_location,
                        content: new_content,
                    };
                }

                comment
            })
            .collect();

        RelocateCommentsResult {
            comments: relocated_comments,
            fallback_count,
        }
    }

    pub(super) fn reposition_comments_in_file(
        &mut self,
        diff_mode: &DiffMode,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(model) = &self.active_comment_model else {
            log::error!("Failed to relocate PR comments: CodeReviewView diff state not loaded",);
            return;
        };

        let Some(repo_path) = self.repo_path() else {
            log::error!("Failed to relocate PR comments: CodeReviewView has no repo path");
            return;
        };

        let CodeReviewViewState::Loaded(state) = self.state() else {
            log::warn!("Failed to relocate PR comments: CodeReviewView diff state not loaded");
            return;
        };

        let mut comments = model.update(ctx, |batch, _| batch.take_comments());
        let pending_imported = model.update(ctx, |batch, _| {
            batch.take_pending_imported_comments_for_branch(diff_mode)
        });

        let newly_imported = attach_pending_imported_comments(pending_imported, repo_path);
        let newly_imported_ids: HashSet<CommentId> = newly_imported.iter().map(|c| c.id).collect();
        comments.extend(newly_imported);

        if comments.is_empty() {
            return;
        }

        let RelocateCommentsResult {
            comments: relocated_comments,
            fallback_count,
        } = Self::relocate_comments(comments, state, repo_path, ctx);

        if fallback_count > 0 {
            send_telemetry_from_ctx!(
                CodeReviewTelemetryEvent::CommentRelocationFailed { fallback_count },
                ctx
            );
        }

        if !newly_imported_ids.is_empty() {
            let (active_count, outdated_count) = relocated_comments
                .iter()
                .filter(|c| newly_imported_ids.contains(&c.id))
                .fold((0usize, 0usize), |(active, outdated), c| {
                    if c.outdated {
                        (active, outdated + 1)
                    } else {
                        (active + 1, outdated)
                    }
                });
            send_telemetry_from_ctx!(
                CodeReviewTelemetryEvent::CommentsAttached {
                    active_count,
                    outdated_count,
                },
                ctx
            );
        }

        model.update(ctx, |batch, ctx| {
            batch.upsert_comments(relocated_comments, ctx);
        });

        ctx.notify();
    }

    /// Opens the comment list tray to display comments.
    pub(crate) fn expand_comment_list(&mut self, ctx: &mut ViewContext<Self>) {
        self.comment_list_view.update(ctx, |comment_list, ctx| {
            comment_list.expand(ctx);
        });
    }

    /// Opens the comment list tray and scrolls to the given comment.
    pub(crate) fn expand_comment_list_and_scroll_to_comment(
        &mut self,
        comment_id: CommentId,
        ctx: &mut ViewContext<Self>,
    ) {
        self.comment_list_view.update(ctx, |comment_list, ctx| {
            comment_list.expand(ctx);
            comment_list.scroll_to_comment(comment_id, ctx);
        });
    }

    /// Configures the code review view to display and scroll to a specific imported comment.
    /// Sets the diff base, expands the comment list, and queues a jump to the comment location.
    pub(crate) fn navigate_to_imported_comment(
        &mut self,
        comment_id: CommentId,
        diff_mode: DiffMode,
        ctx: &mut ViewContext<Self>,
    ) {
        self.set_diff_base(diff_mode, ctx);
        self.expand_comment_list_and_scroll_to_comment(comment_id, ctx);
        self.pending_jump_to_comment = Some(comment_id);
    }
}
