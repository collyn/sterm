//! Session, startup and SSH settings.

use super::*;

#[derive(Default)]
pub(super) struct NativeRedirectWidget {
    pub(super) additional_info_link: MouseStateHandle,
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for NativeRedirectWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "link open desktop native redirect url intent deep link deeplink"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-open-links-in-desktop"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_link.clone(),
                on_click_action: None,
                secondary_text: None,
                tooltip_override_text: Some(crate::t!(
                    "settings-features-open-links-in-desktop-tooltip"
                )),
            }),
            LocalOnlyIconState::for_setting(
                UserNativeRedirectPreference::storage_key(),
                UserNativeRedirectPreference::sync_to_cloud(),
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
                    NativePreferenceSettings::as_ref(app)
                        .user_native_redirect_preference
                        .value(),
                    UserNativePreference::Desktop
                ))
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleOpenLinksInDesktopApp);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct SessionRestorationWidget {
    pub(super) switch_state: SwitchStateHandle,
    pub(super) additional_info_link: MouseStateHandle,
    pub(super) docs_link: MouseStateHandle,
}

impl SettingsWidget for SessionRestorationWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "restore session window tab pane startup"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();

        let switch = ui_builder
            .switch(self.switch_state.clone())
            .check(*GeneralSettings::as_ref(app).restore_session)
            .build()
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(FeaturesPageAction::ToggleRestoreSession);
            })
            .finish();

        let labeled_switch = render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-restore-session"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_link.clone(),
                on_click_action: Some(FeaturesPageAction::OpenUrl("".into())),
                secondary_text: None,
                tooltip_override_text: None,
            }),
            LocalOnlyIconState::for_setting(
                RestoreSession::storage_key(),
                RestoreSession::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            switch,
            None,
        );

        if app.is_wayland() {
            let message = Text::new_inline(
                crate::t!("settings-features-wayland-window-restore-warning"),
                appearance.ui_font_family(),
                appearance.ui_font_body(),
            )
            .with_color(appearance.theme().disabled_ui_text_color().into())
            .finish();

            let link = ui_builder
                .link(
                    crate::t!("settings-features-see-docs"),
                    Some("".to_owned()),
                    None,
                    self.docs_link.clone(),
                )
                .soft_wrap(false)
                .build()
                .finish();

            Flex::column()
                .with_children([
                    labeled_switch,
                    Container::new(
                        Flex::row()
                            .with_children([message, link])
                            .with_main_axis_alignment(MainAxisAlignment::End)
                            .finish(),
                    )
                    .with_padding_bottom(HEADER_PADDING)
                    .finish(),
                ])
                .with_main_axis_size(MainAxisSize::Min)
                .finish()
        } else {
            labeled_switch
        }
    }
}

#[derive(Default)]
pub(super) struct ConversationPersistenceWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for ConversationPersistenceWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "persist conversations agent history database save 历史 对话 保存"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();

        let switch = ui_builder
            .switch(self.switch_state.clone())
            .check(*GeneralSettings::as_ref(app).persist_conversations)
            .build()
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(FeaturesPageAction::TogglePersistConversations);
            })
            .finish();

        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-persist-conversations"),
            None,
            LocalOnlyIconState::for_setting(
                PersistConversations::storage_key(),
                PersistConversations::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            ToggleState::Enabled,
            appearance,
            switch,
            None,
        )
    }
}

#[cfg(feature = "local_fs")]
#[derive(Default)]
pub(super) struct ExternalEditorWidget {}

#[cfg(feature = "local_fs")]
impl SettingsWidget for ExternalEditorWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "editor open files markdown AI conversations layout pane tab"
    }

    fn render(
        &self,
        view: &Self::View,
        _appearance: &Appearance,
        _app: &AppContext,
    ) -> Box<dyn Element> {
        ChildView::new(&view.external_editor_view).finish()
    }
}

#[derive(Default)]
pub(super) struct QuitWarningModalWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for QuitWarningModalWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "warning popup modal dialog quit logout log out close"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let general_settings = GeneralSettings::as_ref(app);
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-show-quit-warning"),
            None,
            LocalOnlyIconState::for_setting(
                ShowWarningBeforeQuitting::storage_key(),
                ShowWarningBeforeQuitting::sync_to_cloud(),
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
                .check(*general_settings.show_warning_before_quitting)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleShowWarningBeforeQuitting);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct QuitWhenAllWindowsClosedWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for QuitWhenAllWindowsClosedWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "quit all windows closed"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let general_settings = GeneralSettings::as_ref(app);
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-quit-on-last-window-closed"),
            None,
            LocalOnlyIconState::for_setting(
                QuitOnLastWindowClosed::storage_key(),
                QuitOnLastWindowClosed::sync_to_cloud(),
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
                .check(*general_settings.quit_on_last_window_closed)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleQuitOnLastWindowClosed);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct AutoOpenCodeReviewPaneWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for AutoOpenCodeReviewPaneWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "oz auto open code review pane panel agent mode change first time accepted diff view conversation"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let general_settings = GeneralSettings::as_ref(app);
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-auto-open-code-review"),
            None,
            LocalOnlyIconState::for_setting(
                AutoOpenCodeReviewPaneOnFirstAgentChange::storage_key(),
                AutoOpenCodeReviewPaneOnFirstAgentChange::sync_to_cloud(),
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
                .check(*general_settings.auto_open_code_review_pane_on_first_agent_change)
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleAutoOpenCodeReviewPane);
                })
                .finish(),
            Some(crate::t!(
                "settings-features-auto-open-code-review-description"
            )),
        )
    }
}

#[derive(Default)]
pub(super) struct DefaultTerminalWidget {
    pub(super) link_state: MouseStateHandle,
}

impl SettingsWidget for DefaultTerminalWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "warp default terminal application"
    }

    fn render(
        &self,
        _view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        let default_terminal = DefaultTerminal::as_ref(app);
        if default_terminal.is_warp_default() {
            ui_builder
                .wrappable_text(
                    crate::t!("settings-features-default-terminal-current"),
                    true,
                )
                .with_style(UiComponentStyles {
                    font_color: Some(appearance.theme().disabled_ui_text_color().into()),
                    margin: Some(Coords::default().bottom(16.)),
                    ..Default::default()
                })
                .build()
                .finish()
        } else {
            ui_builder
                .link(
                    crate::t!("settings-features-make-default-terminal"),
                    None,
                    Some(Box::new(|ctx| {
                        ctx.dispatch_typed_action(FeaturesPageAction::MakeWarpDefaultTerminal);
                    })),
                    self.link_state.clone(),
                )
                .build()
                .with_margin_bottom(16.)
                .finish()
        }
    }
}

#[derive(Default)]
pub(super) struct SSHWrapperWidget {
    pub(super) additional_info_link: MouseStateHandle,
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for SSHWrapperWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "ssh wrapper"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-ssh-wrapper"),
            Some(AdditionalInfo {
                mouse_state: self.additional_info_link.clone(),
                on_click_action: Some(FeaturesPageAction::OpenUrl("".into())),
                secondary_text: if view.ssh_wrapper_toggled {
                    Some(crate::t!("settings-features-takes-effect-new-sessions"))
                } else {
                    None
                },
                tooltip_override_text: None,
            }),
            LocalOnlyIconState::for_setting(
                EnableSshWrapper::storage_key(),
                EnableSshWrapper::sync_to_cloud(),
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
                .check(*SshSettings::as_ref(app).enable_legacy_ssh_wrapper.value())
                .build()
                .on_click(move |ctx, _, _| {
                    #[allow(deprecated)]
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleSshWrapper);
                })
                .finish(),
            None,
        )
    }
}

#[derive(Default)]
pub(super) struct SSHAutoDiscoveryWidget {
    pub(super) switch_state: SwitchStateHandle,
}

impl SettingsWidget for SSHAutoDiscoveryWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "ssh auto discovery"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        render_body_item::<FeaturesPageAction>(
            crate::t!("settings-features-ssh-auto-discovery"),
            None,
            LocalOnlyIconState::for_setting(
                EnableSshAutoDiscovery::storage_key(),
                EnableSshAutoDiscovery::sync_to_cloud(),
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
                .check(*SshSettings::as_ref(app).enable_ssh_auto_discovery.value())
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(FeaturesPageAction::ToggleSshAutoDiscovery);
                })
                .finish(),
            None,
        )
    }
}

#[cfg(feature = "local_tty")]
#[derive(Default)]
pub(super) struct StartupShellWidget {}

#[cfg(feature = "local_tty")]
impl SettingsWidget for StartupShellWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "startup shell session"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        Flex::column()
            .with_children([
                render_sub_sub_header(
                    appearance,
                    crate::t!("settings-features-default-shell-header"),
                    Some(LocalOnlyIconState::for_setting(
                        StartupShellOverride::storage_key(),
                        StartupShellOverride::sync_to_cloud(),
                        &mut view
                            .button_mouse_states
                            .local_only_icon_tooltip_states
                            .borrow_mut(),
                        app,
                    )),
                ),
                ChildView::new(&view.startup_shell_view).finish(),
            ])
            .finish()
    }
}

#[cfg(feature = "local_tty")]
#[derive(Default)]
pub(super) struct WorkingDirectoryWidget {}

#[cfg(feature = "local_tty")]
impl SettingsWidget for WorkingDirectoryWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "starting working directory pwd session"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        Flex::column()
            .with_children([
                render_sub_sub_header(
                    appearance,
                    crate::t!("settings-features-working-directory-header"),
                    Some(LocalOnlyIconState::for_setting(
                        WorkingDirectoryConfig::storage_key(),
                        WorkingDirectoryConfig::sync_to_cloud(),
                        &mut view
                            .button_mouse_states
                            .local_only_icon_tooltip_states
                            .borrow_mut(),
                        app,
                    )),
                ),
                ChildView::new(&view.working_directory_view).finish(),
            ])
            .finish()
    }
}

#[derive(Default)]
pub(super) struct UndoCloseWidget {}

impl SettingsWidget for UndoCloseWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "reopen restore recover closed tab session"
    }

    fn render(
        &self,
        view: &Self::View,
        _appearance: &Appearance,
        _app: &AppContext,
    ) -> Box<dyn Element> {
        ChildView::new(&view.undo_close_view).finish()
    }
}

#[derive(Default)]
pub(super) struct CtrlTabBehaviorWidget {}

impl SettingsWidget for CtrlTabBehaviorWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "ctrl tab behavior pane switch session recent"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let mut column = Flex::column();
        add_setting(
            &mut column,
            &KeysSettings::as_ref(app).ctrl_tab_behavior,
            || {
                render_dropdown_item(
                    appearance,
                    &crate::t!("settings-features-ctrl-tab-behavior-label"),
                    None,
                    None,
                    LocalOnlyIconState::for_setting(
                        CtrlTabBehaviorSetting::storage_key(),
                        CtrlTabBehaviorSetting::sync_to_cloud(),
                        &mut view
                            .button_mouse_states
                            .local_only_icon_tooltip_states
                            .borrow_mut(),
                        app,
                    ),
                    None,
                    &view.ctrl_tab_behavior_dropdown,
                )
            },
        );
        column.finish()
    }
}

#[derive(Default)]
pub(super) struct NewTabPlacementWidget {}

impl SettingsWidget for NewTabPlacementWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "new tab placement"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        render_dropdown_item(
            appearance,
            &crate::t!("settings-features-new-tab-placement"),
            None,
            None,
            LocalOnlyIconState::for_setting(
                NewTabPlacement::storage_key(),
                NewTabPlacement::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            None,
            &view.new_tab_placement_dropdown,
        )
    }
}

#[derive(Default)]
pub(super) struct DefaultSessionModeWidget {}

impl SettingsWidget for DefaultSessionModeWidget {
    type View = FeaturesPageView;

    fn search_terms(&self) -> &str {
        "default session mode agent terminal new pane tab open config"
    }

    fn render(
        &self,
        view: &Self::View,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let label = render_dropdown_item_label(
            crate::t!("settings-features-default-session-mode"),
            None,
            LocalOnlyIconState::for_setting(
                DefaultSessionMode::storage_key(),
                DefaultSessionMode::sync_to_cloud(),
                &mut view
                    .button_mouse_states
                    .local_only_icon_tooltip_states
                    .borrow_mut(),
                app,
            ),
            None,
            appearance,
        );

        Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                Shrinkable::new(
                    1.0,
                    Container::new(Align::new(label).left().finish())
                        .with_margin_bottom(4.)
                        .with_padding_right(16.)
                        .finish(),
                )
                .finish(),
            )
            .with_child(ChildView::new(&view.default_session_mode_dropdown).finish())
            .finish()
    }
}
