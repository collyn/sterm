//! Rendering helpers.

use super::*;

impl FeaturesPageView {
    /// This function renders the component that allows the user to record a keybinding for the
    /// global hotkey. The default is to display the current keybinding, called the "summary".
    /// Once clicked, it tells the view to disable keybinding dispatching in order to record a
    /// keybinding. From there it can be saved or cancelled.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_keybinding_editor_row<T: Fn(&mut EventContext, Keystroke) + 'static>(
        &self,
        outer_button_mouse_state: Arc<Mutex<MouseState>>,
        cancel_button_mouse_state: Arc<Mutex<MouseState>>,
        save_button_mouse_state: Arc<Mutex<MouseState>>,
        keybinding_editor_state: KeybindingEditorState,
        keybinding: &KeyBindingModifyingState,
        editor_clicked_action: FeaturesPageAction,
        cancel_action: FeaturesPageAction,
        save_action: FeaturesPageAction,
        record_keystroke: T,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        Hoverable::new(outer_button_mouse_state, |state| {
            let background: Option<Fill> = if state.is_hovered() {
                Some(appearance.theme().accent().with_opacity(40).into())
            } else {
                None
            };

            let container =
                Container::new(if keybinding_editor_state == KeybindingEditorState::Idle {
                    self.render_summary(
                        keybinding,
                        keybinding_editor_state,
                        record_keystroke,
                        appearance,
                    )
                } else {
                    self.render_clicked(
                        cancel_button_mouse_state,
                        save_button_mouse_state,
                        keybinding,
                        keybinding_editor_state,
                        cancel_action,
                        save_action,
                        record_keystroke,
                        appearance,
                    )
                })
                .with_padding_left(10.)
                .with_padding_right(10.)
                .with_padding_top(10.)
                .with_margin_right(4.)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)));

            if let Some(background) = background {
                container.with_background(background).finish()
            } else {
                container.finish()
            }
        })
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(editor_clicked_action.clone());
        })
        .finish()
    }

    pub(super) fn render_dropdown(
        &self,
        drop_down: &ViewHandle<Dropdown<FeaturesPageAction>>,
        width: f32,
    ) -> Box<dyn Element> {
        ConstrainedBox::new(ChildView::new(drop_down).finish())
            .with_width(width)
            .finish()
    }

    pub(super) fn render_quake_width_height_editor(
        &self,
        quake_mode_settings: &QuakeModeSettings,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let editor_style = UiComponentStyles {
            width: Some(40.),
            padding: Some(Coords::uniform(5.)),
            background: Some(theme.surface_2().into()),
            ..Default::default()
        };
        Flex::column()
            .with_child(
                Container::new(
                    Flex::row()
                        .with_child(
                            Container::new(
                                Text::new_inline(
                                    crate::t!("settings-features-width-percent"),
                                    appearance.ui_font_family(),
                                    appearance.ui_font_size(),
                                )
                                .with_color(theme.active_ui_text_color().into())
                                .finish(),
                            )
                            .with_padding_right(8.5)
                            .finish(),
                        )
                        .with_child(
                            Dismiss::new(
                                appearance
                                    .ui_builder()
                                    .text_input(self.quake_mode_width_editor.clone())
                                    .with_style(editor_style)
                                    .build()
                                    .finish(),
                            )
                            .on_dismiss(|ctx, _app| {
                                ctx.dispatch_typed_action(
                                    FeaturesPageAction::QuakeEditorSetWidthPercentage,
                                )
                            })
                            .finish(),
                        )
                        .with_cross_axis_alignment(CrossAxisAlignment::Center)
                        .finish(),
                )
                .with_padding_top(5.)
                .finish(),
            )
            .with_child(
                Container::new(
                    Flex::row()
                        .with_child(
                            Container::new(
                                Text::new_inline(
                                    crate::t!("settings-features-height-percent"),
                                    appearance.ui_font_family(),
                                    appearance.ui_font_size(),
                                )
                                .with_color(theme.active_ui_text_color().into())
                                .finish(),
                            )
                            .with_padding_right(5.)
                            .finish(),
                        )
                        .with_child(
                            Dismiss::new(
                                appearance
                                    .ui_builder()
                                    .text_input(self.quake_mode_height_editor.clone())
                                    .with_style(editor_style)
                                    .build()
                                    .finish(),
                            )
                            .on_dismiss(|ctx, _app| {
                                ctx.dispatch_typed_action(
                                    FeaturesPageAction::QuakeEditorSetHeightPercentage,
                                )
                            })
                            .finish(),
                        )
                        .with_cross_axis_alignment(CrossAxisAlignment::Center)
                        .finish(),
                )
                .with_padding_top(5.)
                .finish(),
            )
            .with_child({
                let button = build_reset_button(
                    appearance,
                    self.button_mouse_states
                        .quake_mode_width_height_reset
                        .clone(),
                    quake_mode_settings.size_changed_from_default(),
                );

                button
                    .build()
                    .on_click(move |ctx, _, _| {
                        ctx.dispatch_typed_action(FeaturesPageAction::QuakeEditorResetWidthHeight);
                    })
                    .finish()
            })
            .with_cross_axis_alignment(CrossAxisAlignment::Start)
            .finish()
    }

    pub(super) fn render_quake_mode_pin_window_toggle_row(
        &self,
        quake_mode_settings: &QuakeModeSettings,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        Container::new(
            Flex::row()
                .with_child(
                    appearance
                        .ui_builder()
                        .checkbox(
                            self.button_mouse_states.quake_mode_pin_window_check.clone(),
                            None,
                        )
                        .check(quake_mode_settings.hide_window_when_unfocused)
                        .build()
                        .on_click(move |ctx, _, _| {
                            ctx.dispatch_typed_action(
                                FeaturesPageAction::QuakeEditorTogglePinWindow,
                            )
                        })
                        .finish(),
                )
                .with_child(
                    appearance
                        .ui_builder()
                        .span(crate::t!("settings-features-autohide-on-focus-loss"))
                        .build()
                        .with_margin_left(5.)
                        .finish(),
                )
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .finish(),
        )
        .with_margin_bottom(2.)
        .finish()
    }

    pub(super) fn render_quake_mode_position_row(
        &self,
        quake_mode_settings: &QuakeModeSettings,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        Flex::row()
            .with_child(
                Container::new(
                    self.render_dropdown(
                        &self.quake_mode_pin_position_dropdown,
                        QUAKE_DROPDOWN_WIDTH,
                    ),
                )
                .with_padding_right(30.)
                .finish(),
            )
            .with_child(
                Container::new(
                    self.render_dropdown(
                        &self.quake_mode_pin_screen_dropdown,
                        QUAKE_DROPDOWN_WIDTH,
                    ),
                )
                .with_padding_right(30.)
                .finish(),
            )
            .with_child(self.render_quake_width_height_editor(quake_mode_settings, appearance))
            .with_cross_axis_alignment(CrossAxisAlignment::Start)
            .finish()
    }

    pub(super) fn render_long_running_notifications_setting(
        &self,
        notification_settings: &Notifications,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let font_size = appearance.ui_font_footnote();
        let font_color = if notification_settings.is_long_running_enabled {
            theme.active_ui_text_color()
        } else {
            theme.nonactive_ui_text_color()
        };

        let editor_style = UiComponentStyles {
            width: Some(appearance.ui_font_size() * 3.),
            height: Some(appearance.ui_font_size() * 2.),
            padding: Some(Coords::uniform(5.)),
            background: Some(theme.surface_2().into()),
            ..Default::default()
        };

        Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                Container::new(
                    Align::new(
                        appearance
                            .ui_builder()
                            .checkbox(
                                self.button_mouse_states
                                    .long_running_notifications_checkbox
                                    .clone(),
                                None,
                            )
                            .check(notification_settings.is_long_running_enabled)
                            .build()
                            .on_click(move |ctx, _, _| {
                                ctx.dispatch_typed_action(
                                    FeaturesPageAction::ToggleLongRunningNotifications,
                                );
                            })
                            .finish(),
                    )
                    .top_left()
                    .finish(),
                )
                .with_margin_right(NOTIFICATION_CHECKBOX_MARGIN_RIGHT)
                .finish(),
            )
            .with_child(
                Container::new(
                    Align::new(
                        Text::new_inline(
                            crate::t!("settings-features-long-running-prefix"),
                            appearance.ui_font_family(),
                            font_size,
                        )
                        .with_color(font_color.into())
                        .finish(),
                    )
                    .finish(),
                )
                .finish(),
            )
            .with_child(
                Container::new(
                    Dismiss::new(
                        appearance
                            .ui_builder()
                            .text_input(self.notifications_long_running_threshold_editor.clone())
                            .with_style(editor_style)
                            .build()
                            .finish(),
                    )
                    .on_dismiss(|ctx, _app| {
                        ctx.dispatch_typed_action(
                            FeaturesPageAction::SetLongRunningNotificationThreshold,
                        )
                    })
                    .finish(),
                )
                .with_margin_right(NOTIFICATION_EDITOR_MARGIN)
                .with_margin_left(NOTIFICATION_EDITOR_MARGIN)
                .finish(),
            )
            .with_child(
                Container::new(
                    Align::new(
                        Text::new_inline(
                            crate::t!("settings-features-long-running-suffix"),
                            appearance.ui_font_family(),
                            font_size,
                        )
                        .with_color(font_color.into())
                        .finish(),
                    )
                    .finish(),
                )
                .finish(),
            )
            .finish()
    }

    pub(super) fn render_notification_toggle(
        &self,
        is_enabled: bool,
        text: &str,
        toggle_action: FeaturesPageAction,
        mouse_state: Arc<Mutex<MouseState>>,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let text = text.to_string();
        let font_size = appearance.ui_font_footnote();
        let font_color = if is_enabled {
            appearance.theme().active_ui_text_color()
        } else {
            appearance.theme().nonactive_ui_text_color()
        };
        Container::new(
            Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_child(
                    Container::new(
                        Align::new(
                            appearance
                                .ui_builder()
                                .checkbox(mouse_state.clone(), None)
                                .check(is_enabled)
                                .build()
                                .on_click(move |ctx, _, _| {
                                    let toggle_action = toggle_action.clone();
                                    ctx.dispatch_typed_action(toggle_action);
                                })
                                .finish(),
                        )
                        .top_left()
                        .finish(),
                    )
                    .with_margin_right(NOTIFICATION_CHECKBOX_MARGIN_RIGHT)
                    .finish(),
                )
                .with_child(
                    Container::new(
                        Align::new(
                            Text::new_inline(text, appearance.ui_font_family(), font_size)
                                .with_color(font_color.into())
                                .finish(),
                        )
                        .finish(),
                    )
                    .finish(),
                )
                .finish(),
        )
        .finish()
    }

    pub(super) fn render_summary<T: Fn(&mut EventContext, Keystroke) + 'static>(
        &self,
        keybinding: &KeyBindingModifyingState,
        keybinding_editor_state: KeybindingEditorState,
        record_keystroke: T,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let element = Container::new(
            Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_child(
                    Shrinkable::new(
                        2.,
                        Align::new(
                            Text::new_inline(
                                crate::t!("settings-features-keybinding-label"),
                                appearance.ui_font_family(),
                                13.,
                            )
                            .with_color(appearance.theme().active_ui_text_color().into())
                            .finish(),
                        )
                        .left()
                        .finish(),
                    )
                    .finish(),
                )
                .with_child(
                    Shrinkable::new(
                        1.,
                        Align::new(if let Some(keybinding) = &keybinding.unsaved_binding {
                            appearance
                                .ui_builder()
                                .keyboard_shortcut(keybinding)
                                .build()
                                .finish()
                        } else {
                            appearance
                                .ui_builder()
                                .paragraph(crate::t!("settings-features-click-set-global-hotkey"))
                                .build()
                                .finish()
                        })
                        .finish(),
                    )
                    .finish(),
                )
                .finish(),
        )
        .with_padding_bottom(10.)
        .finish();

        match keybinding_editor_state {
            KeybindingEditorState::Recording => {
                EventHandler::new(element)
                    .on_keydown(move |ctx, _, keystroke| {
                        let mut keystroke = keystroke.clone();

                        // For global hotkey we don't support meta keys.
                        if keystroke.meta {
                            keystroke.alt = true;
                            keystroke.meta = false;
                        }

                        record_keystroke(ctx, keystroke);
                        DispatchEventResult::StopPropagation
                    })
                    .finish()
            }
            _ => element,
        }
    }

    /// This renders the keybinding editor once it's clicked, and is listening to record a new
    /// keybinding.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_clicked<T: Fn(&mut EventContext, Keystroke) + 'static>(
        &self,
        cancel_button_mouse_state: Arc<Mutex<MouseState>>,
        save_button_mouse_state: Arc<Mutex<MouseState>>,
        keybinding: &KeyBindingModifyingState,
        keybinding_editor_state: KeybindingEditorState,
        cancel_action: FeaturesPageAction,
        save_action: FeaturesPageAction,
        record_keystroke: T,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let cancel_button = appearance
            .ui_builder()
            .button(ButtonVariant::Text, cancel_button_mouse_state)
            .with_style(UiComponentStyles {
                padding: Some(Coords::default().right(10.)),
                ..Default::default()
            })
            .with_text_label(crate::t!("settings-features-cancel"))
            .build()
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(cancel_action.clone());
            })
            .finish();

        let save_button = Shrinkable::new(
            1.,
            appearance
                .ui_builder()
                .button(ButtonVariant::Text, save_button_mouse_state)
                .with_text_label(crate::t!("settings-features-save"))
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(save_action.clone());
                })
                .finish(),
        )
        .finish();

        Container::new(
            Flex::column()
                .with_child(self.render_summary(
                    keybinding,
                    keybinding_editor_state,
                    record_keystroke,
                    appearance,
                ))
                .with_child(
                    Flex::row()
                        .with_child(
                            Shrinkable::new(
                                2.,
                                Align::new(
                                    Text::new_inline(
                                        crate::t!("settings-features-press-new-shortcut"),
                                        appearance.ui_font_family(),
                                        13.,
                                    )
                                    .with_color(appearance.theme().active_ui_text_color().into())
                                    .finish(),
                                )
                                .left()
                                .finish(),
                            )
                            .finish(),
                        )
                        .with_child(
                            Shrinkable::new(
                                1.,
                                Align::new(
                                    Flex::row()
                                        .with_child(cancel_button)
                                        .with_child(save_button)
                                        .finish(),
                                )
                                .left()
                                .finish(),
                            )
                            .finish(),
                        )
                        .finish(),
                )
                .finish(),
        )
        .with_padding_bottom(10.)
        .finish()
    }

    pub(super) fn render_change_keybinding_button(
        &self,
        keybinding_name: &str,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let keybinding_name = keybinding_name.to_string();
        Hoverable::new(
            self.button_mouse_states.change_keybinding.clone(),
            |state| {
                let button_color = appearance.theme().accent().into_solid();

                let mut border = Border::bottom(1.);
                if state.is_hovered() {
                    border = border.with_border_color(button_color);
                }

                Container::new(
                    Text::new_inline(
                        crate::t!("settings-features-change-keybinding"),
                        appearance.ui_font_family(),
                        12.,
                    )
                    .with_color(button_color)
                    .finish(),
                )
                .with_border(border)
                .finish()
            },
        )
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(FeaturesPageAction::SearchForKeybinding(
                keybinding_name.clone(),
            ));
        })
        .with_cursor(Cursor::PointingHand)
        .finish()
    }
}
