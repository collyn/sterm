//! Dropdown contents.

use super::*;

impl AppearanceSettingsPageView {
    pub(super) fn default_font_item<V>(
        ctx: &mut ViewContext<V>,
        is_ai_font: bool,
    ) -> DropdownItem<AppearancePageAction>
    where
        V: View,
    {
        let font_name = if is_ai_font {
            AIFontName::default_value()
        } else {
            MonospaceFontName::default_value()
        };
        let mut initial_dropdown_item = DropdownItem::new(
            default_font_label(is_ai_font),
            if is_ai_font {
                AppearancePageAction::SetAIFontFamily(font_name.clone())
            } else {
                AppearancePageAction::SetFontFamily(font_name.clone())
            },
        );

        // If we're on a non-Linux platform, render the dropdown item in the
        // actual font.  We currently don't do this on Linux because
        // pre-loading all of the fonts is too expensive.
        if cfg!(not(any(target_os = "linux", target_os = "freebsd"))) {
            if let Some(family_id) = ctx.font_cache().family_id_for_name(&font_name) {
                initial_dropdown_item = initial_dropdown_item.with_font_override(family_id);
            }
        }

        initial_dropdown_item
    }

    pub(super) fn default_ui_font_item<V>(
        ctx: &mut ViewContext<V>,
    ) -> DropdownItem<AppearancePageAction>
    where
        V: View,
    {
        let font_name = UiFontName::default_value();
        let mut initial_dropdown_item = DropdownItem::new(
            format!("{} (default)", font_name),
            AppearancePageAction::SetUIFontFamily(font_name.clone()),
        );

        if cfg!(not(any(target_os = "linux", target_os = "freebsd"))) {
            if let Some(family_id) = ctx.font_cache().family_id_for_name(&font_name) {
                initial_dropdown_item = initial_dropdown_item.with_font_override(family_id);
            }
        }

        initial_dropdown_item
    }

    pub(super) fn input_mode_dropdown_item_label(val: InputMode) -> String {
        match val {
            InputMode::PinnedToBottom => crate::t!("settings-appearance-input-mode-pinned-bottom"),
            InputMode::PinnedToTop => crate::t!("settings-appearance-input-mode-pinned-top"),
            InputMode::Waterfall => crate::t!("settings-appearance-input-mode-waterfall"),
        }
    }

    pub(super) fn language_dropdown_item_label(val: Language) -> &'static str {
        match val {
            Language::System => crate::t_static!("settings-language-system-default"),
            Language::English => crate::t_static!("settings-language-english"),
            Language::SimplifiedChinese => "简体中文",
            Language::Japanese => "日本語",
        }
    }

    pub(super) fn app_icon_dropdown_item_label(val: AppIcon) -> &'static str {
        match val {
            AppIcon::Aurora => "Aurora",
            AppIcon::Default => "Default",
            AppIcon::Classic1 => "Classic 1",
            AppIcon::Classic2 => "Classic 2",
            AppIcon::Classic3 => "Classic 3",
            AppIcon::Comets => "Comets",
            AppIcon::GlassSky => "Glass Sky",
            AppIcon::Glitch => "Glitch",
            AppIcon::Cow => "Cow",
            AppIcon::Glow => "Glow",
            AppIcon::Holographic => "Holographic",
            AppIcon::Mono => "Mono",
            AppIcon::Neon => "Neon",
            AppIcon::Original => "Original",
            AppIcon::Starburst => "Starburst",
            AppIcon::Sticker => "Sticker",
            AppIcon::WarpOne => "Zap 1",
        }
    }

    pub(super) fn thin_strokes_dropdown_item_label(val: ThinStrokes) -> String {
        match val {
            ThinStrokes::Never => crate::t!("settings-appearance-font-thin-strokes-never"),
            ThinStrokes::OnLowDpiDisplays => {
                crate::t!("settings-appearance-font-thin-strokes-low-dpi")
            }
            ThinStrokes::OnHighDpiDisplays => {
                crate::t!("settings-appearance-font-thin-strokes-high-dpi")
            }
            ThinStrokes::Always => crate::t!("settings-appearance-font-thin-strokes-always"),
        }
    }

    pub(super) fn enforce_minimum_contrast_dropdown_item_label(
        val: EnforceMinimumContrast,
    ) -> String {
        match val {
            EnforceMinimumContrast::Always => {
                crate::t!("settings-appearance-font-min-contrast-always")
            }
            EnforceMinimumContrast::OnlyNamedColors => {
                crate::t!("settings-appearance-font-min-contrast-named-only")
            }
            EnforceMinimumContrast::Never => {
                crate::t!("settings-appearance-font-min-contrast-never")
            }
        }
    }

    pub(super) fn workspace_decoration_visibility_dropdown_item_label(
        value: WorkspaceDecorationVisibility,
    ) -> String {
        match value {
            WorkspaceDecorationVisibility::AlwaysShow => {
                crate::t!("settings-appearance-zen-decoration-always")
            }
            WorkspaceDecorationVisibility::HideFullscreen => {
                crate::t!("settings-appearance-zen-decoration-windowed")
            }
            WorkspaceDecorationVisibility::OnHover => {
                crate::t!("settings-appearance-zen-decoration-on-hover")
            }
        }
    }

    pub(super) fn tab_close_button_position_dropdown_item_label(
        value: TabCloseButtonPosition,
    ) -> String {
        match value {
            TabCloseButtonPosition::Right => {
                crate::t!("settings-appearance-tab-close-position-right")
            }
            TabCloseButtonPosition::Left => {
                crate::t!("settings-appearance-tab-close-position-left")
            }
        }
    }

    pub(super) fn update_font_dropdown(&mut self, ctx: &mut ViewContext<Self>) {
        let monospace_font_family = Appearance::as_ref(ctx).monospace_font_family();
        let ai_font_family = Appearance::as_ref(ctx).ai_font_family();
        let ui_font_family = Appearance::as_ref(ctx).ui_font_family();

        self.font_family_dropdown.update(ctx, |dropdown, ctx| {
            // Get the family name of the current monospace font.
            // We check the font_cache for the current monospace family.
            // We also make sure that
            // - If the current monospace family is in our available_families map,
            //   we update its entry to ensure it has the correct family_id
            // - Otherwise, we add a new entry for the current monospace family
            let font_name = ctx
                .font_cache()
                .load_family_name_from_id(monospace_font_family);

            if let Some(font_name) = &font_name {
                self.available_families
                    .entry(font_name.clone())
                    .and_modify(|entry| entry.0 = Some(monospace_font_family))
                    .or_insert((Some(monospace_font_family), FontType::Monospace));
            }
            let font_name = font_name.unwrap_or_default();

            let mut items = self
                .available_families
                .iter()
                .filter_map(|(name, (family, font_type))| {
                    // Only add the item if it's not a default font and then check whether we want
                    // to see it depending on it being monospace and user's preference. We also
                    // want to include the currently selected font, even if it's non-monospace and
                    // user hasn't chosen to view all system fonts.
                    let include_in_dropdown = name != &MonospaceFontName::default_value()
                        && (matches!(self.view_font_type, FontType::Any)
                            || matches!(font_type, FontType::Monospace)
                            || *name == font_name);
                    if include_in_dropdown {
                        let name_move = name.clone();
                        let mut dropdown =
                            DropdownItem::new(name, AppearancePageAction::SetFontFamily(name_move));

                        // If we're on a non-Linux platform, render the dropdown item in the
                        // actual font.  We currently don't do this on Linux because
                        // pre-loading all of the fonts is too expensive.
                        if cfg!(not(any(target_os = "linux", target_os = "freebsd"))) {
                            if let Some(family_id) = family {
                                dropdown = dropdown.with_font_override(*family_id)
                            }
                        }

                        Some(dropdown)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();

            // Sort the font names by alphabetical order.
            items.sort_by(|a, b| a.display_text.cmp(&b.display_text));
            // Prepend the default item
            items.insert(0, Self::default_font_item(ctx, false));
            dropdown.set_items(items, ctx);

            if !font_name.is_empty() {
                let label = if font_name == MonospaceFontName::default_value() {
                    &default_font_label(false)
                } else {
                    &font_name
                };
                dropdown.set_selected_by_name(label, ctx);
            }
        });

        self.ai_font_family_dropdown.update(ctx, |dropdown, ctx| {
            // Get the family name of the current agent mode font.
            // We check the font_cache for the current agent mode family.
            // We also make sure that
            // - If the current family is in our available_families map,
            //   we update its entry to ensure it has the correct family_id
            // - Otherwise, we add a new entry for the current agent mode family
            let font_name = ctx.font_cache().load_family_name_from_id(ai_font_family);

            if let Some(font_name) = &font_name {
                self.available_families
                    .entry(font_name.clone())
                    .and_modify(|entry| entry.0 = Some(ai_font_family))
                    .or_insert((Some(ai_font_family), FontType::Any));
            }
            let font_name = font_name.unwrap_or_default();

            let mut items = self
                .available_families
                .iter()
                .filter_map(|(name, (family, _font_type))| {
                    if name == &AIFontName::default_value() {
                        return None;
                    }

                    let name_move = name.clone();
                    let mut dropdown =
                        DropdownItem::new(name, AppearancePageAction::SetAIFontFamily(name_move));

                    // If we're on a non-Linux platform, render the dropdown item in the
                    // actual font.  We currently don't do this on Linux because
                    // pre-loading all of the fonts is too expensive.
                    if cfg!(not(any(target_os = "linux", target_os = "freebsd"))) {
                        if let Some(family_id) = family {
                            dropdown = dropdown.with_font_override(*family_id)
                        }
                    }

                    Some(dropdown)
                })
                .collect::<Vec<_>>();

            // Sort the font names by alphabetical order.
            items.sort_by(|a, b| a.display_text.cmp(&b.display_text));
            // Prepend the default item
            items.insert(0, Self::default_font_item(ctx, true));
            dropdown.set_items(items, ctx);

            if !font_name.is_empty() {
                let label = if font_name == AIFontName::default_value() {
                    &default_font_label(true)
                } else {
                    &font_name
                };
                dropdown.set_selected_by_name(label, ctx);
            }
        });

        self.ui_font_family_dropdown.update(ctx, |dropdown, ctx| {
            let font_name = ctx.font_cache().load_family_name_from_id(ui_font_family);

            if let Some(font_name) = &font_name {
                self.available_families
                    .entry(font_name.clone())
                    .and_modify(|entry| entry.0 = Some(ui_font_family))
                    .or_insert((Some(ui_font_family), FontType::Any));
            }
            let font_name = font_name.unwrap_or_default();

            let mut items = self
                .available_families
                .iter()
                .filter_map(|(name, (family, _font_type))| {
                    if name == &UiFontName::default_value() {
                        return None;
                    }

                    let name_move = name.clone();
                    let mut dropdown =
                        DropdownItem::new(name, AppearancePageAction::SetUIFontFamily(name_move));

                    if cfg!(not(any(target_os = "linux", target_os = "freebsd"))) {
                        if let Some(family_id) = family {
                            dropdown = dropdown.with_font_override(*family_id)
                        }
                    }

                    Some(dropdown)
                })
                .collect::<Vec<_>>();

            items.sort_by(|a, b| a.display_text.cmp(&b.display_text));
            items.insert(0, Self::default_ui_font_item(ctx));
            dropdown.set_items(items, ctx);

            if !font_name.is_empty() {
                let label = if font_name == UiFontName::default_value() {
                    &format!("{} (default)", UiFontName::default_value())
                } else {
                    &font_name
                };
                dropdown.set_selected_by_name(label, ctx);
            }
        });

        ctx.notify();
    }

    pub(super) fn build_workspace_decoration_visibility_dropdown(
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<Dropdown<AppearancePageAction>> {
        ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);

            let values = [
                WorkspaceDecorationVisibility::AlwaysShow,
                WorkspaceDecorationVisibility::OnHover,
                WorkspaceDecorationVisibility::HideFullscreen,
            ];

            let current_value = TabSettings::as_ref(ctx).workspace_decoration_visibility;
            let selected_index = values.iter().position(|val| *val == current_value).unwrap_or_else(|| {
                log::error!("Could not find current WorkspaceDecorationVisibility value in dropdown option list");
                0
            });

            dropdown.set_items(values.into_iter().map(|value| {
                DropdownItem::new(Self::workspace_decoration_visibility_dropdown_item_label(value), AppearancePageAction::SetWorkspaceDecorationVisibility(value))
            }).collect(), ctx);
            dropdown.set_selected_by_index(selected_index, ctx);

            dropdown
        })
    }

    pub(super) fn build_tab_close_button_position_dropdown(
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<Dropdown<AppearancePageAction>> {
        ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);

            let values = [
                TabCloseButtonPosition::Right,
                TabCloseButtonPosition::Left,
            ];

            let current_value = TabSettings::as_ref(ctx).close_button_position;
            let selected_index = values.iter().position(|val| *val == current_value).unwrap_or_else(|| {
                log::error!("Could not find current TabCloseButtonPosition value in dropdown option list");
                0
            });

            dropdown.set_items(values.into_iter().map(|value| {
                DropdownItem::new(Self::tab_close_button_position_dropdown_item_label(value), AppearancePageAction::SetTabCloseButtonPosition(value))
            }).collect(), ctx);
            dropdown.set_selected_by_index(selected_index, ctx);

            dropdown
        })
    }

    pub(super) fn build_zoom_level_dropdown(
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<Dropdown<AppearancePageAction>> {
        ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);

            dropdown.set_items(
                crate::window_settings::ZoomLevel::VALUES
                    .iter()
                    .map(|&value| {
                        DropdownItem::new(
                            format!("{value}%"),
                            AppearancePageAction::SetZoomLevel(value),
                        )
                    })
                    .collect(),
                ctx,
            );

            let current_value = *WindowSettings::as_ref(ctx).zoom_level.value();
            dropdown.set_selected_by_action(AppearancePageAction::SetZoomLevel(current_value), ctx);

            dropdown
        })
    }
}
