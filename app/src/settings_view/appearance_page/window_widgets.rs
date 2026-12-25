//! Window, theme and layout settings.

use super::*;

#[derive(Default)]
pub(super) struct CreateCustomThemeWidget {
    pub(super) mouse_state: MouseStateHandle,
}

impl SettingsWidget for CreateCustomThemeWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "create theme create custom theme"
    }

    fn render(
        &self,
        _view: &Self::View,
        appearance: &Appearance,
        _app: &AppContext,
    ) -> Box<dyn Element> {
        Align::new(
            appearance
                .ui_builder()
                .link(
                    crate::t!("settings-appearance-theme-create-custom"),
                    Some("".to_string()),
                    None,
                    self.mouse_state.clone(),
                )
                .soft_wrap(false)
                .build()
                .with_margin_bottom(10.)
                .finish(),
        )
        .left()
        .finish()
    }
}

#[derive(Default)]
pub(super) struct ThemeSelectWidget {
    pub(super) sync_os_switch_state: SwitchStateHandle,
    pub(super) open_theme_chooser_button_mouse_state: MouseStateHandle,
    pub(super) open_theme_chooser_button_mouse_state_light: MouseStateHandle,
    pub(super) open_theme_chooser_button_mouse_state_dark: MouseStateHandle,
}

impl ThemeSelectWidget {
    pub(super) fn render_theme_option(
        &self,
        appearance: &Appearance,
        theme_kind: ThemeKind,
        theme_chooser_mode: ThemeChooserMode,
        state: MouseStateHandle,
        is_selected: bool,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let theme: WarpTheme = WarpConfig::as_ref(app).theme_config().theme(&theme_kind);
        let mode_ui_label: String = match theme_chooser_mode {
            ThemeChooserMode::SystemLight => crate::t!("settings-appearance-theme-mode-light"),
            ThemeChooserMode::SystemDark => crate::t!("settings-appearance-theme-mode-dark"),
            ThemeChooserMode::SystemAgnostic => crate::t!("settings-appearance-theme-mode-current"),
        };

        ConstrainedBox::new(
            Hoverable::new(state, |hover_state| {
                let (border_color, border_width) = match hover_state.is_hovered() {
                    true => (theme.accent(), 1.0),
                    false => (theme.accent(), 0.0),
                };

                let mut container = Container::new(
                    Flex::row()
                        .with_child(
                            appearance
                                .ui_builder()
                                .span(mode_ui_label.to_owned())
                                .with_style(
                                    UiComponentStyles::default()
                                        .set_font_weight(Weight::Bold)
                                        .set_margin(Coords {
                                            top: 20.,
                                            bottom: 20.,
                                            left: 10.,
                                            right: 20.,
                                        }),
                                )
                                .build()
                                .finish(),
                        )
                        .with_child(theme::render_preview(
                            &theme,
                            appearance.monospace_font_family(),
                            Some(0.6),
                        ))
                        .with_child(
                            appearance
                                .ui_builder()
                                .span(theme_kind.to_string())
                                .with_style(UiComponentStyles::default().set_margin(Coords {
                                    top: 20.,
                                    bottom: 20.,
                                    left: 20.,
                                    right: 10.,
                                }))
                                .build()
                                .finish(),
                        )
                        .finish(),
                )
                .with_border(Border::all(border_width).with_border_fill(border_color))
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(5.)))
                .with_padding_left(10. - border_width)
                .with_padding_top(5. - border_width)
                .with_padding_bottom(5. - border_width);

                if is_selected {
                    container = container
                        .with_background(internal_colors::fg_overlay_1(appearance.theme()));
                }
                container.finish()
            })
            .with_cursor(Cursor::PointingHand)
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(WorkspaceAction::ShowThemeChooser(theme_chooser_mode));
            })
            .finish(),
        )
        .with_min_height(70.)
        .with_min_width(450.)
        .finish()
    }
}

impl SettingsWidget for ThemeSelectWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "sync with os theme themes background backgrounds color colors customize"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let theme_settings = ThemeSettings::handle(app);
        let theme_picker = match respect_system_theme(theme_settings.as_ref(app)) {
            RespectSystemTheme::Off => self.render_theme_option(
                appearance,
                active_theme_kind(theme_settings.as_ref(app), app),
                ThemeChooserMode::SystemAgnostic,
                self.open_theme_chooser_button_mouse_state.clone(),
                true, // is selected
                app,
            ),
            RespectSystemTheme::On(SelectedSystemThemes { light, dark }) => Flex::column()
                .with_child(self.render_theme_option(
                    appearance,
                    light.clone(),
                    ThemeChooserMode::SystemLight,
                    self.open_theme_chooser_button_mouse_state_light.clone(),
                    app.system_theme() == SystemTheme::Light,
                    app,
                ))
                .with_child(self.render_theme_option(
                    appearance,
                    dark.clone(),
                    ThemeChooserMode::SystemDark,
                    self.open_theme_chooser_button_mouse_state_dark.clone(),
                    app.system_theme() == SystemTheme::Dark,
                    app,
                ))
                .finish(),
        };

        Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_child(render_body_item::<AppearancePageAction>(
                crate::t!("settings-appearance-theme-sync-os-label"),
                None,
                LocalOnlyIconState::for_setting(
                    UseSystemTheme::storage_key(),
                    UseSystemTheme::sync_to_cloud(),
                    &mut view.local_only_icon_tooltip_states.borrow_mut(),
                    app,
                ),
                ToggleState::Enabled,
                appearance,
                appearance
                    .ui_builder()
                    .switch(self.sync_os_switch_state.clone())
                    .check(matches!(
                        respect_system_theme(ThemeSettings::as_ref(app)),
                        RespectSystemTheme::On { .. }
                    ))
                    .build()
                    .on_click(move |ctx, _, _| {
                        ctx.dispatch_typed_action(AppearancePageAction::ToggleRespectSystemTheme);
                    })
                    .finish(),
                None,
            ))
            .with_child(
                appearance
                    .ui_builder()
                    .span(crate::t!("settings-appearance-theme-sync-os-description"))
                    .with_style(
                        UiComponentStyles::default().set_margin(Coords::default().bottom(10.)),
                    )
                    .build()
                    .finish(),
            )
            .with_child(
                Container::new(theme_picker)
                    .with_margin_bottom(25.)
                    .finish(),
            )
            .finish()
    }
}

#[derive(Default)]
pub(super) struct LanguageWidget {}

impl SettingsWidget for LanguageWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "language locale 语言 中文 english 翻译 international i18n"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        _app: &AppContext,
    ) -> Box<dyn Element> {
        let label = crate::t!("language-widget-label");
        let secondary = crate::t!("language-widget-secondary");
        render_dropdown_item(
            appearance,
            &label,
            Some(&secondary),
            None,
            LocalOnlyIconState::Hidden,
            None,
            &view.language_dropdown,
        )
    }
}

#[derive(Default)]
pub(super) struct CustomAppIconWidget {}

impl SettingsWidget for CustomAppIconWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "customize custom app icon icons"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        _app: &AppContext,
    ) -> Box<dyn Element> {
        #[allow(unused_mut)]
        let show_bundle_warning = {
            #[cfg(target_os = "macos")]
            #[allow(deprecated)]
            {
                use cocoa::base::id;
                use objc::{class, msg_send, sel, sel_impl};
                unsafe {
                    let running_app: id =
                        msg_send![class!(NSRunningApplication), currentApplication];
                    let bundle_id: id = msg_send![running_app, bundleIdentifier];
                    bundle_id.is_null()
                }
            }
            #[cfg(not(target_os = "macos"))]
            {
                false
            }
        };

        let icon_label = crate::t!("settings-appearance-custom-icon-label");
        let bundle_warning = crate::t!("settings-appearance-custom-icon-bundle-warning");
        let dropdown = render_dropdown_item(
            appearance,
            &icon_label,
            show_bundle_warning.then_some(bundle_warning.as_str()),
            None,
            LocalOnlyIconState::Hidden,
            None,
            &view.app_icon_dropdown,
        );

        #[cfg(target_os = "macos")]
        {
            use crate::appearance::AppearanceManager;

            let app_icon_at_startup = AppearanceManager::as_ref(_app).app_icon_at_startup();
            let current_icon = *AppIconSettings::as_ref(_app).app_icon;
            if current_icon == AppIcon::Default
                && ChannelState::channel() != Channel::Local
                && app_icon_at_startup != AppIcon::Default
            {
                let theme = appearance.theme();
                return Flex::column()
                    .with_child(dropdown)
                    .with_child(
                        appearance
                            .ui_builder()
                            .wrappable_text(
                                crate::t!("settings-appearance-custom-icon-restart-warning"),
                                true,
                            )
                            .with_style(UiComponentStyles {
                                font_color: Some(
                                    theme.sub_text_color(theme.background()).into_solid(),
                                ),
                                margin: Some(Coords::default().bottom(8.)),
                                ..Default::default()
                            })
                            .build()
                            .finish(),
                    )
                    .finish();
            }
        }

        dropdown
    }
}

#[derive(Default)]
pub(super) struct CustomWindowSizeWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for CustomWindowSizeWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "open windows with custom size"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let window_settings = WindowSettings::as_ref(app);
        let column_border_color: Option<Fill> =
            (!view.valid_new_window_columns).then(|| themes::theme::Fill::error().into());
        let row_border_color: Option<Fill> =
            (!view.valid_new_window_rows).then(|| themes::theme::Fill::error().into());
        let mut column = Flex::column().with_child(render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-window-custom-size-label"),
            None,
            LocalOnlyIconState::for_setting(
                OpenWindowsAtCustomSize::storage_key(),
                OpenWindowsAtCustomSize::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*window_settings.open_windows_at_custom_size.value())
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::ToggleOpenWindowsAtCustomSize);
                })
                .finish(),
            None,
        ));
        if *window_settings.open_windows_at_custom_size.value() {
            column.add_child(
                Container::new(render_body_item::<AppearancePageAction>(
                    crate::t!("settings-appearance-window-columns-label"),
                    None,
                    // We show the local-only icon for this with the toggle, not the individual inputs.
                    LocalOnlyIconState::Hidden,
                    ToggleState::Enabled,
                    appearance,
                    Dismiss::new(
                        appearance
                            .ui_builder()
                            .text_input(view.new_window_columns_editor.clone())
                            .with_style(UiComponentStyles {
                                width: Some(appearance.ui_font_size() * 5.),
                                padding: Some(Coords {
                                    top: appearance.ui_font_size() / 3.,
                                    bottom: appearance.ui_font_size() / 3.,
                                    left: appearance.ui_font_size() / 2.,
                                    right: appearance.ui_font_size() / 2.,
                                }),
                                background: Some(appearance.theme().surface_2().into()),
                                border_color: column_border_color,
                                ..Default::default()
                            })
                            .build()
                            .finish(),
                    )
                    .on_dismiss(|ctx, _app| {
                        ctx.dispatch_typed_action(AppearancePageAction::SetNewWindowsCustomColumns)
                    })
                    .finish(),
                    None,
                ))
                .with_margin_left(10.)
                .finish(),
            );
            column.add_child(
                Container::new(render_body_item::<AppearancePageAction>(
                    crate::t!("settings-appearance-window-rows-label"),
                    None,
                    // We show the local-only icon for this with the toggle, not the individual inputs.
                    LocalOnlyIconState::Hidden,
                    ToggleState::Enabled,
                    appearance,
                    Dismiss::new(
                        appearance
                            .ui_builder()
                            .text_input(view.new_window_rows_editor.clone())
                            .with_style(UiComponentStyles {
                                width: Some(appearance.ui_font_size() * 5.),
                                padding: Some(Coords {
                                    top: appearance.ui_font_size() / 3.,
                                    bottom: appearance.ui_font_size() / 3.,
                                    left: appearance.ui_font_size() / 2.,
                                    right: appearance.ui_font_size() / 2.,
                                }),
                                background: Some(appearance.theme().surface_2().into()),
                                border_color: row_border_color,
                                ..Default::default()
                            })
                            .build()
                            .finish(),
                    )
                    .on_dismiss(|ctx, _app| {
                        ctx.dispatch_typed_action(AppearancePageAction::SetNewWindowsCustomRows)
                    })
                    .finish(),
                    None,
                ))
                .with_margin_left(10.)
                .finish(),
            );
        }
        column.finish()
    }
}

#[derive(Default)]
pub(super) struct WindowOpacityWidget {
    pub(super) slider_state: SliderStateHandle,
}

impl SettingsWidget for WindowOpacityWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "window opacity transparency"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let window_settings = WindowSettings::as_ref(app);
        if !window_settings
            .background_opacity
            .is_configurable(view.window_id, app)
        {
            return Flex::column()
                .with_child(
                    Container::new(render_body_item_label::<AppearancePageAction>(
                        crate::t!("settings-appearance-window-opacity-label"),
                        None,
                        None,
                        LocalOnlyIconState::Hidden,
                        ToggleState::Disabled,
                        appearance,
                    ))
                    .finish(),
                )
                .with_child(
                    Container::new(
                        FormattedTextElement::from_str(
                            crate::t!("settings-appearance-window-opacity-not-supported"),
                            appearance.ui_font_family(),
                            appearance.ui_font_size(),
                        )
                        .with_color(appearance.theme().disabled_ui_text_color().into_solid())
                        .finish(),
                    )
                    .with_margin_bottom(8.0)
                    .finish(),
                )
                .finish();
        }

        let opacity_value = *window_settings.background_opacity;
        let mut col = Flex::column().with_child(render_body_item::<AppearancePageAction>(
            crate::t!(
                "settings-appearance-window-opacity-value",
                value = opacity_value.to_string()
            ),
            // TODO(CORE-3384) add AdditionalInfo here.
            None,
            LocalOnlyIconState::for_setting(
                BackgroundOpacity::storage_key(),
                BackgroundOpacity::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .slider(self.slider_state.clone())
                .with_range(BackgroundOpacity::MIN as f32..BackgroundOpacity::MAX as f32)
                .with_default_value(opacity_value as f32)
                .with_style(UiComponentStyles {
                    width: Some(OPACITY_SLIDER_WIDTH),
                    // Margin is 3. to add up with 7. padding on slider for a total of 10.
                    margin: Some(Coords::default().top(3.).bottom(3.)),
                    ..Default::default()
                })
                .on_drag(|ctx, _, val| {
                    ctx.dispatch_typed_action(AppearancePageAction::OpacitySliderDragged(val))
                })
                .on_change(|ctx, _, val| {
                    ctx.dispatch_typed_action(AppearancePageAction::SetOpacity(val))
                })
                .build()
                .finish(),
            None,
        ));
        if let Some(window) = app.windows().platform_window(view.window_id) {
            // Skip showing the warning for OpenGL since WGPU often incorrectly reports it as not
            // supporting alpha.
            if !window.supports_transparency() && window.graphics_backend() != GraphicsBackend::Gl {
                let mut message: Cow<'static, str> = Cow::Owned(crate::t!(
                    "settings-appearance-window-opacity-graphics-warning"
                ));
                let gpu_settings = GPUSettings::as_ref(app);
                if (gpu_settings
                    .prefer_low_power_gpu
                    .is_supported_on_current_platform()
                    && GPUState::as_ref(app).is_low_power_gpu_available())
                    || gpu_settings
                        .preferred_backend
                        .is_supported_on_current_platform()
                {
                    message.to_mut().push(' ');
                    message.to_mut().push_str(&crate::t!(
                        "settings-appearance-window-opacity-graphics-warning-hint"
                    ));
                }

                col.add_child(
                    Container::new(
                        FormattedTextElement::from_str(
                            message,
                            appearance.ui_font_family(),
                            appearance.ui_font_size(),
                        )
                        .with_color(appearance.theme().disabled_ui_text_color().into_solid())
                        .finish(),
                    )
                    .with_margin_bottom(8.0)
                    .finish(),
                );
            }
        }
        col.finish()
    }
}

#[derive(Default)]
pub(super) struct WindowBlurWidget {
    pub(super) slider_state: SliderStateHandle,
    pub(super) info_button: MouseStateHandle,
}

impl SettingsWidget for WindowBlurWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "window blur radius"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let window_settings = WindowSettings::as_ref(app);
        let blur_value = *window_settings.background_blur_radius;
        let label_info = AdditionalInfo {
            mouse_state: self.info_button.clone(),
            on_click_action: Some(AppearancePageAction::OpenUrl("".into())),
            secondary_text: None,
            tooltip_override_text: None,
        };

        Flex::column()
            .with_child(render_body_item::<AppearancePageAction>(
                crate::t!(
                    "settings-appearance-window-blur-radius",
                    value = blur_value.to_string()
                ),
                Some(label_info),
                LocalOnlyIconState::for_setting(
                    BackgroundBlurRadius::storage_key(),
                    BackgroundBlurRadius::sync_to_cloud(),
                    &mut view.local_only_icon_tooltip_states.borrow_mut(),
                    app,
                ),
                ToggleState::Enabled,
                appearance,
                appearance
                    .ui_builder()
                    .slider(self.slider_state.clone())
                    .with_range(BackgroundBlurRadius::MIN as f32..BackgroundBlurRadius::MAX as f32)
                    .with_default_value(blur_value as f32)
                    .with_style(UiComponentStyles {
                        width: Some(OPACITY_SLIDER_WIDTH),
                        // Margin is 3. to add up with 7. padding on slider
                        // for a total of 10.
                        margin: Some(Coords::default().top(3.).bottom(3.)),
                        ..Default::default()
                    })
                    .on_drag(|ctx, _, val| {
                        ctx.dispatch_typed_action(AppearancePageAction::BlurSliderDragged(val))
                    })
                    .on_change(|ctx, _, val| {
                        ctx.dispatch_typed_action(AppearancePageAction::SetBlur(val))
                    })
                    .build()
                    .finish(),
                None,
            ))
            .finish()
    }
}

#[derive(Default)]
pub(super) struct WindowBlurTextureWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for WindowBlurTextureWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "window blur texture acrylic"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let window_settings = WindowSettings::as_ref(app);
        let use_blur_texture = *window_settings.background_blur_texture;
        let mut col = Flex::column().with_child(render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-window-blur-texture-label"),
            None,
            LocalOnlyIconState::for_setting(
                BackgroundBlurTexture::storage_key(),
                BackgroundBlurTexture::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(use_blur_texture)
                .build()
                .on_click(|evt_ctx, _app, _v2f| {
                    evt_ctx.dispatch_typed_action(AppearancePageAction::ToggleBlurTexture);
                })
                .finish(),
            None,
        ));
        if let Some(window) = app.windows().platform_window(view.window_id) {
            if !window.supports_transparency() && window.graphics_backend() != GraphicsBackend::Gl {
                col.add_child(
                    Container::new(
                        FormattedTextElement::from_str(
                            crate::t!("settings-appearance-window-blur-texture-not-supported"),
                            appearance.ui_font_family(),
                            appearance.ui_font_size(),
                        )
                        .with_color(appearance.theme().disabled_ui_text_color().into_solid())
                        .finish(),
                    )
                    .with_margin_bottom(8.0)
                    .finish(),
                );
            }
        }
        col.finish()
    }
}

#[derive(Default)]
pub(super) struct ToolsPanelStateScopeWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for ToolsPanelStateScopeWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "left tools panel open closed across tabs file tree project explorer global search zap drive conversation list"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let window_settings = WindowSettings::as_ref(app);
        let is_enabled = *window_settings.left_panel_visibility_across_tabs;

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-tools-panel-consistent-label"),
            None,
            LocalOnlyIconState::for_setting(
                LeftPanelVisibilityAcrossTabs::storage_key(),
                LeftPanelVisibilityAcrossTabs::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(is_enabled)
                .build()
                .on_click(|evt_ctx, _app, _v2f| {
                    evt_ctx.dispatch_typed_action(AppearancePageAction::ToggleLeftPanelVisibility);
                })
                .finish(),
            None,
        )
    }
}

pub(super) struct InputTypeWidget {
    pub(super) radio_buttons_states: Vec<MouseStateHandle>,
}

impl Default for InputTypeWidget {
    fn default() -> Self {
        Self {
            radio_buttons_states: vec![MouseStateHandle::default(), MouseStateHandle::default()],
        }
    }
}

impl SettingsWidget for InputTypeWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "input type warp universal classic style prompt terminal ai developer mode interface shell chips ps1"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let input_type = InputSettings::as_ref(app).input_type(app);
        let radio_buttons = appearance
            .ui_builder()
            .radio_buttons(
                self.radio_buttons_states.clone(),
                vec![
                    RadioButtonItem::text(crate::t!("settings-appearance-input-type-warp")),
                    RadioButtonItem::text(crate::t!("settings-appearance-input-type-shell")),
                ],
                view.input_type_radio_state.clone(),
                Some(input_type as usize),
                appearance.ui_font_size(),
                RadioButtonLayout::Row,
            )
            .on_change(Rc::new(move |ctx, _, index| {
                if let Some(index) = index {
                    let input_type = match index {
                        0 => InputBoxType::Universal,
                        _ => InputBoxType::Classic,
                    };
                    ctx.dispatch_typed_action(AppearancePageAction::SetInputType(input_type));
                }
            }))
            .build()
            .finish();

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-input-type-label"),
            None,
            LocalOnlyIconState::Hidden,
            ToggleState::Enabled,
            appearance,
            radio_buttons,
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct InputModeWidget {}

impl SettingsWidget for InputModeWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "input mode input position pinned top bottom classic waterfall reverse"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let input_position_label = crate::t!("settings-appearance-input-position-label");
        render_dropdown_item(
            appearance,
            &input_position_label,
            None,
            None,
            LocalOnlyIconState::for_setting(
                InputModeState::storage_key(),
                InputModeState::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            None,
            &view.input_mode_dropdown,
        )
    }
}

#[derive(Default)]
pub(super) struct DimInactivePanesWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for DimInactivePanesWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "dim inactive panes"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-pane-dim-inactive-label"),
            None,
            LocalOnlyIconState::for_setting(
                ShouldDimInactivePanes::storage_key(),
                ShouldDimInactivePanes::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*PaneSettings::as_ref(app).should_dim_inactive_panes)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::ToggleDimInactivePanes);
                })
                .finish(),
            None,
        )
    }
}

pub(super) struct ZoomLevelWidget;

impl SettingsWidget for ZoomLevelWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "zoom level zoom size scale"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let current_zoom_level = *WindowSettings::as_ref(app).zoom_level.value();
        let changed_from_default = current_zoom_level != ZoomLevel::default_value();

        let reset_button = build_reset_button(
            appearance,
            view.zoom_reset_button_mouse_state.clone(),
            changed_from_default,
        )
        .build()
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(AppearancePageAction::ResetZoomLevel);
        })
        .finish();

        let zoom_label = crate::t!("settings-appearance-zoom-label");
        let zoom_secondary = crate::t!("settings-appearance-zoom-secondary");
        render_dropdown_item(
            appearance,
            &zoom_label,
            Some(zoom_secondary.as_str()),
            Some(reset_button),
            LocalOnlyIconState::for_setting(
                crate::window_settings::ZoomLevel::storage_key(),
                crate::window_settings::ZoomLevel::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            None,
            &view.zoom_level_dropdown,
        )
    }
}
