//! VS Code's default font stacks, expressed as ordered candidate lists. Fonts are referenced by
//! name only; nothing is bundled. A candidate that is not installed is skipped.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Mac,
    Windows,
    Linux,
}

impl Os {
    pub const fn current() -> Os {
        if cfg!(target_os = "macos") {
            Os::Mac
        } else if cfg!(target_os = "windows") {
            Os::Windows
        } else {
            Os::Linux
        }
    }
}

/// VS Code's `editor.fontFamily` / `terminal.integrated.fontFamily` defaults.
pub fn monospace_candidates(os: Os) -> &'static [&'static str] {
    match os {
        Os::Mac => &["Menlo", "Monaco", "Courier New", "monospace"],
        Os::Windows => &["Consolas", "Courier New", "monospace"],
        Os::Linux => &["Droid Sans Mono", "monospace"],
    }
}

/// The system UI font stack VS Code uses for its chrome.
pub fn ui_candidates(os: Os) -> &'static [&'static str] {
    match os {
        Os::Mac => &["-apple-system", "SF Pro Text", "Helvetica Neue"],
        Os::Windows => &["Segoe UI"],
        Os::Linux => &["system-ui", "Ubuntu", "Droid Sans", "sans-serif"],
    }
}

/// The first candidate for which `is_installed` returns true.
pub fn pick_first_available<'a>(
    candidates: &[&'a str],
    mut is_installed: impl FnMut(&str) -> bool,
) -> Option<&'a str> {
    candidates.iter().copied().find(|name| is_installed(name))
}

/// Name stored as the default of the monospace font setting on this platform.
pub fn default_monospace_font_name() -> &'static str {
    monospace_candidates(Os::current())[0]
}

#[cfg(test)]
#[path = "font_stack_tests.rs"]
mod tests;
