use crate::workspace::tab_settings::{
    VerticalTabsCompactSubtitle, VerticalTabsDisplayGranularity, VerticalTabsPrimaryInfo,
    VerticalTabsTabItemMode, VerticalTabsViewMode,
};

/// Which display option on the vertical tabs settings popup the user changed,
/// along with the new value they picked.
#[derive(Clone, Copy, Debug)]
pub enum VerticalTabsDisplayOption {
    DisplayGranularity(VerticalTabsDisplayGranularity),
    TabItemMode(VerticalTabsTabItemMode),
    ViewMode(VerticalTabsViewMode),
    PrimaryInfo(VerticalTabsPrimaryInfo),
    CompactSubtitle(VerticalTabsCompactSubtitle),
    ShowPrLink(bool),
    ShowDiffStats(bool),
    ShowDetailsOnHover(bool),
}

/// Where in the vertical tabs UI a clickable diff-stats or GitHub PR chip
/// was rendered when the user clicked it.
#[derive(Clone, Copy, Debug)]
pub enum VerticalTabsChipEntrypoint {
    /// The chip was rendered on a row representing a single pane
    /// (display granularity: Panes).
    Pane,
    /// The chip was rendered on a row representing a tab group
    /// (display granularity: Tabs).
    Tab,
    /// The chip was rendered inside the detail sidecar that appears on row hover.
    DetailsSidecar,
}

#[derive(Debug)]
pub enum VerticalTabsTelemetryEvent {
    /// The user updated a display option in the vertical tabs settings popup.
    DisplayOptionChanged(VerticalTabsDisplayOption),
    /// The user clicked the diff stats chip on a vertical tabs row or the detail sidecar.
    DiffStatsChipClicked {
        entrypoint: VerticalTabsChipEntrypoint,
    },
    /// The user clicked the GitHub PR chip on a vertical tabs row or the detail sidecar.
    PrChipClicked {
        entrypoint: VerticalTabsChipEntrypoint,
    },
}
