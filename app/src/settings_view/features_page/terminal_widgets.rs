//! Terminal behavior settings.

use super::*;

#[derive(Default)]
pub(super) struct SnackbarHeaderWidget {
    pub(super) switch_state: SwitchStateHandle,
    pub(super) additional_info_link: MouseStateHandle,
}

impl SettingsWidget for SnackbarHeaderWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "sticky command block header snackbar"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-show-sticky-command-header"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_link.clone(),
                on_click_action: Some(FeaturesPageAction::OpenUrl("".into())),
                secondary_text: None,
                tooltip_override_text: None,
            }),
            LocalOnlyIconState::for_setting(
                SnackbarEnabled::storage_key(),
                SnackbarEnabled::sync_to_cloud(),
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
                .check(*BlockListSettings::as_ref(app).snackbar_enabled)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleSnackbar)
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct LinkTooltipWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for LinkTooltipWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "link tooltip click open"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-show-link-tooltip"),
            None,
            LocalOnlyIconState::for_setting(
                LinkTooltip::storage_key(),
                LinkTooltip::sync_to_cloud(),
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
                .check(*GeneralSettings::as_ref(app).link_tooltip)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleLinkTooltip);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct MouseScrollMultiplierWidget {
    pub(super) additional_info_link: MouseStateHandle,
}

impl SettingsWidget for MouseScrollMultiplierWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "mouse scroll wheel multiplier lines"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let border_color = match view.valid_mouse_scroll_multiplier {
            false => Some(themes::theme::Fill::error().into()),
            true => None,
        };
        let input_field = appearance
            .ui_builder()
            .text_input(view.mouse_scroll_input_editor.clone())
            .with_style(UiComponentStyles {
                width: Some(MOUSE_SCROLL_EDITOR_WIDTH),
                padding: Some(Coords {
                    top: 4.,
                    bottom: 4.,
                    left: 6.,
                    right: 6.,
                }),
                background: Some(appearance.theme().surface_2().into()),
                border_color,
                ..Default::default()
            })
            .build()
            .finish();
        let input_column = Flex::column()
            .with_children([
                input_field,
                if view.valid_mouse_scroll_multiplier {
                    Empty::new().finish()
                } else {
                    appearance
                        .ui_builder()
                        .wrappable_text(crate::t!("settings-features-allowed-values-1-20"), true)
                        .with_style(UiComponentStyles {
                            font_color: Some(themes::theme::Fill::error().into_solid()),
                            ..Default::default()
                        })
                        .build()
                        .finish()
                },
            ])
            .with_cross_axis_alignment(CrossAxisAlignment::End)
            .finish();

        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-mouse-scroll-multiplier"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_link.clone(),
                on_click_action: None,
                secondary_text: None,
                tooltip_override_text: Some(crate::t!("settings-features-supports-floating-1-20")),
            }),
            LocalOnlyIconState::for_setting(
                MouseScrollMultiplier::storage_key(),
                MouseScrollMultiplier::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            input_column,
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct BlockLimitWidget {}

impl SettingsWidget for BlockLimitWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "max block size lines maximum limit memory"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let border_color: Option<Fill> = match view.valid_max_block_size {
            false => Some(themes::theme::Fill::error().into()),
            true => Default::default(),
        };
        let input_field = appearance
            .ui_builder()
            .text_input(view.max_block_size_input_editor.clone())
            .with_style(UiComponentStyles {
                width: Some(MAX_BLOCK_SIZE_INPUT_BOX_WIDTH),
                padding: Some(Coords {
                    top: 4.,
                    bottom: 4.,
                    left: 6.,
                    right: 6.,
                }),
                background: Some(appearance.theme().surface_2().into()),
                border_color,
                ..Default::default()
            })
            .build()
            .finish();

        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-max-rows-per-block"),
            None,
            LocalOnlyIconState::for_setting(
                MaximumGridSize::storage_key(),
                MaximumGridSize::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            input_field,
            Some(block_maximum_rows_description()),
        )
    }
}

#[derive(Default)]
pub(super) struct MiddleClickPasteWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for MiddleClickPasteWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "middle click paste clipboard"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        let selection_settings = SelectionSettings::as_ref(app);
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-middle-click-paste"),
            None,
            LocalOnlyIconState::for_setting(
                MiddleClickPasteEnabled::storage_key(),
                MiddleClickPasteEnabled::sync_to_cloud(),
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
                .check(*selection_settings.middle_click_paste_enabled)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleMiddleClickPaste);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct ShowTerminalInputMessageLineWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for ShowTerminalInputMessageLineWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "terminal input message line bar agent"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-show-input-message-bar"),
            None,
            LocalOnlyIconState::for_setting(
                ShowTerminalInputMessageBar::storage_key(),
                ShowTerminalInputMessageBar::sync_to_cloud(),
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
                .check(InputSettings::as_ref(app).is_terminal_input_message_bar_enabled())
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(
                        FeaturesPageAction::ToggleShowTerminalInputMessageLine,
                    );
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct MouseReportingWidget {
    pub(super) additional_info_link: MouseStateHandle,
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for MouseReportingWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "mouse reporting"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let reporting_settings = AltScreenReporting::as_ref(app);
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-enable-mouse-reporting"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_link.clone(),
                on_click_action: Some(FeaturesPageAction::OpenUrl("".into())),
                secondary_text: None,
                tooltip_override_text: None,
            }),
            LocalOnlyIconState::for_setting(
                MouseReportingEnabled::storage_key(),
                MouseReportingEnabled::sync_to_cloud(),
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
                .check(*reporting_settings.mouse_reporting_enabled.value())
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleMouseReporting)
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct ScrollReportingWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for ScrollReportingWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "scroll reporting"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let reporting_settings = AltScreenReporting::as_ref(app);
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-enable-scroll-reporting"),
            None,
            LocalOnlyIconState::for_setting(
                ScrollReportingEnabled::storage_key(),
                ScrollReportingEnabled::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            if *reporting_settings.mouse_reporting_enabled.value() {
                ToggleState::Enabled
            } else {
                ToggleState::Disabled
            },
            appearance,
            {
                let switch = ui_builder
                    .switch(self.switch_state.clone())
                    .check(*reporting_settings.scroll_reporting_enabled.value());
                if *reporting_settings.mouse_reporting_enabled.value() {
                    switch
                        .build()
                        .on_click(move |ctx, _, _| {
                            ctx.dispatch_typed_action(FeaturesPageAction::ToggleScrollReporting)
                        })
                        .finish()
                } else {
                    switch.disable().build().finish()
                }
            },
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct FocusReportingWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for FocusReportingWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "focus reporting"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let reporting_settings = AltScreenReporting::as_ref(app);
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-enable-focus-reporting"),
            None,
            LocalOnlyIconState::for_setting(
                FocusReportingEnabled::storage_key(),
                FocusReportingEnabled::sync_to_cloud(),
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
                .check(*reporting_settings.focus_reporting_enabled.value())
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleFocusReporting)
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct AudibleBellWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for AudibleBellWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "audible bell"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        let terminal_settings = TerminalSettings::as_ref(app);
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-use-audible-bell"),
            None,
            LocalOnlyIconState::for_setting(
                UseAudibleBell::storage_key(),
                UseAudibleBell::sync_to_cloud(),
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
                .check(*terminal_settings.use_audible_bell)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleUseAudibleBell)
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct SmartSelectWidget {
    pub(super) additional_info_link: MouseStateHandle,
    pub(super) switch_state: SwitchStateHandle,
    pub(super) word_char_allowlist_reset_state: MouseStateHandle,
}

impl SmartSelectWidget {
    pub(super) fn render_word_char_config(
        &self,
        view: &FeaturesPageView,
        appearance: &Appearance,
        non_default: bool,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        Flex::column()
            .with_child(
                ui_builder
                    .label(crate::t!("settings-features-word-characters-label"))
                    .with_style(UiComponentStyles {
                        margin: Some(Coords {
                            top: 10.0,
                            bottom: 5.0,
                            ..Default::default()
                        }),
                        ..Default::default()
                    })
                    .build()
                    .finish(),
            )
            .with_child(
                Dismiss::new(
                    ui_builder
                        .text_input(view.word_boundary_editor.clone())
                        .with_style(UiComponentStyles {
                            width: Some(240.0),
                            ..Default::default()
                        })
                        .build()
                        .finish(),
                )
                .on_dismiss(|ctx, _app| {
                    ctx.dispatch_typed_action(FeaturesPageAction::SetWordCharAllowlist)
                })
                .finish(),
            )
            .with_child(
                build_reset_button(
                    appearance,
                    self.word_char_allowlist_reset_state.clone(),
                    non_default,
                )
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ResetWordCharAllowlist);
                })
                .finish(),
            )
            .finish()
    }
}

impl SettingsWidget for SmartSelectWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "word smart select semantic separator"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        let selection = SemanticSelection::as_ref(app);
        let mut column = Flex::column();
        column.add_child(render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-double-click-smart-selection"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_link.clone(),
                on_click_action: Some(FeaturesPageAction::OpenUrl("".into())),
                secondary_text: None,
                tooltip_override_text: None,
            }),
            LocalOnlyIconState::for_setting(
                SmartSelectEnabled::storage_key(),
                SmartSelectEnabled::sync_to_cloud(),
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
                .check(selection.smart_select_enabled())
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleSmartSelection)
                })
                .finish(),
            None,
        ));

        if !selection.smart_select_enabled() {
            column.add_child(render_group(
                [self.render_word_char_config(
                    view,
                    appearance,
                    selection.word_char_allowlist_changed_from_default(),
                )],
                appearance,
            ));
        }

        column.finish()
    }
}

#[derive(Default)]
pub(super) struct CopyOnSelectWidget {
    pub(super) switch_state: SwitchStateHandle,
}

#[derive(Default)]
pub(super) struct ShowTerminalZeroStateBlockWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for ShowTerminalZeroStateBlockWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "zero state new conversation terminal block welcome output first"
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
        let terminal_settings = TerminalSettings::as_ref(app);
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-show-help-block-in-new-sessions"),
            None,
            LocalOnlyIconState::for_setting(
                ShowTerminalZeroStateBlock::storage_key(),
                ShowTerminalZeroStateBlock::sync_to_cloud(),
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
                .check(*terminal_settings.show_terminal_zero_state_block)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleShowTerminalZeroStateBlock)
                })
                .finish(),
            None,
        )
    }
}

impl SettingsWidget for CopyOnSelectWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "copy on select"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        let copy_on_select_enabled = SelectionSettings::as_ref(app).copy_on_select_enabled();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-copy-on-select"),
            None,
            LocalOnlyIconState::for_setting(
                CopyOnSelect::storage_key(),
                CopyOnSelect::sync_to_cloud(),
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
                .check(copy_on_select_enabled)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleCopyOnSelect);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct LinuxSelectionClipboardWidget {
    pub(super) additional_info_link: MouseStateHandle,
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for LinuxSelectionClipboardWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "linux selection clipboard middle click"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-linux-selection-clipboard"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_link.clone(),
                on_click_action: None,
                secondary_text: None,
                tooltip_override_text: Some(crate::t!(
                    "settings-features-linux-selection-clipboard-tooltip"
                )),
            }),
            LocalOnlyIconState::for_setting(
                LinuxSelectionClipboard::storage_key(),
                LinuxSelectionClipboard::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(SelectionSettings::as_ref(app).linux_selection_clipboard_enabled())
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleLinuxClipboardSelection);
                })
                .finish(),
            None,
        )
    }
}
