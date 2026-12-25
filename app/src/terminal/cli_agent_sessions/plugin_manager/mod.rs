pub(crate) mod claude;
pub(crate) mod codex;
pub(crate) mod deepseek;
pub(crate) mod gemini;
pub(crate) mod opencode;

use std::cmp::Ordering;
use std::path::PathBuf;

use async_trait::async_trait;

use crate::features::FeatureFlag;
use crate::terminal::shell::ShellType;
use crate::terminal::CLIAgent;
use claude::ClaudeCodePluginManager;
use codex::CodexPluginManager;
use deepseek::DeepSeekPluginManager;
use gemini::GeminiPluginManager;
use opencode::OpenCodePluginManager;

/// Distinguishes whether the plugin instructions modal should show install or update steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginModalKind {
    Install,
    Update,
}

/// A single step in the plugin install/update instructions pane.
pub(crate) struct PluginInstructionStep {
    pub description: &'static str,
    pub command: &'static str,
    /// When true, the code block shows a "Run" button that inserts the command into the terminal.
    /// Defaults-by-convention to `true`; set to `false` for steps that are not runnable
    /// (e.g. config file snippets).
    pub executable: bool,
    /// Optional URL rendered as a clickable "Learn more" link after the description.
    /// When set with an empty `command`, the code block is omitted entirely.
    pub link: Option<&'static str>,
}

/// All content needed to render the plugin instructions pane for a given agent.
pub(crate) struct PluginInstructions {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub steps: Vec<PluginInstructionStep>,
    /// Displayed after the steps in the same style as the subtitle, one per paragraph.
    pub post_install_notes: Vec<&'static str>,
}

/// Compares two `X.Y.Z` version strings.
/// Returns `Ordering::Less` if `a < b`, etc.
/// Unparseable components are treated as 0.
pub(crate) fn compare_versions(a: &str, b: &str) -> Ordering {
    let parse = |s: &str| -> [u64; 3] {
        let mut parts = s.splitn(3, '.');
        let major = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
        let minor = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
        let patch = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
        [major, minor, patch]
    };
    parse(a).cmp(&parse(b))
}

/// Manages the Zap notification plugin for a specific CLI agent.
///
/// Each supported CLI agent has its own implementation that knows how to
/// check installation state and perform install/update operations.
#[async_trait]
pub(crate) trait CliAgentPluginManager: Send + Sync {
    /// The minimum plugin version required by this Zap build.
    fn minimum_plugin_version(&self) -> &'static str;

    /// Whether this agent supports one-click auto-install/update.
    /// When `false`, the footer always opens the manual instructions modal.
    fn can_auto_install(&self) -> bool;

    /// Whether the Zap notification plugin is installed.
    /// Default returns `false` (no filesystem check).
    fn is_installed(&self) -> bool {
        false
    }

    /// Manual installation instructions for the modal UI.
    fn install_instructions(&self) -> &'static PluginInstructions;

    /// Whether this agent supports version-based update checking.
    /// When `false`, the update chip is never shown; only the install chip appears.
    fn supports_update(&self) -> bool {
        true
    }

    /// Manual update instructions for the modal UI.
    fn update_instructions(&self) -> &'static PluginInstructions;
}

/// Returns a plugin manager for the given CLI agent, or `None` if the agent
/// doesn't have Zap notification plugin support.
pub(crate) fn plugin_manager_for(agent: CLIAgent) -> Option<Box<dyn CliAgentPluginManager>> {
    plugin_manager_for_with_shell(agent, None, None, None)
}
/// Returns a plugin manager for the given CLI agent, or `None` if the agent
/// doesn't have Zap notification plugin support.
///
/// When a shell path and type are provided, plugin commands run through that shell.
/// When `path_env_var` is provided, it is set as the PATH for plugin commands
/// (needed for nvm-installed tools that are only on PATH in interactive shells).
pub(crate) fn plugin_manager_for_with_shell(
    agent: CLIAgent,
    shell_path: Option<PathBuf>,
    shell_type: Option<ShellType>,
    path_env_var: Option<String>,
) -> Option<Box<dyn CliAgentPluginManager>> {
    match agent {
        CLIAgent::Claude => Some(Box::new(ClaudeCodePluginManager::new(
            shell_path,
            shell_type,
            path_env_var,
        ))),
        CLIAgent::OpenCode
            if FeatureFlag::OpenCodeNotifications.is_enabled()
                && FeatureFlag::HOANotifications.is_enabled() =>
        {
            Some(Box::new(OpenCodePluginManager))
        }
        CLIAgent::Codex
            if FeatureFlag::CodexNotifications.is_enabled()
                && FeatureFlag::HOANotifications.is_enabled() =>
        {
            Some(Box::new(CodexPluginManager))
        }
        CLIAgent::Gemini
            if FeatureFlag::GeminiNotifications.is_enabled()
                && FeatureFlag::HOANotifications.is_enabled() =>
        {
            Some(Box::new(GeminiPluginManager::new(
                shell_path,
                shell_type,
                path_env_var,
            )))
        }
        CLIAgent::DeepSeek if FeatureFlag::HOANotifications.is_enabled() => {
            Some(Box::new(DeepSeekPluginManager))
        }
        CLIAgent::OpenCode
        | CLIAgent::Codex
        | CLIAgent::Gemini
        | CLIAgent::DeepSeek
        | CLIAgent::Amp
        | CLIAgent::Droid
        | CLIAgent::Copilot
        | CLIAgent::Pi
        | CLIAgent::Auggie
        | CLIAgent::CursorCli
        | CLIAgent::Goose
        | CLIAgent::Antigravity
        | CLIAgent::Unknown => None,
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
