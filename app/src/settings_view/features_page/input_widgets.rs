//! Command input settings.

use super::*;

#[derive(Default)]
pub(super) struct ExtraMetaKeysWidget {
    pub(super) left_switch_state: SwitchStateHandle,
    pub(super) right_switch_state: SwitchStateHandle,
}

impl SettingsWidget for ExtraMetaKeysWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "extra meta key alt option"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        let key_settings = KeysSettings::as_ref(app);
        let mut tooltip_states = view
            .button_mouse_states
            .local_only_icon_tooltip_states
            .borrow_mut();
        Flex::column()
            .with_child(render_body_item::<FeaturesPageAction>(
                extra_meta_keys_left_text(),
                None,
                LocalOnlyIconState::for_setting(
                    crate::terminal::keys_settings::ExtraMetaKeys::storage_key(),
                    crate::terminal::keys_settings::ExtraMetaKeys::sync_to_cloud(),
                    &mut tooltip_states,
                    app,
                ),
                ToggleState::Enabled,
                appearance,
                ui_builder
                    .switch(self.left_switch_state.clone())
                    .check(key_settings.extra_meta_keys.left_alt)
                    .build()
                    .on_click(move |ctx, _, _| {
                        ctx.dispatch_typed_action(FeaturesPageAction::ToggleLeftMetaKey);
                    })
                    .finish(),
                None,
            ))
            .with_child(render_body_item::<FeaturesPageAction>(
                extra_meta_keys_right_text(),
                None,
                LocalOnlyIconState::for_setting(
                    crate::terminal::keys_settings::ExtraMetaKeys::storage_key(),
                    crate::terminal::keys_settings::ExtraMetaKeys::sync_to_cloud(),
                    &mut tooltip_states,
                    app,
                ),
                ToggleState::Enabled,
                appearance,
                ui_builder
                    .switch(self.right_switch_state.clone())
                    .check(key_settings.extra_meta_keys.right_alt)
                    .build()
                    .on_click(move |ctx, _, _| {
                        ctx.dispatch_typed_action(FeaturesPageAction::ToggleRightMetaKey);
                    })
                    .finish(),
                None,
            ))
            .finish()
    }
}

#[derive(Default)]
pub(super) struct AutocompleteSymbolsWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for AutocompleteSymbolsWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "autocomplete autoclose symbol bracket quote parentheses braces"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-autocomplete-symbols"),
            None,
            LocalOnlyIconState::for_setting(
                AutocompleteSymbols::storage_key(),
                AutocompleteSymbols::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            ui_builder
                .switch(self.switch_state.clone())
                .check(*AppEditorSettings::as_ref(app).autocomplete_symbols)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleAutocompleteSymbols);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct ErrorUnderliningWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for ErrorUnderliningWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "error underline editor"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-error-underlining"),
            None,
            LocalOnlyIconState::for_setting(
                ErrorUnderliningEnabled::storage_key(),
                ErrorUnderliningEnabled::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            ui_builder
                .switch(self.switch_state.clone())
                .check(*InputSettings::as_ref(app).error_underlining.value())
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleErrorUnderlining);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct SyntaxHighlightingWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for SyntaxHighlightingWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "syntax highlighting editor"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-syntax-highlighting"),
            None,
            LocalOnlyIconState::for_setting(
                SyntaxHighlighting::storage_key(),
                SyntaxHighlighting::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            ui_builder
                .switch(self.switch_state.clone())
                .check(*InputSettings::as_ref(app).syntax_highlighting.value())
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleSyntaxHighlighting);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct CompletionsMenuWhileTypingWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for CompletionsMenuWhileTypingWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "completions menu type typing"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-completions-while-typing"),
            None,
            LocalOnlyIconState::for_setting(
                CompletionsOpenWhileTyping::storage_key(),
                CompletionsOpenWhileTyping::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            ui_builder
                .switch(self.switch_state.clone())
                .check(
                    *InputSettings::as_ref(app)
                        .completions_open_while_typing
                        .value(),
                )
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleCompletionsOpenWhileTyping);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct CommandCorrectionsWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for CommandCorrectionsWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "suggest command corrections"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-command-corrections"),
            None,
            LocalOnlyIconState::for_setting(
                CommandCorrections::storage_key(),
                CommandCorrections::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            ui_builder
                .switch(self.switch_state.clone())
                .check(*InputSettings::as_ref(app).command_corrections.value())
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleCommandCorrections);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct AliasExpansionWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for AliasExpansionWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "expand alias expansion"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let alias_expansion_settings = AliasExpansionSettings::as_ref(app);
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-expand-aliases"),
            None,
            LocalOnlyIconState::for_setting(
                AliasExpansionEnabled::storage_key(),
                AliasExpansionEnabled::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            ui_builder
                .switch(self.switch_state.clone())
                .check(*alias_expansion_settings.alias_expansion_enabled)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleAliasExpansion);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct AtContextMenuInTerminalModeWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for AtContextMenuInTerminalModeWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "@ at sign context menu terminal mode AI assistant"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-at-context-menu"),
            None,
            LocalOnlyIconState::for_setting(
                AtContextMenuInTerminalMode::storage_key(),
                AtContextMenuInTerminalMode::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            ui_builder
                .switch(self.switch_state.clone())
                .check(
                    *InputSettings::as_ref(app)
                        .at_context_menu_in_terminal_mode
                        .value(),
                )
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(
                        FeaturesPageAction::ToggleAtContextMenuInTerminalMode,
                    );
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct SlashCommandsInTerminalModeWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for SlashCommandsInTerminalModeWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "slash commands terminal mode input menu"
    }

    fn should_render(&self, app: &AppContext) -> bool {
        AISettings::as_ref(app).is_any_ai_enabled(app)
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-slash-commands-in-terminal"),
            None,
            LocalOnlyIconState::for_setting(
                EnableSlashCommandsInTerminal::storage_key(),
                EnableSlashCommandsInTerminal::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            ui_builder
                .switch(self.switch_state.clone())
                .check(
                    *InputSettings::as_ref(app)
                        .enable_slash_commands_in_terminal
                        .value(),
                )
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(
                        FeaturesPageAction::ToggleSlashCommandsInTerminalMode,
                    );
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct AutosuggestionKeybindingHintWidget {
    pub(super) enabled_switch_state: SwitchStateHandle,
}

impl SettingsWidget for AutosuggestionKeybindingHintWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "autosuggestion keybinding hint"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        let mut column = Flex::column();

        let app_editor_settings = AppEditorSettings::as_ref(app);
        let autosuggestion_keybinding_hint =
            *app_editor_settings.autosuggestion_keybinding_hint.value();
        column.add_child(render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-show-autosuggestion-hint"),
            None,
            LocalOnlyIconState::for_setting(
                AutosuggestionKeybindingHint::storage_key(),
                AutosuggestionKeybindingHint::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            ui_builder
                .switch(self.enabled_switch_state.clone())
                .check(autosuggestion_keybinding_hint)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(
                        FeaturesPageAction::ToggleAutosuggestionKeybindingHint,
                    );
                })
                .finish(),
            None,
        ));

        column.finish()
    }
}

#[derive(Default)]
pub(super) struct AutosuggestionIgnoreButtonWidget {
    pub(super) enabled_switch_state: SwitchStateHandle,
}

impl SettingsWidget for AutosuggestionIgnoreButtonWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "autosuggestion ignore button hide"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        let mut column = Flex::column();

        let app_editor_settings = AppEditorSettings::as_ref(app);
        let show_autosuggestion_ignore_button = *app_editor_settings
            .show_autosuggestion_ignore_button
            .value();
        column.add_child(render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-show-autosuggestion-ignore"),
            None,
            LocalOnlyIconState::for_setting(
                ShowAutosuggestionIgnoreButton::storage_key(),
                ShowAutosuggestionIgnoreButton::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            ui_builder
                .switch(self.enabled_switch_state.clone())
                .check(show_autosuggestion_ignore_button)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(
                        FeaturesPageAction::ToggleShowAutosuggestionIgnoreButton,
                    );
                })
                .finish(),
            None,
        ));

        column.finish()
    }
}

#[derive(Default)]
pub(super) struct TabKeyBehaviorWidget {}

impl TabKeyBehaviorWidget {
    pub(super) fn render_tab_behavior_setting_secondary_row(
        &self,
        view: &FeaturesPageView,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let input_settings = InputSettings::as_ref(app);
        let other_keybinding_info = match *view.tab_behavior {
            TabBehavior::Completions if view.autosuggestions_keystroke.is_empty() => {
                // If the "Accept autosuggestions" keybinding is unbound, the
                // user can always still accept with right arrow.
                Some(crate::t!(
                    "settings-features-tab-behavior-right-arrow-accepts"
                ))
            }
            TabBehavior::Completions => Some(crate::t!(
                "settings-features-tab-behavior-key-accepts",
                keybinding = view.autosuggestions_keystroke.as_str()
            )),
            TabBehavior::Autosuggestions
                if *input_settings.completions_open_while_typing.value() =>
            {
                if view.completions_keystroke.is_empty() {
                    Some(crate::t!(
                        "settings-features-completions-open-while-typing-sentence"
                    ))
                } else {
                    Some(crate::t!(
                        "settings-features-completions-open-while-typing-or-key",
                        keybinding = view.completions_keystroke.as_str()
                    ))
                }
            }
            TabBehavior::Autosuggestions if view.completions_keystroke.is_empty() => {
                Some(crate::t!("settings-features-open-completions-unbound"))
            }
            TabBehavior::Autosuggestions => Some(crate::t!(
                "settings-features-tab-behavior-key-opens-completions",
                keybinding = view.completions_keystroke.as_str()
            )),
            TabBehavior::UserDefined => None,
        };
        let other_keybinding_name = match *view.tab_behavior {
            TabBehavior::Completions => {
                Some(crate::t!("settings-features-tab-behavior-autosuggestions"))
            }
            TabBehavior::Autosuggestions => {
                Some(crate::t!("settings-features-tab-behavior-completions"))
            }
            TabBehavior::UserDefined => None,
        };

        if let (Some(other_keybinding_info), Some(other_keybinding_name)) =
            (other_keybinding_info, other_keybinding_name)
        {
            Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_child(Shrinkable::new(1.0, Empty::new().finish()).finish())
                .with_child(
                    appearance
                        .ui_builder()
                        .span(other_keybinding_info)
                        .with_style(UiComponentStyles {
                            font_color: Some(appearance.theme().nonactive_ui_text_color().into()),
                            ..Default::default()
                        })
                        .build()
                        .finish(),
                )
                .with_child(
                    Container::new(
                        view.render_change_keybinding_button(&other_keybinding_name, appearance),
                    )
                    .with_margin_left(4.)
                    .finish(),
                )
                .finish()
        } else {
            Empty::new().finish()
        }
    }
}

impl SettingsWidget for TabKeyBehaviorWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "completions autosuggestions tab keybinding arrow accept"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let tab_key_span = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Start)
            .with_child(
                appearance
                    .ui_builder()
                    .span(crate::t!("settings-features-tab-key-behavior"))
                    .with_style(UiComponentStyles {
                        font_size: Some(appearance.ui_font_body_large()),
                        ..Default::default()
                    })
                    .build()
                    .finish(),
            );

        let main_row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                Shrinkable::new(1.0, Align::new(tab_key_span.finish()).left().finish()).finish(),
            )
            .with_child(ChildView::new(&view.tab_behavior_dropdown).finish())
            .finish();

        Container::new(
            Flex::column()
                .with_child(main_row)
                .with_child(self.render_tab_behavior_setting_secondary_row(view, appearance, app))
                .finish(),
        )
        .with_margin_bottom(10.)
        .finish()
    }
}

#[derive(Default)]
pub(super) struct WorkflowsInCommandSearch {
    pub(super) additional_info_link: MouseStateHandle,
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for WorkflowsInCommandSearch {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "global workflows command search"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        let workflow_settings = CommandSearchSettings::as_ref(app);
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-show-global-workflows-in-command-search"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_link.clone(),
                on_click_action: Some(FeaturesPageAction::OpenUrl("".into())),
                secondary_text: None,
                tooltip_override_text: None,
            }),
            LocalOnlyIconState::for_setting(
                ShowGlobalWorkflowsInUniversalSearch::storage_key(),
                ShowGlobalWorkflowsInUniversalSearch::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            ui_builder
                .switch(self.switch_state.clone())
                .check(*workflow_settings.show_global_workflows_in_universal_search)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(
                        FeaturesPageAction::ToggleGlobalWorkflowsInUniversalSearch,
                    )
                })
                .finish(),
            None,
        )
    }
}
