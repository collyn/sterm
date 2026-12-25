//! Applying changed settings.

use super::*;

impl AppearanceSettingsPageView {
    pub(super) fn set_alt_screen_padding_editor_text(&mut self, ctx: &mut ViewContext<Self>) {
        if let AltScreenPaddingMode::Custom { uniform_padding } =
            *TerminalSettings::as_ref(ctx).alt_screen_padding
        {
            self.alt_screen_padding_editor.update(ctx, |editor, ctx| {
                let val = format!("{:.1}", uniform_padding.as_f32());
                editor.set_buffer_text(val.trim_end_matches(".0"), ctx);
            });
            ctx.notify();
        }
    }

    pub(super) fn handle_appearance_update(
        &mut self,
        handle: ModelHandle<Appearance>,
        event: &AppearanceEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            AppearanceEvent::MonospaceFontFamilyChanged { .. } => {
                self.update_font_dropdown(ctx);
            }
            AppearanceEvent::MonospaceFontSizeChanged { .. } => {
                let font_size = handle.as_ref(ctx).monospace_font_size();
                self.font_size_editor.update(ctx, move |editor, ctx| {
                    editor.set_buffer_text(&format!("{font_size}"), ctx);
                });
            }
            AppearanceEvent::MonospaceFontWeightChanged { .. } => {
                let font_weight = handle.as_ref(ctx).monospace_font_weight();
                self.font_weight_dropdown.update(ctx, |dropdown, ctx| {
                    dropdown.set_selected_by_name(font_weight.to_string(), ctx);
                });
            }
            AppearanceEvent::LineHeightRatioChanged { .. } => {
                let line_height_ratio = handle.as_ref(ctx).line_height_ratio();
                self.line_height_editor.update(ctx, move |editor, ctx| {
                    editor.set_buffer_text(&format!("{line_height_ratio}"), ctx);
                });
            }
            AppearanceEvent::UiFontSizeChanged { .. } => {
                let ui_font_size = *FontSettings::as_ref(ctx).ui_font_size;
                let target = format!("{ui_font_size}");
                let current = self.ui_font_size_editor.as_ref(ctx).buffer_text(ctx);
                if current != target {
                    self.ui_font_size_editor.update(ctx, move |editor, ctx| {
                        editor.set_buffer_text(&target, ctx);
                    });
                }
            }
            AppearanceEvent::UiFontFamilyChanged { .. } => {
                self.update_font_dropdown(ctx);
            }
            _ => {}
        }

        ctx.notify();
    }

    pub(super) fn handle_prompt_update(
        &mut self,
        _prompt: ModelHandle<Prompt>,
        _event: &PromptEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        self.context_chips = Self::get_context_chip_renderers(ctx);
    }

    pub(super) fn handle_alt_screen_padding_editor_event(
        &mut self,
        event: &EditorEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            EditorEvent::Edited(EditOrigin::UserTyped | EditOrigin::UserInitiated) => {
                let buffer_text = self.alt_screen_padding_editor.as_ref(ctx).buffer_text(ctx);

                if let Ok(padding) = buffer_text.parse::<f32>() {
                    if padding >= 0. {
                        TerminalSettings::handle(ctx).update(ctx, |terminal_settings, ctx| {
                            let new_mode = AltScreenPaddingMode::Custom {
                                uniform_padding: padding.into_pixels(),
                            };
                            report_if_error!(terminal_settings
                                .alt_screen_padding
                                .set_value(new_mode, ctx));
                            send_telemetry_from_ctx!(
                                TelemetryEvent::UpdateAltScreenPaddingMode { new_mode },
                                ctx
                            );
                        });
                    }
                }

                ctx.notify();
            }
            EditorEvent::Escape | EditorEvent::Blurred | EditorEvent::Enter => {
                self.set_alt_screen_padding_editor_text(ctx);
                ctx.emit(SettingsPageEvent::FocusModal)
            }
            _ => {}
        }
    }

    pub fn handle_font_size_editor_event(
        &mut self,
        event: &EditorEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            EditorEvent::Blurred | EditorEvent::Enter => self.set_font_size(ctx),
            EditorEvent::Escape => ctx.emit(SettingsPageEvent::FocusModal),
            _ => {}
        }
    }

    pub fn handle_notebook_font_size_editor_event(
        &mut self,
        event: &EditorEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            EditorEvent::Blurred | EditorEvent::Enter => self.set_notebook_font_size(ctx),
            EditorEvent::Escape => ctx.emit(SettingsPageEvent::FocusModal),
            _ => {}
        }
    }

    pub fn handle_ui_font_size_editor_event(
        &mut self,
        event: &EditorEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            EditorEvent::Blurred | EditorEvent::Enter => self.set_ui_font_size_setting(ctx),
            EditorEvent::Escape => ctx.emit(SettingsPageEvent::FocusModal),
            _ => {}
        }
    }

    pub fn handle_line_editor_event(&mut self, event: &EditorEvent, ctx: &mut ViewContext<Self>) {
        match event {
            EditorEvent::Blurred | EditorEvent::Enter => self.set_line_height_ratio(ctx),
            EditorEvent::Escape => ctx.emit(SettingsPageEvent::FocusModal),
            _ => {}
        }
    }

    /// Updates the prompt that is shown when PS1 is selected, in the 'Prompt' section.
    pub(in crate::settings_view) fn set_ps1_info(
        &mut self,
        ps1_grid_info: Option<(BlockGrid, SizeInfo)>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.ps1_grid_info = ps1_grid_info;
        ctx.notify();
    }

    pub(super) fn update_new_windows_num_columns(
        &mut self,
        blurred: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let user_input = self.new_window_columns_editor.as_ref(ctx).buffer_text(ctx);
        if let Some(columns) = Self::parse_new_window_size(user_input) {
            self.valid_new_window_columns = true;
            if blurred {
                self.set_new_windows_num_columns(columns, ctx);
            }
        } else {
            self.valid_new_window_columns = false;
            if blurred {
                let window_settings: &WindowSettings = WindowSettings::as_ref(ctx);
                // Revert to the saved value
                self.set_new_windows_num_columns(
                    *window_settings.new_windows_num_columns.value(),
                    ctx,
                );
            }
        }
        if blurred {
            ctx.focus_self();
        }
        ctx.notify();
    }

    pub(super) fn update_new_windows_num_rows(
        &mut self,
        blurred: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let user_input = self.new_window_rows_editor.as_ref(ctx).buffer_text(ctx);
        if let Some(rows) = Self::parse_new_window_size(user_input) {
            self.valid_new_window_rows = true;
            if blurred {
                self.set_new_windows_num_rows(rows, ctx);
            }
        } else {
            self.valid_new_window_rows = false;
            if blurred {
                let window_settings: &WindowSettings = WindowSettings::as_ref(ctx);
                // Revert to the saved value
                self.set_new_windows_num_columns(
                    *window_settings.new_windows_num_columns.value(),
                    ctx,
                );
            }
        }
        if blurred {
            ctx.focus_self();
        }
        ctx.notify();
    }

    pub(super) fn set_font_size(&mut self, ctx: &mut ViewContext<Self>) {
        let user_input = self.font_size_editor.as_ref(ctx).buffer_text(ctx);
        if let Ok(num) = user_input.parse::<usize>() {
            if (MIN_FONT_SIZE..=MAX_FONT_SIZE).contains(&num) {
                FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
                    report_if_error!(font_settings
                        .monospace_font_size
                        .set_value(num as f32, ctx,));
                });
            }
        }
    }

    pub fn set_font_weight(&mut self, value: Weight, ctx: &mut ViewContext<Self>) {
        FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
            report_if_error!(font_settings.monospace_font_weight.set_value(value, ctx))
        });
    }

    pub(super) fn set_notebook_font_size(&mut self, ctx: &mut ViewContext<Self>) {
        let user_input = self.notebook_font_size_editor.as_ref(ctx).buffer_text(ctx);
        if let Ok(num) = user_input.parse::<usize>() {
            if (MIN_FONT_SIZE..=MAX_FONT_SIZE).contains(&num) {
                FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
                    report_if_error!(font_settings.notebook_font_size.set_value(num as f32, ctx,));
                });
            }
        }
    }

    pub(super) fn set_opacity(
        &mut self,
        opacity_value: f32,
        should_set_defaults: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if should_set_defaults {
            send_telemetry_from_ctx!(
                TelemetryEvent::SetOpacity {
                    opacity: opacity_value as u8
                },
                ctx
            );
        }
        WindowSettings::handle(ctx).update(ctx, |window_settings, ctx| {
            report_if_error!(window_settings
                .background_opacity
                .set_value(opacity_value as u8, ctx));
        });
        ctx.notify();
    }

    pub(super) fn set_blur(
        &mut self,
        blur_value: f32,
        should_set_defaults: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if should_set_defaults {
            send_telemetry_from_ctx!(
                TelemetryEvent::SetBlurRadius {
                    blur_radius: blur_value as u8
                },
                ctx
            );
        }

        ctx.windows()
            .set_all_windows_background_blur_radius(blur_value as u8);

        WindowSettings::handle(ctx).update(ctx, |window_settings, ctx| {
            report_if_error!(window_settings
                .background_blur_radius
                .set_value(blur_value as u8, ctx));
        });
        ctx.notify()
    }

    pub(super) fn reset_line_height_ratio(&mut self, ctx: &mut ViewContext<Self>) {
        self.line_height_editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(&format!("{DEFAULT_UI_LINE_HEIGHT_RATIO}"), ctx);
        });

        send_telemetry_from_ctx!(
            TelemetryEvent::SetLineHeight {
                new_value: DEFAULT_UI_LINE_HEIGHT_RATIO
            },
            ctx
        );

        FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
            report_if_error!(font_settings
                .line_height_ratio
                .set_value(DEFAULT_UI_LINE_HEIGHT_RATIO, ctx));
        });
    }

    pub(super) fn set_line_height_ratio(&mut self, ctx: &mut ViewContext<Self>) {
        let user_input = self.line_height_editor.as_ref(ctx).buffer_text(ctx);
        let Ok(new_line_height) = user_input.parse::<f32>() else {
            return;
        };

        let appearance = Appearance::as_ref(ctx);
        let current_line_height = appearance.ui_builder().line_height_ratio();

        if (current_line_height - new_line_height).abs() > f32::EPSILON {
            send_telemetry_from_ctx!(
                TelemetryEvent::SetLineHeight {
                    new_value: new_line_height
                },
                ctx
            );

            if (MIN_LINE_SPACING..=MAX_LINE_SPACING).contains(&new_line_height) {
                FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
                    report_if_error!(font_settings
                        .line_height_ratio
                        .set_value(new_line_height, ctx));
                });
            }
        }
    }

    pub fn toggle_open_windows_at_custom_size(&mut self, ctx: &mut ViewContext<Self>) {
        WindowSettings::handle(ctx).update(ctx, |window_settings, ctx| {
            let current_val = window_settings.open_windows_at_custom_size.value();
            let new_val: bool = !current_val;
            send_telemetry_from_ctx!(
                TelemetryEvent::ToggleNewWindowsAtCustomSize { enabled: new_val },
                ctx
            );
            report_if_error!(window_settings
                .open_windows_at_custom_size
                .set_value(new_val, ctx));
        });
        ctx.notify();
    }

    pub(super) fn set_new_windows_num_columns(
        &mut self,
        columns: u16,
        ctx: &mut ViewContext<Self>,
    ) {
        WindowSettings::handle(ctx).update(ctx, |window_settings, ctx| {
            send_telemetry_from_ctx!(TelemetryEvent::SetNewWindowsAtCustomSize, ctx);
            report_if_error!(window_settings
                .new_windows_num_columns
                .set_value(columns, ctx));
        });
    }

    pub(super) fn set_new_windows_num_rows(&mut self, rows: u16, ctx: &mut ViewContext<Self>) {
        WindowSettings::handle(ctx).update(ctx, |window_settings, ctx| {
            send_telemetry_from_ctx!(TelemetryEvent::SetNewWindowsAtCustomSize, ctx);
            report_if_error!(window_settings.new_windows_num_rows.set_value(rows, ctx));
        });
    }

    #[cfg_attr(target_family = "wasm", allow(dead_code))]
    pub fn set_system_fonts(
        &mut self,
        available_families: Vec<(Option<FamilyId>, FontInfo)>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.available_families = available_families
            .into_iter()
            .map(|(family_id, font_info)| {
                let font_type = if font_info.is_monospace {
                    FontType::Monospace
                } else {
                    FontType::Any
                };
                (font_info.family_name, (family_id, font_type))
            })
            .collect();

        // Add Hack font to the available monospace families so user could switch back to it.
        if let Some(family_id) = ctx
            .font_cache()
            .family_id_for_name(DEFAULT_MONOSPACE_FONT_NAME)
        {
            self.available_families.insert(
                String::from(DEFAULT_MONOSPACE_FONT_NAME),
                (Some(family_id), FontType::Monospace),
            );
        }

        self.update_font_dropdown(ctx);
    }

    pub fn set_font_family(&mut self, name: &str, ctx: &mut ViewContext<Self>) {
        FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
            report_if_error!(font_settings
                .monospace_font_name
                .set_value(name.to_string(), ctx));
            if *font_settings.match_ai_font_to_terminal_font.value() {
                report_if_error!(font_settings.ai_font_name.set_value(name.to_string(), ctx))
            }
        });
    }

    pub fn toggle_match_ai_font_to_terminal_font(&mut self, ctx: &mut ViewContext<Self>) {
        FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
            report_if_error!(font_settings
                .match_ai_font_to_terminal_font
                .toggle_and_save_value(ctx));
            if *font_settings.match_ai_font_to_terminal_font.value() {
                let font_name = font_settings.monospace_font_name.value().clone();
                self.ai_font_family_dropdown.update(ctx, |dropdown, ctx| {
                    dropdown.clear_filter(ctx);
                });
                report_if_error!(font_settings.ai_font_name.set_value(font_name, ctx))
            }
        });
    }

    pub fn set_ai_font_family(&mut self, name: &str, ctx: &mut ViewContext<Self>) {
        FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
            report_if_error!(font_settings.ai_font_name.set_value(name.to_string(), ctx))
        });
    }

    pub(super) fn set_ui_font_family_setting(&mut self, name: &str, ctx: &mut ViewContext<Self>) {
        FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
            report_if_error!(font_settings.ui_font_name.set_value(name.to_string(), ctx));
        });
    }

    pub(super) fn set_ui_font_size_setting(&mut self, ctx: &mut ViewContext<Self>) {
        let user_input = self.ui_font_size_editor.as_ref(ctx).buffer_text(ctx);
        if let Ok(num) = user_input.parse::<f32>() {
            let clamped = num.clamp(UI_FONT_SIZE_MIN, UI_FONT_SIZE_MAX);
            FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
                report_if_error!(font_settings.ui_font_size.set_value(clamped, ctx));
            });
        }
    }

    pub(super) fn set_thin_strokes(&mut self, value: &ThinStrokes, ctx: &mut ViewContext<Self>) {
        FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
            match font_settings.use_thin_strokes.set_value(*value, ctx) {
                Ok(_) => {
                    send_telemetry_from_ctx!(
                        TelemetryEvent::ThinStrokesSettingChanged { new_value: *value },
                        ctx
                    );
                }
                Err(e) => {
                    report_error!(e);
                }
            }
        });
    }

    pub fn toggle_jump_to_bottom_of_block_button(&mut self, ctx: &mut ViewContext<Self>) {
        let block_list_settings = BlockListSettings::handle(ctx);
        let new_value = {
            !*block_list_settings
                .as_ref(ctx)
                .show_jump_to_bottom_of_block_button
                .value()
        };
        send_telemetry_from_ctx!(
            TelemetryEvent::ToggleJumpToBottomofBlockButton { enabled: new_value },
            ctx
        );
        ctx.update_model(&block_list_settings, move |block_list_settings, ctx| {
            report_if_error!(block_list_settings
                .show_jump_to_bottom_of_block_button
                .set_value(new_value, ctx));
        });
    }

    pub fn toggle_show_block_dividers(&mut self, ctx: &mut ViewContext<Self>) {
        let block_list_settings = BlockListSettings::handle(ctx);
        let new_value = { !*block_list_settings.as_ref(ctx).show_block_dividers.value() };
        send_telemetry_from_ctx!(
            TelemetryEvent::ToggleShowBlockDividers { enabled: new_value },
            ctx
        );
        ctx.update_model(&block_list_settings, move |block_list_settings, ctx| {
            report_if_error!(block_list_settings
                .show_block_dividers
                .set_value(new_value, ctx));
        });
    }

    pub fn toggle_compact_mode(&mut self, ctx: &mut ViewContext<Self>) {
        TerminalSettings::handle(ctx).update(ctx, |terminal_settings, ctx| {
            let current_value = *terminal_settings.spacing_mode.value();
            report_if_error!(terminal_settings
                .spacing_mode
                .set_value(current_value.other_mode(), ctx));
        });
    }

    pub fn toggle_cursor_blink(&mut self, ctx: &mut ViewContext<Self>) {
        AppEditorSettings::handle(ctx).update(ctx, |me, ctx| {
            me.toggle_cursor_blink(ctx);
        })
    }

    pub fn toggle_respect_system_theme(&mut self, ctx: &mut ViewContext<Self>) {
        ThemeSettings::handle(ctx).update(ctx, |theme_settings, ctx| {
            report_if_error!(theme_settings.use_system_theme.toggle_and_save_value(ctx));
        });
        ctx.notify();
    }

    pub fn toggle_dim_inactive_panes(&mut self, ctx: &mut ViewContext<Self>) {
        PaneSettings::handle(ctx).update(ctx, |pane_settings, ctx| {
            match pane_settings
                .should_dim_inactive_panes
                .toggle_and_save_value(ctx)
            {
                Ok(new_value) => {
                    send_telemetry_from_ctx!(
                        TelemetryEvent::ToggleDimInactivePanes { enabled: new_value },
                        ctx
                    );
                }
                Err(e) => {
                    report_error!(e);
                }
            }
        });
    }

    pub fn toggle_blur_texture(&mut self, ctx: &mut ViewContext<Self>) {
        let blur_enabled = WindowSettings::handle(ctx).read(ctx, |window_settings, _ctx| {
            *window_settings.background_blur_texture.value()
        });
        ctx.windows()
            .set_all_windows_background_blur_texture(!blur_enabled);
        WindowSettings::handle(ctx).update(ctx, |window_settings, ctx| {
            report_if_error!(window_settings
                .background_blur_texture
                .toggle_and_save_value(ctx));
        });
        ctx.notify();
    }

    pub fn toggle_left_panel_visibility(&mut self, ctx: &mut ViewContext<Self>) {
        WindowSettings::handle(ctx).update(ctx, |window_settings, ctx| {
            report_if_error!(window_settings
                .left_panel_visibility_across_tabs
                .toggle_and_save_value(ctx));
        });
        ctx.notify();
    }

    pub fn set_input_mode(
        &mut self,
        new_mode: InputMode,
        from_binding: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let old_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
        send_telemetry_from_ctx!(TelemetryEvent::InputModeChanged { old_mode, new_mode }, ctx);
        InputModeSettings::handle(ctx).update(ctx, |input_mode, ctx| {
            report_if_error!(input_mode.input_mode.set_value(new_mode, ctx));
        });
        let item_name = Self::input_mode_dropdown_item_label(new_mode);

        if from_binding {
            // If this update is from a command palette action, we need to update the dropdown
            // If not, we can't update it because there is a circular view reference, but the dropdown
            // will update it itself.  Not great state management - I think ideally the dropdowns would have
            // a model they are listening to.
            self.input_mode_dropdown.update(ctx, |input_dropdown, ctx| {
                input_dropdown.set_selected_by_name(item_name, ctx);
                ctx.notify();
            });
        }
    }

    pub(super) fn set_input_type(&mut self, new_type: InputBoxType, ctx: &mut ViewContext<Self>) {
        let old_type = InputSettings::as_ref(ctx).input_type(ctx);

        if old_type != new_type {
            InputSettings::handle(ctx).update(ctx, |input_type_settings, ctx| {
                report_if_error!(input_type_settings.input_box_type.set_value(new_type, ctx));
            });
            self.input_type_radio_state
                .set_selected_idx(new_type as usize);

            let is_udi_enabled = new_type == InputBoxType::Universal;
            send_telemetry_from_ctx!(
                TelemetryEvent::InputUXModeChanged {
                    is_udi_enabled,
                    origin: InputUXChangeOrigin::Settings
                },
                ctx
            );

            // Selecting classic mode must also enable honor_ps1 so the mode takes
            // effect immediately (input_type() requires honor_ps1 to return classic).
            SessionSettings::handle(ctx).update(ctx, |session_settings, ctx| {
                report_if_error!(session_settings
                    .honor_ps1
                    .set_value(new_type == InputBoxType::Classic, ctx));
            });

            ctx.notify();
        }
    }

    pub(super) fn set_language(&mut self, new_lang: Language, ctx: &mut ViewContext<Self>) {
        let prev_lang = *LanguageSettings::as_ref(ctx).language;
        LanguageSettings::handle(ctx).update(ctx, |language_settings, ctx| {
            report_if_error!(language_settings.language.set_value(new_lang, ctx));
        });
        match new_lang.to_locale_str() {
            Some(locale) => crate::i18n::set_locale(locale),
            None => crate::i18n::reset_to_system_locale(),
        }

        if prev_lang == new_lang {
            return;
        }

        let dialog = warpui::modals::AlertDialogWithCallbacks::for_app(
            crate::t!("language-restart-required-title"),
            crate::t!("language-restart-required-body"),
            vec![warpui::modals::ModalButton::for_app(
                crate::t!("common-ok"),
                |_app| {},
            )],
            |_app| {},
        );
        let window_id = ctx.window_id();
        let workspace = ctx
            .views_of_type::<crate::workspace::Workspace>(window_id)
            .and_then(|workspaces| workspaces.first().cloned());
        if let Some(workspace) = workspace {
            workspace.update(ctx, |view, ctx| {
                view.show_native_modal(dialog, ctx);
            });
        } else {
            log::warn!("[i18n] no Workspace view in window {window_id:?} to show restart notice");
        }
    }

    pub(super) fn set_app_icon(&mut self, new_icon: AppIcon, ctx: &mut ViewContext<Self>) {
        AppIconSettings::handle(ctx).update(ctx, |app_icon_settings, ctx| {
            report_if_error!(app_icon_settings.app_icon.set_value(new_icon, ctx));
            send_telemetry_from_ctx!(
                TelemetryEvent::AppIconSelection {
                    icon: new_icon.to_string(),
                },
                ctx
            );
        });
    }

    pub(super) fn set_cursor_type(
        &mut self,
        new_cursor_type: CursorDisplayType,
        ctx: &mut ViewContext<Self>,
    ) {
        AppEditorSettings::handle(ctx).update(ctx, |app_editor_settings, ctx| {
            report_if_error!(app_editor_settings
                .cursor_display_type
                .set_value(new_cursor_type, ctx));
            send_telemetry_from_ctx!(
                TelemetryEvent::CursorDisplayType {
                    cursor: new_cursor_type.to_string(),
                },
                ctx
            );
        });
    }

    pub(super) fn toggle_all_available_fonts(&mut self, ctx: &mut ViewContext<Self>) {
        self.view_font_type = self.view_font_type.toggle();
        self.update_font_dropdown(ctx);
    }

    pub(super) fn toggle_tab_indicators(&mut self, ctx: &mut ViewContext<Self>) {
        let tab_settings = TabSettings::handle(ctx);
        let new_value = { !*tab_settings.as_ref(ctx).show_indicators.value() };

        ctx.update_model(&tab_settings, move |tab_settings, ctx| {
            report_if_error!(tab_settings.show_indicators.set_value(new_value, ctx));
        });

        send_telemetry_from_ctx!(
            TelemetryEvent::ToggleTabIndicators { enabled: new_value },
            ctx
        );
    }

    pub(super) fn toggle_show_code_review_button(&mut self, ctx: &mut ViewContext<Self>) {
        let tab_settings = TabSettings::handle(ctx);
        let new_value = !*tab_settings.as_ref(ctx).show_code_review_button.value();

        ctx.update_model(&tab_settings, move |tab_settings, ctx| {
            report_if_error!(tab_settings
                .show_code_review_button
                .set_value(new_value, ctx));
        });
    }

    pub(super) fn toggle_preserve_active_tab_color(&mut self, ctx: &mut ViewContext<Self>) {
        let tab_settings = TabSettings::handle(ctx);
        let new_value = !*tab_settings.as_ref(ctx).preserve_active_tab_color.value();

        ctx.update_model(&tab_settings, move |tab_settings, ctx| {
            report_if_error!(tab_settings
                .preserve_active_tab_color
                .set_value(new_value, ctx));
        });

        send_telemetry_from_ctx!(
            TelemetryEvent::TogglePreserveActiveTabColor { enabled: new_value },
            ctx
        );
    }

    pub(super) fn toggle_vertical_tabs(&mut self, ctx: &mut ViewContext<Self>) {
        let tab_settings = TabSettings::handle(ctx);
        let new_value = !*tab_settings.as_ref(ctx).use_vertical_tabs.value();

        ctx.update_model(&tab_settings, move |tab_settings, ctx| {
            report_if_error!(tab_settings.use_vertical_tabs.set_value(new_value, ctx));
        });
    }

    pub(super) fn toggle_show_vertical_tab_panel_in_restored_windows(
        &mut self,
        ctx: &mut ViewContext<Self>,
    ) {
        TabSettings::handle(ctx).update(ctx, |settings, ctx| {
            report_if_error!(settings
                .show_vertical_tab_panel_in_restored_windows
                .toggle_and_save_value(ctx));
        });
    }

    pub(super) fn toggle_show_title_bar_search_bar(&mut self, ctx: &mut ViewContext<Self>) {
        TabSettings::handle(ctx).update(ctx, |settings, ctx| {
            report_if_error!(settings
                .show_title_bar_search_bar
                .toggle_and_save_value(ctx));
        });
    }

    pub(super) fn toggle_use_latest_user_prompt_as_conversation_title_in_tab_names(
        &mut self,
        ctx: &mut ViewContext<Self>,
    ) {
        TabSettings::handle(ctx).update(ctx, |settings, ctx| {
            report_if_error!(settings
                .use_latest_user_prompt_as_conversation_title_in_tab_names
                .toggle_and_save_value(ctx));
        });
    }

    /// Set the workspace decoration visibility to a particular value.
    pub(super) fn set_workspace_decoration_visibility(
        &mut self,
        new_value: WorkspaceDecorationVisibility,
        ctx: &mut ViewContext<Self>,
    ) {
        let previous_value = TabSettings::handle(ctx).update(ctx, |tab_settings, ctx| {
            let prev_value = *tab_settings.workspace_decoration_visibility.value();
            report_if_error!(tab_settings
                .workspace_decoration_visibility
                .set_value(new_value, ctx));
            prev_value
        });
        send_telemetry_from_ctx!(
            TelemetryEvent::ToggleWorkspaceDecorationVisibility {
                previous_value,
                new_value
            },
            ctx
        );
    }

    /// Toggle among the supported workspace decoration visibility values.
    pub(super) fn toggle_workspace_decoration_visiblity(&mut self, ctx: &mut ViewContext<Self>) {
        let (new_value, previous_value) =
            TabSettings::handle(ctx).update(ctx, |tab_settings, ctx| {
                let previous_value = *tab_settings.workspace_decoration_visibility.value();
                let new_value = previous_value.toggled();
                report_if_error!(tab_settings
                    .workspace_decoration_visibility
                    .set_value(new_value, ctx));
                (new_value, previous_value)
            });
        send_telemetry_from_ctx!(
            TelemetryEvent::ToggleWorkspaceDecorationVisibility {
                previous_value,
                new_value
            },
            ctx
        );
    }

    pub(super) fn handle_directory_color_add_picker_event(
        &mut self,
        event: &DirectoryColorAddPickerEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            DirectoryColorAddPickerEvent::Selected(path) => {
                add_directory_tab_color_path(path.clone(), ctx);
            }
            DirectoryColorAddPickerEvent::RequestAddFromFilePicker => {
                open_directory_tab_color_folder_picker(ctx);
            }
        }
    }

    pub(super) fn handle_tab_settings_event(
        &mut self,
        event: &TabSettingsChangedEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        if let TabSettingsChangedEvent::WorkspaceDecorationVisibility { .. } = event {
            let value = TabSettings::as_ref(ctx).workspace_decoration_visibility;
            let name = Self::workspace_decoration_visibility_dropdown_item_label(value);
            self.workspace_decorations_dropdown
                .update(ctx, |dropdown, ctx| {
                    dropdown.set_selected_by_name(name, ctx);
                });
        }
        if let TabSettingsChangedEvent::DirectoryTabColors { .. } = event {
            let count = directory_tab_colors(ctx).len();
            self.color_picker_dot_states.resize_with(count, || {
                (0..TAB_COLOR_OPTIONS.len() + 1)
                    .map(|_| MouseStateHandle::default())
                    .collect()
            });
            self.directory_tab_color_delete_buttons = build_directory_delete_buttons(ctx);
        }
        ctx.notify();
    }

    pub(super) fn toggle_ligature_rendering(&mut self, ctx: &mut ViewContext<Self>) {
        if FeatureFlag::Ligatures.is_enabled() {
            let ligature_settings = LigatureSettings::handle(ctx);
            let new_value = !*ligature_settings
                .as_ref(ctx)
                .ligature_rendering_enabled
                .value();

            ligature_settings.update(ctx, |settings, ctx| {
                report_if_error!(settings
                    .ligature_rendering_enabled
                    .set_value(new_value, ctx));
            });

            send_telemetry_from_ctx!(
                TelemetryEvent::ToggleLigatureRendering { enabled: new_value },
                ctx
            );
        }
    }

    pub fn toggle_input_mode(&mut self, ctx: &mut ViewContext<Self>) {
        // Get the current input type
        let current_type = InputSettings::as_ref(ctx).input_type(ctx);

        // Toggle between Universal and Classic
        let new_type = match current_type {
            InputBoxType::Universal => InputBoxType::Classic,
            InputBoxType::Classic => InputBoxType::Universal,
        };

        // Update the setting
        self.set_input_type(new_type, ctx);
    }

    pub fn update_tab_close_button_position(
        &mut self,
        position: TabCloseButtonPosition,
        ctx: &mut ViewContext<Self>,
    ) {
        TabSettings::handle(ctx).update(ctx, |tab_settings, ctx| {
            report_if_error!(tab_settings.close_button_position.set_value(position, ctx));
        });
        send_telemetry_from_ctx!(
            TelemetryEvent::TabCloseButtonPositionUpdated { position },
            ctx
        );
        ctx.notify();
    }
}
