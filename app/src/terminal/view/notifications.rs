//! Notifications.

use super::*;

impl TerminalView {
    pub(super) fn maybe_send_block_completed_notification(
        &mut self,
        block: &UserBlockCompleted,
        block_duration: Duration,
        ctx: &mut ViewContext<TerminalView>,
    ) {
        let session_settings_handle = SessionSettings::as_ref(ctx);

        // If notifications are not enabled on this platform, we don't want to
        // send notifications or show any of the notification-related banners.
        if !session_settings_handle
            .notifications
            .is_supported_on_current_platform()
        {
            return;
        }

        let notification_settings = session_settings_handle.notifications.value().clone();
        let long_running_trigger = NotificationsTrigger::LongRunningCommand(
            !block.serialized_block.has_failed(),
            block_duration,
        );
        match notification_settings.mode {
            NotificationsMode::Unset => {
                if let NotificationsDiscoveryBanner::Triggered(trigger) =
                    self.inline_banners_state.notifications_discovery_banner
                {
                    // if the banner is not yet open, but there is some trigger,
                    // we were likely waiting on the block to finish so insert it now
                    self.insert_notifications_discovery_banner(trigger, ctx);
                } else if self.is_navigated_away_from_window(ctx)
                    && block_duration >= *DEFAULT_THRESHOLD_FOR_LONG_RUNNING_NOTIFICATION
                {
                    // otherwise, if the user is navigated away when the block completes
                    // and the block ran longer than the default for long-running notifications,
                    // insert a banner for the long running trigger
                    self.insert_notifications_discovery_banner(long_running_trigger, ctx);
                }
            }
            NotificationsMode::Enabled => {
                // If the notifications error is not open but was triggered,
                // we should insert a banner to surface the error
                if let NotificationsErrorBannerType::Triggered = self
                    .inline_banners_state
                    .notifications_error_banner
                    .banner_type
                {
                    self.insert_notifications_error_banner(ctx);
                } else if self.is_navigated_away_from_window(ctx)
                    && notification_settings.is_long_running_enabled
                    && block_duration >= notification_settings.long_running_threshold
                {
                    // Otherwise, since the block completed, check if we
                    // should send a notification for long-running command
                    let notification_content = long_running_trigger.create_notification_content(
                        block.command.clone(),
                        // Only include the last line when displaying a notification.
                        block
                            .output_truncated
                            .lines()
                            .last()
                            .map_or_else(String::new, ToOwned::to_owned),
                    );
                    ctx.emit(Event::SendNotification(notification_content));
                    send_telemetry_from_ctx!(
                        TelemetryEvent::NotificationSent {
                            trigger: long_running_trigger,
                            agent_variant: None,
                        },
                        ctx
                    );
                }
            }
            _ => {}
        }
    }

    /// Adds persistent toast to toast stack.
    pub fn show_persistent_toast(
        &mut self,
        text: String,
        flavor: ToastFlavor,
        ctx: &mut ViewContext<Self>,
    ) {
        let window_id = ctx.window_id();
        ToastStack::handle(ctx).update(ctx, |toast_stack, ctx| {
            let toast = DismissibleToast::new(text, flavor);
            toast_stack.add_persistent_toast(toast, window_id, ctx);
        });
    }

    /// Currently, we show the notification error in the form of a banner,
    /// similar to how we help the user discover notifications via a banner.
    pub fn show_notification_error(
        &mut self,
        error: NotificationSendError,
        ctx: &mut ViewContext<Self>,
    ) {
        // If notifications are not enabled on this platform, we don't want to
        // show the notification error banner.
        if !SessionSettings::as_ref(ctx)
            .notifications
            .is_supported_on_current_platform()
        {
            return;
        }

        self.inline_banners_state.notifications_error_banner.error = Some(error);

        // Only show a banner if it is currently closed
        if matches!(
            self.inline_banners_state
                .notifications_error_banner
                .banner_type,
            NotificationsErrorBannerType::Closed
        ) {
            if self
                .model
                .lock()
                .block_list()
                .active_block()
                .is_active_and_long_running()
            {
                // If the current block is still running, mark the banner as
                // triggered so we can surface it once this block completes
                self.inline_banners_state
                    .notifications_error_banner
                    .banner_type = NotificationsErrorBannerType::Triggered;
            } else {
                // If the current block is not running, open the banner up right away
                self.insert_notifications_error_banner(ctx);
            }
        }
    }

    /// If password notification settings enabled, send a notification.
    /// Otherwise, set the banner trigger so that we show the banner the next
    /// time a block completes.
    pub fn maybe_send_password_notification(
        &mut self,
        block_index: BlockIndex,
        ctx: &mut ViewContext<Self>,
    ) {
        let model = self.model.lock();
        let active_block = model.block_list().active_block();
        let notification_settings = SessionSettings::as_ref(ctx).notifications.value().clone();

        // The active block could have changed before we send the notification
        // so double check before sending
        if self.is_block_active_and_running(&model, block_index) {
            match notification_settings.mode {
                NotificationsMode::Enabled if notification_settings.is_needs_attention_enabled => {
                    let password_trigger = NotificationsTrigger::NeedsAttention;
                    let notification_content = password_trigger.create_notification_content(
                        active_block.command_to_string(),
                        "Command is waiting for a password".to_string(),
                    );
                    ctx.emit(Event::SendNotification(notification_content));
                    send_telemetry_from_ctx!(
                        TelemetryEvent::NotificationSent {
                            trigger: password_trigger,
                            agent_variant: None,
                        },
                        ctx
                    );
                }
                NotificationsMode::Unset
                    if matches!(
                        self.inline_banners_state.notifications_discovery_banner,
                        NotificationsDiscoveryBanner::Unset
                    ) =>
                {
                    // if the user hasn't configured notifications before and there isn't already
                    // a banner, we should add the banner once the block completes
                    self.inline_banners_state.notifications_discovery_banner =
                        NotificationsDiscoveryBanner::Triggered(
                            NotificationsTrigger::NeedsAttention,
                        );
                }
                _ => {}
            }
        }
    }
}
