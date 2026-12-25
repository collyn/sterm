//! Block, cursor and remaining settings.

use super::*;

#[derive(Default)]
pub(super) struct PromptWidget {
    pub(super) button_mouse_state: MouseStateHandle,
}

impl SettingsWidget for PromptWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "prompt ps1 terminal warp shell custom"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let session_settings = SessionSettings::as_ref(app);
        let honor_ps1 = *session_settings.honor_ps1;
        let background = internal_colors::fg_overlay_1(appearance.theme());

        let body = if honor_ps1 {
            // TODO: we should render something else when the grid info isn't available.
            if let Some((grid, size_info)) = &view.ps1_grid_info {
                let left_padding = size_info.padding_x_px();
                let prompt_grid = BlockGridElement::new(
                    grid,
                    appearance,
                    *FontSettings::as_ref(app).enforce_minimum_contrast,
                    ObfuscateSecrets::No,
                    *size_info,
                )
                .finish();

                Flex::row()
                    .with_main_axis_size(MainAxisSize::Max)
                    .with_child(
                        Clipped::new(
                            Container::new(prompt_grid)
                                // Remove any left-padding built into the prompt to make sure it's
                                // left-aligned with the title.
                                .with_padding_left(-left_padding.as_f32())
                                .finish(),
                        )
                        .finish(),
                    )
                    .finish()
            } else {
                Empty::new().finish()
            }
        } else {
            Wrap::row()
                .with_children(view.context_chips.iter().map(|renderer| {
                    Container::new(renderer.render_unused(ChipDragState::Undraggable, appearance))
                        .with_margin_right(4.)
                        .finish()
                }))
                .with_run_spacing(4.)
                .finish()
        };

        Hoverable::new(self.button_mouse_state.clone(), |hover_state| {
            let (border_color, border_width) = match hover_state.is_hovered() {
                true => (appearance.theme().accent(), 1.0),
                false => (appearance.theme().accent(), 0.0),
            };

            Container::new(body)
                .with_background(background)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(8.)))
                .with_border(Border::all(border_width).with_border_fill(border_color))
                .with_horizontal_padding(24. - border_width)
                .with_vertical_padding(12. - border_width)
                .with_margin_right(4.)
                .with_margin_bottom(16.)
                .finish()
        })
        .with_cursor(Cursor::PointingHand)
        .on_click(|ctx, _, _| {
            ctx.dispatch_typed_action(WorkspaceAction::OpenPromptEditor {
                open_source: PromptEditorOpenSource::AppearancePage,
            })
        })
        .finish()
    }
}

#[derive(Default)]
pub(super) struct FocusFollowsMouseWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for FocusFollowsMouseWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "focus follows mouse"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-pane-focus-follows-mouse-label"),
            None,
            LocalOnlyIconState::for_setting(
                FocusPaneOnHover::storage_key(),
                FocusPaneOnHover::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*PaneSettings::as_ref(app).focus_panes_on_hover)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::ToggleFocusPaneOnHover);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct CompactModeWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for CompactModeWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "compact mode spacing padding"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let is_compact_mode = matches!(
            TerminalSettings::as_ref(app).spacing_mode.value(),
            SpacingMode::Compact
        );

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-block-compact-label"),
            None,
            LocalOnlyIconState::for_setting(
                Spacing::storage_key(),
                Spacing::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(is_compact_mode)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::ToggleCompactMode);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct JumpToBottomOfBlockWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for JumpToBottomOfBlockWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "jump to bottom of block button"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let block_list_settings = BlockListSettings::as_ref(app);
        let enabled = block_list_settings
            .show_jump_to_bottom_of_block_button
            .value();
        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-block-jump-bottom-label"),
            None,
            LocalOnlyIconState::for_setting(
                ShowJumpToBottomOfBlockButton::storage_key(),
                ShowJumpToBottomOfBlockButton::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*enabled)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(
                        AppearancePageAction::ToggleJumpToBottomOfBlockButton,
                    );
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct ShowBlockDividersWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for ShowBlockDividersWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "show block dividers"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let block_list_settings = BlockListSettings::as_ref(app);
        let enabled = block_list_settings.show_block_dividers.value();
        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-block-show-dividers-label"),
            None,
            LocalOnlyIconState::for_setting(
                ShowBlockDividers::storage_key(),
                ShowBlockDividers::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*enabled)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::ToggleShowBlockDividers);
                })
                .finish(),
            None,
        )
    }
}

pub(super) struct CursorTypeWidget {
    pub(super) radio_state: RadioButtonStateHandle,
    pub(super) radio_buttons_states: Vec<MouseStateHandle>,
}

impl Default for CursorTypeWidget {
    fn default() -> Self {
        Self {
            radio_state: Default::default(),
            radio_buttons_states: all::<CursorDisplayType>()
                .map(|_| Default::default())
                .collect(),
        }
    }
}

impl SettingsWidget for CursorTypeWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "cursor shape cursor type block bar beam underline"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let settings = AppEditorSettings::as_ref(app);
        let cursor_display_type = &settings.cursor_display_type;

        let cursor_display_types: Vec<CursorDisplayType> = all::<CursorDisplayType>().collect();

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-cursor-type-label"),
            None,
            LocalOnlyIconState::for_setting(
                CursorBlinkEnabled::storage_key(),
                CursorBlinkEnabled::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .radio_buttons(
                    self.radio_buttons_states.clone(),
                    cursor_display_types
                        .iter()
                        .map(|x| RadioButtonItem::text(x.to_string()))
                        .collect(),
                    self.radio_state.clone(),
                    Some(cursor_display_type.value().to_index()),
                    appearance.ui_font_size(),
                    RadioButtonLayout::Row,
                )
                .on_change(Rc::new(move |ctx, _, index| {
                    if let Some(index) = index {
                        ctx.dispatch_typed_action(AppearancePageAction::SetCursorType(
                            CursorDisplayType::nth(index).expect("Cursor does not exist"),
                        ));
                    }
                }))
                .build()
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct BlinkingCursorWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for BlinkingCursorWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "blinking cursor"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let settings = AppEditorSettings::as_ref(app);
        let cursor_blink = &settings.cursor_blink;
        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-cursor-blink-label"),
            None,
            LocalOnlyIconState::for_setting(
                CursorBlinkEnabled::storage_key(),
                CursorBlinkEnabled::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(cursor_blink.value() == &CursorBlink::Enabled)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::ToggleCursorBlink);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct ShowTitleBarSearchBarWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for ShowTitleBarSearchBarWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "title bar search bar palette session agent vertical tabs"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let tab_settings = TabSettings::as_ref(app);

        render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-tab-show-title-bar-search-bar-label"),
            None,
            LocalOnlyIconState::for_setting(
                ShowTitleBarSearchBar::storage_key(),
                ShowTitleBarSearchBar::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(*tab_settings.show_title_bar_search_bar)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(AppearancePageAction::ToggleShowTitleBarSearchBar);
                })
                .finish(),
            Some(crate::t!(
                "settings-appearance-tab-show-title-bar-search-bar-description"
            )),
        )
    }
}

#[derive(Default)]
pub(super) struct ZenModeWidget {}

impl SettingsWidget for ZenModeWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "zen mode minimal tab bar window decoration"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let label = crate::t!("settings-appearance-zen-mode-label");
        render_dropdown_item(
            appearance,
            &label,
            None,
            None,
            LocalOnlyIconState::for_setting(
                WorkspaceDecorationVisibility::storage_key(),
                WorkspaceDecorationVisibility::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            None,
            &view.workspace_decorations_dropdown,
        )
    }
}

#[derive(Default)]
pub(super) struct AltScreenPaddingWidget {
    pub(super) switch_state: SwitchStateHandle,
    pub(super) additional_info_mouse_state: MouseStateHandle,
}

impl SettingsWidget for AltScreenPaddingWidget {
    type View = AppearanceSettingsPageView;

    fn search_terms(&self) -> &str {
        "alt screen padding border space vim"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let terminal_settings = &TerminalSettings::as_ref(app);
        let theme = appearance.theme();
        let mut column = Flex::column().with_child(render_body_item::<AppearancePageAction>(
            crate::t!("settings-appearance-alt-screen-padding-label"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_mouse_state.clone(),
                on_click_action: Some(AppearancePageAction::OpenUrl("".into())),
                secondary_text: None,
                tooltip_override_text: None,
            }),
            LocalOnlyIconState::for_setting(
                AltScreenPadding::storage_key(),
                AltScreenPadding::sync_to_cloud(),
                &mut view.local_only_icon_tooltip_states.borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            appearance
                .ui_builder()
                .switch(self.switch_state.clone())
                .check(matches!(
                    terminal_settings.alt_screen_padding.value(),
                    AltScreenPaddingMode::Custom { .. }
                ))
                .build()
                .on_click(move |ctx, app, _| {
                    let new_mode = TerminalSettings::as_ref(app).alt_screen_padding.toggled();
                    ctx.dispatch_typed_action(AppearancePageAction::UpdateAltScreenPaddingMode(
                        new_mode,
                    ));
                })
                .finish(),
            None,
        ));

        if matches!(
            terminal_settings.alt_screen_padding.value(),
            AltScreenPaddingMode::Custom { .. }
        ) {
            let buffer_text = view.alt_screen_padding_editor.as_ref(app).buffer_text(app);
            let border_color = match buffer_text.parse::<f32>() {
                Ok(p) if p >= 0. => None,
                _ => Some(themes::theme::Fill::error().into()),
            };

            let editor_style = UiComponentStyles {
                width: Some(appearance.ui_font_size() * 3.33),
                padding: Some(Coords::uniform(appearance.ui_font_size() * 5. / 12.)),
                background: Some(theme.surface_2().into()),
                border_color,
                ..Default::default()
            };

            let editor_row = Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .with_main_axis_size(MainAxisSize::Max)
                .with_child(
                    Container::new(
                        Align::new(
                            Text::new(
                                crate::t!("settings-appearance-alt-screen-uniform-padding-label"),
                                appearance.ui_font_family(),
                                appearance.ui_font_size(),
                            )
                            .with_color(theme.active_ui_text_color().into())
                            .finish(),
                        )
                        .finish(),
                    )
                    .finish(),
                )
                .with_child(
                    appearance
                        .ui_builder()
                        .text_input(view.alt_screen_padding_editor.clone())
                        .with_style(editor_style)
                        .build()
                        .finish(),
                )
                .finish();

            column.add_child(render_group([editor_row], appearance));
        }
        column.finish()
    }
}
