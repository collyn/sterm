# STerm 桌面端 — 简体中文
# 缺失的 key 会自动 fallback 到 en/warp.ftl，所以可以分批补译。
# 术语统一：Agent → 智能体 / Block → 命令块 / Drive → 云盘 / Workflow → 工作流 / Profile → 配置

# =============================================================================
# SECTION: common (Owner: foundation)
# =============================================================================


common-ok = 确定
common-cancel = 取消
common-save = 保存
common-confirm = 确认
common-close = 关闭
common-next = 下一步
common-no = 否
common-import = 导入
common-something-went-wrong = 出了点问题
common-no-results-found = 未找到结果。
common-edit = 编辑
common-remove = 移除
common-copy = 复制
common-paste = 粘贴
common-search = 搜索
common-loading = 加载中…
common-all = 全部
common-unknown = 未知
common-open = 打开
common-restore = 恢复
common-copy-link = 复制链接
common-maximize = 最大化
common-undo = 撤销
common-commit = 提交
common-push = 推送
common-publish = 发布
common-configure = 配置
common-cut = 剪切
common-previous = 上一个
common-copied-to-clipboard = 已复制到剪贴板
common-new = 新增
common-no-results = 无结果
common-learn-more = 了解更多
common-try-again = 重试
common-settings = 设置
common-premium = 高级版
common-subscribe = 订阅

# =============================================================================
# SECTION: agent-management (Owner: agent-i18n-remaining)
# =============================================================================


# =============================================================================
# SECTION: workspace-runtime (Owner: agent-i18n-remaining)
# =============================================================================

workspace-menu-update-warp-manually = 手动更新 STerm
workspace-menu-settings = 设置
workspace-menu-keyboard-shortcuts = 快捷键
workspace-menu-documentation = 文档
workspace-menu-feedback = 反馈
workspace-menu-view-warp-logs = 查看 STerm 日志
workspace-menu-slack = Slack
workspace-toast-disabled-synchronized-inputs = 已停用所有同步输入。
workspace-search-tabs-placeholder = 搜索标签页...
workspace-rearrange-toolbar-items = 重新排列工具栏项目
workspace-new-session-terminal = 终端
workspace-reopen-closed-session = 重新打开已关闭的会话
app-menu-new-window = 新建窗口
app-menu-warp = STerm
app-menu-preferences = 偏好设置
app-menu-privacy-policy = 隐私政策...
app-menu-debug = 调试
app-menu-set-default-terminal = 将 STerm 设为默认终端
app-menu-file = 文件
app-menu-edit = 编辑
app-menu-use-warp-prompt = 使用 STerm 提示符
app-menu-copy-on-select-terminal = 在终端中选中即复制
app-menu-synchronize-inputs = 同步输入
app-menu-view = 视图
app-menu-toggle-mouse-reporting = 切换鼠标上报
app-menu-toggle-scroll-reporting = 切换滚动上报
app-menu-toggle-focus-reporting = 切换焦点上报
app-menu-compact-mode = 紧凑模式
app-menu-tab = 标签页
app-menu-blocks = 命令块
app-menu-show-in-band-command-blocks = 显示内嵌命令块
app-menu-hide-in-band-command-blocks = 隐藏内嵌命令块
app-menu-show-warpified-ssh-blocks = 显示 STerm 化 SSH 块
app-menu-hide-warpified-ssh-blocks = 隐藏 STerm 化 SSH 块
app-menu-show-initialization-block = 显示初始化命令块
app-menu-hide-initialization-block = 隐藏初始化命令块
app-menu-window = 窗口
app-menu-enable-shell-debug-mode = 为新会话启用 Shell 调试模式 (-x)
app-menu-disable-shell-debug-mode = 为新会话停用 Shell 调试模式 (-x)
app-menu-enable-pty-recording = 启用 PTY 录制模式 (warp.pty.recording)
app-menu-disable-pty-recording = 停用 PTY 录制模式 (warp.pty.recording)
app-menu-enable-in-band-generators = 为新会话启用内嵌生成器
app-menu-disable-in-band-generators = 为新会话停用内嵌生成器
app-menu-manually-toggle-network-status = 手动切换网络状态
app-menu-export-default-settings-csv = 将默认设置导出为 CSV 到主目录
app-menu-send-feedback = 发送反馈...
app-menu-help = 帮助
app-menu-warp-documentation = STerm 文档...
app-menu-github-issues = GitHub Issues...
app-menu-warp-slack-community = STerm Slack 社区...
workspace-update-and-relaunch-warp = 更新并重启 STerm
workspace-updating-to-version = 正在更新到（{ $version }）
workspace-update-warp-manually = 手动更新 STerm
pane-new-tab-title = 新建标签页

# =============================================================================
# SECTION: terminal-runtime (Owner: agent-i18n-remaining)
# =============================================================================

terminal-banner-completions-not-working-prefix = 你的补全看起来没有正常工作（
terminal-banner-more-info-lower = 更多信息
terminal-banner-more-info = 更多信息
terminal-banner-completions-not-working-middle = ）。在{" "}
terminal-banner-settings = 设置
terminal-banner-completions-not-working-suffix =  中启用 tmux warpification 可能会解决此问题。
terminal-banner-shell-config-incompatible = 你的 shell 配置与 STerm 不兼容...{"  "}
terminal-banner-did-you-intend = 你是否想用{" "}
terminal-banner-move-cursor =  移动光标？
terminal-dont-ask-again = 不再询问
terminal-clear-upload = 清除上传
ssh-remote-choice-title = 为此远程会话选择体验：
ssh-remote-choice-install-extension = 安装 STerm 的 SSH 扩展
ssh-remote-choice-install-extension-desc = 安装 Warp 扩展以在此会话中启用文件浏览、代码评审和智能命令补全等智能体功能。
ssh-remote-choice-continue-without-installing = 不安装并继续
ssh-remote-choice-continue-without-installing-desc = 你仍可获得 STerm 化体验，但不包含智能体功能。
ssh-remote-choice-manage-warpify-settings = 管理 Warpify 设置
ai-artifact-prepare-download-failed = 准备文件下载失败。
ai-notifications-mark-all-as-read = 全部标为已读
code-comment = 评论
code-copy-file-path = 复制文件路径
code-select-all = 全选
code-replace-all = 全部替换
code-goto-line-placeholder = 行号:列号
code-view-markdown-preview = 查看 Markdown 预览
markdown-display-mode-rendered = 预览
markdown-display-mode-raw = 源码
code-review-commit-and-create-pr = 提交并创建 PR
notebook-link-text-placeholder = 文本
notebook-link-url-placeholder = 链接（网页或文件）
notebook-block-divider = 分割线
notebook-insert-block-tooltip = 插入块
notebook-refresh-file = 刷新文件
notebook-open-in-editor = 在编辑器中打开
editor-custom-keybinding = 自定义...
editor-change-keybinding = 更改快捷键
autosuggestion-ignore-this-suggestion = 忽略此建议
sterm-launch-visit-repo = 访问仓库
sterm-launch-title = STerm 现已开源
sterm-launch-description = 你和我们的社区现在可以使用智能体优先的工作流参与构建 STerm。
sterm-launch-contribute-title = 参与贡献
sterm-launch-contribute-description = STerm 客户端代码现已开源。你可以先使用 /feedback skill 创建 issue，并阅读这里的贡献指南。
sterm-launch-contribute-link-text = 这里
sterm-launch-oad-title = 开放自动化开发
sterm-launch-oad-description = STerm 仓库由智能体优先的本地工作流管理，并由 Oz 本地智能体体验提供支持。
sterm-launch-auto-model-title = 介绍「auto（开放权重）」
sterm-launch-auto-model-description = 我们新增了一个 auto 模型，可为任务选择最佳开放权重模型，例如 Kimi 或 MiniMax。
uri-custom-uri-invalid = 自定义 URI 无效。
context-node-install-nvm = 安装 nvm
context-node-install-node = nvm install node
context-node-installed = 已安装
context-chip-change-git-branch = 切换 Git 分支
context-chip-view-pull-request = 查看 Pull Request
context-chip-change-working-directory = 更改工作目录
context-chip-working-directory = 工作目录
settings-working-directory-path-placeholder = 路径
settings-startup-shell-executable-path-placeholder = 可执行文件路径
terminal-warpify-subshell = Warpify subshell
terminal-open-in-warp = 在 STerm 中打开
terminal-input-cli-agent-rich-input-hint = 告诉智能体要构建什么...
terminal-input-a11y-label = 命令输入。
terminal-input-a11y-helper = 输入 shell 命令，按 Enter 执行。按 cmd-up 导航到之前执行命令的输出。按 cmd-l 重新聚焦命令输入框。
terminal-input-ai-command-search-hint = 输入 '#' 获取 AI 命令建议
terminal-input-run-commands-hint = 运行命令
terminal-input-agent-hint-deploy-react-vercel = 让 STerm 处理任何任务，例如将 React 应用部署到 Vercel 并配置环境变量
terminal-input-agent-hint-debug-python-ci = 让 STerm 处理任何任务，例如帮我调试 Python 测试在 CI 中失败的原因
terminal-input-agent-hint-setup-microservice = 让 STerm 处理任何任务，例如用 Docker 搭建新的微服务并创建部署流水线
terminal-input-agent-hint-fix-node-memory-leak = 让 STerm 处理任何任务，例如查找并修复 Node.js 应用中的内存泄漏
terminal-input-agent-hint-backup-postgres = 让 STerm 处理任何任务，例如为 PostgreSQL 数据库创建备份脚本并设置定时任务
terminal-input-agent-hint-migrate-mysql-postgres = 让 STerm 处理任何任务，例如帮我把数据从 MySQL 迁移到 PostgreSQL
terminal-input-agent-hint-monitor-aws = 让 STerm 处理任何任务，例如为 AWS 基础设施设置监控和告警
terminal-input-agent-hint-build-fastapi = 让 STerm 处理任何任务，例如用 FastAPI 为移动应用构建 REST API
terminal-input-agent-hint-optimize-sql = 让 STerm 处理任何任务，例如帮我优化运行缓慢的 SQL 查询
terminal-input-agent-hint-github-actions = 让 STerm 处理任何任务，例如创建 GitHub Actions 工作流，在合并后自动部署
terminal-input-agent-hint-redis-cache = 让 STerm 处理任何任务，例如为 Web 应用设置 Redis 缓存
terminal-input-agent-hint-kubernetes-pods = 让 STerm 处理任何任务，例如帮我排查 Kubernetes Pod 持续崩溃的原因
terminal-input-agent-hint-bigquery-pipeline = 让 STerm 处理任何任务，例如构建数据流水线来处理 CSV 文件并加载到 BigQuery
terminal-input-agent-hint-ssl-https = 让 STerm 处理任何任务，例如设置 SSL 证书并为域名配置 HTTPS
terminal-input-agent-hint-refactor-legacy-code = 让 STerm 处理任何任务，例如帮我将这段遗留代码重构为现代设计模式
terminal-input-agent-hint-unit-tests = 让 STerm 处理任何任务，例如为认证服务创建单元测试
terminal-input-agent-hint-elk-logs = 让 STerm 处理任何任务，例如为分布式系统设置 ELK 日志聚合
terminal-input-agent-hint-oauth-express = 让 STerm 处理任何任务，例如帮我在 Express.js 应用中实现 OAuth2 认证
terminal-input-agent-hint-optimize-docker = 让 STerm 处理任何任务，例如优化 Docker 镜像以减少构建时间和体积
terminal-input-agent-hint-ab-testing = 让 STerm 处理任何任务，例如为 Web 应用搭建 A/B 测试基础设施
terminal-input-steer-agent-hint = 指导正在运行的智能体
terminal-input-steer-agent-backspace-hint = 指导正在运行的智能体，或按 Backspace 退出
terminal-input-follow-up-hint = 继续追问
terminal-input-follow-up-backspace-hint = 继续追问，或按 Backspace 退出
terminal-message-to-dismiss = {" "}以关闭
terminal-message-to-execute = {" "}执行
terminal-message-to-navigate = {" "}导航
terminal-message-to-cycle-tabs = {" "}切换标签页
terminal-starting-shell = 正在启动 shell...
terminal-filter-block-output-placeholder = 筛选命令块输出

# =============================================================================
# SECTION: object-surfaces (Owner: agent-i18n-remaining)
# =============================================================================

code-review-tooltip-show-file-navigation = 显示文件导航
code-review-discard-changes = 放弃更改
code-review-create-pr = 创建 PR
code-review-show-saved-comment = 显示已保存评论
code-review-add-comment = 添加评论
code-review-discard-all = 放弃全部
code-review-open-repository = 打开仓库
code-review-open-repository-tooltip = 前往仓库并初始化用于编码
code-review-open-file = 打开文件
code-review-copy-file-path = 复制文件路径
code-review-no-open-changes = 没有打开的变更
code-review-header-reviewing-changes = 正在查看代码变更
code-review-search-diff-placeholder = 搜索要比较的 diff 集或分支…
code-review-one-comment = 1 条评论
code-review-copy-text = 复制文本
code-review-file-level-comment-cannot-edit = 暂不支持编辑文件级评论。
code-review-outdated-comment-cannot-edit = 无法编辑已过期评论。
code-review-view-in-github = 在 GitHub 中查看

# =============================================================================
# SECTION: remaining-settings-tabs-env (Owner: agent-i18n-remaining)
# =============================================================================

settings-language-system-default = 系统默认
settings-language-english = 英文

# =============================================================================
# SECTION: onboarding-callout (Owner: agent-i18n-remaining)
# =============================================================================


# =============================================================================
# SECTION: language (Owner: foundation)
# =============================================================================

language-widget-label = 语言
language-widget-secondary = 重启 STerm 以让此更改完全生效。
language-restart-required-title = 语言已切换
language-restart-required-body = STerm 的界面语言已更新。部分文字会立即切换，完整生效需要重启 STerm。

# =============================================================================
# SECTION: settings (Owner: agent-settings)
# =============================================================================

# --- ANCHOR-SUB-MOD-NAV (agent-settings-mod) ---
# settings_view/mod.rs SettingsSection 标签 + 上下文菜单分屏/关闭操作

# 侧边栏 / SettingsSection 标签（Display impl）
settings-section-about = 关于
settings-section-appearance = 外观
settings-section-features = 功能
settings-section-keybindings = 快捷键
settings-section-warpify = Warpify
settings-section-network = 网络
settings-section-code = 代码
settings-section-editor-and-code-review = 编辑器与代码评审
settings-title = 设置

# 上下文菜单项（分屏 / 关闭窗格）
settings-pane-split-right = 向右拆分窗格
settings-pane-split-left = 向左拆分窗格
settings-pane-split-down = 向下拆分窗格
settings-pane-split-up = 向上拆分窗格
settings-pane-close = 关闭窗格

# 调试开关设置描述（命令面板）
settings-debug-show-init-block = 显示初始化命令块
settings-debug-hide-init-block = 隐藏初始化命令块
settings-debug-show-inband-blocks = 显示行内命令块
settings-debug-hide-inband-blocks = 隐藏行内命令块

# --- ANCHOR-SUB-ABOUT (agent-settings-about) ---

# about_page.rs
settings-about-copyright = 版权所有 2026 STerm
settings-about-automatic-updates-label = 自动检查更新
settings-about-automatic-updates-description = 开启后，STerm 会在后台定期检查是否有新版本;发现新版本后自动下载安装包到本地缓存,等您主动点击「立即安装」时才会启动安装程序,期间不会改动当前正在运行的 STerm。
settings-about-update-checking = 正在检查更新…
settings-about-update-up-to-date = 已是最新版本。
settings-about-update-available = 发现新版本 { $version }。
settings-about-update-downloading = 正在下载 { $version }… { $progress }
settings-about-update-downloading-init = 正在下载 { $version }…
settings-about-update-ready = { $version } 已下载,可立即安装。
settings-about-update-check-now = 检查更新
settings-about-update-open-release = 前往 GitHub 下载
settings-about-update-install-now = 立即安装
settings-about-update-install-hint-macos = 安装包将打开,请把 STerm 拖到「应用程序」文件夹完成升级。
settings-about-update-install-hint-windows = 安装向导将启动,按提示完成升级。
settings-about-update-install-hint-linux = AppImage 将就地更新并重启 STerm。
settings-about-export-logs = 导出日志…
settings-about-export-logs-description = 将最近的应用日志(以及存在时的 MCP / 自动更新日志)和一份诊断摘要打包为 zip，由您选择保存位置，便于分享给排查人员。
settings-about-export-logs-success = 日志已导出到 { $path }
settings-about-export-logs-failure = 导出日志失败：{ $error }

# STerm：main_page.rs 相关文案随 Account 设置页一同删除。










# --- ANCHOR-SUB-KEYBINDINGS (agent-settings-keybindings) ---
settings-keybindings-search-placeholder = 按名称或按键搜索（例如 "cmd d"）
settings-keybindings-conflict-warning = 此快捷键与其他快捷键冲突
settings-keybindings-button-default = 默认
settings-keybindings-button-cancel = 取消
settings-keybindings-button-clear = 清除
settings-keybindings-button-save = 保存
settings-keybindings-press-new-shortcut = 按下新的快捷键
settings-keybindings-description = 在下方为已有操作添加你自己的自定义快捷键。
settings-keybindings-use-prefix = 使用
settings-keybindings-use-suffix = 可随时在侧边栏中参考这些快捷键。
settings-keybindings-subheader = 配置键盘快捷键
settings-keybindings-command-column = 命令


# --- ANCHOR-SUB-WARPIFY (agent-settings-warpify) ---
settings-warpify-page-title = Warpify
settings-warpify-description-prefix = 配置 STerm 是否尝试对特定 Shell 执行 "Warpify"（为其添加命令块、输入模式等支持）。
settings-warpify-learn-more = 了解更多
settings-warpify-section-subshells = 子 Shell
settings-warpify-section-subshells-subtitle = 支持的子 Shell:bash、zsh、fish。
settings-warpify-section-ssh = SSH
settings-warpify-section-ssh-subtitle = 对交互式 SSH 会话启用 Warpify。
settings-warpify-added-commands = 已添加的命令
settings-warpify-denylisted-commands = 拒绝列表中的命令
settings-warpify-denylisted-hosts = 拒绝列表中的主机
settings-warpify-command-placeholder = 命令（支持正则）
settings-warpify-host-placeholder = 主机（支持正则）
settings-warpify-enable-ssh = 对 SSH 会话启用 Warpify
settings-warpify-install-ssh-extension = 安装 SSH 扩展
settings-warpify-install-ssh-extension-description = 控制远程主机未安装 STerm 的 SSH 扩展时的安装行为。
settings-warpify-use-tmux = 使用 Tmux Warpify
settings-warpify-tmux-description = tmux ssh 包装器在许多默认方式无效的场景下能正常工作，但可能需要你手动点击按钮才能 Warpify。在新标签页中生效。
settings-warpify-ssh-tmux-toggle-binding-label = 用于 Warpify 的 SSH 会话检测

# --- ANCHOR-SUB-NETWORK (network-settings) ---
# 全局 HTTP 代理设置页(见 Issue #72)。
settings-network-page-title = 网络
settings-network-header = HTTP 代理
settings-network-description = 为所有出站 HTTP / WebSocket 请求配置全局代理。改完字段后按回车保存。\n新发起的请求(BYOP 拉模型列表 / 测试连接 / 对话加载 等)立即生效;autoupdate / changelog 等启动时构造的长周期 Client 需重启应用后生效。
settings-network-mode-label = 代理模式
settings-network-mode-description = System 跟随系统 / 环境变量(默认);Custom 使用下方 URL;Off 完全禁用代理。
settings-network-mode-system = 系统代理
settings-network-mode-custom = 自定义
settings-network-mode-off = 关闭
settings-network-url-label = 代理 URL
settings-network-url-placeholder = http://proxy.example.com:8080
settings-network-url-description = 例:http://proxy.corp:8080
settings-network-username-label = 用户名
settings-network-username-placeholder = 用户名(可选)
settings-network-username-description = 若代理需要 Basic Auth,在此填用户名。
settings-network-password-label = 密码
settings-network-password-placeholder = 密码(提交后保存到系统密钥库)
settings-network-password-description = 提交后保存到 OS 密钥库(不写入 settings.toml)。
settings-network-no-proxy-label = 例外列表 (no_proxy)
settings-network-no-proxy-placeholder = localhost,127.0.0.1,.internal
settings-network-no-proxy-description = 逗号分隔的 host 列表。
settings-network-save = 保存
settings-network-clear = 清除
settings-network-test-button = 测试连接
settings-network-test-idle-tcp = 对代理 host:port 做 TCP 探测,只验证代理本身可达不验证出网 — 适合只能走内网的代理。
settings-network-test-idle-http = 用当前配置对 {$url} 发一次 GET。验证出网连通性。
settings-network-test-running = 测试中…
settings-network-test-success-tcp = ✅ 代理可达(耗时 {$latency} 毫秒)
settings-network-test-success-http = ✅ 出网正常(耗时 {$latency} 毫秒)
settings-network-test-failed-tcp = ❌ 代理不可达:{$error}
settings-network-test-failed-http = ❌ 连接失败:{$error}
















# --- ANCHOR-SUB-FEATURES (agent-settings-features) ---
settings-features-category-general = 通用
settings-features-category-session = 会话
settings-features-category-keys = 按键
settings-features-category-text-editing = 文本编辑
settings-features-category-terminal-input = 终端输入
settings-features-category-terminal = 终端
settings-features-category-notifications = 通知
settings-features-category-workflows = 工作流
settings-features-category-system = 系统
settings-features-open-links-in-desktop = 在桌面应用中打开链接
settings-features-open-links-in-desktop-tooltip = 尽可能自动在桌面应用中打开链接。
settings-features-restore-session = 启动时恢复窗口、标签页和面板
settings-features-persist-conversations = 保存智能体对话到本地历史
settings-features-show-sticky-command-header = 显示固定的命令标题栏
settings-features-show-link-tooltip = 点击链接时显示提示
settings-features-show-quit-warning = 退出/登出前显示警告
settings-features-quit-on-last-window-closed = 关闭所有窗口时退出应用
settings-features-mouse-scroll-multiplier = 鼠标滚轮每次滚动的行数
settings-features-auto-open-code-review = 自动打开代码评审面板
settings-features-max-rows-per-block = 命令块最大行数
settings-features-ssh-wrapper = STerm SSH 包装器
settings-features-ssh-auto-discovery = 自动发现 SSH 主机
settings-features-receive-desktop-notifications = 接收来自 STerm 的桌面通知
settings-features-show-in-app-agent-notifications = 显示应用内 Agent 通知
settings-features-global-hotkey-label = 全局快捷键：
settings-features-global-hotkey-not-supported-on-wayland = Wayland 下不支持。
settings-features-autocomplete-symbols = 自动补全引号、圆括号和方括号
settings-features-error-underlining = 命令错误下划线提示
settings-features-syntax-highlighting = 命令语法高亮
settings-features-completions-while-typing = 输入时自动打开补全菜单
settings-features-command-corrections = 建议修正后的命令
settings-features-expand-aliases = 输入时展开别名
settings-features-middle-click-paste = 中键点击粘贴
settings-features-at-context-menu = 在终端模式下启用「@」上下文菜单
settings-features-slash-commands-in-terminal = 在终端模式下启用斜杠命令
settings-features-show-input-message-bar = 显示终端输入消息行
settings-features-show-autosuggestion-hint = 显示自动建议快捷键提示
settings-features-show-autosuggestion-ignore = 显示自动建议忽略按钮
settings-features-enable-mouse-reporting = 启用鼠标事件上报
settings-features-enable-scroll-reporting = 启用滚动事件上报
settings-features-enable-focus-reporting = 启用焦点事件上报
settings-features-use-audible-bell = 启用响铃
settings-features-double-click-smart-selection = 双击智能选择
settings-features-show-help-block-in-new-sessions = 新会话中显示帮助命令块
settings-features-copy-on-select = 选中即复制
settings-features-show-global-workflows-in-command-search = 在命令搜索（ctrl-r）中显示全局工作流
settings-features-linux-selection-clipboard = 兼容 Linux 选区剪贴板
settings-features-prefer-low-power-gpu = 新窗口优先使用集成 GPU 渲染（低功耗）
settings-features-use-wayland = 使用 Wayland 进行窗口管理
settings-features-use-wayland-tooltip = 启用 Wayland 支持
settings-features-ctrl-tab-behavior-label = Ctrl+Tab 行为：
settings-features-extra-meta-key-left-mac = 左 Option 键作为 Meta
settings-features-extra-meta-key-right-mac = 右 Option 键作为 Meta
settings-features-extra-meta-key-left-other = 左 Alt 键作为 Meta
settings-features-extra-meta-key-right-other = 右 Alt 键作为 Meta
settings-features-default-shell-header = 新会话默认 shell
settings-features-working-directory-header = 新会话工作目录
settings-features-notify-agent-task-completed = Agent 完成任务时通知
settings-features-notify-needs-attention = 命令或 Agent 需要继续操作时通知
settings-features-play-notification-sounds = 播放通知声音
settings-features-default-session-mode = 新会话默认模式
settings-features-block-rows-description = 将上限设置为超过 10 万行可能影响性能。最大支持行数为 { $max_rows }。
settings-features-toast-duration-label = Toast 通知保持显示时长
settings-features-tab-key-behavior = Tab 键行为
settings-features-graphics-backend-label = 首选图形后端
settings-features-graphics-backend-current = 当前后端：{ $backend }
settings-features-working-dir-home = 用户主目录
settings-features-working-dir-previous = 上一个会话的目录
settings-features-working-dir-custom = 自定义目录
settings-features-undo-close-enable = 启用重新打开已关闭的会话
settings-features-undo-close-grace-period = 宽限期（秒）
settings-features-configure-global-hotkey = 配置全局快捷键
settings-features-make-default-terminal = 将 STerm 设为默认终端
settings-features-pin-top = 固定到顶部
settings-features-pin-bottom = 固定到底部
settings-features-pin-left = 固定到左侧
settings-features-pin-right = 固定到右侧
settings-features-default-option = 默认
settings-features-tab-behavior-completions = 打开补全菜单
settings-features-tab-behavior-autosuggestions = 接受自动建议
settings-features-tab-behavior-user-defined = 用户自定义
settings-features-new-tab-placement-all = 在所有标签页之后
settings-features-new-tab-placement-current = 在当前标签页之后
settings-features-width-percent = 宽度 %
settings-features-height-percent = 高度 %
settings-features-autohide-on-focus-loss = 键盘焦点丢失时自动隐藏
settings-features-long-running-prefix = 当命令执行时间超过
settings-features-long-running-suffix = 秒时完成
settings-features-keybinding-label = 快捷键
settings-features-click-set-global-hotkey = 点击设置全局快捷键
settings-features-cancel = 取消
settings-features-save = 保存
settings-features-press-new-shortcut = 按下新的键盘快捷键
settings-features-change-keybinding = 更改快捷键
settings-features-active-screen = 当前屏幕
settings-features-wayland-window-restore-warning = 在 Wayland 下不会恢复窗口位置。
settings-features-see-docs = 查看文档。
settings-features-allowed-values-1-20 = 允许的取值范围：1-20
settings-features-supports-floating-1-20 = 支持 1 到 20 之间的浮点数。
settings-features-auto-open-code-review-description = 打开此设置后，对话中第一次接受 diff 时会自动打开代码评审面板
settings-features-default-terminal-current = STerm 已是默认终端
settings-features-takes-effect-new-sessions = 此更改会在新会话中生效
settings-features-seconds = 秒
settings-features-tab-behavior-right-arrow-accepts = 按右箭头可接受自动建议。
settings-features-tab-behavior-key-accepts = { $keybinding } 可接受自动建议。
settings-features-completions-open-while-typing-sentence = 输入时会自动打开补全菜单。
settings-features-completions-open-while-typing-or-key = 输入时会自动打开补全菜单（或按 { $keybinding }）。
settings-features-open-completions-unbound = 打开补全菜单未绑定快捷键。
settings-features-tab-behavior-key-opens-completions = { $keybinding } 可打开补全菜单。
settings-features-word-characters-label = 视为单词一部分的字符
settings-features-new-tab-placement = 新标签页位置
settings-features-linux-selection-clipboard-tooltip = 是否支持 Linux 主选区剪贴板。
settings-features-changes-apply-new-windows = 更改会应用到新窗口。
settings-features-wayland-description = 启用此设置会禁用全局快捷键支持。禁用时，如果 Wayland 合成器使用分数缩放（例如 125%），文本可能会发虚。
settings-features-restart-warp-to-apply = 重启 STerm 以使更改生效。

# --- ANCHOR-SUB-SETTINGS-PAGE-NAV (agent-settings-page-nav) ---

# ---- settings_page.rs ----
settings-page-info-icon-tooltip = 点击查看文档详情
settings-page-local-only-icon-tooltip = 此设置不会同步到你的其他设备
settings-page-reset-to-default = 重置为默认值


# ---- directory_color_add_picker.rs ----
settings-color-picker-add-directory-footer = + 添加目录…
settings-color-picker-add-directory-color = 添加目录颜色

# ---- settings_file_footer.rs ----
settings-footer-open-file = 打开设置文件
settings-footer-alert-open-file = 打开文件

# --- ANCHOR-SUB-CODE (agent-settings-code) ---
settings-code-auto-open-review-panel = 自动打开代码评审面板
settings-code-auto-open-review-panel-desc = 启用后，代码评审面板将在会话首次接受 diff 时自动打开。
settings-code-show-code-review-button = 显示代码评审按钮
settings-code-show-code-review-button-desc = 在窗口右上角显示用于切换代码评审面板的按钮。
settings-code-show-diff-stats = 在代码评审按钮上显示差异统计
settings-code-show-diff-stats-desc = 在代码评审按钮上显示新增与删除行数。
settings-code-project-explorer = 项目浏览器
settings-code-project-explorer-desc = 在左侧工具面板添加 IDE 风格的项目浏览器 / 文件树。
settings-code-folder-colors = 文件夹颜色
settings-code-folder-colors-desc = 在项目浏览器中使用不同的颜色渲染不同的文件夹。
settings-code-global-search = 全局文件搜索
settings-code-global-search-desc = 在左侧工具面板添加全局文件搜索。





    取消后将无法通过链接访问，并将从 STerm 服务器永久删除。

# --- ANCHOR-SUB-APPEARANCE (agent-settings-appearance) ---

# Categories
settings-appearance-category-themes = 主题
settings-appearance-category-language = 语言
settings-appearance-category-icon = 图标
settings-appearance-category-window = 窗口
settings-appearance-category-input = 输入
settings-appearance-category-panes = 窗格
settings-appearance-category-blocks = 命令块
settings-appearance-category-text = 文本
settings-appearance-category-cursor = 光标
settings-appearance-category-tabs = 标签页
settings-appearance-category-fullscreen-apps = 全屏应用

# Theme widget
settings-appearance-theme-create-custom = 创建你自己的自定义主题
settings-appearance-theme-mode-light = 浅色
settings-appearance-theme-mode-dark = 深色
settings-appearance-theme-mode-current = 当前主题
settings-appearance-theme-sync-os-label = 跟随系统
settings-appearance-theme-sync-os-description = 当系统切换浅色/深色时自动跟随。

# Custom App Icon widget
settings-appearance-custom-icon-label = 自定义应用图标
settings-appearance-custom-icon-bundle-warning = 修改应用图标需要应用以 bundle 形式运行。
settings-appearance-custom-icon-restart-warning = 你可能需要重启 STerm 才能让 macOS 应用所选图标样式。

# Window widgets
settings-appearance-window-custom-size-label = 以自定义尺寸打开新窗口
settings-appearance-window-columns-label = 列数
settings-appearance-window-rows-label = 行数
settings-appearance-window-opacity-label = 窗口不透明度：
settings-appearance-window-opacity-value = 窗口不透明度：{ $value }
settings-appearance-window-opacity-not-supported = 当前显卡驱动不支持透明效果。
settings-appearance-window-opacity-graphics-warning = 当前图形设置可能不支持透明窗口渲染。
settings-appearance-window-opacity-graphics-warning-hint = 请尝试在 Features > System 中调整图形后端或集成 GPU 设置。
settings-appearance-window-blur-radius = 窗口模糊半径：{ $value }
settings-appearance-window-blur-texture-label = 启用窗口模糊（Acrylic 纹理）
settings-appearance-window-blur-texture-not-supported = 当前硬件可能不支持透明窗口渲染。
settings-appearance-tools-panel-consistent-label = 工具面板在所有标签页保持一致显示

# Input
settings-appearance-input-type-label = 输入类型
settings-appearance-input-type-warp = STerm
settings-appearance-input-type-shell = Shell (PS1)
settings-appearance-input-position-label = 输入位置
settings-appearance-input-mode-pinned-bottom = 固定在底部（STerm 模式）
settings-appearance-input-mode-pinned-top = 固定在顶部（反转模式）
settings-appearance-input-mode-waterfall = 从顶部开始（经典模式）

# Panes
settings-appearance-pane-dim-inactive-label = 暗化非活动窗格
settings-appearance-pane-focus-follows-mouse-label = 焦点跟随鼠标

# Blocks
settings-appearance-block-compact-label = 紧凑模式
settings-appearance-block-jump-bottom-label = 显示「跳到命令块底部」按钮
settings-appearance-block-show-dividers-label = 显示命令块分隔线

# Text / Fonts
settings-appearance-font-agent-label = Agent 字体
settings-appearance-font-match-terminal = 匹配终端
settings-appearance-font-ui-label = UI 字体
settings-appearance-font-terminal-label = 终端字体
settings-appearance-font-view-all-system = 查看所有可用系统字体
settings-appearance-font-weight-label = 字重
settings-appearance-font-size-label = 字号（像素）
settings-appearance-font-line-height-label = 行高
settings-appearance-font-reset-default = 恢复默认
settings-appearance-font-notebook-size-label = 笔记本字号
settings-appearance-font-thin-strokes-label = 使用细笔画
settings-appearance-font-thin-strokes-never = 从不
settings-appearance-font-thin-strokes-low-dpi = 仅低 DPI 显示器
settings-appearance-font-thin-strokes-high-dpi = 仅高 DPI 显示器
settings-appearance-font-thin-strokes-always = 始终
settings-appearance-font-min-contrast-label = 强制最低对比度
settings-appearance-font-min-contrast-always = 始终
settings-appearance-font-min-contrast-named-only = 仅命名颜色
settings-appearance-font-min-contrast-never = 从不
settings-appearance-font-ligatures-label = 在终端显示连字
settings-appearance-font-ligatures-perf-tooltip = 连字可能影响性能

# Cursor
settings-appearance-cursor-type-label = 光标类型
settings-appearance-cursor-blink-label = 闪烁光标

# Tabs
settings-appearance-tab-close-position-label = 标签页关闭按钮位置
settings-appearance-tab-close-position-right = 右侧
settings-appearance-tab-close-position-left = 左侧
settings-appearance-tab-show-indicators-label = 显示标签页指示器
settings-appearance-tab-show-code-review-label = 显示代码审查按钮
settings-appearance-tab-preserve-active-color-label = 新标签页保留当前标签页颜色
settings-appearance-tab-vertical-layout-label = 使用垂直标签页布局
settings-appearance-tab-show-vertical-panel-in-restored-windows-label = 恢复窗口时显示垂直标签页面板
settings-appearance-tab-show-vertical-panel-in-restored-windows-description = 启用后，重新打开或恢复窗口时会展开垂直标签页面板，即使上次保存时该面板是关闭的。
settings-appearance-tab-show-title-bar-search-bar-label = 在标题栏显示搜索框
settings-appearance-tab-show-title-bar-search-bar-description = 在标签栏中央显示「搜索会话、智能体、文件...」搜索框，点击打开命令面板。关闭后该位置留空。仅在垂直标签页布局下生效。
workspace-title-bar-search-placeholder = 搜索会话、智能体、文件...
settings-appearance-tab-use-prompt-as-title-label = 在标签页名称中使用最近的用户提示作为对话标题
settings-appearance-tab-use-prompt-as-title-description = 在垂直标签页中，对内置 AI 与第三方 agent 会话显示最近的用户提示，而不是生成的对话标题。
settings-appearance-tab-toolbar-layout-label = 标题栏工具条布局
settings-appearance-tab-directory-colors-label = 目录标签页颜色
settings-appearance-tab-directory-colors-description = 根据当前目录或仓库自动为标签页着色。
settings-appearance-tab-directory-color-default-tooltip = 默认（无颜色）
settings-appearance-zen-mode-label = 显示标签栏
settings-appearance-zen-decoration-always = 始终
settings-appearance-zen-decoration-windowed = 仅在窗口模式
settings-appearance-zen-decoration-on-hover = 仅悬停时

# Full-screen apps
settings-appearance-alt-screen-padding-label = 在 alt 屏幕中使用自定义内边距
settings-appearance-alt-screen-uniform-padding-label = 统一内边距（像素）

# Zoom
settings-appearance-zoom-label = 缩放
settings-appearance-zoom-secondary = 调整所有窗口的默认缩放级别




# =============================================================================
# 其余 surface 章节缺失 key 会自动 fallback 到英文，见 en/warp.ftl
# =============================================================================

# =============================================================================
# SECTION: banner (Owner: agent-banner)
# Files: app/src/banner/**
# =============================================================================

banner-dont-show-again = 不再显示


# =============================================================================
# SECTION: quit-warning (Owner: agent-quit-warning)
# Files: app/src/quit_warning/mod.rs
# =============================================================================









# --- ANCHOR-SUB-KEYBINDING-DESC (agent-keybinding-descriptions) ---
# 键盘快捷键设置页 / 命令面板里每个 binding 的 description 文案。
# binding name（如 `workspace:open_settings_file`）是协议字段（用户自定义快捷键持久化用），
# **不翻译**。

# 标签页 / 会话
keybinding-desc-workspace-cycle-next-session = 切换到下一个标签页
keybinding-desc-workspace-cycle-prev-session = 切换到上一个标签页
keybinding-desc-workspace-add-window = 创建新窗口
keybinding-desc-workspace-new-file = 新建文件
keybinding-desc-workspace-zoom-in = 放大
keybinding-desc-workspace-zoom-out = 缩小
keybinding-desc-workspace-reset-zoom = 重置缩放
keybinding-desc-workspace-increase-font-size = 增大字号
keybinding-desc-workspace-decrease-font-size = 减小字号
keybinding-desc-workspace-reset-font-size = 重置字号为默认值
keybinding-desc-workspace-increase-zoom = 放大缩放级别
keybinding-desc-workspace-decrease-zoom = 缩小缩放级别
keybinding-desc-workspace-reset-zoom-level = 重置缩放级别为默认值

# 项目浏览器 / 面板
keybinding-desc-workspace-toggle-project-explorer = 切换项目浏览器
keybinding-desc-workspace-toggle-project-explorer-menu = 项目浏览器
keybinding-desc-workspace-show-theme-chooser = 打开主题选择器

# 切换到第 N 个标签页
keybinding-desc-workspace-activate-1st-tab = 切换到第 1 个标签页
keybinding-desc-workspace-activate-2nd-tab = 切换到第 2 个标签页
keybinding-desc-workspace-activate-3rd-tab = 切换到第 3 个标签页
keybinding-desc-workspace-activate-4th-tab = 切换到第 4 个标签页
keybinding-desc-workspace-activate-5th-tab = 切换到第 5 个标签页
keybinding-desc-workspace-activate-6th-tab = 切换到第 6 个标签页
keybinding-desc-workspace-activate-7th-tab = 切换到第 7 个标签页
keybinding-desc-workspace-activate-8th-tab = 切换到第 8 个标签页
keybinding-desc-workspace-activate-last-tab = 切换到最后一个标签页
keybinding-desc-workspace-activate-prev-tab = 激活上一个标签页
keybinding-desc-workspace-activate-next-tab = 激活下一个标签页

# 窗格导航
keybinding-desc-pane-group-navigate-prev = 激活上一个窗格
keybinding-desc-pane-group-navigate-next = 激活下一个窗格

# 鼠标 / 笔记本 / 工作流 / 文件夹
keybinding-desc-workspace-toggle-mouse-reporting = 切换鼠标报告

# 新建标签页变体
keybinding-desc-workspace-new-tab = 创建新标签页
keybinding-desc-workspace-new-terminal-tab = 新建终端标签页
new-session-create-new-tab = 新建标签页
new-session-create-new-window = 新建窗口
new-session-split-pane-down = 向下拆分窗格
new-session-split-pane-right = 向右拆分窗格
new-session-split-pane-up = 向上拆分窗格
new-session-split-pane-left = 向左拆分窗格
new-session-create-new-tab-with-shell = 新建标签页: { $shell }
new-session-create-new-window-with-shell = 新建窗口: { $shell }
new-session-split-pane-with-shell = 向{ $direction }拆分窗格: { $shell }
new-session-direction-down = 下
new-session-direction-right = 右
new-session-direction-up = 上
new-session-direction-left = 左

# 左 / 右面板切换
keybinding-desc-workspace-toggle-left-panel = 打开左侧面板
keybinding-desc-workspace-toggle-right-panel = 切换代码评审
keybinding-desc-workspace-toggle-right-panel-menu = 切换代码评审
keybinding-desc-workspace-toggle-vertical-tabs = 切换垂直标签页面板
keybinding-desc-workspace-toggle-vertical-tabs-menu = 切换垂直标签页面板
keybinding-desc-workspace-left-panel-project-explorer = 左侧面板：项目浏览器
keybinding-desc-workspace-left-panel-global-search = 左侧面板：全局搜索
keybinding-desc-workspace-open-global-search = 打开全局搜索
keybinding-desc-workspace-open-global-search-menu = 全局搜索
keybinding-desc-workspace-close-panel = 关闭聚焦面板

# 命令面板 / 导航
keybinding-desc-workspace-toggle-command-palette = 切换命令面板
keybinding-desc-workspace-toggle-command-palette-menu = 命令面板
keybinding-desc-workspace-toggle-navigation-palette = 切换导航面板
keybinding-desc-workspace-toggle-navigation-palette-menu = 导航面板
keybinding-desc-workspace-toggle-files-palette = 切换文件面板
keybinding-desc-workspace-move-tab-left = 标签页左移
keybinding-desc-workspace-move-tab-up = 标签页上移
keybinding-desc-workspace-move-tab-right = 标签页右移
keybinding-desc-workspace-move-tab-down = 标签页下移

# 快捷键设置
keybinding-desc-workspace-toggle-keybindings-page = 切换键盘快捷键
keybinding-desc-workspace-show-keybinding-settings = 打开快捷键编辑器
keybinding-desc-workspace-toggle-block-snackbar = 切换粘性命令头

# 窗口 / 标签页关闭
keybinding-desc-workspace-rename-active-tab = 重命名当前标签页
keybinding-desc-workspace-terminate-app = 退出 STerm
keybinding-desc-workspace-close-window = 关闭窗口
keybinding-desc-workspace-close-active-tab = 关闭当前标签页
keybinding-desc-workspace-close-other-tabs = 关闭其他标签页
keybinding-desc-workspace-close-tabs-right = 关闭右侧的标签页
keybinding-desc-workspace-close-tabs-below = 关闭下方的标签页

# 通知
keybinding-desc-workspace-toggle-notifications-on = 开启通知
keybinding-desc-workspace-toggle-notifications-off = 关闭通知

# 更新 / 更新日志
keybinding-desc-workspace-update-and-relaunch = 安装更新并重启
keybinding-desc-workspace-check-for-updates = 检查更新

keybinding-desc-workspace-install-cli = 安装 Oz CLI 命令
keybinding-desc-workspace-uninstall-cli = 卸载 Oz CLI 命令



# 焦点 / 导入
keybinding-desc-workspace-shift-focus-left = 切换焦点到左侧面板
keybinding-desc-workspace-shift-focus-right = 切换焦点到右侧面板

# Drive / 仓库 / AI Rules / MCP
keybinding-desc-workspace-open-repository = 打开仓库
keybinding-desc-workspace-open-repository-menu = 打开仓库
keybinding-desc-workspace-toggle-notification-mailbox = 切换通知邮箱

# 设置页面
keybinding-desc-workspace-show-settings = 打开设置
keybinding-desc-workspace-show-settings-menu = 设置
# STerm：keybinding-desc-workspace-show-settings-account 随 Account 设置页一同删除。
keybinding-desc-workspace-show-settings-appearance = 打开设置：外观
keybinding-desc-workspace-show-settings-appearance-menu = 外观...
keybinding-desc-workspace-show-settings-features = 打开设置：功能
keybinding-desc-workspace-show-settings-keyboard-shortcuts = 打开设置：键盘快捷键
keybinding-desc-workspace-show-settings-keyboard-shortcuts-menu = 配置键盘快捷键...
keybinding-desc-workspace-show-settings-about = 打开设置：关于
keybinding-desc-workspace-show-settings-about-menu = 关于 STerm
keybinding-desc-workspace-show-settings-warpify = 打开设置：Warpify
keybinding-desc-workspace-show-settings-warpify-menu = 配置 Warpify...
keybinding-desc-workspace-show-settings-code = 打开设置：代码
keybinding-desc-workspace-open-settings-file = 打开设置文件

# 溢出菜单 / 外部链接
keybinding-desc-workspace-link-to-slack = 加入我们的 Slack 社区（打开外部链接）
keybinding-desc-workspace-link-to-user-docs = 查看用户文档（打开外部链接）
keybinding-desc-workspace-send-feedback = 发送反馈（打开外部链接）
keybinding-desc-workspace-view-logs = 查看 STerm 日志
keybinding-desc-workspace-link-to-privacy-policy = 查看隐私政策（打开外部链接）

# 输入 / 终端 / 项目相关 binding（注册在 workspace/mod.rs 之外）
keybinding-desc-input-edit-prompt = 编辑 Prompt

# Workspace 调试 / crash / 堆分析相关 binding
keybinding-desc-workspace-crash-macos = 触发崩溃（用于测试本地 crash reporting）
keybinding-desc-workspace-crash-other = 触发崩溃（用于测试本地 crash reporting）
keybinding-desc-workspace-panic = 触发 panic（用于测试本地 panic 日志）
keybinding-desc-workspace-open-view-tree-debugger = 打开视图树调试器
keybinding-desc-workspace-open-sterm-launch-modal = [调试] 打开 STerm 启动弹窗
keybinding-desc-workspace-reset-sterm-launch-modal-state = [调试] 重置 STerm 启动弹窗状态
keybinding-desc-workspace-install-opencode-warp-plugin = [调试] 安装 OpenCode Warp 插件
keybinding-desc-workspace-use-local-opencode-warp-plugin = [调试] 使用本地 OpenCode Warp 插件（仅测试用）
keybinding-desc-workspace-sample-process = 采样进程
keybinding-desc-workspace-dump-heap-profile = 导出堆分析（只能执行一次）

keybinding-desc-input-clear-screen = 清屏
keybinding-desc-input-toggle-classic-completions = （实验性）切换经典补全模式
keybinding-desc-input-command-search = 命令搜索
keybinding-desc-input-history-search = 历史记录搜索
keybinding-desc-input-open-completions-menu = 打开补全菜单

# 终端视图相关 binding
keybinding-desc-terminal-alternate-paste = 终端备用粘贴
keybinding-desc-terminal-warpify-subshell = Warpify 子 shell
keybinding-desc-terminal-warpify-ssh-session = Warpify SSH 会话
keybinding-desc-terminal-cancel-process-windows = 复制文本或取消正在运行的进程
keybinding-desc-terminal-cancel-process = 取消正在运行的进程
keybinding-desc-terminal-focus-input = 聚焦终端输入
keybinding-desc-terminal-paste = 粘贴
keybinding-desc-terminal-copy = 复制
keybinding-desc-terminal-reinput-commands = 重新输入所选命令
keybinding-desc-terminal-reinput-commands-sudo = 以 root 身份重新输入所选命令
keybinding-desc-terminal-find = 在终端中查找
keybinding-desc-terminal-select-bookmark-up = 选择上方最近的书签
keybinding-desc-terminal-select-bookmark-down = 选择下方最近的书签
keybinding-desc-terminal-open-block-context-menu = 打开命令块上下文菜单
keybinding-desc-terminal-copy-git-branch = 复制 git 分支
keybinding-desc-terminal-clear-blocks = 清空命令块
keybinding-desc-terminal-cursor-word-left = 在执行中的命令内向左移动一个单词
keybinding-desc-terminal-cursor-word-right = 在执行中的命令内向右移动一个单词
keybinding-desc-terminal-cursor-home = 在执行中的命令内移动到行首
keybinding-desc-terminal-cursor-end = 在执行中的命令内移动到行尾
keybinding-desc-terminal-delete-word-left = 在执行中的命令内向左删除一个单词
keybinding-desc-terminal-delete-line-start = 在执行中的命令内删除到行首
keybinding-desc-terminal-delete-line-end = 在执行中的命令内删除到行尾
keybinding-desc-terminal-backward-tabulation = 在执行中的命令内反向跳格
keybinding-desc-terminal-select-previous-block = 选择上一个命令块
keybinding-desc-terminal-select-next-block = 选择下一个命令块
keybinding-desc-terminal-bookmark-selected-block = 收藏所选命令块
keybinding-desc-terminal-find-within-selected-block = 在所选命令块内查找
keybinding-desc-terminal-copy-command-and-output = 复制命令与输出
keybinding-desc-terminal-copy-command-output = 复制命令输出
keybinding-desc-terminal-copy-command = 复制命令
keybinding-desc-terminal-scroll-up-one-line = 终端输出向上滚动一行
keybinding-desc-terminal-scroll-down-one-line = 终端输出向下滚动一行
keybinding-desc-terminal-scroll-up-one-page = 终端输出向上滚动一页
keybinding-desc-terminal-scroll-down-one-page = 终端输出向下滚动一页
keybinding-desc-terminal-scroll-to-top-of-block = 滚动到所选命令块顶部
keybinding-desc-terminal-scroll-to-bottom-of-block = 滚动到所选命令块底部
keybinding-desc-terminal-select-all-blocks = 选择全部命令块
keybinding-desc-terminal-expand-blocks-above = 向上扩展所选命令块
keybinding-desc-terminal-expand-blocks-below = 向下扩展所选命令块
keybinding-desc-terminal-insert-command-correction = 插入命令纠错
keybinding-desc-terminal-toggle-block-filter = 在所选或最近的命令块上切换块过滤
keybinding-desc-terminal-toggle-sticky-command-header = 在当前面板切换粘性命令头

# 面板组相关 binding
keybinding-desc-pane-group-close-current-session = 关闭当前会话
keybinding-desc-pane-group-split-left = 向左分屏
keybinding-desc-pane-group-split-up = 向上分屏
keybinding-desc-pane-group-split-down = 向下分屏
keybinding-desc-pane-group-split-right = 向右分屏
keybinding-desc-pane-group-switch-left = 切换到左侧面板
keybinding-desc-pane-group-switch-right = 切换到右侧面板
keybinding-desc-pane-group-switch-up = 切换到上方面板
keybinding-desc-pane-group-switch-down = 切换到下方面板
keybinding-desc-pane-group-resize-left = 调整面板 > 分隔条左移
keybinding-desc-pane-group-resize-right = 调整面板 > 分隔条右移
keybinding-desc-pane-group-resize-up = 调整面板 > 分隔条上移
keybinding-desc-pane-group-resize-down = 调整面板 > 分隔条下移
keybinding-desc-pane-group-toggle-maximize = 切换最大化当前面板

# 根视图相关 binding
keybinding-desc-root-view-toggle-fullscreen = 切换全屏


# 编辑器视图 binding desc（由 editor/view/mod.rs、code/editor/view/actions.rs、notebooks/editor/view.rs 共用）
keybinding-desc-editor-copy = 复制
keybinding-desc-editor-cut = 剪切
keybinding-desc-editor-paste = 粘贴
keybinding-desc-editor-undo = 撤销
keybinding-desc-editor-redo = 重做
keybinding-desc-editor-select-left-by-word = 向左按词选择
keybinding-desc-editor-select-right-by-word = 向右按词选择
keybinding-desc-editor-select-left = 向左选中一个字符
keybinding-desc-editor-select-right = 向右选中一个字符
keybinding-desc-editor-select-up = 向上选择
keybinding-desc-editor-select-down = 向下选择
keybinding-desc-editor-select-all = 全选
keybinding-desc-editor-select-to-line-start = 选中到行首
keybinding-desc-editor-select-to-line-end = 选中到行尾
keybinding-desc-editor-select-to-line-start-cap = 选中到行首
keybinding-desc-editor-select-to-line-end-cap = 选中到行尾
keybinding-desc-editor-clear-and-copy-lines = 复制并清除选中行
keybinding-desc-editor-add-next-occurrence = 添加下一处匹配到选区
keybinding-desc-editor-up = 光标上移
keybinding-desc-editor-down = 光标下移
keybinding-desc-editor-left = 光标左移
keybinding-desc-editor-right = 光标右移
keybinding-desc-editor-move-to-line-start = 移动到行首
keybinding-desc-editor-move-to-line-end = 移动到行尾
keybinding-desc-editor-move-to-line-start-short = 移动到行首
keybinding-desc-editor-move-to-line-end-short = 移动到行尾
keybinding-desc-editor-home = 行首
keybinding-desc-editor-end = 行尾
keybinding-desc-editor-cmd-down = 移动到末尾
keybinding-desc-editor-cmd-up = 移动到开头
keybinding-desc-editor-move-to-and-select-buffer-start = 选中并移动到开头
keybinding-desc-editor-move-to-and-select-buffer-end = 选中并移动到末尾
keybinding-desc-editor-move-forward-one-word = 向后移动一个词
keybinding-desc-editor-move-backward-one-word = 向前移动一个词
keybinding-desc-editor-move-forward-one-word-cap = 向后移动一个词
keybinding-desc-editor-move-backward-one-word-cap = 向前移动一个词
keybinding-desc-editor-move-to-paragraph-start = 移动到段落开头
keybinding-desc-editor-move-to-paragraph-end = 移动到段落末尾
keybinding-desc-editor-move-to-paragraph-start-short = 移动到段落开头
keybinding-desc-editor-move-to-paragraph-end-short = 移动到段落末尾
keybinding-desc-editor-move-to-buffer-start = 移动到缓冲区开头
keybinding-desc-editor-move-to-buffer-end = 移动到缓冲区末尾
keybinding-desc-editor-cursor-at-buffer-start = 光标移到缓冲区开头
keybinding-desc-editor-cursor-at-buffer-end = 光标移到缓冲区末尾
keybinding-desc-editor-backspace = 删除前一个字符
keybinding-desc-editor-cut-word-left = 剪切左侧词
keybinding-desc-editor-cut-word-right = 剪切右侧词
keybinding-desc-editor-delete-word-left = 删除左侧词
keybinding-desc-editor-delete-word-right = 删除右侧词
keybinding-desc-editor-cut-all-left = 剪切左侧全部
keybinding-desc-editor-cut-all-right = 剪切右侧全部
keybinding-desc-editor-delete-all-left = 删除左侧全部
keybinding-desc-editor-delete-all-right = 删除右侧全部
keybinding-desc-editor-delete = 删除
keybinding-desc-editor-clear-lines = 清除选中行
keybinding-desc-editor-insert-newline = 插入换行
keybinding-desc-editor-fold = 折叠
keybinding-desc-editor-unfold = 展开
keybinding-desc-editor-fold-selected-ranges = 折叠选中范围
keybinding-desc-editor-insert-last-word-prev-cmd = 插入上一条命令的最后一个词
keybinding-desc-editor-move-backward-one-subword = 向前移动一个子词
keybinding-desc-editor-move-forward-one-subword = 向后移动一个子词
keybinding-desc-editor-select-left-by-subword = 向左按子词选择
keybinding-desc-editor-select-right-by-subword = 向右按子词选择
keybinding-desc-editor-accept-autosuggestion = 接受自动建议
keybinding-desc-editor-inspect-command = 检查命令
keybinding-desc-editor-clear-buffer = 清空命令编辑器
keybinding-desc-editor-add-cursor-above = 在上方添加光标
keybinding-desc-editor-add-cursor-below = 在下方添加光标
keybinding-desc-editor-insert-nonexpanding-space = 插入不可扩展空格
keybinding-desc-editor-toggle-comment = 切换注释
keybinding-desc-editor-go-to-line = 跳转到行
keybinding-desc-editor-find-in-code-editor = 在代码编辑器中查找

# 代码编辑器（Code） binding desc
keybinding-desc-code-save-as = 文件另存为
keybinding-desc-code-close-all-tabs = 关闭所有标签页
keybinding-desc-code-close-saved-tabs = 关闭已保存的标签页

# 欢迎视图 binding desc
keybinding-desc-welcome-terminal-session = 终端会话
keybinding-desc-welcome-add-repository = 添加仓库


# 代码审阅 binding desc
keybinding-desc-code-review-save-all = 保存代码审阅中所有未保存的文件
keybinding-desc-code-review-show-find = 在代码审阅中显示查找栏

# 项目按钮 binding desc
keybinding-desc-project-buttons-open-repository = 打开仓库
keybinding-desc-project-buttons-create-new-project = 创建新项目

# 查找视图 binding desc
keybinding-desc-find-next-occurrence = 查找下一处匹配
keybinding-desc-find-prev-occurrence = 查找上一处匹配

# Notebook 文件 / 笔记本 binding desc
keybinding-desc-notebook-focus-terminal-input-from-file = 从文件切回终端输入
keybinding-desc-notebook-reload-file = 重新加载文件
keybinding-desc-notebook-focus-terminal-input = 从笔记本切回终端输入

# Notebook 编辑器 binding desc（在共享编辑器 key 之外的）
keybinding-desc-nbeditor-deselect-command = 取消选中 shell 命令
keybinding-desc-nbeditor-select-command = 选中光标处的 shell 命令
keybinding-desc-nbeditor-select-previous-command = 选中上一条命令
keybinding-desc-nbeditor-select-next-command = 选中下一条命令
keybinding-desc-nbeditor-run-commands = 运行选中的命令
keybinding-desc-nbeditor-toggle-debug = 切换富文本调试模式
keybinding-desc-nbeditor-debug-copy-buffer = 复制富文本缓冲区
keybinding-desc-nbeditor-debug-copy-selection = 复制富文本选区
keybinding-desc-nbeditor-log-state = 输出编辑器状态日志
keybinding-desc-nbeditor-edit-link = 创建或编辑链接
keybinding-desc-nbeditor-inline-code = 切换行内代码样式
keybinding-desc-nbeditor-strikethrough = 切换删除线样式
keybinding-desc-nbeditor-underline = 切换下划线样式
keybinding-desc-nbeditor-find = 在笔记本中查找
keybinding-desc-nbeditor-next-find-match = 聚焦下一处匹配
keybinding-desc-nbeditor-previous-find-match = 聚焦上一处匹配
keybinding-desc-nbeditor-toggle-regex-find = 切换正则表达式搜索
keybinding-desc-nbeditor-toggle-case-sensitive-find = 切换大小写敏感搜索

keybinding-desc-undo-close-reopen-session = 重新打开已关闭的会话
keybinding-desc-right-panel-toggle-maximize-code-review = 切换最大化代码审阅面板

# 工作区输入同步 binding desc
keybinding-desc-workspace-disable-sync-inputs = 停止同步所有面板
keybinding-desc-workspace-toggle-sync-inputs-tab = 切换同步当前标签页所有面板
keybinding-desc-workspace-toggle-sync-inputs-all-tabs = 切换同步所有标签页中的所有面板

# 工作区辅助功能 / 调试 binding desc
keybinding-desc-workspace-a11y-concise = [a11y] 设为简洁辅助播报
keybinding-desc-workspace-a11y-verbose = [a11y] 设为详细辅助播报
keybinding-desc-workspace-copy-access-token = 复制访问令牌到剪贴板



# 终端补充 binding desc
keybinding-desc-terminal-show-history = 显示历史

# Notebook 编辑器补充
keybinding-desc-nbeditor-select-to-paragraph-start = 选中到段落开头
keybinding-desc-nbeditor-select-to-paragraph-end = 选中到段落末尾

# 杂项 binding desc（收尾批次：常量/LazyLock/动态描述去硬编码）
keybinding-desc-save-file = 保存文件
keybinding-desc-slash-command = 斜杠命令：{ $name }

# --- 终端零状态块（欢迎提示） ---
terminal-zero-state-title = 新建终端会话
terminal-zero-state-cycle-history = 翻阅历史命令与对话
terminal-zero-state-open-code-review = 打开代码评审
terminal-zero-state-autodetect-prompts = 在终端会话中自动检测 Agent 提示
terminal-zero-state-dismiss = 不再显示


# STerm 已移除远端 Agent 入口，此 key 实际不会被渲染;保留以匹配 en 兜底链。
agent-zero-state-title-cloud = 新建 Agent 对话

# --- ANCHOR-SUB-TOGGLE-PAIR (settings-toggle-pair) ---
toggle-setting-enable = 启用{ $suffix }
toggle-setting-disable = 禁用{ $suffix }

toggle-suffix-compact-mode = 紧凑模式
toggle-suffix-themes-sync-os = 主题：跟随系统
toggle-suffix-cursor-blink = 光标闪烁
toggle-suffix-jump-bottom-block = 跳到块底部按钮
toggle-suffix-block-dividers = 块分隔线
toggle-suffix-dim-inactive-panes = 非活动面板调暗
toggle-suffix-tab-indicators = 标签页指示器
toggle-suffix-focus-follows-mouse = 焦点跟随鼠标
toggle-suffix-zen-mode = 禅模式
toggle-suffix-vertical-tabs = 垂直标签栏布局
toggle-suffix-ligature-rendering = 连字渲染
toggle-suffix-copy-on-select = 终端内选中即复制
toggle-suffix-linux-selection-clipboard = Linux 主选择剪贴板
toggle-suffix-autocomplete-symbols = 自动补全引号、圆括号和方括号
toggle-suffix-restore-session = 启动时恢复窗口、标签页和面板
toggle-suffix-left-option-meta = 左 Option 键作为 Meta
toggle-suffix-left-alt-meta = 左 Alt 键作为 Meta
toggle-suffix-right-option-meta = 右 Option 键作为 Meta
toggle-suffix-right-alt-meta = 右 Alt 键作为 Meta
toggle-suffix-scroll-reporting = 滚动事件上报
toggle-suffix-completions-while-typing = 输入时补全
toggle-suffix-command-corrections = 命令纠错
toggle-suffix-error-underlining = 错误下划线
toggle-suffix-syntax-highlighting = 语法高亮
toggle-suffix-audible-bell = 终端响铃
toggle-suffix-autosuggestions = 自动建议
toggle-suffix-autosuggestion-keybinding-hint = 自动建议快捷键提示
toggle-suffix-ssh-wrapper = STerm SSH 包装器
toggle-suffix-ssh-auto-discovery = 自动发现 SSH 主机
toggle-suffix-link-tooltip = 点击链接显示提示
toggle-suffix-quit-warning = 退出警告弹窗
toggle-suffix-alias-expansion = 别名展开
toggle-suffix-middle-click-paste = 中键粘贴
toggle-suffix-code-as-default-editor = VS Code 作为默认编辑器
toggle-suffix-input-hint-text = 输入提示文字
toggle-suffix-focus-reporting = 焦点上报
toggle-suffix-smart-select = 智能选择
toggle-suffix-input-message-line = 终端输入提示行
toggle-suffix-slash-commands-terminal = 终端模式斜杠命令
toggle-suffix-integrated-gpu = 集成 GPU 渲染（低功耗）
toggle-suffix-wayland = Wayland 窗口管理
toggle-suffix-settings-sync = 设置同步
toggle-suffix-recording-mode = 录制模式
toggle-suffix-inband-generators = 新会话使用 in-band 生成器
toggle-suffix-debug-network = 网络状态调试
toggle-suffix-memory-stats = 内存统计

# Set agent thinking display
agent-thinking-display-show-collapse = 设置 Agent 思考展示：展示并折叠
agent-thinking-display-always-show = 设置 Agent 思考展示：始终展示
agent-thinking-display-never-show = 设置 Agent 思考展示：从不展示

# --- ANCHOR-SUB-EXTERNAL-EDITOR (settings-external-editor) ---
settings-external-editor-choose-default = 选择打开文件链接的编辑器
settings-external-editor-choose-code-panels = 选择从代码评审面板、项目浏览器和全局搜索打开文件的编辑器
settings-external-editor-choose-layout = 选择在 STerm 中打开文件的布局
settings-external-editor-tabbed-header = 多个文件合并到同一编辑器面板
settings-external-editor-tabbed-desc = 开启后，同一标签页中打开的文件会自动归并到单一编辑器面板。
settings-external-editor-font-ligatures = 字体连字与手写体字形
settings-external-editor-font-ligatures-desc = 在等宽文本中启用字体的连字和替代字形(类似 VS Code 的 editor.fontLigatures)。对之后排版的文字生效。
settings-external-editor-color-by-name = 按名称着色
settings-external-editor-color-by-name-desc = 开启后每个变量名有独立颜色,参数和属性为斜体。关闭后颜色遵循普通 VS Code 主题,只有注释为斜体。
settings-external-editor-prefer-markdown = 默认用 STerm Markdown 查看器打开 Markdown 文件
settings-external-editor-layout-split-pane = 分屏面板
settings-external-editor-layout-new-tab = 新建标签页
settings-external-editor-default-app = 系统默认

# =============================================================================
# SECTION: context-menu (Owner: agent-context-menu)
# 鼠标右键弹出菜单
# =============================================================================

# --- block 右键菜单（terminal/view.rs） ---
menu-block-copy = 复制
menu-block-copy-url = 复制 URL
menu-block-copy-path = 复制路径
menu-block-show-in-finder = 在 Finder 中显示
menu-block-show-containing-folder = 显示所在文件夹
menu-block-open-in-warp = 在 STerm 中打开
menu-block-open-in-editor = 在编辑器中打开
menu-block-insert-into-input = 插入到输入框
menu-block-copy-command = 复制命令
menu-block-copy-commands = 复制命令
menu-block-find-within-block = 在块内查找
menu-block-find-within-blocks = 在块内查找
menu-block-scroll-to-top-of-block = 滚动到块顶部
menu-block-scroll-to-top-of-blocks = 滚动到块顶部
menu-block-scroll-to-bottom-of-block = 滚动到块底部
menu-block-scroll-to-bottom-of-blocks = 滚动到块底部
menu-block-copy-output = 复制输出
menu-block-copy-filtered-output = 复制过滤后的输出
menu-block-toggle-block-filter = 切换块过滤器
menu-block-toggle-bookmark = 切换收藏
menu-block-copy-prompt = 复制提示符
menu-block-copy-right-prompt = 复制右侧提示符
menu-block-copy-working-directory = 复制工作目录
menu-block-copy-git-branch = 复制 git 分支
menu-block-edit-prompt = 编辑提示符
menu-block-split-pane-right = 向右分割面板
menu-block-split-pane-left = 向左分割面板
menu-block-split-pane-down = 向下分割面板
menu-block-split-pane-up = 向上分割面板
menu-block-close-pane = 关闭面板

# --- input 右键菜单（terminal/view.rs） ---
menu-input-cut = 剪切
menu-input-copy = 复制
menu-input-paste = 粘贴
menu-input-select-all = 全选
menu-input-command-search = 命令搜索
menu-input-hide-hint-text = 隐藏输入框提示文本
menu-input-show-hint-text = 显示输入框提示文本


menu-tab-rename = 重命名标签页
menu-tab-reset-name = 重置标签页名称
menu-tab-move-down = 向下移动标签页
menu-tab-move-right = 向右移动标签页
menu-tab-move-up = 向上移动标签页
menu-tab-move-left = 向左移动标签页
menu-tab-close = 关闭标签页
menu-tab-close-other = 关闭其他标签页
menu-tab-close-below = 关闭下方标签页
menu-tab-close-right = 关闭右侧标签页
menu-tab-default-no-color = 默认（无颜色）


# --- 文件树右键菜单（code/file_tree/view.rs） ---
menu-filetree-open-in-new-pane = 在新面板中打开
menu-filetree-open-in-new-tab = 在新标签页中打开
menu-filetree-open-file = 打开文件
menu-filetree-new-file = 新建文件
menu-filetree-cd-to-directory = cd 到该目录
menu-filetree-reveal-finder = 在 Finder 中显示
menu-filetree-reveal-explorer = 在资源管理器中显示
menu-filetree-reveal-file-manager = 在文件管理器中显示
menu-filetree-rename = 重命名
menu-filetree-delete = 删除
menu-filetree-copy-path = 复制路径
menu-filetree-copy-relative-path = 复制相对路径



# --- ANCHOR-SUB-SLASH-COMMANDS (agent-slash-commands) ---
# 斜杠命令面板的描述与参数提示
# (app/src/search/slash_command_menu/static_commands/commands.rs)
slash-cmd-agent-desc = 开始新对话
slash-cmd-pr-comments-desc = 拉取 GitHub PR 评审评论
slash-cmd-docker-sandbox-desc = 创建新的 Docker 沙盒终端会话
slash-cmd-create-new-project-desc = 由 Oz 引导你创建新的代码项目
slash-cmd-create-new-project-hint = <描述你想构建什么>
slash-cmd-open-skill-desc = 在 STerm 内置编辑器中打开技能的 markdown 文件
slash-cmd-skills-desc = 调用技能
slash-cmd-add-prompt-desc = 添加新的智能体提示词
slash-cmd-add-rule-desc = 为智能体添加新的全局规则
slash-cmd-open-file-desc = 在 STerm 代码编辑器中打开文件
slash-cmd-open-file-hint = <path/to/file[:line[:col]]> 或输入「@」搜索
slash-cmd-rename-tab-desc = 重命名当前标签页
slash-cmd-rename-tab-hint = <标签页名称>
slash-cmd-fork-desc = 在新窗格或新标签页中分叉当前对话
slash-cmd-fork-hint = <可选：在分叉后的对话中发送的提示词>
slash-cmd-open-code-review-desc = 打开代码评审
slash-cmd-init-desc = 生成或更新 AGENTS.md 文件
slash-cmd-open-project-rules-desc = 打开项目规则文件（AGENTS.md）
slash-cmd-open-settings-file-desc = 打开设置文件（TOML）
slash-cmd-open-repo-desc = 切换到另一个已索引的仓库
slash-cmd-open-rules-desc = 查看你的全部全局规则与项目规则
slash-cmd-new-desc = 开始新对话（/agent 的别名）
slash-cmd-model-desc = 切换基础智能体模型
slash-cmd-profile-desc = 切换当前激活的执行配置
slash-cmd-plan-desc = 让智能体调研并为任务创建计划
slash-cmd-plan-hint = <描述你的任务>
slash-cmd-compact-desc = 通过摘要对话历史来释放上下文
slash-cmd-compact-hint = <可选：自定义摘要指令>
slash-cmd-compact-and-desc = 压缩对话并随后发送一条后续提示词
slash-cmd-compact-and-hint = <压缩后要发送的提示词>
slash-cmd-queue-desc = 排队一条提示词，在智能体完成响应后再发送
slash-cmd-queue-hint = <智能体完成后要发送的提示词>
slash-cmd-fork-and-compact-desc = 分叉当前对话并在分叉副本中压缩
slash-cmd-fork-and-compact-hint = <可选：压缩后要发送的提示词>
slash-cmd-fork-from-desc = 从特定查询处分叉对话
slash-cmd-conversations-desc = 打开对话历史
slash-cmd-prompts-desc = 搜索已保存的提示词
slash-cmd-rewind-desc = 倒回到对话中的上一个节点
slash-cmd-export-to-clipboard-desc = 以 markdown 格式将当前对话导出到剪贴板
slash-cmd-export-to-file-desc = 将当前对话导出为 markdown 文件
slash-cmd-export-to-file-hint = <可选：文件名>

# --- ANCHOR-SUB-PROMPT-TIPS ---
# 提示词编辑弹窗（app/src/prompt/editor_modal.rs）
prompt-editor-title = 编辑提示词
prompt-editor-warp-prompt-section = STerm 终端提示词
prompt-editor-shell-prompt-section = Shell 提示符（PS1）
prompt-editor-restore-default = 恢复默认
prompt-editor-same-line-prompt = 同行提示词
prompt-editor-separator = 分隔符
prompt-editor-cancel = 取消
prompt-editor-save-changes = 保存更改



# --- ANCHOR-SUB-SEARCH-PALETTES ---
# 搜索面板（app/src/search/command_palette/view.rs, app/src/search/welcome_palette/view.rs）
command-palette-search-placeholder = 搜索命令
command-palette-no-results = 未找到结果
command-palette-zero-state-recent = 最近使用
command-palette-zero-state-suggested = 推荐
welcome-palette-search-placeholder = 编码、构建，或搜索任意内容...
welcome-palette-no-results = 未找到结果
search-filter-placeholder-history = 搜索历史记录
search-filter-placeholder-natural-language = 例如：替换文件中的字符串
search-filter-placeholder-actions = 搜索操作
search-filter-placeholder-sessions = 搜索会话
search-filter-placeholder-files = 搜索文件
search-filter-placeholder-commands = 搜索命令
search-filter-placeholder-blocks = 搜索命令块
search-filter-display-history = 历史记录
search-filter-display-natural-language = AI 命令建议
search-filter-display-actions = 操作
search-filter-display-sessions = 会话
search-filter-display-files = 文件
search-filter-display-commands = 命令
search-filter-display-blocks = 命令块
search-results-menu-no-results = 未找到结果




workspace-left-panel-project-explorer = 项目浏览器
project-explorer-unavailable-title = 项目浏览器不可用
project-explorer-unavailable-disabled-description = 项目浏览器需要访问本地工作区。请打开新会话或切换到活动会话后查看。
project-explorer-unavailable-remote-description = 项目浏览器需要访问本地工作区,远程会话暂不支持。
project-explorer-unavailable-wsl-description = 项目浏览器当前不支持 WSL。
workspace-left-panel-global-search = 全局搜索
workspace-left-panel-close-panel = 关闭面板
workspace-tabs-panel-tooltip = 标签页面板
workspace-tools-panel-tooltip = 工具面板
workspace-code-review-panel-tooltip = 代码评审面板
workspace-notifications-tooltip = 通知
workspace-new-tab-tooltip = 新建标签页
workspace-tab-configs-tooltip = 标签页配置
workspace-offline-tooltip = 离线时部分功能可能不可用
workspace-right-panel-open-repository = 打开仓库
workspace-right-panel-open-repository-tooltip = 导航到仓库并将其初始化用于编码
workspace-right-panel-close-panel = 关闭面板
workspace-right-panel-code-review = 代码评审
workspace-activity-bar-open-folder = 打开文件夹
workspace-right-panel-minimize = 最小化
workspace-right-panel-maximize = 最大化
workspace-right-panel-unknown = 未知
terminal-pane-new-cloud-agent-title = 新建智能体
terminal-pane-new-agent-conversation-title = 新建智能体对话
vertical-tabs-no-tabs-open = 没有打开的标签页
vertical-tabs-untitled-tab = 未命名标签页
vertical-tabs-view-options-tooltip = 查看选项
vertical-tabs-new-session = 新建会话
vertical-tabs-terminal-kind-oz = Oz
vertical-tabs-pane-kind-terminal = 终端
vertical-tabs-pane-kind-code = 代码
vertical-tabs-pane-kind-code-diff = 代码差异
vertical-tabs-pane-kind-file = 文件
vertical-tabs-pane-kind-other = 其他
vertical-tabs-setting-view-as = 显示为
vertical-tabs-setting-panes = 窗格
vertical-tabs-setting-tabs = 标签页
vertical-tabs-setting-tab-item = 标签项
vertical-tabs-setting-focused-session = 当前会话
vertical-tabs-setting-summary = 摘要
vertical-tabs-setting-density = 密度
vertical-tabs-setting-pane-title-as = 窗格标题显示为
vertical-tabs-setting-command-conversation = 命令 / 对话
vertical-tabs-setting-working-directory = 工作目录
vertical-tabs-setting-branch = 分支
vertical-tabs-setting-additional-metadata = 附加元数据
vertical-tabs-setting-show = 显示
vertical-tabs-setting-pr-link-requires-gh = 需要安装并认证 GitHub CLI
vertical-tabs-setting-pr-link = PR 链接
vertical-tabs-setting-diff-stats = Diff 统计
vertical-tabs-setting-show-details-on-hover = 悬停时显示详情
global-search-placeholder = 在文件中搜索
global-search-toggle-case-sensitivity = 切换大小写敏感
global-search-toggle-regex = 切换正则表达式
global-search-label = 搜索
global-search-no-results-gitignore = 未找到结果。请检查你的 gitignore 文件。
global-search-result-count-one = 1 个结果，位于 { $files } 个文件中
global-search-result-count-many = { $n } 个结果，位于 { $files } 个文件中
global-search-subset-warning = 结果集仅包含所有匹配项的一部分。请使用更具体的搜索词来缩小结果范围。
global-search-title = 全局搜索
global-search-description = 在当前目录的文件中搜索。
global-search-unavailable-title = 全局搜索不可用
global-search-unavailable-description = 全局搜索需要访问本地工作区。请打开新会话或切换到活动会话后查看。
global-search-remote-description = 全局搜索需要访问本地工作区，远程会话不支持此功能
global-search-unsupported-session-description = 全局搜索目前不支持 Git Bash 或 WSL。
global-search-failed = 全局搜索失败。

# Wasm NUX dialog (app/src/wasm_nux_dialog.rs)
wasm-nux-open-desktop-title = 在 STerm 桌面版中打开？
wasm-nux-open-desktop-detail = 之后的链接会自动在桌面版中打开。
wasm-nux-open-desktop-confirm = 在 STerm 中打开
wasm-nux-download-title = 下载 STerm 桌面版？
wasm-nux-download-description = STerm 是一款内置 AI 和团队知识的智能终端。
wasm-nux-learn-more = 了解更多
wasm-nux-download-confirm = 下载
wasm-nux-object-kind-drive-objects = Drive 对象
wasm-nux-object-kind-warp-links = STerm 链接
wasm-nux-always-open-on-web-title = 始终在网页中打开 { $object_kind } 吗？
wasm-nux-always-open-on-web-detail = 你可以随时在设置中更改此项。
wasm-nux-yes = 是



# CLI agent plugin instructions
cli-agent-plugin-run-on-remote = 请确认在远程机器上运行这些命令。
cli-agent-plugin-codex-install-title = 为 Codex 启用 STerm 通知
cli-agent-plugin-codex-install-subtitle = 将 Codex 更新到最新版本，然后启用聚焦时通知，这样你工作时 STerm 就能显示通知。
cli-agent-plugin-codex-update-step = 将 Codex 更新到最新版本。
cli-agent-plugin-codex-notification-step = 在 Codex 配置中将通知条件设为 "always"。打开或创建 ~/.codex/config.toml 并添加：
cli-agent-plugin-codex-restart-note = 重启 Codex 以应用更改。
cli-agent-plugin-deepseek-install-title = 为 DeepSeek 启用 STerm 通知
cli-agent-plugin-deepseek-install-subtitle = 在 DeepSeek 配置文件（~/.deepseek/config.toml）中添加以下内容，以启用对话完成通知。
cli-agent-plugin-deepseek-notification-step = 在 ~/.deepseek/config.toml 中将通知条件设为 "always"：
cli-agent-plugin-deepseek-restart-note = 重启 DeepSeek 以应用更改。
cli-agent-plugin-claude-install-title = 安装 Claude Code 的 Warp 插件
cli-agent-plugin-claude-install-subtitle = 确保你的机器已安装 jq，然后运行这些命令。
cli-agent-plugin-claude-add-marketplace-step = 添加 Warp 插件市场仓库
cli-agent-plugin-install-warp-plugin-step = 安装 Warp 插件
cli-agent-plugin-claude-restart-note = 重启 Claude Code 以启用插件。
cli-agent-plugin-claude-known-issues-note = Claude Code 的插件系统存在一些已知问题。如果第 1 步后找不到插件，可以尝试手动向 ~/.claude/settings.json 添加 "extraKnownMarketplaces" 条目。
cli-agent-plugin-claude-update-title = 更新 Claude Code 的 Warp 插件
cli-agent-plugin-run-following-commands = 运行以下命令。
cli-agent-plugin-remove-existing-marketplace-step = 移除已有市场仓库（如果存在）
cli-agent-plugin-readd-marketplace-step = 重新添加市场仓库
cli-agent-plugin-install-latest-version-step = 安装最新插件版本
cli-agent-plugin-claude-restart-update-note = 重启 Claude Code 以启用更新。
cli-agent-plugin-gemini-install-title = 安装 Gemini CLI 的 Warp 插件
cli-agent-plugin-gemini-run-command-restart = 运行以下命令，然后重启 Gemini CLI。
cli-agent-plugin-install-warp-extension-step = 安装 Warp 扩展
cli-agent-plugin-gemini-restart-note = 重启 Gemini CLI 以启用插件。
cli-agent-plugin-gemini-update-title = 更新 Gemini CLI 的 Warp 插件
cli-agent-plugin-update-warp-extension-step = 更新 Warp 扩展
cli-agent-plugin-gemini-restart-update-note = 重启 Gemini CLI 以启用更新。
cli-agent-plugin-opencode-install-title = 安装 OpenCode 的 Warp 插件
cli-agent-plugin-opencode-install-subtitle = 将 Warp 插件加入 OpenCode 配置，然后重启 OpenCode。
cli-agent-plugin-opencode-open-config-step = 打开或创建你的 opencode.json。它可以位于项目根目录，也可以位于全局配置路径：
cli-agent-plugin-opencode-add-plugin-step = 将 "@warp-dot-dev/opencode-warp" 添加到顶层 JSON 对象的 "plugin" 数组中：
cli-agent-plugin-opencode-restart-note = 重启 OpenCode 以启用插件。
cli-agent-plugin-opencode-update-title = 更新 OpenCode 的 Warp 插件
cli-agent-plugin-opencode-update-subtitle = 在 opencode.json 中将插件固定到最新版本。OpenCode 会按版本规格缓存插件，修改固定版本会强制它在重启时重新拉取。
cli-agent-plugin-opencode-replace-plugin-step = 将 "plugin" 数组中现有的 "@warp-dot-dev/opencode-warp" 条目替换为显式版本：
cli-agent-plugin-opencode-restart-update-note = 重启 OpenCode 以加载更新后的插件。

terminal-bootstrapping-checking = 正在检查...
terminal-bootstrapping-installing-progress = 正在安装...（{ $p }%）
terminal-bootstrapping-installing = 正在安装...
terminal-bootstrapping-updating = 正在更新...
terminal-bootstrapping-initializing = 正在初始化...
terminal-bootstrapping-installing-warp-ssh-extension-progress = 正在安装 STerm SSH 扩展...（{ $p }%）
terminal-bootstrapping-installing-warp-ssh-extension = 正在安装 STerm SSH 扩展...
terminal-bootstrapping-updating-warp-ssh-extension = 正在更新 STerm SSH 扩展...
terminal-bootstrapping-starting-shell-name = 正在启动 { $shell }...
agent-tip-create-environment = 输入 `/create-environment` 将仓库转换为智能体可运行的远程 docker 环境。
notebook-link-new-session = 新会话
notebook-link-new-session-tooltip = 在此目录中打开新的终端会话
notebook-link-open-terminal-session = 在终端会话中打开
notebook-link-open-in-editor = 在编辑器中打开
notebook-link-edit-markdown-file = 编辑 Markdown 文件
command-palette-navigation-running = 正在运行...
command-palette-navigation-completed-over-hour = 1 小时前已完成
command-palette-navigation-completed-minute-ago = { $mins } 分钟前已完成
command-palette-navigation-completed-minutes-ago = { $mins } 分钟前已完成
command-palette-navigation-no-timestamp = 未找到时间戳
command-palette-navigation-completed = 已完成
command-palette-navigation-empty-session = 空会话
common-current = 当前
requested-script-expand-to-show = 展开以显示脚本
common-hide = 隐藏

# =============================================================================
# SECTION: remaining-ui-surfaces (Owner: codex-i18n-remaining-ui-surfaces)
# =============================================================================

onboarding-agent-upgrade-title = 升级以使用高级模型。
onboarding-agent-upgrade-subtitle = 前沿模型需要付费套餐。
onboarding-agent-paste-token-link = 点击这里
onboarding-agent-open-page-manually = {" "}并手动打开页面。{" "}
onboarding-agent-paste-token-suffix = {" "}以粘贴浏览器中的 token。
onboarding-agent-plan-activated = 套餐已成功激活。所有高级模型均可使用。
onboarding-free-user-title = 开始使用吧。
onboarding-free-user-agent-title = 使用 STerm 内置智能体进行开发
onboarding-free-user-agent-description = 使用 Oz（STerm 内置智能体）迭代、规划和构建。本地运行，不依赖 STerm 云服务。
onboarding-free-user-terminal-title = 搭配第三方智能体的经典终端
onboarding-free-user-terminal-description = 现代终端，支持第三方智能体（Claude Code、Codex、Gemini CLI）和经典终端工作流。
onboarding-free-user-subscribe-title = 订阅后即可使用 STerm 的智能体开发能力。
onboarding-free-user-subscribe-item-credits = 每月 1,500 点额度
onboarding-free-user-subscribe-item-models = 使用 OpenAI、Anthropic 和 Google 的前沿模型
onboarding-free-user-subscribe-item-reload = 使用 Reload 额度和按量折扣
onboarding-free-user-subscribe-item-cloud-agents = 更长的智能体访问权限
onboarding-free-user-subscribe-item-indexing = 最高代码库索引额度
onboarding-free-user-subscribe-item-drive = 不限量 Drive 对象和协作
onboarding-free-user-subscribe-item-support = 私人邮件支持
onboarding-free-user-subscribe-item-cloud-storage = 本地对话存储

auth-browser-not-launched-prefix = 如果浏览器没有打开，{" "}
auth-copy-url = 复制 URL


theme-creator-theme-name = 主题名称
theme-creator-background-color = 背景色
theme-creator-image-subheader = 根据图片（.png、.jpg）中提取的颜色自动生成主题。
theme-creator-select-image = 选择图片
theme-creator-selecting-image = 正在选择图片...
theme-creator-select-new-image = 选择新图片
theme-creator-create-theme = 创建主题
theme-creator-process-image-failed = 无法处理所选图片。请换一张图片后重试。
theme-chooser-current-description = 更改当前主题。
theme-chooser-light-description = 选择系统处于浅色模式时使用的主题。
theme-chooser-dark-description = 选择系统处于深色模式时使用的主题。
theme-chooser-no-matching-themes = 没有匹配的主题！
resource-center-keyboard-shortcuts = 键盘快捷键
resource-center-keybindings-essentials = 基础
resource-center-keybindings-blocks = 命令块
resource-center-keybindings-input-editor = 输入编辑器
resource-center-keybindings-terminal = 终端
resource-center-keybindings-fundamentals = 基本操作

notebook-file-could-not-read = 无法读取 { $name }
notebook-file-loading = 正在加载 { $name }...
notebook-file-missing-source = 缺少源文件

terminal-banner-p10k-supported = Powerlevel10k 现在支持 STerm！{"  "}
terminal-banner-p10k-older-version-prefix = 你似乎正在运行较旧（不受支持）的版本，请按照
terminal-banner-these-instructions = 这些说明
terminal-banner-update-latest-suffix = {" "}更新到最新版本。
terminal-banner-pure-unsupported = STerm 尚不支持 Pure。你可以考虑改用受支持的提示符。{"  "}
terminal-loading-session = 正在加载会话...


code-review-discard-uncommitted-changes-title = 放弃未提交的更改？
code-review-discard-file-uncommitted-changes-title = 放弃此文件的所有未提交更改？
code-review-discard-all-changes-title = 放弃所有更改？
code-review-discard-file-changes-title = 放弃此文件的所有更改？
code-review-discard-uncommitted-changes-description = 你将放弃所有尚未提交的本地更改。
code-review-discard-file-uncommitted-changes-description = 这会将此文件恢复到上次提交的版本，并放弃本地编辑。
code-review-discard-all-changes-description = 你将放弃所有已提交和未提交的更改。
code-review-discard-file-main-branch-description = 这会将此文件恢复到 main 分支版本，并放弃所有已提交和未提交的编辑。
code-review-discard-file-branch-description = 这会将此文件重置为 { $branch } 分支版本，并放弃所有已提交和未提交的编辑。
code-review-stash-changes = 暂存更改
code-review-no-changes-to-commit = 没有可提交的更改
code-review-no-git-actions-available = 没有可用的 Git 操作
settings-import-reset-to-warp-defaults = 重置为 STerm 默认设置
settings-import-type-theme = 主题
settings-import-type-theme-with-comma = 主题，
settings-import-type-option-as-meta = Option 作为 Meta
settings-import-type-mouse-scroll-reporting = 鼠标/滚动上报
settings-import-type-font = 字体
settings-import-type-default-shell = 默认 Shell
settings-import-type-working-directory = 工作目录
settings-import-type-global-hotkey = 全局热键
settings-import-type-window-dimensions = 窗口尺寸
settings-import-type-copy-on-select = 选中即复制
settings-import-type-window-opacity = 窗口透明度
settings-import-type-cursor-blinking = 光标闪烁
settings-import-one-other-setting = 1 项其他设置
settings-import-other-settings = { $count } 项其他设置

# =============================================================================
# SECTION: remaining-ui-surfaces (Owner: agent-i18n-remaining)
# =============================================================================

common-update = 更新
common-reject = 拒绝
common-open-link = 打开链接
common-open-file = 打开文件
common-open-folder = 打开文件夹
common-save-changes = 保存更改
common-do-not-show-again = 不再显示
common-dont-show-again-with-period = 不再显示。
common-resource-not-found-or-access-denied = 资源不存在或无访问权限
workspace-close-session = 关闭会话
workspace-notification-permission-denied-toast = STerm 没有发送桌面通知的权限。
workspace-troubleshoot-notifications-link = 排查通知问题
workspace-update-now = 立即更新
workspace-update-warp = 更新 STerm
workspace-app-out-of-date-needs-update = 你的应用已过期，需要更新。
workspace-restart-app-and-update-now = 重启应用并立即更新
workspace-sampling-process-toast = 正在采样进程，持续 3 秒...
workspace-version-deprecation-banner = 你的应用已过期，部分功能可能无法正常工作。请立即更新。
workspace-version-deprecation-without-permissions-banner = 若不立即更新，部分 STerm 功能可能无法正常工作，但 STerm 无法执行更新。
workspace-new-version-unable-to-update-banner = 有新版本可用，但 STerm 无法执行更新。
workspace-unable-to-launch-new-installed-version = STerm 无法启动新安装的版本。
terminal-copy-error = 复制错误
terminal-warpify-without-tmux = 不使用 TMUX 进行 Warpify
terminal-continue-without-warpification = 不进行 Warpification 继续
terminal-always-install = 始终安装
terminal-never-install = 从不安装
terminal-ssh-report-issue-prefix = 我们正在积极改进 STerm 中 SSH 的稳定性。请考虑
terminal-ssh-report-issue-link = 提交 issue
terminal-ssh-report-issue-suffix = ，方便我们更好地定位问题。
terminal-ssh-why-need-tmux = 为什么需要 tmux？
terminal-ssh-file-uploads-title = 文件上传
terminal-ssh-close-upload-session = 关闭上传会话
terminal-ssh-view-upload-session = 查看上传会话
terminal-reveal-secret = 显示密钥
terminal-hide-secret = 隐藏密钥
terminal-copy-secret = 复制密钥
terminal-slow-shell-startup-banner-prefix = 你的 shell 启动时间似乎有点久...{"  "}
terminal-more-info = 更多信息
terminal-show-initialization-block = 显示初始化 Block
terminal-shell-process-exited = Shell 进程已退出
terminal-shell-process-could-not-start = Shell 进程无法启动！
terminal-shell-process-exited-prematurely = Shell 进程过早退出！
terminal-shell-premature-subtext = 启动 { $shell_detail } 并对其进行 Warpify 时出错，导致进程终止。这里显示了 Warpify 脚本输出，可能能帮助定位原因。
terminal-file-issue = 提交 issue
notifications-banner-troubleshoot = 排查问题
notifications-banner-dismissed-title = 我们不会再显示此横幅，但你仍可随时前往设置启用通知。
notifications-banner-disabled-title = 通知已关闭，但你仍可随时前往设置启用通知。
notifications-banner-enable = 启用
notifications-banner-permissions-accepted-title = 成功！你现在可以接收桌面通知了。
notifications-banner-permissions-denied-title = STerm 被拒绝发送通知的权限。
notifications-banner-permissions-error-title = 请求权限时出错。
notifications-banner-allow-permissions-title = 别忘了在权限请求中点击「允许」以完成通知设置。
notifications-banner-configure-notifications = 配置通知
notifications-banner-set-permissions = 设置权限
agent-zero-state-cloud-agents-description = 使用本地智能体并行运行多个智能体，构建可自主运行的智能体，并在本机查看智能体状态。
ai-execution-profile-always-ask = 始终询问
code-hunk-label = 代码块：
code-discard-this-version = 放弃此版本
code-overwrite = 覆盖
code-review-open-pr = 打开 PR
code-review-pr-created-toast = PR 创建成功。
code-review-tooltip-view-changes = 查看变更
code-review-diffs-local-workspaces-only = Diff 仅适用于本地工作区。
code-review-diffs-git-repositories-only = Diff 仅适用于 Git 仓库。
code-review-diffs-wsl-unsupported = WSL 暂不支持 Diff。
code-review-type-commit-message-placeholder = 输入提交信息
code-review-commit-message-label = 提交信息
code-failed-to-load-file-toast = 文件加载失败。
code-failed-to-save-file-toast = 文件保存失败。
code-file-saved-toast = 文件已保存。
notebook-apply-link = 应用链接
notebook-link-copied-toast = 链接已复制
tooltip-secrets-not-sent-to-warp-server = *密钥不会发送到 STerm 服务器。
quit-warning-dont-save = 不保存
quit-warning-show-running-processes = 显示运行中的进程
quit-warning-save-changes-title = 保存更改？
status-bar-files-changed = { $count } 个文件已更改
source-control-commit = 提交
source-control-message-placeholder = 消息(提交已暂存的更改)
source-control-staged-changes = 已暂存的更改
source-control-changes = 更改
source-control-graph = 图表
source-control-no-repository = 当前文件夹不是 git 仓库。
source-control-detached = HEAD(游离)
workspace-activity-bar-source-control = 源代码管理
source-control-title = 源代码管理
source-control-timeline = 时间线
source-control-in-branches = 所在分支
source-control-loading-branches = 正在加载分支…
source-control-new-branch-placeholder = 新分支名称(回车创建)
