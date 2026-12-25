//! Font and text settings.

use super::*;

#[derive(Default)]
pub(super) struct AIFontWidget {
    pub(super) checkbox_state: MouseStateHandle,
}

impl SettingsWidget for AIFontWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "text agent ai font family font size monospace"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let font_settings = FontSettings::as_ref(app);
        let mut ai_font_row = Flex::row().with_cross_axis_alignment(CrossAxisAlignment::Center);
        let mut ai_font = Flex::column();
        ai_font.add_child(render_body_item_label::<AppearancePageAction>(
            crate::t!("settings-appearance-font-agent-label"),
            None,
            None,
            LocalOnlyIconState::for_setting(
                AIFontName::storage_key(),
                AIFontName::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
        ));
        ai_font.add_child(
            Container::new(ChildView::new(&view.ai_font_family_dropdown).finish())
                .with_margin_bottom(10.)
                .finish(),
        );

        ai_font_row
            .add_child(Shrinkable::new(1., Align::new(ai_font.finish()).left().finish()).finish());
        ai_font_row.add_child(
            appearance
                .ui_builder()
                .checkbox(self.checkbox_state.clone(), None)
                .check(*font_settings.match_ai_font_to_terminal_font)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(
                        AppearancePageAction::ToggleMatchAIToTerminalFontFamily,
                    )
                })
                .finish(),
        );
        ai_font_row.add_child(
            appearance
                .ui_builder()
                .span(crate::t!("settings-appearance-font-match-terminal"))
                .build()
                .with_margin_left(2.)
                .with_margin_right(16.)
                .finish(),
        );

        ai_font_row.finish()
    }
}

#[derive(Default)]
pub(super) struct UIFontWidget;

impl SettingsWidget for UIFontWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "text ui font family font size interface"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        _app: &AppContext,
    ) -> Box<dyn Element> {
        let mut ui_font_row = Flex::row();

        // UI Font Family Dropdown
        let mut ui_font = Flex::column();
        ui_font.add_child(render_body_item_label::<AppearancePageAction>(
            crate::t!("settings-appearance-font-ui-label"),
            None,
            None,
            LocalOnlyIconState::Hidden,
            ToggleState::Enabled,
            appearance,
        ));
        ui_font.add_child(
            Container::new(ChildView::new(&view.ui_font_family_dropdown).finish())
                .with_margin_bottom(10.)
                .finish(),
        );
        ui_font_row.add_child(Shrinkable::new(1., ui_font.finish()).finish());

        // UI Font Size Input
        let mut font_size = Flex::column();
        font_size.add_child(
            appearance
                .ui_builder()
                .label(crate::t!("settings-appearance-font-size-label"))
                .with_style(UiComponentStyles {
                    margin: Some(Coords {
                        left: 2.,
                        ..Default::default()
                    }),
                    font_size: Some(appearance.ui_font_size()),
                    ..Default::default()
                })
                .build()
                .finish(),
        );
        font_size.add_child(
            Container::new(
                Dismiss::new(
                    appearance
                        .ui_builder()
                        .text_input(view.ui_font_size_editor.clone())
                        .with_style(UiComponentStyles {
                            width: Some(appearance.ui_font_size() * 4.2),
                            padding: Some(Coords {
                                top: appearance.ui_font_size() * 7. / 12.,
                                bottom: appearance.ui_font_size() * 7. / 12.,
                                left: appearance.ui_font_size(),
                                right: appearance.ui_font_size(),
                            }),
                            margin: Some(Coords {
                                top: 2.,
                                left: 2.,
                                ..Default::default()
                            }),
                            background: Some(appearance.theme().surface_2().into()),
                            ..Default::default()
                        })
                        .build()
                        .finish(),
                )
                .on_dismiss(|ctx, _app| {
                    ctx.dispatch_typed_action(AppearancePageAction::SetUIFontSize)
                })
                .finish(),
            )
            .with_padding_top(4.)
            .finish(),
        );
        ui_font_row.add_child(
            Container::new(font_size.finish())
                .with_margin_left(12.)
                .finish(),
        );

        ui_font_row.finish()
    }
}

#[derive(Default)]
pub(super) struct TerminalFontWidget {
    pub(super) line_height_button_state: MouseStateHandle,
    pub(super) fonts_checkbox_state: MouseStateHandle,
}

impl TerminalFontWidget {
    pub(super) fn render_line_height_editor(
        &self,
        view: &AppearanceSettingsPageView,
        appearance: &Appearance,
        row: &mut Flex,
    ) {
        let mut line_height = Flex::column();
        line_height.add_child(
            appearance
                .ui_builder()
                .label(crate::t!("settings-appearance-font-line-height-label"))
                .with_style(UiComponentStyles {
                    margin: Some(Coords {
                        left: 12.,
                        ..Default::default()
                    }),
                    font_size: Some(appearance.ui_font_body()),
                    ..Default::default()
                })
                .build()
                .finish(),
        );
        line_height.add_child(
            Container::new(
                Dismiss::new(
                    appearance
                        .ui_builder()
                        .text_input(view.line_height_editor.clone())
                        .with_style(UiComponentStyles {
                            width: Some(LINE_HEIGHT_INPUT_BOX_WIDTH),
                            padding: Some(Coords {
                                top: appearance.ui_font_size() * 7. / 12.,
                                bottom: appearance.ui_font_size() * 7. / 12.,
                                left: appearance.ui_font_size(),
                                right: appearance.ui_font_size(),
                            }),
                            margin: Some(Coords {
                                top: 2.,
                                left: 12.,
                                ..Default::default()
                            }),
                            background: Some(appearance.theme().surface_2().into()),
                            ..Default::default()
                        })
                        .build()
                        .finish(),
                )
                .on_dismiss(|ctx, _app| {
                    ctx.dispatch_typed_action(AppearancePageAction::SetLineHeight)
                })
                .finish(),
            )
            .with_padding_top(4.)
            .finish(),
        );
        line_height.add_child({
            let button = appearance
                .ui_builder()
                .reset_button(
                    ButtonVariant::Text,
                    self.line_height_button_state.clone(),
                    appearance.line_height_ratio() != DEFAULT_UI_LINE_HEIGHT_RATIO,
                    appearance
                        .theme()
                        .disabled_text_color(appearance.theme().surface_2())
                        .into(),
                )
                .with_style(UiComponentStyles {
                    padding: Some(Coords::default().bottom(HEADER_PADDING).top(4.)),
                    margin: Some(Coords {
                        top: 2.,
                        left: 8.,
                        ..Default::default()
                    }),
                    font_size: Some(appearance.ui_font_overline()),
                    ..Default::default()
                })
                .with_text_label(crate::t!("settings-appearance-font-reset-default"));

            button
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::LineHeightEditorResetRatio);
                })
                .finish()
        });
        row.add_child(line_height.finish());
    }
}

impl SettingsWidget for TerminalFontWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "text terminal font family font size line height monospace"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let mut terminal_font_row = Flex::row();

        // Terminal Font
        let mut terminal_font = Flex::column();
        terminal_font.add_child(render_body_item_label::<AppearancePageAction>(
            crate::t!("settings-appearance-font-terminal-label"),
            None,
            None,
            LocalOnlyIconState::for_setting(
                MonospaceFontName::storage_key(),
                MonospaceFontName::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
        ));

        terminal_font.add_child(
            Container::new(ChildView::new(&view.font_family_dropdown).finish())
                .with_margin_bottom(10.)
                .finish(),
        );
        terminal_font.add_child(
            Container::new(
                Flex::row()
                    .with_child(
                        Container::new(
                            appearance
                                .ui_builder()
                                .checkbox(self.fonts_checkbox_state.clone(), None)
                                .check(view.view_font_type == FontType::Any)
                                .build()
                                .on_click(move |ctx, _, _| {
                                    ctx.dispatch_typed_action(
                                        AppearancePageAction::ToggleAllAvailableFonts,
                                    )
                                })
                                .finish(),
                        )
                        .with_margin_left(-7.)
                        .finish(),
                    )
                    .with_child(
                        Shrinkable::new(
                            1.,
                            appearance
                                .ui_builder()
                                .span(crate::t!("settings-appearance-font-view-all-system"))
                                .build()
                                .with_margin_left(2.)
                                .finish(),
                        )
                        .finish(),
                    )
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .finish(),
            )
            .with_margin_bottom(16.)
            .finish(),
        );

        terminal_font_row.add_child(Shrinkable::new(1., terminal_font.finish()).finish());

        // Font Weight
        let mut font_weight = Flex::column();
        font_weight.add_child(
            appearance
                .ui_builder()
                .label(crate::t!("settings-appearance-font-weight-label"))
                .with_style(UiComponentStyles {
                    font_size: Some(appearance.ui_font_body()),
                    ..Default::default()
                })
                .build()
                .with_margin_left(12.)
                .finish(),
        );

        font_weight.add_child(
            Container::new(ChildView::new(&view.font_weight_dropdown).finish())
                .with_margin_left(12.)
                .finish(),
        );

        terminal_font_row.add_child(Container::new(font_weight.finish()).finish());

        // Font Size
        let mut font_size = Flex::column();
        font_size.add_child(
            appearance
                .ui_builder()
                .label(crate::t!("settings-appearance-font-size-label"))
                .with_style(UiComponentStyles {
                    margin: Some(Coords {
                        left: 2.,
                        ..Default::default()
                    }),
                    font_size: Some(appearance.ui_font_body()),
                    ..Default::default()
                })
                .build()
                .finish(),
        );
        font_size.add_child(
            Container::new(
                Dismiss::new(
                    appearance
                        .ui_builder()
                        .text_input(view.font_size_editor.clone())
                        .with_style(UiComponentStyles {
                            width: Some(FONT_SIZE_INPUT_BOX_WIDTH),
                            padding: Some(Coords {
                                top: appearance.ui_font_size() * 7. / 12.,
                                bottom: appearance.ui_font_size() * 7. / 12.,
                                left: appearance.ui_font_size(),
                                right: appearance.ui_font_size(),
                            }),
                            margin: Some(Coords {
                                top: 2.,
                                left: 2.,
                                ..Default::default()
                            }),
                            background: Some(appearance.theme().surface_2().into()),
                            ..Default::default()
                        })
                        .build()
                        .finish(),
                )
                .on_dismiss(|ctx, _app| {
                    ctx.dispatch_typed_action(AppearancePageAction::SetFontSize)
                })
                .finish(),
            )
            .with_padding_top(4.)
            .finish(),
        );
        terminal_font_row.add_child(
            Container::new(font_size.finish())
                .with_margin_left(12.)
                .finish(),
        );

        self.render_line_height_editor(view, appearance, &mut terminal_font_row);
        terminal_font_row.finish()
    }
}

#[derive(Default)]
pub(super) struct NotebookFontSizeWidget {
    pub(super) checkbox_state: MouseStateHandle,
}

impl SettingsWidget for NotebookFontSizeWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "text notebook font size"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let font_settings = FontSettings::as_ref(app);
        Container::new(
            Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_child(
                    Shrinkable::new(
                        1.0,
                        Align::new(
                            appearance
                                .ui_builder()
                                .span(crate::t!("settings-appearance-font-notebook-size-label"))
                                .build()
                                .with_margin_right(16.)
                                .finish(),
                        )
                        .left()
                        .finish(),
                    )
                    .finish(),
                )
                .with_child(
                    appearance
                        .ui_builder()
                        .checkbox(self.checkbox_state.clone(), None)
                        .check(*font_settings.match_notebook_to_monospace_font_size)
                        .build()
                        .on_click(move |ctx, _, _| {
                            ctx.dispatch_typed_action(
                                AppearancePageAction::ToggleMatchNotebookToMonospaceFontSize,
                            )
                        })
                        .finish(),
                )
                .with_child(
                    appearance
                        .ui_builder()
                        .span(crate::t!("settings-appearance-font-match-terminal"))
                        .build()
                        .with_margin_left(2.)
                        .with_margin_right(16.)
                        .finish(),
                )
                .with_child(
                    Container::new(
                        Dismiss::new(
                            appearance
                                .ui_builder()
                                .text_input(view.notebook_font_size_editor.clone())
                                .with_style(UiComponentStyles {
                                    width: Some(NOTEBOOK_FONT_SIZE_INPUT_BOX_WIDTH),
                                    padding: Some(Coords {
                                        top: 7.,
                                        bottom: 7.,
                                        left: 16.,
                                        right: 16.,
                                    }),
                                    background: Some(appearance.theme().surface_2().into()),
                                    ..Default::default()
                                })
                                .build()
                                .finish(),
                        )
                        .on_dismiss(|ctx, _app| {
                            ctx.dispatch_typed_action(AppearancePageAction::SetNotebookFontSize)
                        })
                        .finish(),
                    )
                    .finish(),
                )
                .finish(),
        )
        .with_margin_bottom(10.)
        .finish()
    }
}

#[derive(Default)]
pub(super) struct ThinStrokesWidget {}

impl SettingsWidget for ThinStrokesWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "text thin strokes high dpi"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let label = crate::t!("settings-appearance-font-thin-strokes-label");
        render_dropdown_item(
            appearance,
            &label,
            None,
            None,
            LocalOnlyIconState::for_setting(
                UseThinStrokes::storage_key(),
                UseThinStrokes::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            None,
            &view.thin_strokes_dropdown,
        )
    }
}

#[derive(Default)]
pub(super) struct MinimumContrastWidget {}

impl SettingsWidget for MinimumContrastWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "text minimum contrast high"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let label = crate::t!("settings-appearance-font-min-contrast-label");
        render_dropdown_item(
            appearance,
            &label,
            None,
            None,
            LocalOnlyIconState::for_setting(
                crate::settings::font::EnforceMinimumContrast::storage_key(),
                crate::settings::font::EnforceMinimumContrast::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            None,
            &view.enforce_min_contrast_dropdown,
        )
    }
}

#[derive(Default)]
pub(super) struct LigaturesWidget {
    pub(super) switch_state: SwitchStateHandle,
    pub(super) info_mouse_state: MouseStateHandle,
}

impl SettingsWidget for LigaturesWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "text font ligatures"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ligature_rendering = &LigatureSettings::as_ref(app).ligature_rendering_enabled;
        let ligature_rendering_enabled = ligature_rendering.value();

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-font-ligatures-label"),
            Some(AdditionalInfo {
                mouse_state: self.info_mouse_state.clone(),
                on_click_action: None,
                secondary_text: None,
                tooltip_override_text: Some(crate::t!(
                    "settings-appearance-font-ligatures-perf-tooltip"
                )),
            }),
            LocalOnlyIconState::for_setting(
                LigatureRenderingEnabled::storage_key(),
                LigatureRenderingEnabled::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*ligature_rendering_enabled)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::ToggleLigatureRendering);
                })
                .finish(),
            None,
        )
    }
}
