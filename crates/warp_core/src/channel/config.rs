use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::AppId;

#[derive(Debug, Deserialize, Serialize)]
pub struct ChannelConfig {
    /// The application ID for this channel.
    pub app_id: AppId,

    /// The name of the file to which logs should be written.
    pub logfile_name: Cow<'static, str>,

    /// Configuration for autoupdate functionality.
    pub autoupdate_config: Option<AutoupdateConfig>,
}

#[cfg(not(feature = "test-util"))]
pub(crate) const DISABLED_HTTP_SENTINEL: &str = "http://192.0.2.0:9";

#[derive(Debug, Deserialize, Serialize)]
pub struct AutoupdateConfig {
    /// The base URL for fetching autoupdate versions and updated release bundles.
    pub releases_base_url: Cow<'static, str>,
    /// Whether or not to display menu items relating to autoupdate.
    pub show_autoupdate_menu_items: bool,
}

#[cfg(all(test, not(feature = "test-util")))]
mod tests {
    use super::*;

    #[test]
    fn disabled_http_sentinel_matches_legacy_literal() {
        assert_eq!(DISABLED_HTTP_SENTINEL, "http://192.0.2.0:9");
    }
}
