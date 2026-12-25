//! Applying changed settings.

use super::*;

impl FeaturesPageView {
    pub(super) fn update_ctrl_tab_behavior_dropdown(
        dropdown: ViewHandle<Dropdown<FeaturesPageAction>>,
        ctx: &mut ViewContext<Self>,
    ) {
        dropdown.update(ctx, |dropdown, ctx| {
            let values = vec![
                CtrlTabBehavior::ActivatePrevNextTab,
                CtrlTabBehavior::CycleMostRecentSession,
            ];

            let current_value = *KeysSettings::as_ref(ctx).ctrl_tab_behavior;

            let selected_index = values
                .iter()
                .position(|val| *val == current_value)
                .unwrap_or_else(|| {
                    log::error!(
                        "Could not find current Ctrl-Tab behavior value in dropdown option list"
                    );
                    0
                });

            dropdown.set_items(
                values
                    .into_iter()
                    .map(|val| {
                        DropdownItem::new(
                            val.as_dropdown_label(),
                            FeaturesPageAction::SetCtrlTabBehavior(val),
                        )
                    })
                    .collect(),
                ctx,
            );
            dropdown.set_selected_by_index(selected_index, ctx);
        });
    }

    pub(super) fn update_new_tab_placement_dropdown(
        dropdown: ViewHandle<Dropdown<FeaturesPageAction>>,
        ctx: &mut ViewContext<Self>,
    ) {
        dropdown.update(ctx, |dropdown, ctx| {
            let values = vec![
                NewTabPlacement::AfterCurrentTab,
                NewTabPlacement::AfterAllTabs,
            ];
            let current_value = TabSettings::as_ref(ctx).new_tab_placement;

            let selected_index = values
                .iter()
                .position(|val| *val == current_value)
                .unwrap_or_else(|| {
                    log::error!(
                        "Could not find current NewTabPlacement value in dropdown option list"
                    );
                    0
                });

            dropdown.set_items(
                values
                    .into_iter()
                    .map(|val| {
                        DropdownItem::new(
                            new_tab_placement_dropdown_item_label(val),
                            FeaturesPageAction::SetNewTabPlacement(val),
                        )
                    })
                    .collect(),
                ctx,
            );
            dropdown.set_selected_by_index(selected_index, ctx);
        });
    }

    pub(super) fn handle_hotkey_settings_update(&mut self, ctx: &mut ViewContext<Self>) {
        let global_hotkey_mode =
            KeysSettings::handle(ctx).read(ctx, |settings, ctx| settings.global_hotkey_mode(ctx));
        // Update the keybinding editor if it is already open.
        match global_hotkey_mode {
            GlobalHotkeyMode::Disabled => (),
            GlobalHotkeyMode::QuakeMode => {
                self.quake_mode_keybinding
                    .current_binding
                    .clone_from(&KeysSettings::as_ref(ctx).quake_mode_settings.keybinding);
                self.reset_quake_mode_keybinding_editor();
            }
            GlobalHotkeyMode::ActivationHotkey => {
                self.activation_hotkey_keybinding
                    .current_binding
                    .clone_from(&KeysSettings::as_ref(ctx).activation_hotkey_keybinding);
                self.reset_activation_hotkey_keybinding_editor();
            }
        }
        // the selected item needs to update if the settings gets changed via the command palette
        self.global_hotkey_dropdown.update(ctx, |dropdown, ctx| {
            dropdown.set_selected_by_name(global_hotkey_mode.as_dropdown_label(), ctx);
            ctx.notify();
        });
        ctx.notify();
    }

    pub(super) fn on_display_count_model_changed(
        &mut self,
        display_count: ModelHandle<DisplayCount>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.quake_mode_pin_screen_dropdown
            .update(ctx, |dropdown, ctx| {
                init_display_count_dropdown(
                    &KeysSettings::as_ref(ctx)
                        .quake_mode_settings
                        .value()
                        .clone(),
                    display_count.as_ref(ctx).num_displays(),
                    dropdown,
                    ctx,
                );
                ctx.notify();
            });
    }

    pub fn handle_height_editor_event(&mut self, event: &EditorEvent, ctx: &mut ViewContext<Self>) {
        match event {
            EditorEvent::Blurred | EditorEvent::Enter => self.set_height_ratio(ctx),
            EditorEvent::Escape => ctx.emit(FeaturesSettingsPageEvent::FocusModal),
            _ => {}
        }
    }

    pub fn handle_width_editor_event(&mut self, event: &EditorEvent, ctx: &mut ViewContext<Self>) {
        match event {
            EditorEvent::Blurred | EditorEvent::Enter => self.set_width_ratio(ctx),
            EditorEvent::Escape => ctx.emit(FeaturesSettingsPageEvent::FocusModal),
            _ => {}
        }
    }

    pub fn handle_block_size_editor_event(
        &mut self,
        event: &EditorEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            EditorEvent::Edited(_) => {
                let buffer_text = self
                    .max_block_size_input_editor
                    .as_ref(ctx)
                    .buffer_text(ctx);

                if let Ok(input) = buffer_text.parse::<usize>() {
                    if (MIN_MAX_GRID_SIZE..=max_max_grid_size()).contains(&input) {
                        self.valid_max_block_size = true;
                        ctx.notify();
                        return;
                    }
                }
                self.valid_max_block_size = false;
                ctx.notify();
            }
            EditorEvent::Enter | EditorEvent::Blurred => self.set_max_block_size(ctx),
            EditorEvent::Escape => ctx.emit(FeaturesSettingsPageEvent::FocusModal),
            _ => {}
        }
    }

    pub(super) fn set_max_block_size(&mut self, ctx: &mut ViewContext<Self>) {
        let buffer_text = self
            .max_block_size_input_editor
            .as_ref(ctx)
            .buffer_text(ctx);

        if let Ok(input) = buffer_text.parse::<usize>() {
            // Block sizes need to fall within the range limit
            let new_size = input.clamp(MIN_MAX_GRID_SIZE, max_max_grid_size());

            if new_size != input {
                self.max_block_size_input_editor.update(ctx, |editor, ctx| {
                    editor.set_buffer_text(&format!("{new_size}"), ctx);
                });
            };

            // If the input is not a new value, do nothing
            let current_size = *TerminalSettings::as_ref(ctx).maximum_grid_size.value();
            if current_size == new_size {
                return;
            }

            TerminalSettings::handle(ctx).update(ctx, |settings, ctx| {
                report_if_error!(settings.maximum_grid_size.set_value(new_size, ctx));
            });
        } else {
            // Any invalid input should reset the input back to the last known value
            self.max_block_size_input_editor.update(ctx, |editor, ctx| {
                editor.set_buffer_text(
                    &format!(
                        "{}",
                        *TerminalSettings::handle(ctx)
                            .as_ref(ctx)
                            .maximum_grid_size
                            .value()
                    ),
                    ctx,
                );
            });
        }
    }

    pub(super) fn handle_mouse_scroll_input_editor_event(
        &mut self,
        event: &EditorEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            EditorEvent::Edited(_) => {
                let buffer_text = self.mouse_scroll_input_editor.as_ref(ctx).buffer_text(ctx);

                if buffer_text.parse::<f32>().is_ok_and(|parsed_multiplier| {
                    (MIN_MOUSE_SCROLL_MULTIPLIER..=MAX_MOUSE_SCROLL_MULTIPLIER)
                        .contains(&parsed_multiplier)
                }) {
                    self.valid_mouse_scroll_multiplier = true;
                    ctx.notify();
                } else {
                    self.valid_mouse_scroll_multiplier = false;
                    ctx.notify();
                }
            }
            EditorEvent::Enter | EditorEvent::Blurred => self.set_mouse_scroll_multiplier(ctx),
            EditorEvent::Escape => ctx.emit(FeaturesSettingsPageEvent::FocusModal),
            _ => {}
        }
    }

    pub(super) fn set_mouse_scroll_multiplier(&mut self, ctx: &mut ViewContext<Self>) {
        let user_input = self.mouse_scroll_input_editor.as_ref(ctx).buffer_text(ctx);
        let scroll_settings = ScrollSettings::handle(ctx);

        if let Ok(new_multiplier) = user_input.parse::<f32>() {
            let constrained_multiplier =
                new_multiplier.clamp(MIN_MOUSE_SCROLL_MULTIPLIER, MAX_MOUSE_SCROLL_MULTIPLIER);

            if constrained_multiplier != new_multiplier {
                self.mouse_scroll_input_editor.update(ctx, |editor, ctx| {
                    editor.set_buffer_text(format!("{constrained_multiplier}").as_str(), ctx);
                });
            }

            if *scroll_settings.as_ref(ctx).mouse_scroll_multiplier.value()
                == constrained_multiplier
            {
                return;
            }

            scroll_settings.update(ctx, |settings, ctx| {
                let _ = settings
                    .mouse_scroll_multiplier
                    .set_value(constrained_multiplier, ctx);
            });
        } else {
            // Fall back to the current setting value.
            self.mouse_scroll_input_editor.update(ctx, |editor, ctx| {
                editor.set_buffer_text(
                    format!(
                        "{}",
                        scroll_settings.as_ref(ctx).mouse_scroll_multiplier.value()
                    )
                    .as_str(),
                    ctx,
                );
            })
        }
    }

    pub(super) fn set_height_ratio(&mut self, ctx: &mut ViewContext<Self>) {
        let user_input = self.quake_mode_height_editor.as_ref(ctx).buffer_text(ctx);

        if let Ok(num) = user_input.parse() {
            KeysSettings::handle(ctx).update(ctx, |keys_settings, ctx| {
                keys_settings.set_quake_mode_width_or_height_and_write_to_user_defaults(
                    None,
                    Some(num),
                    ctx,
                )
            })
        }
    }

    pub(super) fn set_width_ratio(&mut self, ctx: &mut ViewContext<Self>) {
        let user_input = self.quake_mode_width_editor.as_ref(ctx).buffer_text(ctx);

        if let Ok(num) = user_input.parse::<usize>() {
            KeysSettings::handle(ctx).update(ctx, |keys_settings, ctx| {
                keys_settings.set_quake_mode_width_or_height_and_write_to_user_defaults(
                    Some(num as u8),
                    None,
                    ctx,
                );
            })
        }
    }

    pub(super) fn reset_size_percentage(&mut self, ctx: &mut ViewContext<Self>) {
        let default_size_percentage = DEFAULT_QUAKE_MODE_SIZE_PERCENTAGES
            .get(
                &KeysSettings::as_ref(ctx)
                    .quake_mode_settings
                    .value()
                    .active_pin_position,
            )
            .expect("Pin position should exist in default size percentages");

        self.quake_mode_height_editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(&format!("{}", default_size_percentage.height), ctx);
        });

        self.quake_mode_width_editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(&format!("{}", default_size_percentage.width), ctx);
        });

        KeysSettings::handle(ctx).update(ctx, |keys_settings, ctx| {
            keys_settings.set_quake_mode_width_or_height_and_write_to_user_defaults(
                Some(default_size_percentage.width),  /*width percentages*/
                Some(default_size_percentage.height), /*height percentages*/
                ctx,
            );
        });

        ctx.notify();
    }

    pub(super) fn reset_quake_mode_keybinding_editor(&mut self) {
        self.quake_mode_keybinding
            .unsaved_binding
            .clone_from(&self.quake_mode_keybinding.current_binding);
        self.quake_mode_keybinding_editor_state = KeybindingEditorState::Idle;
    }

    pub(super) fn enable_quake_mode_global_shortcut(&self, app: &mut AppContext) {
        if let Some(shortcut) = &self.quake_mode_keybinding.current_binding {
            app.register_global_shortcut(
                shortcut.clone(),
                "root_view:toggle_quake_mode_window",
                self.global_resource_handles.clone(),
            );
        }
    }

    pub(super) fn disable_quake_mode_global_shortcut(&self, app: &mut AppContext) {
        if let Some(shortcut) = &self.quake_mode_keybinding.current_binding {
            app.unregister_global_shortcut(shortcut);
        }
    }

    pub(super) fn reset_activation_hotkey_keybinding_editor(&mut self) {
        self.activation_hotkey_keybinding
            .unsaved_binding
            .clone_from(&self.activation_hotkey_keybinding.current_binding);
        self.activation_hotkey_keybinding_editor_state = KeybindingEditorState::Idle;
    }

    pub(super) fn enable_activation_hotkey_global_shortcut(&self, app: &mut AppContext) {
        if let Some(shortcut) = &self.activation_hotkey_keybinding.current_binding {
            app.register_global_shortcut(
                shortcut.clone(),
                "root_view:show_or_hide_non_quake_mode_windows",
                (),
            );
        }
    }

    pub(super) fn disable_activation_hotkey_global_shortcut(&self, app: &mut AppContext) {
        if let Some(shortcut) = &self.activation_hotkey_keybinding.current_binding {
            app.unregister_global_shortcut(shortcut);
        }
    }

    /// A lot of state needs to get updated here:
    ///   1. Settings
    ///   2. AppContext::disabled_key_bindings_windows
    ///   3. AppContext::global_shortcuts
    ///   4. self.quake_mode_keybinding and self.activation_hotkey_keybinding
    ///   5. quake_mode_keybinding_editor_state and activation_hotkey_keybinding_editor_state
    pub(super) fn set_global_hotkey_mode(
        &mut self,
        mode: &GlobalHotkeyMode,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.enable_key_bindings_dispatching();

        self.reset_quake_mode_keybinding_editor();
        self.reset_activation_hotkey_keybinding_editor();
        ctx.notify();

        KeysSettings::handle(ctx).update(ctx, |keys_settings, ctx| {
            keys_settings.set_global_hotkey_mode_and_write_to_user_defaults(mode, ctx);
        });

        self.disable_quake_mode_global_shortcut(ctx);
        self.disable_activation_hotkey_global_shortcut(ctx);

        match mode {
            GlobalHotkeyMode::Disabled => {}
            GlobalHotkeyMode::QuakeMode => {
                self.enable_quake_mode_global_shortcut(ctx);
            }
            GlobalHotkeyMode::ActivationHotkey => {
                self.enable_activation_hotkey_global_shortcut(ctx);
            }
        }
    }

    pub(in crate::settings_view) fn refresh_preferred_graphics_backend_dropdown(
        &mut self,
        ctx: &mut ViewContext<Self>,
    ) {
        self.graphics_backend_dropdown.update(ctx, |dropdown, ctx| {
            if let Some(window) = ctx.windows().platform_window(ctx.window_id()) {
                let mut items = vec![DropdownItem::new(
                    preferred_graphics_backend_label(None),
                    FeaturesPageAction::SetPreferredGraphicsBackend(None),
                )];
                items.extend(window.supported_backends().into_iter().map(|backend| {
                    DropdownItem::new(
                        backend.to_label(),
                        FeaturesPageAction::SetPreferredGraphicsBackend(Some(backend)),
                    )
                }));
                dropdown.set_items(items, ctx);
            }
            let gpu_settings = GPUSettings::as_ref(ctx);
            dropdown.set_selected_by_name(
                preferred_graphics_backend_label(*gpu_settings.preferred_backend),
                ctx,
            );
        });
    }

    /// Updates the state of the tab behavior dropdown based on the current tab behavior.
    pub(super) fn refresh_tab_behavior_dropdown(&mut self, ctx: &mut ViewContext<Self>) {
        self.tab_behavior_dropdown.update(ctx, |dropdown, ctx| {
            let mut items = vec![
                DropdownItem::new(
                    tab_behavior_dropdown_item_label(TabBehavior::Completions),
                    FeaturesPageAction::SetTabBehavior(TabBehavior::Completions),
                ),
                DropdownItem::new(
                    tab_behavior_dropdown_item_label(TabBehavior::Autosuggestions),
                    FeaturesPageAction::SetTabBehavior(TabBehavior::Autosuggestions),
                ),
            ];
            // We only show the "User defined" label if the user has manually edited their
            // Tab keybinding to neither completions nor autosuggestions. It's not a
            // selectable option from the dropdown.
            if matches!(*self.tab_behavior, TabBehavior::UserDefined) {
                items.push(DropdownItem::new(
                    tab_behavior_dropdown_item_label(TabBehavior::UserDefined),
                    FeaturesPageAction::SetTabBehavior(TabBehavior::UserDefined),
                ));
            }
            dropdown.set_items(items, ctx);
            dropdown
                .set_selected_by_name(tab_behavior_dropdown_item_label(*self.tab_behavior), ctx);
        });
    }

    /// Retrieves the current completions/autosuggestions keybindings, determines the
    /// current tab behavior, and updates the state on the view.
    ///
    /// Note that this method does not update the state of the tab behavior dropdown.
    /// To update that, use `refresh_tab_behavior_dropdown`.
    pub(super) fn refresh_tab_behavior_state(&mut self, ctx: &mut ViewContext<Self>) {
        // Get the current keybindings for opening the completions menu and inserting
        // autosuggestions.
        *self.completions_keystroke =
            keybinding_name_to_display_string(OPEN_COMPLETIONS_KEYBINDING_NAME, ctx)
                .unwrap_or_default();
        *self.autosuggestions_keystroke =
            keybinding_name_to_display_string(ACCEPT_AUTOSUGGESTION_KEYBINDING_NAME, ctx)
                .unwrap_or_default();

        // Determine the current tab behavior based on the user's keybindings.
        *self.tab_behavior = if self.completions_keystroke.to_uppercase() == TAB_KEYSTROKE_STR {
            TabBehavior::Completions
        } else if self.autosuggestions_keystroke.to_uppercase() == TAB_KEYSTROKE_STR {
            TabBehavior::Autosuggestions
        } else {
            TabBehavior::UserDefined
        };
    }

    /// Sets the keybindings for opening the completions menu and inserting autosuggestions
    /// when the user selects an option from the tab key behavior dropdown.
    pub(super) fn set_tab_behavior_setting(
        &mut self,
        tab_behavior: &TabBehavior,
        ctx: &mut ViewContext<Self>,
    ) {
        match tab_behavior {
            TabBehavior::Completions => {
                // Set the binding for opening completions to Tab. If accepting autosuggestions
                // was previously bound to Tab, unbind it. We unbind because autosuggestions
                // are accepted via right arrow by default, so we don't need another binding.
                if *self.autosuggestions_keystroke == TAB_KEYSTROKE_STR {
                    reset_keybinding_to_default(ACCEPT_AUTOSUGGESTION_KEYBINDING_NAME, ctx);
                }
                set_custom_keybinding(OPEN_COMPLETIONS_KEYBINDING_NAME, &TAB_KEYSTROKE, ctx);
            }
            TabBehavior::Autosuggestions => {
                // Set the binding for accepting autosuggestions to Tab. If opening completions
                // was previously bound to Tab, set it to ctrl-space.
                if *self.completions_keystroke == TAB_KEYSTROKE_STR {
                    set_custom_keybinding(
                        OPEN_COMPLETIONS_KEYBINDING_NAME,
                        &CTRL_SPACE_KEYSTROKE,
                        ctx,
                    );
                }
                set_custom_keybinding(ACCEPT_AUTOSUGGESTION_KEYBINDING_NAME, &TAB_KEYSTROKE, ctx);
            }
            // No-op if the user selects "User defined" from the dropdown.
            TabBehavior::UserDefined => {}
        }

        self.refresh_tab_behavior_state(ctx);
    }

    pub(super) fn set_new_tab_placement(
        &mut self,
        value: &NewTabPlacement,
        ctx: &mut ViewContext<Self>,
    ) {
        let _ = TabSettings::handle(ctx).update(ctx, |tab_settings, ctx| {
            tab_settings.new_tab_placement.set_value(*value, ctx)
        });
    }

    pub(super) fn update_default_session_mode_dropdown(
        dropdown: ViewHandle<FilterableDropdown<FeaturesPageAction>>,
        ctx: &mut ViewContext<Self>,
    ) {
        dropdown.update(
            ctx,
            |dropdown: &mut FilterableDropdown<FeaturesPageAction>, ctx| {
                let is_ai_enabled = AISettings::as_ref(ctx).is_any_ai_enabled(ctx);

                if is_ai_enabled {
                    dropdown.set_enabled(ctx);
                } else {
                    dropdown.set_disabled(ctx);
                }

                let ai_settings = AISettings::as_ref(ctx);
                let current_mode = ai_settings.default_session_mode(ctx);

                // Build items: skip DockerSandbox when its feature flag is disabled.
                let docker_sandbox_enabled = FeatureFlag::LocalDockerSandbox.is_enabled();
                let items: Vec<DropdownItem<FeaturesPageAction>> = DefaultSessionMode::iter()
                    .filter(|val| {
                        *val != DefaultSessionMode::DockerSandbox || docker_sandbox_enabled
                    })
                    // 去中心化分支:不再展示 Oz / Agent 选项。
                    .filter(|val| *val != DefaultSessionMode::AmbientAgent)
                    .map(|val| {
                        DropdownItem::new(
                            val.display_name(),
                            FeaturesPageAction::SetDefaultSessionMode(val),
                        )
                    })
                    .collect();

                dropdown.set_items(items, ctx);

                // Select the currently active item.
                let selected_name = current_mode.display_name().to_string();
                dropdown.set_selected_by_name(&selected_name, ctx);
            },
        );
    }

    pub(super) fn set_default_session_mode(
        &mut self,
        value: &DefaultSessionMode,
        ctx: &mut ViewContext<Self>,
    ) {
        AISettings::handle(ctx).update(ctx, |ai_settings, ctx| {
            report_if_error!(ai_settings
                .default_session_mode_internal
                .set_value(*value, ctx));
        });
    }
}
