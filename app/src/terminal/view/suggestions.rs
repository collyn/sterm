//! Command corrections and alias expansion.

use super::*;

impl TerminalView {
    pub(super) fn insert_most_recent_command_correction(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some(most_recent_command_correction) = self.most_recent_command_correction.as_ref() {
            self.input.update(ctx, |input, ctx| {
                input.replace_buffer_content(most_recent_command_correction.command.as_str(), ctx);
                ctx.notify()
            });

            send_telemetry_from_ctx!(
                TelemetryEvent::CommandCorrection {
                    event: CommandCorrectionEvent::Accepted {
                        via: CommandCorrectionAcceptedType::Keybinding,
                        rule: most_recent_command_correction.rule_applied.to_str(),
                    }
                },
                ctx
            );
        }
    }

    pub(super) fn insert_command_correction(
        &mut self,
        correction: &Correction,
        ctx: &mut ViewContext<Self>,
    ) {
        self.input.update(ctx, |input, ctx| {
            input.replace_buffer_content(correction.command.as_str(), ctx);
            ctx.notify()
        });

        send_telemetry_from_ctx!(
            TelemetryEvent::CommandCorrection {
                event: CommandCorrectionEvent::Accepted {
                    via: CommandCorrectionAcceptedType::Banner,
                    rule: correction.rule_applied.to_str(),
                }
            },
            ctx
        );
    }

    pub(super) async fn fetch_command_corrections(
        block: UserBlockCompleted,
        session: Option<Arc<Session>>,
        history_commands: Vec<HistoryEntry>,
    ) -> Vec<Correction> {
        // Create the command
        let (input, output, exit_code, working_dir) = (
            block.command.as_str(),
            block.output_truncated.as_str(),
            block.serialized_block.exit_code,
            block.serialized_block.pwd.as_ref(),
        );

        let mut command = Command::new(input, output, exit_code.into());
        if let Some(working_dir) = working_dir {
            command = command.set_working_dir(working_dir);
        }

        // Create the session metadata
        // TODO: we need to figure out how to avoid re-creating this
        // for every single invocation of correct_command.
        let mut session_metadata = SessionMetadata::new();

        session_metadata.set_history(history_commands.iter().filter_map(|s| {
            Some(HistoryItem::new(
                s.command.as_str(),
                s.exit_code?,
                s.pwd.as_ref()?.as_str(),
            ))
        }));

        let mut git_branches = None;
        if let Some(session) = &session {
            session_metadata.set_session_type(session.session_type().clone().into());
            let shell = session.shell();
            session_metadata.set_shell(shell.shell_type().into(), shell.version().as_deref());
            session_metadata.set_aliases(session.alias_names());
            session_metadata.set_executables(session.executable_names());
            session_metadata.set_functions(session.function_names());
            session_metadata.set_builtins(session.builtin_names());
            session_metadata.set_platform_type(session.host_info().platform_type());
            if let Some(working_dir) = working_dir {
                git_branches = Some(
                    session
                        .git_branches_for_command_corrections(working_dir)
                        .await,
                );
            }
        }
        session_metadata.set_git_branches(git_branches.iter().flatten().map(|s| s.as_str()));

        // https://github.com/warpdotdev/command-corrections/blob/df7848d4fb3da7883623e959889a296a07d88053/src/rules/cd/mod.rs#L31-L36
        // We don't currently support dynamic rules over SSH, so we should not attempt to correct commands if
        // inside ssh session.
        let is_ssh_command = SshWarpifyCommand::matches(input).is_some();
        if is_ssh_command {
            return vec![];
        }
        if FeatureFlag::CommandCorrectionsHistoryRule.is_enabled() {
            correct_command(command, &session_metadata, std::iter::empty())
        } else {
            correct_command(
                command,
                &session_metadata,
                DEFAULT_IGNORED_RULES_FOR_COMMAND_CORRECTIONS.into_iter(),
            )
        }
    }

    /// If a command correction exists, generate the command correction banner.
    pub(super) fn after_command_correction_generation(
        &mut self,
        corrections: Vec<Correction>,
        ctx: &mut ViewContext<TerminalView>,
    ) {
        if let Some(correction) = corrections.into_iter().next() {
            let rule = correction.rule_applied;

            // Set the autosuggestion only if the input is still empty
            self.input.update(ctx, |input, ctx| {
                if input.buffer_text(ctx).is_empty() {
                    input.set_autosuggestion(
                        correction.command.as_str(),
                        AutosuggestionType::Command {
                            was_intelligent_autosuggestion: false,
                        },
                        ctx,
                    );
                }
            });

            let a11y_content = AccessibilityContent::new(
                format!("Suggested corrected command: {}", correction.command),
                "Press right arrow to insert or keep editing to ignore",
                WarpA11yRole::HelpRole,
            );
            ctx.emit_a11y_content(a11y_content);

            self.most_recent_command_correction = Some(correction);

            ctx.notify();

            send_telemetry_from_ctx!(
                TelemetryEvent::CommandCorrection {
                    event: CommandCorrectionEvent::Proposed {
                        rule: rule.to_str()
                    }
                },
                ctx
            );
        }
    }

    /// Generates command corrections, if applicable.
    pub(super) fn maybe_generate_command_suggestions(
        &mut self,
        block_completed: &UserBlockCompleted,
        ctx: &mut ViewContext<TerminalView>,
    ) {
        let block_completed = block_completed.to_owned();

        if *InputSettings::as_ref(ctx).command_corrections.value() {
            let session_id = self.active_block_session_id();

            let session = session_id.and_then(|id| self.sessions.as_ref(ctx).get(id));
            let history_entries = session_id
                .and_then(|id| History::as_ref(ctx).commands(id))
                .into_iter()
                .flatten()
                .cloned()
                .collect();

            let _ = ctx.spawn(
                Self::fetch_command_corrections(block_completed.clone(), session, history_entries),
                Self::after_command_correction_generation,
            );
        }
    }

    pub(super) fn can_suggest_alias_expansion(
        &mut self,
        ctx: &mut ViewContext<TerminalView>,
    ) -> bool {
        let has_user_seen_banner: bool = ctx
            .private_user_preferences()
            .read_value(ALIAS_EXPANSION_BANNER_SEEN_KEY)
            .unwrap_or_default()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or(false);
        let alias_expansion_settings = AliasExpansionSettings::as_ref(ctx);
        let supported_on_current_platform = alias_expansion_settings
            .alias_expansion_enabled
            .is_supported_on_current_platform();
        let is_fish_shell = self
            .active_block_session_id()
            .and_then(|id| self.sessions.as_ref(ctx).get(id))
            .is_some_and(|s| s.shell().shell_type() == ShellType::Fish);

        supported_on_current_platform
            && !*alias_expansion_settings.alias_expansion_enabled
            && !has_user_seen_banner
            // We don't suggest alias expansions for fish since we already expand
            // abbreviations by default.
            && !is_fish_shell
    }

    pub(super) fn maybe_suggest_alias_expansion(
        &mut self,
        block_completed: &UserBlockCompleted,
        ctx: &mut ViewContext<TerminalView>,
    ) {
        if let Some(session) = self
            .active_block_session_id()
            .and_then(|id| self.sessions.as_ref(ctx).get(id))
        {
            let command = block_completed.command.clone();
            ctx.spawn(
                async move { check_for_alias_async(&command, session).await },
                move |view, aliased_command, ctx| {
                    view.suggest_alias_expansion(aliased_command, ctx);
                },
            );
        }
    }

    pub(super) fn suggest_alias_expansion(
        &mut self,
        aliased_command: Option<AliasedCommand>,
        ctx: &mut ViewContext<TerminalView>,
    ) {
        if let Some(aliased_command) = aliased_command {
            let _ = ctx
                .private_user_preferences()
                .write_value(ALIAS_EXPANSION_BANNER_SEEN_KEY, "true".to_owned());
            self.insert_alias_expansion_banner(aliased_command, ctx);
        }
    }
}
