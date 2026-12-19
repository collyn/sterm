# STerm Desktop — English (source-of-truth locale)
# 本文件由多 agent 并行编辑,各自维护自己的 SECTION,key 以 surface 前缀隔离避免冲突。
# 加 key 时 ctrl-F 找到对应 SECTION 头追加;新 surface 在文件末尾加新 SECTION。
#
# 命名规范:kebab-case,前缀按 surface,例 settings-ai-title / drive-folder-rename-title
# 变量插值用 Fluent { $name } 语法,不要拼接

# =============================================================================
# SECTION: common (Owner: foundation)
# =============================================================================


common-ok = OK
common-cancel = Cancel
common-save = Save
common-confirm = Confirm
common-close = Close
common-next = Next
common-no = No
common-import = Import
common-something-went-wrong = Something went wrong
common-no-results-found = No results found.
common-edit = Edit
common-remove = Remove
common-copy = Copy
common-paste = Paste
common-search = Search
common-loading = Loading…
common-all = All
common-unknown = Unknown
common-open = Open
common-restore = Restore
common-copy-link = Copy link
common-maximize = Maximize
common-undo = Undo
common-commit = Commit
common-push = Push
common-publish = Publish
common-configure = Configure
common-cut = Cut
common-previous = Previous
common-copied-to-clipboard = Copied to clipboard
common-new = New
common-no-results = No results
common-learn-more = Learn more
common-try-again = Try again
common-settings = Settings

# =============================================================================
# SECTION: agent-management (Owner: agent-i18n-remaining)
# Files: app/src/ai/agent_management/**
# =============================================================================


# =============================================================================
# SECTION: workspace-runtime (Owner: agent-i18n-remaining)
# Files: app/src/workspace/view.rs
# =============================================================================

workspace-menu-update-warp-manually = Update STerm manually
workspace-menu-settings = Settings
workspace-menu-keyboard-shortcuts = Keyboard shortcuts
workspace-menu-documentation = Documentation
workspace-menu-feedback = Feedback
workspace-menu-view-warp-logs = View STerm logs
workspace-menu-slack = Slack
workspace-toast-disabled-synchronized-inputs = Disabled all synchronized inputs.
workspace-search-tabs-placeholder = Search tabs...
workspace-rearrange-toolbar-items = Re-arrange toolbar items
workspace-new-session-terminal = Terminal
workspace-reopen-closed-session = Reopen closed session
app-menu-new-window = New Window
app-menu-warp = STerm
app-menu-preferences = Preferences
app-menu-privacy-policy = Privacy Policy...
app-menu-debug = Debug
app-menu-set-default-terminal = Set STerm as Default Terminal
app-menu-file = File
app-menu-edit = Edit
app-menu-use-warp-prompt = Use STerm's Prompt
app-menu-copy-on-select-terminal = Copy on Select within the Terminal
app-menu-synchronize-inputs = Synchronize Inputs
app-menu-view = View
app-menu-toggle-mouse-reporting = Toggle Mouse Reporting
app-menu-toggle-scroll-reporting = Toggle Scroll Reporting
app-menu-toggle-focus-reporting = Toggle Focus Reporting
app-menu-compact-mode = Compact Mode
app-menu-tab = Tab
app-menu-blocks = Blocks
app-menu-show-in-band-command-blocks = Show In-band Command Blocks
app-menu-hide-in-band-command-blocks = Hide In-band Command Blocks
app-menu-show-warpified-ssh-blocks = Show Warpified SSH Blocks
app-menu-hide-warpified-ssh-blocks = Hide Warpified SSH Blocks
app-menu-show-initialization-block = Show Initialization Block
app-menu-hide-initialization-block = Hide Initialization Block
app-menu-window = Window
app-menu-enable-shell-debug-mode = Enable Shell Debug Mode (-x) for New Sessions
app-menu-disable-shell-debug-mode = Disable Shell Debug Mode (-x) for New Sessions
app-menu-enable-pty-recording = Enable PTY Recording Mode (warp.pty.recording)
app-menu-disable-pty-recording = Disable PTY Recording Mode (warp.pty.recording)
app-menu-enable-in-band-generators = Enable in-band generators for new sessions
app-menu-disable-in-band-generators = Disable in-band generators for new sessions
app-menu-manually-toggle-network-status = Manually Toggle Network Status
app-menu-export-default-settings-csv = Export Default Settings as CSV to home dir
app-menu-send-feedback = Send Feedback...
app-menu-help = Help
app-menu-warp-documentation = STerm Documentation...
app-menu-github-issues = GitHub Issues...
app-menu-warp-slack-community = STerm Slack Community...
workspace-update-and-relaunch-warp = Update and relaunch STerm
workspace-updating-to-version = Updating to ({ $version })
workspace-update-warp-manually = Update STerm manually
pane-new-tab-title = New tab

# =============================================================================
# SECTION: terminal-runtime (Owner: agent-i18n-remaining)
# Files: app/src/terminal/view.rs
# =============================================================================

terminal-banner-completions-not-working-prefix = Seems like your completions are not working (
terminal-banner-more-info-lower = more info
terminal-banner-more-info = More info
terminal-banner-completions-not-working-middle = ). Enabling tmux warpification in {" "}
terminal-banner-settings = settings
terminal-banner-completions-not-working-suffix =  may resolve this issue.
terminal-banner-shell-config-incompatible = Your shell configuration is incompatible with STerm...{"  "}
terminal-banner-did-you-intend = Did you intend {" "}
terminal-banner-move-cursor =  to move the cursor?
terminal-dont-ask-again = Don't ask me this again
terminal-clear-upload = Clear upload
ssh-remote-choice-title = Choose your experience for this remote session:
ssh-remote-choice-install-extension = Install STerm's SSH extension
ssh-remote-choice-install-extension-desc = Install STerm's extension to enable agent features like file browsing, code review, and intelligent command completions in this session.
ssh-remote-choice-continue-without-installing = Continue without installing
ssh-remote-choice-continue-without-installing-desc = You'll still get a Warpified experience just without the agent features.
ssh-remote-choice-manage-warpify-settings = Manage Warpify settings
ai-notifications-mark-all-as-read = Mark all as read
code-comment = Comment
code-copy-file-path = Copy file path
code-select-all = Select all
code-replace-all = Replace all
code-goto-line-placeholder = Line number:Column
code-view-markdown-preview = View Markdown preview
markdown-display-mode-rendered = Rendered
markdown-display-mode-raw = Raw
code-review-commit-and-create-pr = Commit and create PR
notebook-link-text-placeholder = Text
notebook-link-url-placeholder = Link (web or file)
notebook-block-divider = Divider
notebook-insert-block-tooltip = Insert block
notebook-refresh-file = Refresh file
notebook-open-in-editor = Open in editor
editor-custom-keybinding = Custom...
editor-change-keybinding = Change keybinding
autosuggestion-ignore-this-suggestion = Ignore this suggestion
sterm-launch-visit-repo = Visit the repo
sterm-launch-title = STerm is now open-source
sterm-launch-description = You, our community, can participate in building STerm using an agent-first workflow.
sterm-launch-contribute-title = Contribute
sterm-launch-contribute-description = STerm's client code is now open source. Get started by using the /feedback skill to open an issue, and follow the contribution guidelines here.
sterm-launch-contribute-link-text = here
sterm-launch-oad-title = Open Automated Development
sterm-launch-oad-description = The STerm repo is managed by an agent-first local workflow powered by Oz.
sterm-launch-auto-model-title = Introducing 'auto (open-weights)'
sterm-launch-auto-model-description = We've added a new auto model that picks the best open weight model for a task, like Kimi or MiniMax.
uri-custom-uri-invalid = Custom URI is invalid.
context-node-install-nvm = Install nvm
context-node-install-node = nvm install node
context-node-installed = Installed
context-chip-change-git-branch = Change git branch
context-chip-view-pull-request = View pull request
context-chip-change-working-directory = Change working directory
context-chip-working-directory = Working directory
settings-working-directory-path-placeholder = Directory path
settings-startup-shell-executable-path-placeholder = Executable path
terminal-warpify-subshell = Warpify subshell
terminal-open-in-warp = Open in STerm
terminal-input-cli-agent-rich-input-hint = Tell the agent what to build...
terminal-input-a11y-label = Command Input.
terminal-input-a11y-helper = Input your shell command, press enter to execute. Press cmd-up to navigate to output of previously executed commands. Press cmd-l to re-focus command input.
terminal-input-ai-command-search-hint = Type '#' for AI command suggestions
terminal-input-run-commands-hint = Run commands
terminal-input-agent-hint-deploy-react-vercel = STerm anything e.g. Deploy my React app to Vercel and set up environment variables
terminal-input-agent-hint-debug-python-ci = STerm anything e.g. Help me debug why my Python tests are failing in CI
terminal-input-agent-hint-setup-microservice = STerm anything e.g. Set up a new microservice with Docker and create the deployment pipeline
terminal-input-agent-hint-fix-node-memory-leak = STerm anything e.g. Find and fix the memory leak in my Node.js application
terminal-input-agent-hint-backup-postgres = STerm anything e.g. Create a backup script for my PostgreSQL database and schedule it
terminal-input-agent-hint-migrate-mysql-postgres = STerm anything e.g. Help me migrate my data from MySQL to PostgreSQL
terminal-input-agent-hint-monitor-aws = STerm anything e.g. Set up monitoring and alerts for my AWS infrastructure
terminal-input-agent-hint-build-fastapi = STerm anything e.g. Build a REST API for my mobile app using FastAPI
terminal-input-agent-hint-optimize-sql = STerm anything e.g. Help me optimize my SQL queries that are running slowly
terminal-input-agent-hint-github-actions = STerm anything e.g. Create a GitHub Actions workflow to automatically deploy on merge
terminal-input-agent-hint-redis-cache = STerm anything e.g. Set up Redis caching for my web application
terminal-input-agent-hint-kubernetes-pods = STerm anything e.g. Help me troubleshoot why my Kubernetes pods keep crashing
terminal-input-agent-hint-bigquery-pipeline = STerm anything e.g. Build a data pipeline to process CSV files and load them into BigQuery
terminal-input-agent-hint-ssl-https = STerm anything e.g. Set up SSL certificates and configure HTTPS for my domain
terminal-input-agent-hint-refactor-legacy-code = STerm anything e.g. Help me refactor this legacy code to use modern design patterns
terminal-input-agent-hint-unit-tests = STerm anything e.g. Create unit tests for my authentication service
terminal-input-agent-hint-elk-logs = STerm anything e.g. Set up log aggregation with ELK stack for my distributed system
terminal-input-agent-hint-oauth-express = STerm anything e.g. Help me implement OAuth2 authentication in my Express.js app
terminal-input-agent-hint-optimize-docker = STerm anything e.g. Optimize my Docker images to reduce build times and size
terminal-input-agent-hint-ab-testing = STerm anything e.g. Set up A/B testing infrastructure for my web application
terminal-input-steer-agent-hint = Steer the running agent
terminal-input-steer-agent-backspace-hint = Steer the running agent, or backspace to exit
terminal-input-follow-up-hint = Ask a follow up
terminal-input-follow-up-backspace-hint = Ask a follow up, or backspace to exit
terminal-message-to-dismiss = {" "}to dismiss
terminal-message-to-execute = {" "}to execute
terminal-message-to-navigate = {" "}to navigate
terminal-message-to-cycle-tabs = {" "}to cycle tabs
terminal-starting-shell = Starting shell...
terminal-filter-block-output-placeholder = Filter block output

# =============================================================================
# SECTION: object-surfaces (Owner: agent-i18n-remaining)
# Files: app/src/code_review/**, app/src/notebooks/**, app/src/workflows/**, app/src/drive/**
# =============================================================================

code-review-tooltip-show-file-navigation = Show file navigation
code-review-discard-changes = Discard changes
code-review-create-pr = Create PR
code-review-show-saved-comment = Show saved comment
code-review-add-comment = Add comment
code-review-discard-all = Discard all
code-review-open-repository = Open repository
code-review-open-repository-tooltip = Navigate to a repo and initialize it for coding
code-review-open-file = Open file
code-review-copy-file-path = Copy file path
code-review-no-open-changes = No open changes
code-review-header-reviewing-changes = Reviewing code changes
code-review-search-diff-placeholder = Search diff sets or branches to compare…
code-review-one-comment = 1 Comment
code-review-copy-text = Copy text
code-review-file-level-comment-cannot-edit = File-level comments currently can't be edited.
code-review-outdated-comment-cannot-edit = Outdated comments can't be edited.
code-review-view-in-github = View in GitHub

# =============================================================================
# SECTION: remaining-settings-tabs-env (Owner: agent-i18n-remaining)
# Files: app/src/settings_view/**, app/src/tab_configs/**, app/src/env_vars/**
# =============================================================================

settings-language-system-default = System default
settings-language-english = English

# =============================================================================
# SECTION: onboarding-callout (Owner: agent-i18n-remaining)
# Files: crates/onboarding/src/callout/view.rs
# =============================================================================


# =============================================================================
# SECTION: language (Owner: foundation)
# Files: app/src/settings_view/appearance_page.rs (Language widget + restart modal)
# =============================================================================

language-widget-label = Language
language-widget-secondary = Restart STerm for the change to fully take effect.
language-restart-required-title = Language changed
language-restart-required-body = STerm's UI language has been updated. Some text will switch immediately, but a full restart is required for the change to take effect everywhere.

# =============================================================================
# SECTION: settings (Owner: agent-settings)
# Files: app/src/settings_view/**
# =============================================================================

# --- ANCHOR-SUB-MOD-NAV (agent-settings-mod) ---
# settings_view/mod.rs SettingsSection Display labels + context menu pane actions

# Sidebar / SettingsSection labels (Display impl)
settings-section-about = About
settings-section-appearance = Appearance
settings-section-features = Features
settings-section-keybindings = Keyboard shortcuts
settings-section-warpify = Warpify
settings-section-network = Network
settings-section-code = Code
settings-section-editor-and-code-review = Editor and Code Review
settings-title = Settings

# Context menu items (split / close pane)
settings-pane-split-right = Split pane right
settings-pane-split-left = Split pane left
settings-pane-split-down = Split pane down
settings-pane-split-up = Split pane up
settings-pane-close = Close pane

# Debug toggle setting descriptions (command palette)
settings-debug-show-init-block = Show initialization block
settings-debug-hide-init-block = Hide initialization block
settings-debug-show-inband-blocks = Show in-band command blocks
settings-debug-hide-inband-blocks = Hide in-band command blocks

# --- ANCHOR-SUB-ABOUT (agent-settings-about) ---
# 此锚点下放 settings_view/about_page.rs + main_page.rs 字符串
# 命名前缀:settings-about-* / settings-main-*

# about_page.rs
settings-about-copyright = Copyright 2026 STerm
settings-about-automatic-updates-label = Automatic updates
settings-about-automatic-updates-description = When enabled, STerm checks for new versions in the background and downloads the installer to a local cache. The currently running STerm is not touched until you click "Install now" to launch the installer yourself.
settings-about-update-checking = Checking for updates…
settings-about-update-up-to-date = STerm is up to date.
settings-about-update-available = New version { $version } is available.
settings-about-update-downloading = Downloading { $version }… { $progress }
settings-about-update-downloading-init = Downloading { $version }…
settings-about-update-ready = { $version } is downloaded and ready to install.
settings-about-update-check-now = Check for updates
settings-about-update-open-release = Download from GitHub
settings-about-update-install-now = Install now
settings-about-update-install-hint-macos = The installer will open — drag STerm into your Applications folder to finish.
settings-about-update-install-hint-windows = The setup wizard will launch — follow the prompts to finish the upgrade.
settings-about-update-install-hint-linux = The AppImage will be replaced in place and STerm will restart.
settings-about-export-logs = Export logs…
settings-about-export-logs-description = Bundles recent app logs (and MCP / update logs when present) plus a diagnostic summary into a zip you choose where to save, so you can share it for troubleshooting.
settings-about-export-logs-success = Logs exported to { $path }
settings-about-export-logs-failure = Failed to export logs: { $error }

# STerm: main_page.rs (Account / version / autoupdate) strings removed alongside
# the Account settings page. The About page now owns version / update CTAs.










# --- ANCHOR-SUB-KEYBINDINGS (agent-settings-keybindings) ---
settings-keybindings-search-placeholder = Search by name or by keys (ex. "cmd d")
settings-keybindings-conflict-warning = This shortcut conflicts with other keybinds
settings-keybindings-button-default = Default
settings-keybindings-button-cancel = Cancel
settings-keybindings-button-clear = Clear
settings-keybindings-button-save = Save
settings-keybindings-press-new-shortcut = Press new keyboard shortcut
settings-keybindings-description = Add your own custom keybindings to existing actions below.
settings-keybindings-use-prefix = Use
settings-keybindings-use-suffix = to reference these keybindings in a side pane at anytime.
settings-keybindings-subheader = Configure keyboard shortcuts
settings-keybindings-command-column = Command


# --- ANCHOR-SUB-WARPIFY (agent-settings-warpify) ---
settings-warpify-page-title = Warpify
settings-warpify-description-prefix = Configure whether STerm attempts to "Warpify" (add support for blocks, input modes, etc) certain shells.
settings-warpify-learn-more = Learn more
settings-warpify-section-subshells = Subshells
settings-warpify-section-subshells-subtitle = Subshells supported: bash, zsh, and fish.
settings-warpify-section-ssh = SSH
settings-warpify-section-ssh-subtitle = Warpify your interactive SSH sessions.
settings-warpify-added-commands = Added commands
settings-warpify-denylisted-commands = Denylisted commands
settings-warpify-denylisted-hosts = Denylisted hosts
settings-warpify-command-placeholder = command (supports regex)
settings-warpify-host-placeholder = host (supports regex)
settings-warpify-enable-ssh = Warpify SSH Sessions
settings-warpify-install-ssh-extension = Install SSH extension
settings-warpify-install-ssh-extension-description = Controls the installation behavior for STerm's SSH extension when a remote host doesn't have it installed.
settings-warpify-use-tmux = Use Tmux Warpification
settings-warpify-tmux-description = The tmux ssh wrapper works in many situations where the default one does not, but may require you to hit a button to warpify. Takes effect in new tabs.
settings-warpify-ssh-tmux-toggle-binding-label = SSH session detection for Warpification

# --- ANCHOR-SUB-NETWORK (network-settings) ---
# Global HTTP proxy settings page (see Issue #72).
settings-network-page-title = Network
settings-network-header = HTTP proxy
settings-network-description = Configure a global proxy for all outbound HTTP / WebSocket requests. Press Enter after editing a field to save.\nNew requests (BYOP model list, test connection, conversation loading, etc.) take effect immediately; long-lived clients constructed at startup (autoupdate, changelog) require an app restart.
settings-network-mode-label = Proxy mode
settings-network-mode-description = System follows OS / env vars (default); Custom uses the URL below; Off disables all proxying.
settings-network-mode-system = System
settings-network-mode-custom = Custom
settings-network-mode-off = Off
settings-network-url-label = Proxy URL
settings-network-url-placeholder = http://proxy.example.com:8080
settings-network-url-description = e.g. http://proxy.corp:8080
settings-network-username-label = Username
settings-network-username-placeholder = Username (optional)
settings-network-username-description = If the proxy requires Basic Auth, fill in the username here.
settings-network-password-label = Password
settings-network-password-placeholder = Password (saved to the OS keyring on submit)
settings-network-password-description = Submitted password is stored in the OS keyring (not in settings.toml).
settings-network-no-proxy-label = No-proxy list
settings-network-no-proxy-placeholder = localhost,127.0.0.1,.internal
settings-network-no-proxy-description = Comma-separated hosts.
settings-network-save = Save
settings-network-clear = Clear
settings-network-test-button = Test connection
settings-network-test-idle-tcp = Probes the proxy host:port via TCP. Tests reachability of the proxy itself, not internet egress — suitable for intranet-only proxies.
settings-network-test-idle-http = Sends a GET to {$url} through the current configuration. Tests internet egress.
settings-network-test-running = Testing…
settings-network-test-success-tcp = ✅ Proxy reachable ({$latency} ms)
settings-network-test-success-http = ✅ Internet reachable ({$latency} ms)
settings-network-test-failed-tcp = ❌ Cannot reach proxy: {$error}
settings-network-test-failed-http = ❌ Connection failed: {$error}
















# --- ANCHOR-SUB-FEATURES (agent-settings-features) ---
# settings_view/features_page.rs P0 + P1(category + toggle labels)
# 命名前缀:settings-features-*
settings-features-category-general = General
settings-features-category-session = Session
settings-features-category-keys = Keys
settings-features-category-text-editing = Text Editing
settings-features-category-terminal-input = Terminal Input
settings-features-category-terminal = Terminal
settings-features-category-notifications = Notifications
settings-features-category-workflows = Workflows
settings-features-category-system = System
settings-features-open-links-in-desktop = Open links in desktop app
settings-features-open-links-in-desktop-tooltip = Automatically open links in desktop app whenever possible.
settings-features-restore-session = Restore windows, tabs, and panes on startup
settings-features-persist-conversations = Save agent conversations to local history
settings-features-show-sticky-command-header = Show sticky command header
settings-features-show-link-tooltip = Show tooltip on click on links
settings-features-show-quit-warning = Show warning before quitting/logging out
settings-features-quit-on-last-window-closed = Quit when all windows are closed
settings-features-mouse-scroll-multiplier = Lines scrolled by mouse wheel interval
settings-features-auto-open-code-review = Auto open code review panel
settings-features-max-rows-per-block = Maximum rows in a block
settings-features-ssh-wrapper = STerm SSH Wrapper
settings-features-ssh-auto-discovery = Auto-discover SSH hosts
settings-features-receive-desktop-notifications = Receive desktop notifications from STerm
settings-features-show-in-app-agent-notifications = Show in-app agent notifications
settings-features-global-hotkey-label = Global hotkey:
settings-features-global-hotkey-not-supported-on-wayland = Not supported on Wayland.
settings-features-autocomplete-symbols = Autocomplete quotes, parentheses, and brackets
settings-features-error-underlining = Error underlining for commands
settings-features-syntax-highlighting = Syntax highlighting for commands
settings-features-completions-while-typing = Open completions menu as you type
settings-features-command-corrections = Suggest corrected commands
settings-features-expand-aliases = Expand aliases as you type
settings-features-middle-click-paste = Middle-click to paste
settings-features-at-context-menu = Enable '@' context menu in terminal mode
settings-features-slash-commands-in-terminal = Enable slash commands in terminal mode
settings-features-show-input-message-bar = Show terminal input message line
settings-features-show-autosuggestion-hint = Show autosuggestion keybinding hint
settings-features-show-autosuggestion-ignore = Show autosuggestion ignore button
settings-features-enable-mouse-reporting = Enable Mouse Reporting
settings-features-enable-scroll-reporting = Enable Scroll Reporting
settings-features-enable-focus-reporting = Enable Focus Reporting
settings-features-use-audible-bell = Use Audible Bell
settings-features-double-click-smart-selection = Double-click smart selection
settings-features-show-help-block-in-new-sessions = Show help block in new sessions
settings-features-copy-on-select = Copy on select
settings-features-show-global-workflows-in-command-search = Show Global Workflows in Command Search (ctrl-r)
settings-features-linux-selection-clipboard = Honor linux selection clipboard
settings-features-prefer-low-power-gpu = Prefer rendering new windows with integrated GPU (low power)
settings-features-use-wayland = Use Wayland for window management
settings-features-use-wayland-tooltip = Enables the use of Wayland
settings-features-ctrl-tab-behavior-label = Ctrl+Tab behavior:
settings-features-extra-meta-key-left-mac = Left Option key is Meta
settings-features-extra-meta-key-right-mac = Right Option key is Meta
settings-features-extra-meta-key-left-other = Left Alt key is Meta
settings-features-extra-meta-key-right-other = Right Alt key is Meta
settings-features-default-shell-header = Default shell for new sessions
settings-features-working-directory-header = Working directory for new sessions
settings-features-notify-agent-task-completed = Notify when an agent completes a task
settings-features-notify-needs-attention = Notify when a command or agent needs your attention to continue
settings-features-play-notification-sounds = Play notification sounds
settings-features-default-session-mode = Default mode for new sessions
settings-features-block-rows-description = Setting the limit above 100k lines may impact performance. Maximum rows supported is { $max_rows }.
settings-features-toast-duration-label = Toast notifications stay visible for
settings-features-tab-key-behavior = Tab key behavior
settings-features-graphics-backend-label = Preferred graphics backend
settings-features-graphics-backend-current = Current backend: { $backend }
settings-features-working-dir-home = Home directory
settings-features-working-dir-previous = Previous session's directory
settings-features-working-dir-custom = Custom directory
settings-features-undo-close-enable = Enable reopening of closed sessions
settings-features-undo-close-grace-period = Grace period (seconds)
settings-features-configure-global-hotkey = Configure Global Hotkey
settings-features-make-default-terminal = Make STerm the default terminal
settings-features-pin-top = Pin to top
settings-features-pin-bottom = Pin to bottom
settings-features-pin-left = Pin to left
settings-features-pin-right = Pin to right
settings-features-default-option = Default
settings-features-tab-behavior-completions = Open completions menu
settings-features-tab-behavior-autosuggestions = Accept autosuggestion
settings-features-tab-behavior-user-defined = User defined
settings-features-new-tab-placement-all = After all tabs
settings-features-new-tab-placement-current = After current tab
settings-features-width-percent = Width %
settings-features-height-percent = Height %
settings-features-autohide-on-focus-loss = Autohides on loss of keyboard focus
settings-features-long-running-prefix = When a command takes longer than
settings-features-long-running-suffix = seconds to complete
settings-features-keybinding-label = Keybinding
settings-features-click-set-global-hotkey = Click to set global hotkey
settings-features-cancel = Cancel
settings-features-save = Save
settings-features-press-new-shortcut = Press new keyboard shortcut
settings-features-change-keybinding = Change keybinding
settings-features-active-screen = Active Screen
settings-features-wayland-window-restore-warning = Window positions won't be restored on Wayland.
settings-features-see-docs = See docs.
settings-features-allowed-values-1-20 = Allowed Values: 1-20
settings-features-supports-floating-1-20 = Supports floating point values between 1 and 20.
settings-features-auto-open-code-review-description = When this setting is on, the code review panel will open on the first accepted diff of a conversation
settings-features-default-terminal-current = STerm is the default terminal
settings-features-takes-effect-new-sessions = This change will take effect in new sessions
settings-features-seconds = seconds
settings-features-tab-behavior-right-arrow-accepts = → accepts autosuggestions.
settings-features-tab-behavior-key-accepts = { $keybinding } accepts autosuggestions.
settings-features-completions-open-while-typing-sentence = Completions open as you type.
settings-features-completions-open-while-typing-or-key = Completions open as you type (or { $keybinding }).
settings-features-open-completions-unbound = Opening the completion menu is unbound.
settings-features-tab-behavior-key-opens-completions = { $keybinding } opens completion menu.
settings-features-word-characters-label = Characters considered part of a word
settings-features-new-tab-placement = New tab placement
settings-features-linux-selection-clipboard-tooltip = Whether the Linux primary clipboard should be supported.
settings-features-changes-apply-new-windows = Changes will apply to new windows.
settings-features-wayland-description = Enabling this setting disables global hotkey support. When disabled, text may be blurry if your Wayland compositor is using fraction scaling (ex: 125%).
settings-features-restart-warp-to-apply = Restart STerm for changes to take effect.

# --- ANCHOR-SUB-SETTINGS-PAGE-NAV (agent-settings-page-nav) ---
# 此锚点下放 settings_view/{settings_page,nav,delete_environment_confirmation_dialog,directory_color_add_picker,pane_manager}.rs 字符串
# 命名前缀:settings-page-* / settings-nav-* / settings-confirm-* / settings-color-picker-*

# ---- settings_page.rs ----
settings-page-info-icon-tooltip = Click to learn more in docs
settings-page-local-only-icon-tooltip = This setting is not synced to your other devices
settings-page-reset-to-default = Reset to default


# ---- directory_color_add_picker.rs ----
settings-color-picker-add-directory-footer = + Add directory…
settings-color-picker-add-directory-color = Add directory color

# ---- settings_file_footer.rs ----
settings-footer-open-file = Open settings file
settings-footer-alert-open-file = Open file

# --- ANCHOR-SUB-CODE (agent-settings-code) ---
settings-code-auto-open-review-panel = Auto open code review panel
settings-code-auto-open-review-panel-desc = When this setting is on, the code review panel will open on the first accepted diff of a conversation
settings-code-show-code-review-button = Show code review button
settings-code-show-code-review-button-desc = Show a button in the top right of the window to toggle the code review panel.
settings-code-show-diff-stats = Show diff stats on code review button
settings-code-show-diff-stats-desc = Show lines added and removed counts on the code review button.
settings-code-project-explorer = Project explorer
settings-code-project-explorer-desc = Adds an IDE-style project explorer / file tree to the left side tools panel.
settings-code-folder-colors = Folder colors
settings-code-folder-colors-desc = Render different folders with distinct colors in the project explorer.
settings-code-global-search = Global file search
settings-code-global-search-desc = Adds global file search to the left side tools panel.






    It will no longer be accessible by link and will be permanently deleted from STerm servers.

# --- ANCHOR-SUB-APPEARANCE (agent-settings-appearance) ---
# 此锚点下放 settings_view/appearance_page.rs 剩余字符串(不含已完成的 Language widget)
# 命名前缀:settings-appearance-*

# Categories
settings-appearance-category-themes = Themes
settings-appearance-category-language = Language
settings-appearance-category-icon = Icon
settings-appearance-category-window = Window
settings-appearance-category-input = Input
settings-appearance-category-panes = Panes
settings-appearance-category-blocks = Blocks
settings-appearance-category-text = Text
settings-appearance-category-cursor = Cursor
settings-appearance-category-tabs = Tabs
settings-appearance-category-fullscreen-apps = Full-screen Apps

# Theme widget
settings-appearance-theme-create-custom = Create your own custom theme
settings-appearance-theme-mode-light = Light
settings-appearance-theme-mode-dark = Dark
settings-appearance-theme-mode-current = Current theme
settings-appearance-theme-sync-os-label = Sync with OS
settings-appearance-theme-sync-os-description = Automatically switch between light and dark themes when your system does.

# Custom App Icon widget
settings-appearance-custom-icon-label = Customize your app icon
settings-appearance-custom-icon-bundle-warning = Changing the app icon requires the app to be bundled.
settings-appearance-custom-icon-restart-warning = You may need to restart STerm for MacOS to apply the preferred icon style.

# Window widgets
settings-appearance-window-custom-size-label = Open new windows with custom size
settings-appearance-window-columns-label = Columns
settings-appearance-window-rows-label = Rows
settings-appearance-window-opacity-label = Window Opacity:
settings-appearance-window-opacity-value = Window Opacity: { $value }
settings-appearance-window-opacity-not-supported = Transparency is not supported with your graphics drivers.
settings-appearance-window-opacity-graphics-warning = The selected graphics settings may not support rendering transparent windows.
settings-appearance-window-opacity-graphics-warning-hint = Try changing the settings for the graphics backend or integrated GPU in Features > System.
settings-appearance-window-blur-radius = Window Blur Radius: { $value }
settings-appearance-window-blur-texture-label = Use Window Blur (Acrylic texture)
settings-appearance-window-blur-texture-not-supported = The selected hardware may not support rendering transparent windows.
settings-appearance-tools-panel-consistent-label = Tools panel visibility is consistent across tabs

# Input
settings-appearance-input-type-label = Input type
settings-appearance-input-type-warp = STerm
settings-appearance-input-type-shell = Shell (PS1)
settings-appearance-input-position-label = Input position
settings-appearance-input-mode-pinned-bottom = Pin to the bottom (STerm mode)
settings-appearance-input-mode-pinned-top = Pin to the top (Reverse mode)
settings-appearance-input-mode-waterfall = Start at the top (Classic mode)

# Panes
settings-appearance-pane-dim-inactive-label = Dim inactive panes
settings-appearance-pane-focus-follows-mouse-label = Focus follows mouse

# Blocks
settings-appearance-block-compact-label = Compact mode
settings-appearance-block-jump-bottom-label = Show Jump to Bottom of Block button
settings-appearance-block-show-dividers-label = Show block dividers

# Text / Fonts
settings-appearance-font-agent-label = Agent font
settings-appearance-font-match-terminal = Match terminal
settings-appearance-font-ui-label = UI font
settings-appearance-font-terminal-label = Terminal font
settings-appearance-font-view-all-system = View all available system fonts
settings-appearance-font-weight-label = Font weight
settings-appearance-font-size-label = Font size (px)
settings-appearance-font-line-height-label = Line height
settings-appearance-font-reset-default = Reset to default
settings-appearance-font-notebook-size-label = Notebook font size
settings-appearance-font-thin-strokes-label = Use thin strokes
settings-appearance-font-thin-strokes-never = Never
settings-appearance-font-thin-strokes-low-dpi = On low-DPI displays
settings-appearance-font-thin-strokes-high-dpi = On high-DPI displays
settings-appearance-font-thin-strokes-always = Always
settings-appearance-font-min-contrast-label = Enforce minimum contrast
settings-appearance-font-min-contrast-always = Always
settings-appearance-font-min-contrast-named-only = Only for named colors
settings-appearance-font-min-contrast-never = Never
settings-appearance-font-ligatures-label = Show ligatures in terminal
settings-appearance-font-ligatures-perf-tooltip = Ligatures may reduce performance

# Cursor
settings-appearance-cursor-type-label = Cursor type
settings-appearance-cursor-blink-label = Blinking cursor

# Tabs
settings-appearance-tab-close-position-label = Tab close button position
settings-appearance-tab-close-position-right = Right
settings-appearance-tab-close-position-left = Left
settings-appearance-tab-show-indicators-label = Show tab indicators
settings-appearance-tab-show-code-review-label = Show code review button
settings-appearance-tab-preserve-active-color-label = Preserve active tab color for new tabs
settings-appearance-tab-vertical-layout-label = Use vertical tab layout
settings-appearance-tab-show-vertical-panel-in-restored-windows-label = Show vertical tabs panel in restored windows
settings-appearance-tab-show-vertical-panel-in-restored-windows-description = When enabled, reopening or restoring a window opens the vertical tabs panel even if it was closed when the window was last saved.
settings-appearance-tab-show-title-bar-search-bar-label = Show search bar in title bar
settings-appearance-tab-show-title-bar-search-bar-description = Show the "Search sessions, agents, files…" search bar in the middle of the title bar; click to open the command palette. Disable to leave the slot empty. Only applies to vertical tabs layout.
workspace-title-bar-search-placeholder = Search sessions, agents, files...
settings-appearance-tab-use-prompt-as-title-label = Use latest user prompt as conversation title in tab names
settings-appearance-tab-use-prompt-as-title-description = Show the latest user prompt instead of the generated conversation title for built-in AI and third-party agent sessions in vertical tabs.
settings-appearance-tab-toolbar-layout-label = Header toolbar layout
settings-appearance-tab-directory-colors-label = Directory tab colors
settings-appearance-tab-directory-colors-description = Automatically color tabs based on the directory or repo you're working in.
settings-appearance-tab-directory-color-default-tooltip = Default (no color)
settings-appearance-zen-mode-label = Show the tab bar
settings-appearance-zen-decoration-always = Always
settings-appearance-zen-decoration-windowed = When windowed
settings-appearance-zen-decoration-on-hover = Only on hover

# Full-screen apps
settings-appearance-alt-screen-padding-label = Use custom padding in alt-screen
settings-appearance-alt-screen-uniform-padding-label = Uniform padding (px)

# Zoom
settings-appearance-zoom-label = Zoom
settings-appearance-zoom-secondary = Adjusts the default zoom level across all windows




# =============================================================================
# SECTION: ai (Owner: agent-ai)
# Files: app/src/ai/**, app/src/ai_assistant/**
# =============================================================================

# (placeholder — to be filled by agent-ai)

# =============================================================================
# SECTION: command-palette (Owner: agent-cmdpal)
# Files: app/src/command_palette.rs, app/src/palette/**
# =============================================================================

# (placeholder)

# =============================================================================
# SECTION: drive (Owner: agent-drive)
# Files: app/src/drive/**
# =============================================================================

# (placeholder)

# =============================================================================
# SECTION: workspace (Owner: agent-workspace)
# Files: app/src/workspace/**, app/src/workspaces/**
# =============================================================================

# (placeholder)

# =============================================================================
# SECTION: modal (Owner: agent-modal)
# Files: app/src/modal/**, app/src/prompt/**, app/src/quit_warning/**
# =============================================================================

# (placeholder)

# =============================================================================
# SECTION: auth (Owner: agent-auth)
# Files: app/src/auth/**
# =============================================================================

# (placeholder)

# =============================================================================
# SECTION: banner (Owner: agent-banner)
# Files: app/src/banner/**
# =============================================================================

banner-dont-show-again = Don't show me again

# =============================================================================
# SECTION: quit-warning (Owner: agent-quit-warning)
# Files: app/src/quit_warning/mod.rs
# =============================================================================









# --- ANCHOR-SUB-KEYBINDING-DESC (agent-keybinding-descriptions) ---
# Description 文案 for keyboard binding entries shown in the Settings >
# Keyboard Shortcuts page and the command palette. Each key corresponds to
# a binding registered via `EditableBinding::new(name, description, action)`
# or `BindingDescription::new("…")`. The binding `name` (e.g.
# `workspace:open_settings_file`) is **not** translated — it is a protocol
# field used to persist user-customised shortcuts.

# Tabs / sessions
keybinding-desc-workspace-cycle-next-session = Switch to next tab
keybinding-desc-workspace-cycle-prev-session = Switch to previous tab
keybinding-desc-workspace-add-window = Create New Window
keybinding-desc-workspace-new-file = New File
keybinding-desc-workspace-zoom-in = Zoom In
keybinding-desc-workspace-zoom-out = Zoom Out
keybinding-desc-workspace-reset-zoom = Reset Zoom
keybinding-desc-workspace-increase-font-size = Increase font size
keybinding-desc-workspace-decrease-font-size = Decrease font size
keybinding-desc-workspace-reset-font-size = Reset font size to default
keybinding-desc-workspace-increase-zoom = Increase zoom level
keybinding-desc-workspace-decrease-zoom = Decrease zoom level
keybinding-desc-workspace-reset-zoom-level = Reset zoom level to default

# Project Explorer / panels
keybinding-desc-workspace-toggle-project-explorer = Toggle project explorer
keybinding-desc-workspace-toggle-project-explorer-menu = Project Explorer
keybinding-desc-workspace-show-theme-chooser = Open theme picker

# Switch to N-th tab
keybinding-desc-workspace-activate-1st-tab = Switch to 1st tab
keybinding-desc-workspace-activate-2nd-tab = Switch to 2nd tab
keybinding-desc-workspace-activate-3rd-tab = Switch to 3rd tab
keybinding-desc-workspace-activate-4th-tab = Switch to 4th tab
keybinding-desc-workspace-activate-5th-tab = Switch to 5th tab
keybinding-desc-workspace-activate-6th-tab = Switch to 6th tab
keybinding-desc-workspace-activate-7th-tab = Switch to 7th tab
keybinding-desc-workspace-activate-8th-tab = Switch to 8th tab
keybinding-desc-workspace-activate-last-tab = Switch to last tab
keybinding-desc-workspace-activate-prev-tab = Activate previous tab
keybinding-desc-workspace-activate-next-tab = Activate next tab

# Pane navigation
keybinding-desc-pane-group-navigate-prev = Activate previous pane
keybinding-desc-pane-group-navigate-next = Activate next pane

# Mouse / Notebooks / Workflows / Folders
keybinding-desc-workspace-toggle-mouse-reporting = Toggle Mouse Reporting

# New tab variants
keybinding-desc-workspace-new-tab = Create new tab
keybinding-desc-workspace-new-terminal-tab = New Terminal Tab
new-session-create-new-tab = Create New Tab
new-session-create-new-window = Create New Window
new-session-split-pane-down = Split Pane Down
new-session-split-pane-right = Split Pane Right
new-session-split-pane-up = Split Pane Up
new-session-split-pane-left = Split Pane Left
new-session-create-new-tab-with-shell = Create New Tab: { $shell }
new-session-create-new-window-with-shell = Create New Window: { $shell }
new-session-split-pane-with-shell = Split Pane { $direction }: { $shell }
new-session-direction-down = Down
new-session-direction-right = Right
new-session-direction-up = Up
new-session-direction-left = Left

# Left / right panel toggles
keybinding-desc-workspace-toggle-left-panel = Open Left Panel
keybinding-desc-workspace-toggle-right-panel = Toggle code review
keybinding-desc-workspace-toggle-right-panel-menu = Toggle Code Review
keybinding-desc-workspace-toggle-vertical-tabs = Toggle vertical tabs panel
keybinding-desc-workspace-toggle-vertical-tabs-menu = Toggle Vertical Tabs Panel
keybinding-desc-workspace-left-panel-project-explorer = Left Panel: Project explorer
keybinding-desc-workspace-left-panel-global-search = Left Panel: Global search
keybinding-desc-workspace-open-global-search = Open global search
keybinding-desc-workspace-open-global-search-menu = Global Search
keybinding-desc-workspace-close-panel = Close focused panel

# Command palette / navigation
keybinding-desc-workspace-toggle-command-palette = Toggle command palette
keybinding-desc-workspace-toggle-command-palette-menu = Command Palette
keybinding-desc-workspace-toggle-navigation-palette = Toggle navigation palette
keybinding-desc-workspace-toggle-navigation-palette-menu = Navigation Palette
keybinding-desc-workspace-toggle-files-palette = Toggle Files Palette
keybinding-desc-workspace-move-tab-left = Move tab left
keybinding-desc-workspace-move-tab-up = move tab up
keybinding-desc-workspace-move-tab-right = Move tab right
keybinding-desc-workspace-move-tab-down = move tab down

# Keybindings settings
keybinding-desc-workspace-toggle-keybindings-page = Toggle keyboard shortcuts
keybinding-desc-workspace-show-keybinding-settings = Open keybindings editor
keybinding-desc-workspace-toggle-block-snackbar = Toggle sticky command header

# Window / tab close
keybinding-desc-workspace-rename-active-tab = Rename the current tab
keybinding-desc-workspace-terminate-app = Quit STerm
keybinding-desc-workspace-close-window = Close Window
keybinding-desc-workspace-close-active-tab = Close the current tab
keybinding-desc-workspace-close-other-tabs = Close other tabs
keybinding-desc-workspace-close-tabs-right = Close tabs to the right
keybinding-desc-workspace-close-tabs-below = close tabs below

# Notifications
keybinding-desc-workspace-toggle-notifications-on = Turn notifications on
keybinding-desc-workspace-toggle-notifications-off = Turn notifications off

# Updates / changelog
keybinding-desc-workspace-update-and-relaunch = Install update and relaunch
keybinding-desc-workspace-check-for-updates = Check for updates

keybinding-desc-workspace-install-cli = Install Oz CLI command
keybinding-desc-workspace-uninstall-cli = Uninstall Oz CLI command



# Focus / import
keybinding-desc-workspace-shift-focus-left = Switch Focus to Left Panel
keybinding-desc-workspace-shift-focus-right = Switch Focus to Right Panel

# Drive / repository / AI rules / MCP
keybinding-desc-workspace-open-repository = Open repository
keybinding-desc-workspace-open-repository-menu = Open Repository
keybinding-desc-workspace-toggle-notification-mailbox = Toggle notification mailbox

# Settings pages
keybinding-desc-workspace-show-settings = Open Settings
keybinding-desc-workspace-show-settings-menu = Settings
# STerm: keybinding-desc-workspace-show-settings-account removed alongside the
# Account settings page.
keybinding-desc-workspace-show-settings-appearance = Open Settings: Appearance
keybinding-desc-workspace-show-settings-appearance-menu = Appearance...
keybinding-desc-workspace-show-settings-features = Open Settings: Features
keybinding-desc-workspace-show-settings-keyboard-shortcuts = Open Settings: Keyboard Shortcuts
keybinding-desc-workspace-show-settings-keyboard-shortcuts-menu = Configure Keyboard Shortcuts...
keybinding-desc-workspace-show-settings-about = Open Settings: About
keybinding-desc-workspace-show-settings-about-menu = About STerm
keybinding-desc-workspace-show-settings-warpify = Open Settings: Warpify
keybinding-desc-workspace-show-settings-warpify-menu = Configure Warpify...
keybinding-desc-workspace-show-settings-code = Open Settings: Code
keybinding-desc-workspace-open-settings-file = Open settings file

# Overflow menu / external links
keybinding-desc-workspace-link-to-slack = Join our Slack community (opens external link)
keybinding-desc-workspace-link-to-user-docs = View user docs (opens external link)
keybinding-desc-workspace-send-feedback = Send feedback (opens external link)
keybinding-desc-workspace-view-logs = View STerm logs
keybinding-desc-workspace-link-to-privacy-policy = View privacy policy (opens external link)

# Input / terminal / project bindings (registered outside workspace/mod.rs)
keybinding-desc-input-edit-prompt = Edit Prompt

# Workspace debug / crash / heap profile bindings
keybinding-desc-workspace-crash-macos = Crash the app (for testing local crash reporting)
keybinding-desc-workspace-crash-other = Crash the app (for testing local crash reporting)
keybinding-desc-workspace-panic = Trigger a panic (for testing local panic logging)
keybinding-desc-workspace-open-view-tree-debugger = Open view tree debugger
keybinding-desc-workspace-open-sterm-launch-modal = [Debug] Open STerm Launch Modal
keybinding-desc-workspace-reset-sterm-launch-modal-state = [Debug] Reset STerm Launch Modal State
keybinding-desc-workspace-install-opencode-warp-plugin = [Debug] Install OpenCode Warp plugin
keybinding-desc-workspace-use-local-opencode-warp-plugin = [Debug] Use local OpenCode Warp plugin (testing only)
keybinding-desc-workspace-sample-process = Sample Process
keybinding-desc-workspace-dump-heap-profile = Dump heap profile (can only be done once)

keybinding-desc-input-clear-screen = Clear screen
keybinding-desc-input-toggle-classic-completions = (Experimental) Toggle classic completions mode
keybinding-desc-input-command-search = Command Search
keybinding-desc-input-history-search = History Search
keybinding-desc-input-open-completions-menu = Open completions menu

# Terminal view bindings
keybinding-desc-terminal-alternate-paste = Alternate terminal paste
keybinding-desc-terminal-warpify-subshell = Warpify subshell
keybinding-desc-terminal-warpify-ssh-session = Warpify ssh session
keybinding-desc-terminal-cancel-process-windows = Copy text or cancel active process
keybinding-desc-terminal-cancel-process = Cancel active process
keybinding-desc-terminal-focus-input = Focus terminal input
keybinding-desc-terminal-paste = Paste
keybinding-desc-terminal-copy = Copy
keybinding-desc-terminal-reinput-commands = Reinput selected commands
keybinding-desc-terminal-reinput-commands-sudo = Reinput selected commands as root
keybinding-desc-terminal-find = Find in Terminal
keybinding-desc-terminal-select-bookmark-up = Select the closest bookmark up
keybinding-desc-terminal-select-bookmark-down = Select the closest bookmark down
keybinding-desc-terminal-open-block-context-menu = Open block context menu
keybinding-desc-terminal-copy-git-branch = Copy git branch
keybinding-desc-terminal-clear-blocks = Clear Blocks
keybinding-desc-terminal-cursor-word-left = Move cursor one word to the left within an executing command
keybinding-desc-terminal-cursor-word-right = Move cursor one word to the right within an executing command
keybinding-desc-terminal-cursor-home = Move cursor home within an executing command
keybinding-desc-terminal-cursor-end = Move cursor end within an executing command
keybinding-desc-terminal-delete-word-left = Delete word left within an executing command
keybinding-desc-terminal-delete-line-start = Delete to line start within an executing command
keybinding-desc-terminal-delete-line-end = Delete to line end within an executing command
keybinding-desc-terminal-backward-tabulation = Backward tabulation within an executing command
keybinding-desc-terminal-select-previous-block = Select previous block
keybinding-desc-terminal-select-next-block = Select next block
keybinding-desc-terminal-bookmark-selected-block = Bookmark selected block
keybinding-desc-terminal-find-within-selected-block = Find within selected block
keybinding-desc-terminal-copy-command-and-output = Copy command and output
keybinding-desc-terminal-copy-command-output = Copy command output
keybinding-desc-terminal-copy-command = Copy command
keybinding-desc-terminal-scroll-up-one-line = Scroll terminal output up one line
keybinding-desc-terminal-scroll-down-one-line = Scroll terminal output down one line
keybinding-desc-terminal-scroll-up-one-page = Scroll terminal output up one page
keybinding-desc-terminal-scroll-down-one-page = Scroll terminal output down one page
keybinding-desc-terminal-scroll-to-top-of-block = Scroll to top of selected block
keybinding-desc-terminal-scroll-to-bottom-of-block = Scroll to bottom of selected block
keybinding-desc-terminal-select-all-blocks = Select all blocks
keybinding-desc-terminal-expand-blocks-above = Expand selected blocks above
keybinding-desc-terminal-expand-blocks-below = Expand selected blocks below
keybinding-desc-terminal-insert-command-correction = Insert Command Correction
keybinding-desc-terminal-toggle-block-filter = Toggle block filter on selected or last block
keybinding-desc-terminal-toggle-sticky-command-header = Toggle Sticky Command Header in Active Pane

# Pane group bindings
keybinding-desc-pane-group-close-current-session = Close Current Session
keybinding-desc-pane-group-split-left = Split pane left
keybinding-desc-pane-group-split-up = Split pane up
keybinding-desc-pane-group-split-down = Split pane down
keybinding-desc-pane-group-split-right = Split pane right
keybinding-desc-pane-group-switch-left = Switch panes left
keybinding-desc-pane-group-switch-right = Switch panes right
keybinding-desc-pane-group-switch-up = Switch panes up
keybinding-desc-pane-group-switch-down = Switch panes down
keybinding-desc-pane-group-resize-left = Resize pane > Move divider left
keybinding-desc-pane-group-resize-right = Resize pane > Move divider right
keybinding-desc-pane-group-resize-up = Resize pane > Move divider up
keybinding-desc-pane-group-resize-down = Resize pane > Move divider down
keybinding-desc-pane-group-toggle-maximize = Toggle Maximize Active Pane

# Root view bindings
keybinding-desc-root-view-toggle-fullscreen = Toggle fullscreen


# Editor view binding desc (shared by editor/view/mod.rs, code/editor/view/actions.rs, notebooks/editor/view.rs)
keybinding-desc-editor-copy = Copy
keybinding-desc-editor-cut = Cut
keybinding-desc-editor-paste = Paste
keybinding-desc-editor-undo = Undo
keybinding-desc-editor-redo = Redo
keybinding-desc-editor-select-left-by-word = Select one word to the left
keybinding-desc-editor-select-right-by-word = Select one word to the right
keybinding-desc-editor-select-left = Select one character to the left
keybinding-desc-editor-select-right = Select one character to the right
keybinding-desc-editor-select-up = Select up
keybinding-desc-editor-select-down = Select down
keybinding-desc-editor-select-all = Select all
keybinding-desc-editor-select-to-line-start = Select to start of line
keybinding-desc-editor-select-to-line-end = Select to end of line
keybinding-desc-editor-select-to-line-start-cap = Select To Line Start
keybinding-desc-editor-select-to-line-end-cap = Select To Line End
keybinding-desc-editor-clear-and-copy-lines = Copy and clear selected lines
keybinding-desc-editor-add-next-occurrence = Add selection for next occurrence
keybinding-desc-editor-up = Move cursor up
keybinding-desc-editor-down = Move cursor down
keybinding-desc-editor-left = Move cursor left
keybinding-desc-editor-right = Move cursor right
keybinding-desc-editor-move-to-line-start = Move to start of line
keybinding-desc-editor-move-to-line-end = Move to end of line
keybinding-desc-editor-move-to-line-start-short = Move to line start
keybinding-desc-editor-move-to-line-end-short = Move to line end
keybinding-desc-editor-home = Home
keybinding-desc-editor-end = End
keybinding-desc-editor-cmd-down = Move cursor to the bottom
keybinding-desc-editor-cmd-up = Move cursor to the top
keybinding-desc-editor-move-to-and-select-buffer-start = Select and move to the top
keybinding-desc-editor-move-to-and-select-buffer-end = Select and move to the bottom
keybinding-desc-editor-move-forward-one-word = Move forward one word
keybinding-desc-editor-move-backward-one-word = Move backward one word
keybinding-desc-editor-move-forward-one-word-cap = Move Forward One Word
keybinding-desc-editor-move-backward-one-word-cap = Move Backward One Word
keybinding-desc-editor-move-to-paragraph-start = Move to the start of the paragraph
keybinding-desc-editor-move-to-paragraph-end = Move to the end of the paragraph
keybinding-desc-editor-move-to-paragraph-start-short = Move to start of paragraph
keybinding-desc-editor-move-to-paragraph-end-short = Move to end of paragraph
keybinding-desc-editor-move-to-buffer-start = Move to the start of the buffer
keybinding-desc-editor-move-to-buffer-end = Move to the end of the buffer
keybinding-desc-editor-cursor-at-buffer-start = Cursor at buffer start
keybinding-desc-editor-cursor-at-buffer-end = Cursor at buffer end
keybinding-desc-editor-backspace = Remove the previous character
keybinding-desc-editor-cut-word-left = Cut word left
keybinding-desc-editor-cut-word-right = Cut word right
keybinding-desc-editor-delete-word-left = Delete word left
keybinding-desc-editor-delete-word-right = Delete word right
keybinding-desc-editor-cut-all-left = Cut all left
keybinding-desc-editor-cut-all-right = Cut all right
keybinding-desc-editor-delete-all-left = Delete all left
keybinding-desc-editor-delete-all-right = Delete all right
keybinding-desc-editor-delete = Delete
keybinding-desc-editor-clear-lines = Clear selected lines
keybinding-desc-editor-insert-newline = Insert newline
keybinding-desc-editor-fold = Fold
keybinding-desc-editor-unfold = Unfold
keybinding-desc-editor-fold-selected-ranges = Fold selected ranges
keybinding-desc-editor-insert-last-word-prev-cmd = Insert last word of previous command
keybinding-desc-editor-move-backward-one-subword = Move Backward One Subword
keybinding-desc-editor-move-forward-one-subword = Move Forward One Subword
keybinding-desc-editor-select-left-by-subword = Select one subword to the left
keybinding-desc-editor-select-right-by-subword = Select one subword to the right
keybinding-desc-editor-accept-autosuggestion = Accept autosuggestion
keybinding-desc-editor-inspect-command = Inspect Command
keybinding-desc-editor-clear-buffer = Clear command editor
keybinding-desc-editor-add-cursor-above = Add cursor above
keybinding-desc-editor-add-cursor-below = Add cursor below
keybinding-desc-editor-insert-nonexpanding-space = Insert non-expanding space
keybinding-desc-editor-toggle-comment = Toggle comment
keybinding-desc-editor-go-to-line = Go to line
keybinding-desc-editor-find-in-code-editor = Find in code editor
keybinding-desc-editor-replace-in-code-editor = Replace in code editor
keybinding-desc-editor-move-lines-up = Move line up
keybinding-desc-editor-move-lines-down = Move line down
keybinding-desc-editor-copy-lines-up = Copy line up
keybinding-desc-editor-copy-lines-down = Copy line down
keybinding-desc-editor-delete-lines = Delete line
keybinding-desc-editor-insert-line-below = Insert line below
keybinding-desc-editor-insert-line-above = Insert line above
keybinding-desc-editor-select-line = Select line
keybinding-desc-editor-add-next-occurrence = Add selection to next find match
keybinding-desc-editor-select-all-occurrences = Select all occurrences of find match
keybinding-desc-editor-indent-lines = Indent line
keybinding-desc-editor-outdent-lines = Outdent line
keybinding-desc-editor-join-lines = Join lines
keybinding-desc-editor-jump-to-bracket = Go to matching bracket

# Code editor (Code) binding desc
keybinding-desc-code-save-as = Save file as
keybinding-desc-code-close-all-tabs = Close all tabs
keybinding-desc-code-close-saved-tabs = Close saved tabs

# Welcome view binding desc
keybinding-desc-welcome-terminal-session = Terminal session
keybinding-desc-welcome-add-repository = Add repository


# Code review binding desc
keybinding-desc-code-review-save-all = Save all unsaved files in code review
keybinding-desc-code-review-show-find = Show find bar in code review

# Project buttons binding desc
keybinding-desc-project-buttons-open-repository = Open repository
keybinding-desc-project-buttons-create-new-project = Create new project

# Find view binding desc
keybinding-desc-find-next-occurrence = Find the next occurrence of your search query
keybinding-desc-find-prev-occurrence = Find the previous occurrence of your search query

# Notebook file / notebook binding desc
keybinding-desc-notebook-focus-terminal-input-from-file = Focus Terminal Input from File
keybinding-desc-notebook-reload-file = Reload file
keybinding-desc-notebook-focus-terminal-input = Focus Terminal Input from Notebook

# Notebook editor binding desc (extra to shared editor keys)
keybinding-desc-nbeditor-deselect-command = De-select shell commands
keybinding-desc-nbeditor-select-command = Select shell command at cursor
keybinding-desc-nbeditor-select-previous-command = Select previous command
keybinding-desc-nbeditor-select-next-command = Select next command
keybinding-desc-nbeditor-run-commands = Run selected commands
keybinding-desc-nbeditor-toggle-debug = Toggle rich-text debug mode
keybinding-desc-nbeditor-debug-copy-buffer = Copy rich-text buffer
keybinding-desc-nbeditor-debug-copy-selection = Copy rich-text selection
keybinding-desc-nbeditor-log-state = Log editor state
keybinding-desc-nbeditor-edit-link = Create or edit link
keybinding-desc-nbeditor-inline-code = Toggle inline code styling
keybinding-desc-nbeditor-strikethrough = Toggle strikethrough styling
keybinding-desc-nbeditor-underline = Toggle underline styling
keybinding-desc-nbeditor-find = Find in Notebook
keybinding-desc-nbeditor-next-find-match = Focus next match
keybinding-desc-nbeditor-previous-find-match = Focus previous match
keybinding-desc-nbeditor-toggle-regex-find = Toggle regular expression search
keybinding-desc-nbeditor-toggle-case-sensitive-find = Toggle case-sensitive search

keybinding-desc-undo-close-reopen-session = Reopen closed session
keybinding-desc-right-panel-toggle-maximize-code-review = Toggle Maximize Code Review Panel

# Workspace sync inputs binding desc
keybinding-desc-workspace-disable-sync-inputs = Stop Synchronizing Any Panes
keybinding-desc-workspace-toggle-sync-inputs-tab = Toggle Synchronizing All Panes in Current Tab
keybinding-desc-workspace-toggle-sync-inputs-all-tabs = Toggle Synchronizing All Panes in All Tabs

# Workspace a11y / debug binding desc
keybinding-desc-workspace-a11y-concise = [a11y] Set concise accessibility announcements
keybinding-desc-workspace-a11y-verbose = [a11y] Set verbose accessibility announcements
keybinding-desc-workspace-copy-access-token = Copy access token to clipboard



# Terminal extras binding desc
keybinding-desc-terminal-show-history = Show History

# Notebook editor extra
keybinding-desc-nbeditor-select-to-paragraph-start = Select to start of paragraph
keybinding-desc-nbeditor-select-to-paragraph-end = Select to end of paragraph

# Misc binding desc(收尾批次:常量/LazyLock/动态描述去硬编码)
keybinding-desc-save-file = Save file
keybinding-desc-slash-command = Slash command: { $name }

# --- Terminal zero-state block (welcome chips) ---
terminal-zero-state-title = New terminal session
terminal-zero-state-cycle-history = cycle past commands and conversations
terminal-zero-state-open-code-review = open code review
terminal-zero-state-autodetect-prompts = autodetect agent prompts in terminal sessions
terminal-zero-state-dismiss = Don't show again



# --- ANCHOR-SUB-TOGGLE-PAIR (settings-toggle-pair) ---
toggle-setting-enable = Enable { $suffix }
toggle-setting-disable = Disable { $suffix }

toggle-suffix-compact-mode = compact mode
toggle-suffix-themes-sync-os = themes: sync with OS
toggle-suffix-cursor-blink = cursor blink
toggle-suffix-jump-bottom-block = jump to bottom of block button
toggle-suffix-block-dividers = block dividers
toggle-suffix-dim-inactive-panes = dim inactive panes
toggle-suffix-tab-indicators = tab indicators
toggle-suffix-focus-follows-mouse = focus follows mouse
toggle-suffix-zen-mode = zen mode
toggle-suffix-vertical-tabs = vertical tab layout
toggle-suffix-ligature-rendering = ligature rendering
toggle-suffix-copy-on-select = copy on select within the terminal
toggle-suffix-linux-selection-clipboard = linux selection clipboard
toggle-suffix-autocomplete-symbols = autocomplete quotes, parentheses, and brackets
toggle-suffix-restore-session = restore windows, tabs, and panes on startup
toggle-suffix-left-option-meta = Left Option key is Meta
toggle-suffix-left-alt-meta = Left Alt key is Meta
toggle-suffix-right-option-meta = Right Option key is Meta
toggle-suffix-right-alt-meta = Right Alt key is Meta
toggle-suffix-scroll-reporting = scroll reporting
toggle-suffix-completions-while-typing = completions while typing
toggle-suffix-command-corrections = command corrections
toggle-suffix-error-underlining = error underlining
toggle-suffix-syntax-highlighting = syntax highlighting
toggle-suffix-audible-bell = audible terminal bell
toggle-suffix-autosuggestions = autosuggestions
toggle-suffix-autosuggestion-keybinding-hint = autosuggestion keybinding hint
toggle-suffix-ssh-wrapper = STerm SSH wrapper
toggle-suffix-ssh-auto-discovery = auto-discover SSH hosts
toggle-suffix-link-tooltip = show tooltip on click on links
toggle-suffix-quit-warning = quit warning modal
toggle-suffix-alias-expansion = alias expansion
toggle-suffix-middle-click-paste = middle-click paste
toggle-suffix-code-as-default-editor = code as default editor
toggle-suffix-input-hint-text = input hint text
toggle-suffix-focus-reporting = focus reporting
toggle-suffix-smart-select = smart select
toggle-suffix-input-message-line = terminal input message line
toggle-suffix-slash-commands-terminal = slash commands in terminal mode
toggle-suffix-integrated-gpu = integrated GPU rendering (low power)
toggle-suffix-wayland = Wayland for window management
toggle-suffix-recording-mode = recording mode
toggle-suffix-inband-generators = in-band generators for new sessions
toggle-suffix-debug-network = debug network status
toggle-suffix-memory-stats = memory statistics

# Set agent thinking display
agent-thinking-display-show-collapse = Set agent thinking display: show & collapse
agent-thinking-display-always-show = Set agent thinking display: always show
agent-thinking-display-never-show = Set agent thinking display: never show

# --- ANCHOR-SUB-EXTERNAL-EDITOR (settings-external-editor) ---
settings-external-editor-choose-default = Choose an editor to open file links
settings-external-editor-choose-code-panels = Choose an editor to open files from the code review panel, project explorer, and global search
settings-external-editor-choose-layout = Choose a layout to open files in STerm
settings-external-editor-tabbed-header = Group files into single editor pane
settings-external-editor-tabbed-desc = When this setting is on, any files opened in the same tab will be automatically grouped into a single editor pane.
settings-external-editor-font-ligatures = Font ligatures and cursive letters
settings-external-editor-font-ligatures-desc = Use the font's ligatures and stylistic alternates in monospace text (like VS Code's editor.fontLigatures). Applies to text laid out afterwards.
settings-external-editor-color-by-name = Color names individually
settings-external-editor-color-by-name-desc = When on, each variable name gets its own color and parameters and attributes are italic. When off, colors follow the plain VS Code theme and only comments are italic.
settings-external-editor-prefer-markdown = Open Markdown files in STerm's Markdown Viewer by default
settings-external-editor-layout-split-pane = Split Pane
settings-external-editor-layout-new-tab = New Tab
settings-external-editor-default-app = Default App

# =============================================================================
# SECTION: context-menu (Owner: agent-context-menu)
# 鼠标右键弹出菜单。surface 前缀:menu-{block,input,ai-block,tab,pane,filetree,codeeditor}-*
# =============================================================================

# --- block 右键菜单(terminal/view.rs) ---
menu-block-copy = Copy
menu-block-copy-url = Copy URL
menu-block-copy-path = Copy path
menu-block-show-in-finder = Show in Finder
menu-block-show-containing-folder = Show containing folder
menu-block-open-in-warp = Open in STerm
menu-block-open-in-editor = Open in editor
menu-block-insert-into-input = Insert into input
menu-block-copy-command = Copy command
menu-block-copy-commands = Copy commands
menu-block-find-within-block = Find within block
menu-block-find-within-blocks = Find within blocks
menu-block-scroll-to-top-of-block = Scroll to top of block
menu-block-scroll-to-top-of-blocks = Scroll to top of blocks
menu-block-scroll-to-bottom-of-block = Scroll to bottom of block
menu-block-scroll-to-bottom-of-blocks = Scroll to bottom of blocks
menu-block-copy-output = Copy output
menu-block-copy-filtered-output = Copy filtered output
menu-block-toggle-block-filter = Toggle block filter
menu-block-toggle-bookmark = Toggle bookmark
menu-block-copy-prompt = Copy prompt
menu-block-copy-right-prompt = Copy right prompt
menu-block-copy-working-directory = Copy working directory
menu-block-copy-git-branch = Copy git branch
menu-block-edit-prompt = Edit prompt
menu-block-split-pane-right = Split pane right
menu-block-split-pane-left = Split pane left
menu-block-split-pane-down = Split pane down
menu-block-split-pane-up = Split pane up
menu-block-close-pane = Close pane

# --- input 右键菜单(terminal/view.rs) ---
menu-input-cut = Cut
menu-input-copy = Copy
menu-input-paste = Paste
menu-input-select-all = Select all
menu-input-command-search = Command search
menu-input-hide-hint-text = Hide input hint text
menu-input-show-hint-text = Show input hint text


menu-tab-rename = Rename tab
menu-tab-reset-name = Reset tab name
menu-tab-move-down = Move Tab Down
menu-tab-move-right = Move Tab Right
menu-tab-move-up = Move Tab Up
menu-tab-move-left = Move Tab Left
menu-tab-close = Close tab
menu-tab-close-other = Close other tabs
menu-tab-close-below = Close Tabs Below
menu-tab-close-right = Close Tabs to the Right
menu-tab-default-no-color = Default (no color)


# --- 文件树右键菜单(code/file_tree/view.rs) ---
menu-filetree-open-in-new-pane = Open in new pane
menu-filetree-open-in-new-tab = Open in new tab
menu-filetree-open-file = Open file
menu-filetree-new-file = New file
menu-filetree-cd-to-directory = cd to directory
menu-filetree-reveal-finder = Reveal in Finder
menu-filetree-reveal-explorer = Reveal in Explorer
menu-filetree-reveal-file-manager = Reveal in file manager
menu-filetree-rename = Rename
menu-filetree-delete = Delete
menu-filetree-copy-path = Copy path
menu-filetree-copy-relative-path = Copy relative path



# --- ANCHOR-SUB-SLASH-COMMANDS (agent-slash-commands) ---
# Slash command palette descriptions and argument hints
# (app/src/search/slash_command_menu/static_commands/commands.rs)
slash-cmd-agent-desc = Start a new conversation
slash-cmd-pr-comments-desc = Pull GitHub PR review comments
slash-cmd-docker-sandbox-desc = Create a new docker sandbox terminal session
slash-cmd-create-new-project-desc = Have Oz walk you through creating a new coding project
slash-cmd-create-new-project-hint = <describe what you want to build>
slash-cmd-open-skill-desc = Open a skill's markdown file in STerm's built-in editor
slash-cmd-skills-desc = Invoke a skill
slash-cmd-add-prompt-desc = Add new Agent prompt
slash-cmd-add-rule-desc = Add a new global rule for the agent
slash-cmd-open-file-desc = Open a file in STerm's code editor
slash-cmd-open-file-hint = <path/to/file[:line[:col]]> or "@" to search
slash-cmd-rename-tab-desc = Rename the current tab
slash-cmd-rename-tab-hint = <tab name>
slash-cmd-fork-desc = Fork the current conversation in a new pane or a new tab
slash-cmd-fork-hint = <optional prompt to send in forked conversation>
slash-cmd-open-code-review-desc = Open code review
slash-cmd-init-desc = Generate or update an AGENTS.md file
slash-cmd-open-project-rules-desc = Open the project rules file (AGENTS.md)
slash-cmd-open-settings-file-desc = Open settings file (TOML)
slash-cmd-open-repo-desc = Switch to another indexed repository
slash-cmd-open-rules-desc = View all of your global and project rules
slash-cmd-new-desc = Start a new conversation (alias for /agent)
slash-cmd-model-desc = Switch the base agent model
slash-cmd-profile-desc = Switch the active execution profile
slash-cmd-plan-desc = Prompt the agent to do some research and create a plan for a task
slash-cmd-plan-hint = <describe your task>
slash-cmd-compact-desc = Free up context by summarizing convo history
slash-cmd-compact-hint = <optional custom summarization instructions>
slash-cmd-compact-and-desc = Compact conversation and then send a follow-up prompt
slash-cmd-compact-and-hint = <prompt to send after compaction>
slash-cmd-queue-desc = Queue a prompt to send after the agent finishes responding
slash-cmd-queue-hint = <prompt to send when agent is done>
slash-cmd-fork-and-compact-desc = Fork current conversation and compact it in the forked copy
slash-cmd-fork-and-compact-hint = <optional prompt to send after compaction>
slash-cmd-fork-from-desc = Fork conversation from a specific query
slash-cmd-conversations-desc = Open conversation history
slash-cmd-prompts-desc = Search saved prompts
slash-cmd-rewind-desc = Rewind to a previous point in the conversation
slash-cmd-export-to-clipboard-desc = Export current conversation to clipboard in markdown format
slash-cmd-export-to-file-desc = Export current conversation to a markdown file
slash-cmd-export-to-file-hint = <optional filename>

# --- ANCHOR-SUB-PROMPT-TIPS ---
# Prompt editor modal (app/src/prompt/editor_modal.rs)
prompt-editor-title = Edit prompt
prompt-editor-warp-prompt-section = STerm terminal prompt
prompt-editor-shell-prompt-section = Shell prompt (PS1)
prompt-editor-restore-default = Restore default
prompt-editor-same-line-prompt = Same line prompt
prompt-editor-separator = Separator
prompt-editor-cancel = Cancel
prompt-editor-save-changes = Save changes



# --- ANCHOR-SUB-SEARCH-PALETTES ---
# Search palettes (app/src/search/command_palette/view.rs, app/src/search/welcome_palette/view.rs)
command-palette-search-placeholder = Search for a command
command-palette-no-results = No results found
command-palette-zero-state-recent = Recent
command-palette-zero-state-suggested = Suggested
welcome-palette-search-placeholder = Code, build, or search for anything...
welcome-palette-no-results = No results found
search-filter-placeholder-history = Search history
search-filter-placeholder-natural-language = e.g. replace string in file
search-filter-placeholder-actions = Search actions
search-filter-placeholder-sessions = Search sessions
search-filter-placeholder-files = Search files
search-filter-placeholder-commands = Search commands
search-filter-placeholder-blocks = Search blocks
search-filter-display-history = history
search-filter-display-natural-language = AI command suggestions
search-filter-display-actions = actions
search-filter-display-sessions = sessions
search-filter-display-files = files
search-filter-display-commands = commands
search-filter-display-blocks = blocks
search-results-menu-no-results = No results found




workspace-left-panel-project-explorer = Project explorer
project-explorer-unavailable-title = Project explorer unavailable
project-explorer-unavailable-disabled-description = The Project Explorer requires access to your local workspace. Open a new session or navigate to an active session to view.
project-explorer-unavailable-remote-description = The Project Explorer requires access to your local workspace, which isn’t supported in remote sessions.
project-explorer-unavailable-wsl-description = The Project Explorer doesn't currently work in WSL.
workspace-left-panel-global-search = Global search
workspace-left-panel-close-panel = Close panel
workspace-tabs-panel-tooltip = Tabs panel
workspace-tools-panel-tooltip = Tools panel
workspace-code-review-panel-tooltip = Code review panel
workspace-notifications-tooltip = Notifications
workspace-new-tab-tooltip = New Tab
workspace-tab-configs-tooltip = Tab configs
workspace-offline-tooltip = Some features may be unavailable offline
workspace-right-panel-open-repository = Open repository
workspace-right-panel-open-repository-tooltip = Navigate to a repo and initialize it for coding
workspace-right-panel-close-panel = Close panel
workspace-right-panel-code-review = Code review
workspace-activity-bar-open-folder = Open folder
workspace-right-panel-minimize = Minimize
workspace-right-panel-maximize = Maximize
terminal-pane-new-agent-conversation-title = New agent conversation
vertical-tabs-no-tabs-open = No tabs open
vertical-tabs-untitled-tab = Untitled tab
vertical-tabs-view-options-tooltip = View options
vertical-tabs-new-session = New session
vertical-tabs-terminal-kind-oz = Oz
vertical-tabs-pane-kind-terminal = Terminal
vertical-tabs-pane-kind-code = Code
vertical-tabs-pane-kind-code-diff = Code Diff
vertical-tabs-pane-kind-file = File
vertical-tabs-pane-kind-other = Other
vertical-tabs-setting-view-as = View as
vertical-tabs-setting-panes = Panes
vertical-tabs-setting-tabs = Tabs
vertical-tabs-setting-tab-item = Tab item
vertical-tabs-setting-focused-session = Focused session
vertical-tabs-setting-summary = Summary
vertical-tabs-setting-density = Density
vertical-tabs-setting-pane-title-as = Pane title as
vertical-tabs-setting-command-conversation = Command / Conversation
vertical-tabs-setting-working-directory = Working Directory
vertical-tabs-setting-branch = Branch
vertical-tabs-setting-additional-metadata = Additional metadata
vertical-tabs-setting-show = Show
vertical-tabs-setting-pr-link-requires-gh = Requires the GitHub CLI to be installed and authenticated
vertical-tabs-setting-pr-link = PR link
vertical-tabs-setting-diff-stats = Diff stats
vertical-tabs-setting-show-details-on-hover = Show details on hover
workspace-right-panel-unknown = Unknown
global-search-placeholder = Search in files
global-search-toggle-case-sensitivity = Toggle Case Sensitivity
global-search-toggle-regex = Toggle Regex
global-search-label = Search
global-search-no-results-gitignore = No results found. Review your gitignore files.
global-search-result-count-one = 1 result in { $files } { $files ->
        [one] file
       *[other] files
    }
global-search-result-count-many = { $n } results in { $files } { $files ->
        [one] file
       *[other] files
    }
global-search-subset-warning = The result set only contains a subset of all matches. Be more specific in your search to narrow down results.
global-search-title = Global search
global-search-description = Search in files across your current directories.
global-search-unavailable-title = Global search unavailable
global-search-unavailable-description = Global search requires access to your local workspace. Open a new session or navigate to an active session to view.
global-search-remote-description = Global search requires access to your local workspace, which isn't supported in remote sessions
global-search-unsupported-session-description = Global search doesn't currently work in Git Bash or WSL.
global-search-failed = Global search failed.

# Wasm NUX dialog (app/src/wasm_nux_dialog.rs)
wasm-nux-open-desktop-title = Open in STerm Desktop?
wasm-nux-open-desktop-detail = Future links will automatically open on desktop.
wasm-nux-open-desktop-confirm = Open in STerm
wasm-nux-download-title = Download STerm Desktop?
wasm-nux-download-description = STerm is the intelligent terminal with AI and your dev team's knowledge built-in.
wasm-nux-learn-more = Learn more
wasm-nux-download-confirm = Download
wasm-nux-object-kind-drive-objects = Drive objects
wasm-nux-object-kind-warp-links = STerm links
wasm-nux-always-open-on-web-title = Always open { $object_kind } on the web?
wasm-nux-always-open-on-web-detail = You can change this at any time in settings.
wasm-nux-yes = Yes



# CLI agent plugin instructions
cli-agent-plugin-run-on-remote = Be sure to run these commands on your remote machine.
cli-agent-plugin-codex-install-title = Enable STerm Notifications for Codex
cli-agent-plugin-codex-install-subtitle = Update Codex to the latest version, then enable in-focus notifications so STerm can display them while you work.
cli-agent-plugin-codex-update-step = Update Codex to the latest version.
cli-agent-plugin-codex-notification-step = Set the notification condition to "always" in your Codex config. Open or create ~/.codex/config.toml and add:
cli-agent-plugin-codex-restart-note = Restart Codex to apply the changes.
cli-agent-plugin-deepseek-install-title = Enable STerm Notifications for DeepSeek
cli-agent-plugin-deepseek-install-subtitle = Add the following to your DeepSeek config file (~/.deepseek/config.toml) to enable turn-completion notifications.
cli-agent-plugin-deepseek-notification-step = Set the notification condition to "always" in ~/.deepseek/config.toml:
cli-agent-plugin-deepseek-restart-note = Restart DeepSeek to apply the changes.
cli-agent-plugin-claude-install-title = Install STerm Plugin for Claude Code
cli-agent-plugin-claude-install-subtitle = Ensure that jq is installed on your machine. Then, run these commands.
cli-agent-plugin-claude-add-marketplace-step = Add the Warp plugin marketplace repository
cli-agent-plugin-install-warp-plugin-step = Install the Warp plugin
cli-agent-plugin-claude-restart-note = Restart Claude Code to activate the plugin.
cli-agent-plugin-claude-known-issues-note = There are some known issues with Claude Code's plugin system. If the plugin is not found after step 1, you can try manually adding an "extraKnownMarketplaces" entry to ~/.claude/settings.json.
cli-agent-plugin-claude-update-title = Update STerm Plugin for Claude Code
cli-agent-plugin-run-following-commands = Run the following commands.
cli-agent-plugin-remove-existing-marketplace-step = Remove the existing marketplace (if present)
cli-agent-plugin-readd-marketplace-step = Re-add the marketplace
cli-agent-plugin-install-latest-version-step = Install the latest plugin version
cli-agent-plugin-claude-restart-update-note = Restart Claude Code to activate the update.
cli-agent-plugin-gemini-install-title = Install STerm Plugin for Gemini CLI
cli-agent-plugin-gemini-run-command-restart = Run the following command, then restart Gemini CLI.
cli-agent-plugin-install-warp-extension-step = Install the Warp extension
cli-agent-plugin-gemini-restart-note = Restart Gemini CLI to activate the plugin.
cli-agent-plugin-gemini-update-title = Update STerm Plugin for Gemini CLI
cli-agent-plugin-update-warp-extension-step = Update the Warp extension
cli-agent-plugin-gemini-restart-update-note = Restart Gemini CLI to activate the update.
cli-agent-plugin-opencode-install-title = Install STerm Plugin for OpenCode
cli-agent-plugin-opencode-install-subtitle = Add the Warp plugin to your OpenCode configuration, then restart OpenCode.
cli-agent-plugin-opencode-open-config-step = Open or create your opencode.json. This can be in your project root, or the global config path:
cli-agent-plugin-opencode-add-plugin-step = Add "@warp-dot-dev/opencode-warp" to the "plugin" array in the top-level JSON object:
cli-agent-plugin-opencode-restart-note = Restart OpenCode to activate the plugin.
cli-agent-plugin-opencode-update-title = Update STerm Plugin for OpenCode
cli-agent-plugin-opencode-update-subtitle = Pin the plugin to the latest version in your opencode.json. OpenCode caches plugins per version spec, so changing the pin forces it to re-fetch on restart.
cli-agent-plugin-opencode-replace-plugin-step = Replace the existing "@warp-dot-dev/opencode-warp" entry in the "plugin" array with the explicit version:
cli-agent-plugin-opencode-restart-update-note = Restart OpenCode to load the updated plugin.

terminal-bootstrapping-checking = Checking...
terminal-bootstrapping-installing-progress = Installing... ({ $p }%)
terminal-bootstrapping-installing = Installing...
terminal-bootstrapping-updating = Updating...
terminal-bootstrapping-initializing = Initializing...
terminal-bootstrapping-installing-warp-ssh-extension-progress = Installing STerm SSH Extension... ({ $p }%)
terminal-bootstrapping-installing-warp-ssh-extension = Installing STerm SSH Extension...
terminal-bootstrapping-updating-warp-ssh-extension = Updating STerm SSH Extension...
terminal-bootstrapping-starting-shell-name = Starting { $shell }...
notebook-link-new-session = New session
notebook-link-new-session-tooltip = Open a new terminal session in this directory
notebook-link-open-terminal-session = Open in terminal session
notebook-link-open-in-editor = Open in editor
notebook-link-edit-markdown-file = Edit Markdown file
command-palette-navigation-running = Running...
command-palette-navigation-completed-over-hour = Completed over 1 hour ago
command-palette-navigation-completed-minute-ago = Completed { $mins } minute ago
command-palette-navigation-completed-minutes-ago = Completed { $mins } minutes ago
command-palette-navigation-no-timestamp = No timestamp found
command-palette-navigation-completed = Completed
command-palette-navigation-empty-session = Empty Session
common-current = Current
requested-script-expand-to-show = Expand to show script
common-hide = Hide

# =============================================================================
# SECTION: remaining-ui-surfaces (Owner: codex-i18n-remaining-ui-surfaces)
# Files: onboarding slides, auth modal, voice, launch configs, notebook file state,
#        resource center, theme picker, terminal banners, AI footer/tool output
# =============================================================================




theme-creator-theme-name = Theme name
theme-creator-background-color = Background color
theme-creator-image-subheader = Automatically generate a theme based on extracted colors from an image (.png, .jpg).
theme-creator-select-image = Select an image
theme-creator-selecting-image = Selecting image...
theme-creator-select-new-image = Select a new image
theme-creator-create-theme = Create theme
theme-creator-process-image-failed = Failed to process selected image. Please try again with a different image.
theme-chooser-current-description = Change your current theme.
theme-chooser-light-description = Pick a theme for when your system is in light mode.
theme-chooser-dark-description = Pick a theme for when your system is in dark mode.
theme-chooser-no-matching-themes = No matching themes!
resource-center-keyboard-shortcuts = Keyboard Shortcuts
resource-center-keybindings-essentials = Essentials
resource-center-keybindings-blocks = Blocks
resource-center-keybindings-input-editor = Input Editor
resource-center-keybindings-terminal = Terminal
resource-center-keybindings-fundamentals = Fundamentals

notebook-file-could-not-read = Could not read { $name }
notebook-file-loading = Loading { $name }...
notebook-file-missing-source = Missing source file

terminal-banner-p10k-supported = Powerlevel10k now supports STerm!{"  "}
terminal-banner-p10k-older-version-prefix = You seem to be running an older (unsupported) version, please follow{" "}
terminal-banner-these-instructions = these instructions
terminal-banner-update-latest-suffix = {" "}to update to the latest version.
terminal-banner-pure-unsupported = Pure is not yet supported in STerm. You might consider one of the supported prompts as an alternative.{"  "}
terminal-loading-session = Loading session...


code-review-discard-uncommitted-changes-title = Discard uncommitted changes?
code-review-discard-file-uncommitted-changes-title = Discard all uncommitted changes to file?
code-review-discard-all-changes-title = Discard all changes?
code-review-discard-file-changes-title = Discard all changes to file?
code-review-discard-uncommitted-changes-description = You're about to discard all local changes that haven't been committed.
code-review-discard-file-uncommitted-changes-description = This will restore this file to the last committed version and discard local edits.
code-review-discard-all-changes-description = You're about to discard all committed and uncommitted changes.
code-review-discard-file-main-branch-description = This will restore this file to the main branch version and discard all committed and uncommitted edits.
code-review-discard-file-branch-description = This will reset this file to the { $branch } branch version and discard all committed and uncommitted edits.
code-review-stash-changes = Stash changes
code-review-no-changes-to-commit = No changes to commit
code-review-no-git-actions-available = No git actions available
settings-import-reset-to-warp-defaults = Reset to STerm defaults
settings-import-type-theme = Theme
settings-import-type-theme-with-comma = Theme,
settings-import-type-option-as-meta = Option as Meta
settings-import-type-mouse-scroll-reporting = Mouse/Scroll Reporting
settings-import-type-font = Font
settings-import-type-default-shell = Default Shell
settings-import-type-working-directory = Working Directory
settings-import-type-global-hotkey = Global hotkey
settings-import-type-window-dimensions = Window Dimensions
settings-import-type-copy-on-select = Copy On Select
settings-import-type-window-opacity = Window Opacity
settings-import-type-cursor-blinking = Cursor Blinking
settings-import-one-other-setting = 1 other setting
settings-import-other-settings = { $count } other settings

# =============================================================================
# SECTION: remaining-ui-surfaces (Owner: agent-i18n-remaining)
# Files: app/src/workspace, app/src/terminal, app/src/code, app/src/notebooks,
#        app/src/ai, app/src/settings_view, app/src/workflows, app/src/view_components
# =============================================================================

common-update = Update
common-reject = Reject
common-open-link = Open link
common-open-file = Open file
common-open-folder = Open folder
common-save-changes = Save changes
common-do-not-show-again = Do not show again
common-dont-show-again-with-period = Don't show again.
common-resource-not-found-or-access-denied = Resource not found or access denied
workspace-close-session = Close session
workspace-notification-permission-denied-toast = STerm doesn't have permission to send desktop notifications.
workspace-troubleshoot-notifications-link = Troubleshoot notifications
workspace-update-now = Update now
workspace-update-warp = Update STerm
workspace-app-out-of-date-needs-update = Your app is out of date and needs to update.
workspace-restart-app-and-update-now = Restart app and update now
workspace-sampling-process-toast = Sampling process for 3 seconds...
workspace-version-deprecation-banner = Your app is out of date and some features may not work as expected. Please update immediately.
workspace-version-deprecation-without-permissions-banner = Some STerm features may not work as expected without updating immediately, but STerm is unable to perform the update.
workspace-new-version-unable-to-update-banner = A new version is available but STerm is unable to perform the update.
workspace-unable-to-launch-new-installed-version = STerm was unable to launch the new installed version.
terminal-copy-error = Copy error
terminal-warpify-without-tmux = Warpify without TMUX
terminal-continue-without-warpification = Continue without Warpification
terminal-always-install = Always install
terminal-never-install = Never install
terminal-ssh-report-issue-prefix = We are actively working on improving the stability of SSH in STerm. Please consider{" "}
terminal-ssh-report-issue-link = filing an issue
terminal-ssh-report-issue-suffix = {" "}on GitHub so we can better identify the problem.
terminal-ssh-why-need-tmux = Why do I need tmux?
terminal-ssh-file-uploads-title = File Uploads
terminal-ssh-close-upload-session = Close upload session
terminal-ssh-view-upload-session = View upload session
terminal-reveal-secret = Reveal secret
terminal-hide-secret = Hide secret
terminal-copy-secret = Copy secret
terminal-slow-shell-startup-banner-prefix = Seems like your shell is taking a while to start...{"  "}
terminal-more-info = More info
terminal-show-initialization-block = Show initialization block
terminal-shell-process-exited = Shell process exited
terminal-shell-process-could-not-start = Shell process could not start!
terminal-shell-process-exited-prematurely = Shell process exited prematurely!
terminal-shell-premature-subtext = Something went wrong while starting { $shell_detail } and Warpifying it, causing the process to terminate. Warpify script output is displayed here, which may point at a cause.
terminal-file-issue = File issue
notifications-banner-troubleshoot = Troubleshoot
notifications-banner-dismissed-title = We won't show this banner again, but you can always go to Settings to enable notifications.
notifications-banner-disabled-title = Notifications were turned off, but you can always go to Settings to enable notifications.
notifications-banner-enable = Enable
notifications-banner-permissions-accepted-title = Success! You are now ready to receive desktop notifications.
notifications-banner-permissions-denied-title = STerm was denied permissions to send you notifications.
notifications-banner-permissions-error-title = Something went wrong while requesting permissions.
notifications-banner-allow-permissions-title = Don't forget to 'Allow' the permissions request to finish setting up notifications.
notifications-banner-configure-notifications = Configure notifications
notifications-banner-set-permissions = Set permissions
ai-execution-profile-always-ask = Always ask
code-hunk-label = Hunk:
code-discard-this-version = Discard this version
code-overwrite = Overwrite
code-review-open-pr = Open PR
code-review-pr-created-toast = PR successfully created.
code-review-tooltip-view-changes = View changes
code-review-diffs-local-workspaces-only = Diffs only work for local workspaces.
code-review-diffs-git-repositories-only = Diffs only work for git repositories.
code-review-diffs-wsl-unsupported = Diffs don't currently work in WSL.
code-review-type-commit-message-placeholder = Type a commit message
code-review-commit-message-label = Commit message
code-failed-to-load-file-toast = Failed to load file.
code-failed-to-save-file-toast = Failed to save file.
code-file-saved-toast = File saved.
notebook-apply-link = Apply link
notebook-link-copied-toast = Link copied
tooltip-secrets-not-sent-to-warp-server = *Secrets are not sent to STerm's server.
quit-warning-dont-save = Don't Save
quit-warning-show-running-processes = Show running processes
quit-warning-save-changes-title = Save changes?
status-bar-files-changed = { $count } changed
status-bar-syntax-errors =
    { $count ->
        [one] { $count } syntax error
       *[other] { $count } syntax errors
    }
source-control-commit = Commit
source-control-message-placeholder = Message (commit staged changes)
source-control-staged-changes = Staged Changes
source-control-changes = Changes
source-control-graph = Graph
source-control-no-repository = The current folder is not a git repository.
source-control-detached = HEAD (detached)
workspace-activity-bar-source-control = Source Control
source-control-title = SOURCE CONTROL
source-control-timeline = Timeline
source-control-in-branches = In branches
source-control-loading-branches = Loading branches…
source-control-new-branch-placeholder = New branch name (Enter to create)
