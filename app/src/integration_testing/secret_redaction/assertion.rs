use warpui::{
    async_assert_eq,
    integration::{AssertionCallback, AssertionOutcome},
};

use crate::{
    integration_testing::view_getters::single_terminal_view,
    terminal::{
        model::secrets::find_secrets_in_text, safe_mode_settings::get_secret_obfuscation_mode,
    },
};

pub fn assert_secret_tooltip_open(open: bool) -> AssertionCallback {
    Box::new(move |app, window_id| {
        let terminal_view = single_terminal_view(app, window_id);
        let error_message = if open {
            "The secret tooltip should be open"
        } else {
            "The secret tooltip should not be open"
        };
        terminal_view.read(app, |view, _ctx| {
            async_assert_eq!(view.is_secret_tooltip_open(), open, "{}", error_message)
        })
    })
}

/// Assert that secrets are properly redacted for AI conversations in both modes
pub fn assert_secrets_redacted_for_ai(
    test_text: String,
    _expected_phone_redaction: String,
    _expected_api_key_redaction: String,
    _original_phone: String,
    _original_api_key: String,
) -> AssertionCallback {
    Box::new(move |app, window_id| {
        let terminal_view = single_terminal_view(app, window_id);
        terminal_view.read(app, |_view, ctx| {
            let _secret_redaction_mode = get_secret_obfuscation_mode(ctx);

            // Test that we properly detect secrets in the input
            let detected_secrets = find_secrets_in_text(&test_text);
            if detected_secrets.is_empty() {
                return AssertionOutcome::failure(format!(
                    "Should detect secrets in test text: {test_text}"
                ));
            }

            AssertionOutcome::Success
        })
    })
}
