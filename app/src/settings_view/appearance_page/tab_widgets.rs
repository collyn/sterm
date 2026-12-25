//! Tab and tab bar settings.

use super::*;

#[derive(Default)]
pub(super) struct TabCloseButtonPositionWidget {}

impl SettingsWidget for TabCloseButtonPositionWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "tab bar close button position left right"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let label = crate::t!("settings-appearance-tab-close-position-label");
        render_dropdown_item(
            appearance,
            &label,
            None,
            None,
            LocalOnlyIconState::for_setting(
                TabCloseButtonPosition::storage_key(),
                TabCloseButtonPosition::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            None,
            &view.tab_close_button_position_dropdown,
        )
    }
}

#[derive(Default)]
pub(super) struct TabIndicatorWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for TabIndicatorWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "tab indicator"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let tab_settings = TabSettings::as_ref(app);

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-tab-show-indicators-label"),
            None,
            LocalOnlyIconState::for_setting(
                ShowIndicatorsButton::storage_key(),
                ShowIndicatorsButton::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*tab_settings.show_indicators)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::ToggleTabIndicators);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct CodeReviewButtonWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for CodeReviewButtonWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "code review button tab bar"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let tab_settings = TabSettings::as_ref(app);

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-tab-show-code-review-label"),
            None,
            LocalOnlyIconState::for_setting(
                ShowCodeReviewButton::storage_key(),
                ShowCodeReviewButton::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*tab_settings.show_code_review_button)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::ToggleShowCodeReviewButton);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct PreserveActiveTabColorWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for PreserveActiveTabColorWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "tab color preserve new inherit active"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let tab_settings = TabSettings::as_ref(app);

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-tab-preserve-active-color-label"),
            None,
            LocalOnlyIconState::for_setting(
                PreserveActiveTabColor::storage_key(),
                PreserveActiveTabColor::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*tab_settings.preserve_active_tab_color)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::TogglePreserveActiveTabColor);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct VerticalTabsWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for VerticalTabsWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "vertical tabs sidebar layout"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let tab_settings = TabSettings::as_ref(app);

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-tab-vertical-layout-label"),
            None,
            LocalOnlyIconState::for_setting(
                UseVerticalTabs::storage_key(),
                UseVerticalTabs::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*tab_settings.use_vertical_tabs)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::ToggleVerticalTabs);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct ShowVerticalTabPanelInRestoredWindowsWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for ShowVerticalTabPanelInRestoredWindowsWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "vertical tabs panel restore window session snapshot"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let tab_settings = TabSettings::as_ref(app);

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-tab-show-vertical-panel-in-restored-windows-label"),
            None,
            LocalOnlyIconState::for_setting(
                ShowVerticalTabPanelInRestoredWindows::storage_key(),
                ShowVerticalTabPanelInRestoredWindows::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*tab_settings.show_vertical_tab_panel_in_restored_windows)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(
                        AppearancePageAction::ToggleShowVerticalTabPanelInRestoredWindows,
                    );
                })
                .finish(),
            Some(crate::t!(
                "settings-appearance-tab-show-vertical-panel-in-restored-windows-description"
            )),
        )
    }
}

#[derive(Default)]
pub(super) struct UseLatestUserPromptAsConversationTitleInTabNamesWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for UseLatestUserPromptAsConversationTitleInTabNamesWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "latest user prompt conversation title tab names vertical tabs oz third-party agent"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let tab_settings = TabSettings::as_ref(app);

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-tab-use-prompt-as-title-label"),
            None,
            LocalOnlyIconState::for_setting(
                UseLatestUserPromptAsConversationTitleInTabNames::storage_key(),
                UseLatestUserPromptAsConversationTitleInTabNames::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(
                    *tab_settings
                        .use_latest_user_prompt_as_conversation_title_in_tab_names,
                )
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(
                        AppearancePageAction::ToggleUseLatestUserPromptAsConversationTitleInTabNames,
                    );
                })
                .finish(),
            Some(crate::t!(
                "settings-appearance-tab-use-prompt-as-title-description"
            )),
        )
    }
}

#[derive(Default)]
pub(super) struct EditToolbarWidget;

impl SettingsWidget for EditToolbarWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "edit toolbar header panel buttons configure arrange layout chip chips rearrange re-arrange customize"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        _app: &AppContext,
    ) -> Box<dyn Element> {
        let label = render_body_item_label::<AppearancePageAction>(
            crate::t!("settings-appearance-tab-toolbar-layout-label"),
            None,
            None,
            LocalOnlyIconState::Hidden,
            ToggleState::Enabled,
            appearance,
        );
        let editor = Container::new(ChildView::new(&view.header_toolbar_inline_editor).finish())
            .with_padding_bottom(HEADER_PADDING)
            .finish();

        Flex::column()
            .with_child(Container::new(label).with_margin_bottom(4.).finish())
            .with_child(editor)
            .finish()
    }
}

pub(super) struct DirectoryTabColorsWidget {
    pub(super) add_picker: ViewHandle<DirectoryColorAddPicker>,
}

impl SettingsWidget for DirectoryTabColorsWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "directory tab color folder codebase repo"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();

        let mut content = Flex::column().with_spacing(8.);
        let header_text = Flex::column()
            .with_spacing(4.)
            .with_child(
                Text::new(
                    crate::t!("settings-appearance-tab-directory-colors-label"),
                    appearance.ui_font_family(),
                    appearance.ui_font_size(),
                )
                .with_color(theme.active_ui_text_color().into())
                .soft_wrap(false)
                .finish(),
            )
            .with_child(
                Text::new(
                    crate::t!("settings-appearance-tab-directory-colors-description"),
                    appearance.ui_font_family(),
                    appearance.ui_font_size(),
                )
                .with_color(theme.nonactive_ui_text_color().into())
                .finish(),
            )
            .finish();
        content.add_child(
            Flex::row()
                .with_main_axis_size(MainAxisSize::Max)
                .with_cross_axis_alignment(CrossAxisAlignment::Start)
                .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .with_child(Shrinkable::new(1., header_text).finish())
                .with_child(ChildView::new(&self.add_picker).finish())
                .finish(),
        );

        let home_dir =
            dirs::home_dir().and_then(|home_dir| home_dir.to_str().map(|s| s.to_owned()));
        for (idx, (dir_path, current_color)) in directory_tab_colors(app).into_iter().enumerate() {
            let Some(dot_mouse_states) = view.color_picker_dot_states.get(idx).cloned() else {
                log::error!("Missing color picker dot states for directory index {idx}");
                continue;
            };

            let friendly_path = user_friendly_path(&dir_path, home_dir.as_deref()).to_string();
            let path_label = Shrinkable::new(
                1.,
                Text::new(
                    friendly_path,
                    appearance.ui_font_family(),
                    appearance.ui_font_size(),
                )
                .with_color(theme.nonactive_ui_text_color().into())
                .soft_wrap(false)
                .finish(),
            )
            .finish();

            let mut dots_row = Flex::row().with_cross_axis_alignment(CrossAxisAlignment::Center);

            // None = default (no-color) dot, Some = ANSI color dot
            let color_options =
                std::iter::once(None).chain(TAB_COLOR_OPTIONS.iter().copied().map(Some));
            for (ansi_id, mouse_state) in color_options.zip(dot_mouse_states.iter().cloned()) {
                let tab_color = match ansi_id {
                    None => DirectoryTabColor::Unassigned,
                    Some(id) => DirectoryTabColor::Color(id),
                };
                let dot_color = match ansi_id {
                    None => pathfinder_color::ColorU::transparent_black(),
                    Some(id) => id.to_ansi_color(&theme.terminal_colors().normal).into(),
                };
                let is_selected = current_color == tab_color;
                let tooltip_text = match ansi_id {
                    None => crate::t!("settings-appearance-tab-directory-color-default-tooltip"),
                    Some(id) => id.to_string(),
                };
                let dir_path_clone = PathBuf::from(&dir_path);

                dots_row.add_child(
                    render_color_dot(
                        mouse_state,
                        dot_color,
                        is_selected,
                        theme.accent().into(),
                        ansi_id.is_none(),
                        theme.foreground(),
                        tooltip_text,
                        appearance,
                    )
                    .on_click(move |ctx, _, _| {
                        if !is_selected {
                            ctx.dispatch_typed_action(
                                AppearancePageAction::SetDefaultDirectoryTabColor {
                                    path: dir_path_clone.clone(),
                                    color: tab_color,
                                },
                            );
                        }
                    })
                    .finish(),
                );
            }

            let mut right_controls = Flex::row()
                .with_spacing(8.)
                .with_cross_axis_alignment(CrossAxisAlignment::Center);
            right_controls.add_child(dots_row.finish());
            if let Some(delete_button) = view.directory_tab_color_delete_buttons.get(idx) {
                right_controls.add_child(ChildView::new(delete_button).finish());
            }
            let right_controls = right_controls.finish();

            let row = Flex::row()
                .with_main_axis_size(MainAxisSize::Max)
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .with_child(path_label)
                .with_child(right_controls)
                .finish();

            content.add_child(
                Container::new(row)
                    .with_horizontal_padding(16.)
                    .with_vertical_padding(8.)
                    .with_background(theme.surface_1())
                    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)))
                    .finish(),
            );
        }

        Container::new(content.finish())
            .with_padding_bottom(HEADER_PADDING)
            .finish()
    }
}
