use warpui::elements::MainAxisSize;

/// Represents the type of alert. Controls color and icon in order to communicate success, error, etc.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum AlertFlavor {
    #[default]
    Default,
    Success,
    Error,
    Warning,
}

/// Configuration passed from parent to control the alert's appearance and behavior
#[derive(Default)]
pub struct AlertConfig {
    pub flavor: AlertFlavor,
    pub message: String,
    pub main_axis_size: Option<MainAxisSize>,
}

// Convenience methods for creating common alert configurations
impl AlertConfig {
    pub fn new(message: String, flavor: AlertFlavor) -> Self {
        Self {
            flavor,
            message,
            main_axis_size: None,
        }
    }

    #[allow(dead_code)]
    pub fn success(message: String) -> Self {
        Self::new(message, AlertFlavor::Success)
    }
}
