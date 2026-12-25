//! Notifications, hotkeys and graphics settings.

use super::*;

#[derive(Default)]
pub(super) struct DesktopNotificationsWidget {
    pub(super) additional_info_link: MouseStateHandle,
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for DesktopNotificationsWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "desktop notifications"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let session_settings = SessionSettings::as_ref(app);
        let ui_builder = appearance.ui_builder();
        let mut column = Flex::column();
        column.add_child(render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-receive-desktop-notifications"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_link.clone(),
                on_click_action: Some(FeaturesPageAction::OpenUrl(NOTIFICATIONS_DOCS_URL.into())),
                secondary_text: None,
                tooltip_override_text: None,
            }),
            LocalOnlyIconState::for_setting(
                Notifications::storage_key(),
                Notifications::sync_to_cloud(),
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
                .check(matches!(
                    session_settings.notifications.mode,
                    NotificationsMode::Enabled
                ))
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleNotifications);
                })
                .finish(),
            None,
        ));

        if matches!(
            session_settings.notifications.mode,
            NotificationsMode::Enabled
        ) {
            let toggles = vec![
                view.render_notification_toggle(
                    session_settings
                        .notifications
                        .is_agent_task_completed_enabled,
                    &crate::t!("settings-features-notify-agent-task-completed"),
                    FeaturesPageAction::ToggleAgentTaskCompletedNotifications,
                    view.button_mouse_states
                        .agent_task_completed_notifications_checkbox
                        .clone(),
                    appearance,
                ),
                view.render_long_running_notifications_setting(
                    &session_settings.notifications,
                    appearance,
                ),
                view.render_notification_toggle(
                    session_settings.notifications.is_needs_attention_enabled,
                    &crate::t!("settings-features-notify-needs-attention"),
                    FeaturesPageAction::ToggleNeedsAttentionNotifications,
                    view.button_mouse_states
                        .agent_needs_attention_notifications_checkbox
                        .clone(),
                    appearance,
                ),
                // Add notification sound toggle only on macOS
                #[cfg(target_os = "macos")]
                {
                    view.render_notification_toggle(
                        session_settings.notifications.play_notification_sound,
                        &crate::t!("settings-features-play-notification-sounds"),
                        FeaturesPageAction::ToggleNotificationSound,
                        view.button_mouse_states.notification_sound_checkbox.clone(),
                        appearance,
                    )
                },
            ];

            column.add_child(render_group(toggles, appearance));
        }

        if FeatureFlag::HOANotifications.is_enabled() {
            let ai_settings = AISettings::as_ref(app);
            let show_agent_notifications = *ai_settings.show_agent_notifications;
            column.add_child(render_body_item::<FeaturesPageAction>(
                crate::t!("settings-features-show-in-app-agent-notifications"),
                None,
                LocalOnlyIconState::Hidden,
                ToggleState::Enabled,
                appearance,
                ui_builder
                    .switch(
                        view.button_mouse_states
                            .agent_in_app_notifications_switch
                            .clone(),
                    )
                    .check(show_agent_notifications)
                    .build()
                    .on_click(move |ctx, _, _| {
                        ctx.dispatch_typed_action(
                            FeaturesPageAction::ToggleAgentInAppNotifications,
                        );
                    })
                    .finish(),
                None,
            ));

            if show_agent_notifications {
                let theme = appearance.theme();
                let font_size = appearance.ui_font_footnote();
                let font_color = theme.active_ui_text_color();

                let editor_style = UiComponentStyles {
                    width: Some(appearance.ui_font_size() * 3.),
                    height: Some(appearance.ui_font_size() * 2.),
                    padding: Some(Coords::uniform(5.)),
                    background: Some(theme.surface_2().into()),
                    ..Default::default()
                };

                let toast_duration_row = Flex::row()
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_child(
                        Text::new_inline(
                            crate::t!("settings-features-toast-duration-label"),
                            appearance.ui_font_family(),
                            font_size,
                        )
                        .with_color(font_color.into())
                        .finish(),
                    )
                    .with_child(
                        Container::new(
                            Dismiss::new(
                                appearance
                                    .ui_builder()
                                    .text_input(view.notification_toast_duration_editor.clone())
                                    .with_style(editor_style)
                                    .build()
                                    .finish(),
                            )
                            .on_dismiss(|ctx, _app| {
                                ctx.dispatch_typed_action(
                                    FeaturesPageAction::SetNotificationToastDuration,
                                )
                            })
                            .finish(),
                        )
                        .with_margin_right(NOTIFICATION_EDITOR_MARGIN)
                        .with_margin_left(NOTIFICATION_EDITOR_MARGIN)
                        .finish(),
                    )
                    .with_child(
                        Text::new_inline(
                            crate::t!("settings-features-seconds"),
                            appearance.ui_font_family(),
                            font_size,
                        )
                        .with_color(font_color.into())
                        .finish(),
                    )
                    .finish();

                column.add_child(render_group(vec![toast_duration_row], appearance));
            }
        }

        column.finish()
    }
}

#[derive(Default)]
pub(super) struct GlobalHotkeyWidget {}

impl SettingsWidget for GlobalHotkeyWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "global hotkey quake mode keybinding quick terminal"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let mut column = Flex::column();
        let ui_builder = appearance.ui_builder();
        if app.is_wayland() {
            column.add_child(render_body_item::<FeaturesPageAction>(
                crate::t!("settings-features-global-hotkey-label"),
                None,
                // Fine not to show local only icon state for this, as it's not a supported setting.
                LocalOnlyIconState::Hidden,
                ToggleState::Disabled,
                appearance,
                Flex::row()
                    .with_children([
                        ui_builder
                            .span(crate::t!(
                                "settings-features-global-hotkey-not-supported-on-wayland"
                            ))
                            .build()
                            .finish(),
                        ui_builder
                            .link(
                                crate::t!("settings-features-see-docs"),
                                Some("".to_owned()),
                                None,
                                view.button_mouse_states.global_hotkey_link.clone(),
                            )
                            .soft_wrap(false)
                            .build()
                            .finish(),
                    ])
                    .finish(),
                None,
            ))
        } else {
            add_setting(
                &mut column,
                &KeysSettings::as_ref(app).activation_hotkey_enabled,
                || {
                    render_dropdown_item(
                        appearance,
                        &crate::t!("settings-features-global-hotkey-label"),
                        None,
                        None,
                        LocalOnlyIconState::for_setting(
                            ActivationHotkeyEnabled::storage_key(),
                            ActivationHotkeyEnabled::sync_to_cloud(),
                            &mut view
                                .button_mouse_states
                                .local_only_icon_tooltip_states
                                .borrow_mut(),
                            app,
                        ),
                        None,
                        &view.global_hotkey_dropdown,
                    )
                },
            );
        }

        let global_hotkey_mode =
            KeysSettings::handle(app).read(app, |settings, ctx| settings.global_hotkey_mode(ctx));
        match global_hotkey_mode {
            GlobalHotkeyMode::QuakeMode => {
                column.add_child(render_group(
                    [
                        view.render_keybinding_editor_row(
                            view.button_mouse_states
                                .quake_mode_keybinding_editor
                                .clone(),
                            view.button_mouse_states.quake_mode_cancel.clone(),
                            view.button_mouse_states.quake_mode_save.clone(),
                            view.quake_mode_keybinding_editor_state,
                            &view.quake_mode_keybinding,
                            FeaturesPageAction::QuakeKeybindEditorClicked,
                            FeaturesPageAction::QuakeKeybindEditorCancel,
                            FeaturesPageAction::QuakeKeybindEditorSave,
                            |ctx, keystroke| {
                                ctx.dispatch_typed_action(
                                    FeaturesPageAction::QuakeKeystrokeDefined(keystroke),
                                )
                            },
                            appearance,
                        ),
                        view.render_quake_mode_position_row(
                            KeysSettings::as_ref(app).quake_mode_settings.value(),
                            appearance,
                        ),
                        // This feature is only supported on MacOS.
                        if QUAKE_WINDOW_AUTOHIDE_SUPPORTED {
                            view.render_quake_mode_pin_window_toggle_row(
                                KeysSettings::as_ref(app).quake_mode_settings.value(),
                                appearance,
                            )
                        } else {
                            Empty::new().finish()
                        },
                    ],
                    appearance,
                ));
            }
            GlobalHotkeyMode::ActivationHotkey => column.add_child(render_group(
                [view.render_keybinding_editor_row(
                    view.button_mouse_states
                        .activation_hotkey_keybinding_editor
                        .clone(),
                    view.button_mouse_states.activation_hotkey_cancel.clone(),
                    view.button_mouse_states.activation_hotkey_save.clone(),
                    view.activation_hotkey_keybinding_editor_state,
                    &view.activation_hotkey_keybinding,
                    FeaturesPageAction::ActivationKeybindEditorClicked,
                    FeaturesPageAction::ActivationKeybindEditorCancel,
                    FeaturesPageAction::ActivationKeybindEditorSave,
                    |ctx, keystroke| {
                        ctx.dispatch_typed_action(FeaturesPageAction::ActivationKeystrokeDefined(
                            keystroke,
                        ))
                    },
                    appearance,
                )],
                appearance,
            )),
            GlobalHotkeyMode::Disabled => {}
        }
        column.finish()
    }
}

#[derive(Default)]
pub(super) struct GPUWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for GPUWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "render integrated discrete gpu graphics"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let gpu_settings = GPUSettings::as_ref(app);
        let mut col = Flex::column().with_child(render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-prefer-low-power-gpu"),
            None,
            LocalOnlyIconState::for_setting(
                PreferLowPowerGPU::storage_key(),
                PreferLowPowerGPU::sync_to_cloud(),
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
                .check(*gpu_settings.prefer_low_power_gpu)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::TogglePreferLowPowerGPU)
                })
                .finish(),
            None,
        ));
        if view.gpu_power_preference_changed {
            let theme = appearance.theme();
            col.add_child(
                Container::new(
                    appearance
                        .ui_builder()
                        .wrappable_text(
                            crate::t!("settings-features-changes-apply-new-windows"),
                            true,
                        )
                        .with_style(UiComponentStyles {
                            font_color: Some(theme.sub_text_color(theme.background()).into_solid()),
                            ..Default::default()
                        })
                        .build()
                        .finish(),
                )
                .with_margin_bottom(10.)
                .finish(),
            );
        }
        col.finish()
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
#[derive(Default)]
pub(super) struct WindowSystemWidget {
    pub(super) additional_info_link: MouseStateHandle,
    pub(super) switch_state: SwitchStateHandle,
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
impl SettingsWidget for WindowSystemWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "wayland x11 window system compositor"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let mut children = Flex::column();
        let force_x11 = *LinuxAppConfiguration::as_ref(app).force_x11.value();
        children.add_child(render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-use-wayland"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_link.clone(),
                on_click_action: None,
                secondary_text: None,
                tooltip_override_text: Some(crate::t!("settings-features-use-wayland-tooltip")),
            }),
            LocalOnlyIconState::for_setting(
                ForceX11::storage_key(),
                ForceX11::sync_to_cloud(),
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
                .check(!force_x11)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleForceX11)
                })
                .finish(),
            None,
        ));

        let mut secondary_text = crate::t!("settings-features-wayland-description");
        if view.force_x11_changed {
            secondary_text.push_str("\n\n");
            secondary_text.push_str(&crate::t!("settings-features-restart-warp-to-apply"));
        }
        let warp_theme = appearance.theme();
        children.add_child(
            appearance
                .ui_builder()
                .wrappable_text(secondary_text, true)
                .with_style(UiComponentStyles {
                    font_color: Some(
                        warp_theme
                            .sub_text_color(warp_theme.background())
                            .into_solid(),
                    ),
                    ..Default::default()
                })
                .build()
                .finish(),
        );
        children.finish()
    }
}

#[derive(Default)]
pub(super) struct GraphicsBackendWidget {}

impl SettingsWidget for GraphicsBackendWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "gpu graphics backend vulkan dx12 directx12 opengl driver"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let dropdown = render_dropdown_item(
            appearance,
            &crate::t!("settings-features-graphics-backend-label"),
            None,
            None,
            LocalOnlyIconState::for_setting(
                PreferredGraphicsBackend::storage_key(),
                PreferredGraphicsBackend::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            None,
            &view.graphics_backend_dropdown,
        );
        let mut col = Flex::column().with_child(dropdown);
        if let Some(window) = app.windows().platform_window(view.window_id) {
            let backend = window.graphics_backend();
            col.add_child(
                appearance
                    .ui_builder()
                    .wrappable_text(
                        crate::t!(
                            "settings-features-graphics-backend-current",
                            backend = backend.to_label()
                        ),
                        true,
                    )
                    .with_style(UiComponentStyles {
                        font_color: Some(theme.sub_text_color(theme.background()).into_solid()),
                        ..Default::default()
                    })
                    .build()
                    .finish(),
            );
        }
        if view.graphics_backend_preference_changed {
            col.add_child(
                Container::new(
                    appearance
                        .ui_builder()
                        .wrappable_text(
                            crate::t!("settings-features-changes-apply-new-windows"),
                            true,
                        )
                        .with_style(UiComponentStyles {
                            font_color: Some(theme.sub_text_color(theme.background()).into_solid()),
                            ..Default::default()
                        })
                        .build()
                        .finish(),
                )
                .with_margin_bottom(10.)
                .finish(),
            );
        }
        col.finish()
    }
}
