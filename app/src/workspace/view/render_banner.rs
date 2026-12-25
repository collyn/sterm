//! Workspace banners.

use super::*;

impl Workspace {
    /// Returns whether the workspace is currently showing a settings file
    /// error banner (i.e. settings_file_error is set and not dismissed).
    #[cfg(feature = "integration_tests")]
    pub fn has_settings_file_error_banner(&self) -> bool {
        self.settings_file_error.is_some() && !self.settings_error_banner_dismissed
    }

    // Allow let and return because of the conditional linux compilation (otherwise we get a clippy
    // warning on mac)
    #[allow(clippy::let_and_return)]
    pub(super) fn banner_fields(&self, app: &AppContext) -> Option<WorkspaceBannerFields> {
        // The settings error banner sits just below reauth in priority — it's
        // more important that users are notified their settings file is broken
        // than that they continue to see any of the autoupdate or crash recovery
        // banners.
        // 去中心化分支:reauth banner 已删除。
        let banner_fields = self
            .render_settings_error_banner(app)
            .or_else(|| self.render_autoupdate_banner_element(app));

        #[cfg(enable_crash_recovery)]
        let banner_fields = banner_fields.or_else(|| crash_recovery::banner_metadata(app));

        banner_fields
    }

    pub(super) fn render_settings_error_banner(
        &self,
        _app: &AppContext,
    ) -> Option<WorkspaceBannerFields> {
        if self.settings_error_banner_dismissed {
            return None;
        }
        let error = self.settings_file_error.as_ref()?;
        let (heading, description) = error.heading_and_description();
        Some(WorkspaceBannerFields {
            banner_type: WorkspaceBanner::InvalidSettings,
            severity: BannerSeverity::Warning,
            heading: Some(heading),
            description,
            secondary_button: None,
            button: Some(WorkspaceBannerButtonDetails {
                text: crate::t!("common-open-file"),
                action: WorkspaceAction::OpenSettingsFile,
                variant: BannerButtonVariant::Outlined,
                icon: None,
                more_info_button_action: None,
            }),
        })
    }

    pub(super) fn maybe_render_workspace_banner(
        &self,
        app: &AppContext,
        appearance: &Appearance,
    ) -> Option<Box<dyn Element>> {
        self.banner_fields(app)
            .map(|fields| self.render_workspace_banner(fields, appearance))
    }

    // 去中心化分支:`render_reauth_banner_element` 已删除。

    pub(super) fn render_autoupdate_banner_element(
        &self,
        app: &AppContext,
    ) -> Option<WorkspaceBannerFields> {
        if FeatureFlag::Autoupdate.is_enabled() {
            match autoupdate::get_update_state(app) {
                AutoupdateStage::UnableToUpdateToNewVersion { new_version }
                    if !self.autoupdate_unable_to_update_banner_dismissed =>
                {
                    let description =
                        if is_incoming_version_past_current(new_version.soft_cutoff.as_deref()) {
                            crate::t!("workspace-version-deprecation-without-permissions-banner")
                        } else {
                            crate::t!("workspace-new-version-unable-to-update-banner")
                        };

                    Some(WorkspaceBannerFields {
                        banner_type: WorkspaceBanner::UnableToUpdateToNewVersion,
                        severity: BannerSeverity::Error,
                        heading: None,
                        description,
                        secondary_button: None,
                        button: Some(WorkspaceBannerButtonDetails {
                            text: crate::t!("workspace-update-warp-manually"),
                            action: WorkspaceAction::DownloadNewVersion,
                            variant: BannerButtonVariant::Outlined,
                            icon: None,
                            more_info_button_action: Some(WorkspaceAction::AutoupdateFailureLink),
                        }),
                    })
                }
                AutoupdateStage::UnableToLaunchNewVersion { new_version }
                    if !self.autoupdate_unable_to_launch_new_version =>
                {
                    let description =
                        if is_incoming_version_past_current(new_version.soft_cutoff.as_deref()) {
                            crate::t!("workspace-version-deprecation-without-permissions-banner")
                        } else {
                            crate::t!("workspace-unable-to-launch-new-installed-version")
                        };

                    Some(WorkspaceBannerFields {
                        banner_type: WorkspaceBanner::UnableToLaunchNewVersion,
                        severity: BannerSeverity::Error,
                        heading: None,
                        description,
                        secondary_button: None,
                        button: Some(WorkspaceBannerButtonDetails {
                            text: crate::t!("workspace-update-warp-manually"),
                            action: WorkspaceAction::DownloadNewVersion,
                            variant: BannerButtonVariant::Outlined,
                            icon: None,
                            more_info_button_action: Some(WorkspaceAction::AutoupdateFailureLink),
                        }),
                    })
                }
                AutoupdateStage::UpdateReady { new_version, .. }
                | AutoupdateStage::UpdatedPendingRestart { new_version } => {
                    if is_incoming_version_past_current(new_version.soft_cutoff.as_deref()) {
                        Some(WorkspaceBannerFields {
                            banner_type: WorkspaceBanner::VersionDeprecated,
                            severity: BannerSeverity::Error,
                            heading: None,
                            description: crate::t!("workspace-version-deprecation-banner"),
                            secondary_button: None,
                            button: Some(WorkspaceBannerButtonDetails {
                                text: crate::t!("workspace-update-now"),
                                action: WorkspaceAction::ApplyUpdate,
                                variant: BannerButtonVariant::Outlined,
                                icon: None,
                                more_info_button_action: None,
                            }),
                        })
                    } else if let Some(update_by) = new_version.update_by {
                        self.server_time.as_ref().and_then(|server_time| {
                            (server_time.current_time() > update_by).then(|| {
                                WorkspaceBannerFields {
                                    banner_type: WorkspaceBanner::VersionDeprecated,
                                    severity: BannerSeverity::Warning,
                                    heading: None,
                                    description: crate::t!(
                                        "workspace-app-out-of-date-needs-update"
                                    ),
                                    secondary_button: None,
                                    button: Some(WorkspaceBannerButtonDetails {
                                        text: crate::t!("workspace-restart-app-and-update-now"),
                                        action: WorkspaceAction::ApplyUpdate,
                                        variant: BannerButtonVariant::Outlined,
                                        icon: None,
                                        more_info_button_action: None,
                                    }),
                                }
                            })
                        })
                    } else {
                        None
                    }
                }
                AutoupdateStage::NoUpdateAvailable
                | AutoupdateStage::CheckingForUpdate
                | AutoupdateStage::DownloadingUpdate
                | AutoupdateStage::Updating { .. }
                | AutoupdateStage::UnableToUpdateToNewVersion { .. }
                | AutoupdateStage::UnableToLaunchNewVersion { .. } => None,
            }
        } else {
            None
        }
    }

    pub(super) fn render_workspace_banner(
        &self,
        fields: WorkspaceBannerFields,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let bg_color = match fields.severity {
            BannerSeverity::Warning => theme.ansi_fg_yellow(),
            BannerSeverity::Error => theme.ansi_fg_red(),
        };
        let text_color = theme.main_text_color(Fill::Solid(bg_color)).into_solid();

        // Left side: alert icon + bold heading + regular description, all inline.
        let icon =
            ConstrainedBox::new(Icon::AlertCircle.to_warpui_icon(text_color.into()).finish())
                .with_width(16.)
                .with_height(16.)
                .finish();

        let ui_font_family = appearance.ui_font_family();
        const BANNER_FONT_SIZE: f32 = 12.;

        // Combine heading and description into a single `Text` so it can
        // elide with a trailing ellipsis when there isn't enough room for the
        // buttons. The heading portion is highlighted with Semibold weight.
        // See `ConversationSearchItem::render_item` for the same pattern.
        let heading_char_count = fields
            .heading
            .as_ref()
            .map(|heading| heading.chars().count())
            .unwrap_or(0);
        let combined_text = match fields.heading {
            Some(heading) => format!("{heading} {}", fields.description),
            None => fields.description,
        };
        let mut text = Text::new_inline(combined_text, ui_font_family, BANNER_FONT_SIZE)
            .with_color(text_color)
            .with_clip(ClipConfig::ellipsis());
        if heading_char_count > 0 {
            text = text.with_single_highlight(
                Highlight::new().with_properties(Properties::default().weight(Weight::Semibold)),
                (0..heading_char_count).collect(),
            );
        }

        let mut banner = Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(Container::new(icon).with_margin_right(8.).finish())
            // `Expanded` (not `Shrinkable`) so the text fills the remaining
            // row width and pushes the action buttons to the right even when
            // the text is short. Truncation still applies when the text would
            // otherwise overflow.
            .with_child(Expanded::new(1., text.finish()).finish());

        if let Some(secondary_button) = fields.secondary_button {
            banner.add_child(
                Container::new(self.render_banner_action_button(
                    secondary_button,
                    self.mouse_states.banner_secondary_button.clone(),
                    text_color,
                    appearance,
                ))
                .with_margin_left(4.)
                .finish(),
            );
        }

        if let Some(button) = fields.button {
            let more_info_button_action = button.more_info_button_action.clone();
            banner.add_child(
                Container::new(self.render_banner_action_button(
                    button,
                    self.mouse_states.banner_button.clone(),
                    text_color,
                    appearance,
                ))
                .with_margin_left(4.)
                .finish(),
            );

            if let Some(more_info_button_action) = more_info_button_action {
                let more_info_details = WorkspaceBannerButtonDetails {
                    text: crate::t!("terminal-more-info"),
                    action: more_info_button_action,
                    variant: BannerButtonVariant::Outlined,
                    icon: None,
                    more_info_button_action: None,
                };
                banner.add_child(
                    Container::new(self.render_banner_action_button(
                        more_info_details,
                        self.mouse_states.more_info_banner_button.clone(),
                        text_color,
                        appearance,
                    ))
                    .with_margin_left(4.)
                    .finish(),
                );
            }
        }

        if fields.banner_type.is_dismissible() {
            let dismiss_target = fields.banner_type;
            banner.add_child(
                Container::new(
                    Hoverable::new(
                        self.mouse_states.dismiss_banner_button.clone(),
                        move |state| {
                            let mut container = Container::new(
                                ConstrainedBox::new(
                                    // Plain x-close glyph (`Icon::X` →
                                    // `x-close.svg`), matching the Figma
                                    // design. `Icon::XCircle` wraps the x in
                                    // a circle which is not what we want.
                                    Icon::X.to_warpui_icon(text_color.into()).finish(),
                                )
                                .with_width(16.)
                                .with_height(16.)
                                .finish(),
                            )
                            .with_uniform_padding(2.)
                            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)));
                            if state.is_hovered() {
                                container = container
                                    .with_background_color(coloru_with_opacity(text_color, 20));
                            }
                            container.finish()
                        },
                    )
                    .with_cursor(Cursor::PointingHand)
                    .on_click(move |ctx, _, _| {
                        ctx.dispatch_typed_action(WorkspaceAction::DismissWorkspaceBanner(
                            dismiss_target,
                        ));
                    })
                    .finish(),
                )
                .with_margin_left(4.)
                .finish(),
            );
        }

        ConstrainedBox::new(
            Container::new(banner.finish())
                .with_background_color(bg_color)
                .with_uniform_padding(8.)
                .finish(),
        )
        .finish()
    }

    /// Renders a single banner action button using the Figma-spec'd Naked or
    /// Secondary variants: no fill by default, optional 1px border, text and
    /// icon tinted with the banner's contrast-safe text color.
    pub(super) fn render_banner_action_button(
        &self,
        details: WorkspaceBannerButtonDetails,
        mouse_state: MouseStateHandle,
        text_color: ColorU,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let WorkspaceBannerButtonDetails {
            text,
            action,
            variant,
            icon,
            ..
        } = details;
        let ui_font_family = appearance.ui_font_family();
        Hoverable::new(mouse_state, move |state| {
            let mut row = Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_main_axis_alignment(MainAxisAlignment::Center)
                .with_main_axis_size(MainAxisSize::Min);
            if let Some(icon) = icon {
                row.add_child(
                    Container::new(
                        ConstrainedBox::new(icon.to_warpui_icon(text_color.into()).finish())
                            .with_width(14.)
                            .with_height(14.)
                            .finish(),
                    )
                    .with_margin_right(4.)
                    .finish(),
                );
            }
            row.add_child(
                Text::new_inline(text.clone(), ui_font_family, 12.)
                    .with_color(text_color)
                    .with_style(Properties {
                        weight: Weight::Semibold,
                        ..Default::default()
                    })
                    .finish(),
            );

            let mut container = Container::new(row.finish())
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)))
                .with_horizontal_padding(8.);
            if matches!(variant, BannerButtonVariant::Outlined) {
                container = container.with_border(Border::all(1.).with_border_color(text_color));
            }
            if state.is_hovered() {
                container = container.with_background_color(coloru_with_opacity(text_color, 20));
            }

            ConstrainedBox::new(container.finish())
                .with_height(24.)
                .finish()
        })
        .with_cursor(Cursor::PointingHand)
        .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
        .finish()
    }

    pub(super) fn dismiss_workspace_banner(
        &mut self,
        ctx: &mut ViewContext<Self>,
        banner_type: &WorkspaceBanner,
    ) {
        match banner_type {
            WorkspaceBanner::UnableToUpdateToNewVersion => {
                self.autoupdate_unable_to_update_banner_dismissed = true;
            }
            WorkspaceBanner::UnableToLaunchNewVersion => {
                self.autoupdate_unable_to_launch_new_version = true;
            }
            WorkspaceBanner::VersionDeprecated => {}
            WorkspaceBanner::AnonymousUserAuth => {}
            #[cfg(all(enable_crash_recovery, target_os = "linux"))]
            WorkspaceBanner::WaylandCrashRecovery => {
                crash_recovery::dismiss_workspace_banner(ctx);
            }
            WorkspaceBanner::InvalidSettings => {
                self.settings_error_banner_dismissed = true;
                self.sync_settings_error_state_into_settings_pane(ctx);
            }
        }
        ctx.notify();
    }
}
