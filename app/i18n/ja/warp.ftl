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
common-cancel = キャンセル
common-save = 保存
common-confirm = 確認
common-close = 閉じる
common-next = 次へ
common-no = いいえ
common-import = インポート
common-something-went-wrong = 問題が発生しました
common-no-results-found = 結果が見つかりません。
common-edit = 編集
common-remove = 削除
common-copy = コピー
common-paste = 貼り付け
common-search = 検索
common-loading = 読み込み中…
common-all = すべて
common-unknown = 不明
common-open = 開く
common-restore = 復元
common-copy-link = リンクをコピー
common-maximize = 最大化
common-undo = 元に戻す
common-commit = コミット
common-push = プッシュ
common-publish = 公開
common-configure = 構成
common-cut = 切り取り
common-previous = 前へ
common-copied-to-clipboard = クリップボードにコピーしました
common-new = 新規
common-no-results = 結果なし
common-learn-more = 詳細
common-try-again = もう一度試す
common-settings = 設定
common-premium = プレミアム
common-subscribe = 購読

# =============================================================================
# =============================================================================
# SECTION: agent-management (Owner: agent-i18n-remaining)
# Files: app/src/ai/agent_management/**
# =============================================================================


# =============================================================================
# SECTION: workspace-runtime (Owner: agent-i18n-remaining)
# Files: app/src/workspace/view.rs
# =============================================================================

workspace-menu-update-warp-manually = STerm を手動で更新
workspace-menu-settings = 設定
workspace-menu-keyboard-shortcuts = キーボードショートカット
workspace-menu-documentation = ドキュメント
workspace-menu-feedback = フィードバック
workspace-menu-view-warp-logs = STerm ログを表示
workspace-menu-slack = Slack
workspace-toast-disabled-synchronized-inputs = すべての同期入力を無効化しました。
workspace-search-tabs-placeholder = タブを検索...
workspace-rearrange-toolbar-items = ツールバー項目を並べ替え
workspace-new-session-terminal = ターミナル
workspace-reopen-closed-session = 閉じたセッションを再度開く
workspace-update-and-relaunch-warp = STerm を更新して再起動
workspace-updating-to-version = ({ $version }) に更新中
workspace-update-warp-manually = STerm を手動で更新
pane-new-tab-title = 新規タブ
# =============================================================================
# SECTION: terminal-runtime (Owner: agent-i18n-remaining)
# Files: app/src/terminal/view.rs
# =============================================================================

terminal-banner-completions-not-working-prefix = 補完が機能していないようです (
terminal-banner-more-info-lower = 詳細
terminal-banner-more-info = 詳細
terminal-banner-completions-not-working-middle = )。{" "}
terminal-banner-settings = 設定
terminal-banner-completions-not-working-suffix =  で tmux warpification を有効にすると解決する場合があります。
terminal-banner-shell-config-incompatible = シェルの設定が STerm と互換性がありません...{"  "}
terminal-banner-did-you-intend = もしかして {" "}
terminal-banner-move-cursor =  でカーソルを移動しようとしましたか?
terminal-dont-ask-again = 次回から確認しない
terminal-clear-upload = アップロードをクリア
ai-artifact-prepare-download-failed = ファイルダウンロードの準備に失敗しました。
ai-notifications-mark-all-as-read = すべて既読にする
code-comment = コメント
code-copy-file-path = ファイルパスをコピー
code-select-all = すべて選択
code-replace-all = すべて置換
code-goto-line-placeholder = 行番号:列
code-view-markdown-preview = Markdown プレビューを表示
code-review-commit-and-create-pr = コミットして PR を作成
notebook-link-text-placeholder = テキスト
notebook-link-url-placeholder = リンク (Web またはファイル)
notebook-block-divider = 区切り線
notebook-insert-block-tooltip = ブロックを挿入
notebook-refresh-file = ファイルを更新
notebook-open-in-editor = エディターで開く
editor-custom-keybinding = カスタム...
editor-change-keybinding = キーバインドを変更
autosuggestion-ignore-this-suggestion = この提案を無視
sterm-launch-visit-repo = リポジトリを見る
sterm-launch-title = STerm がオープンソースになりました
sterm-launch-description = コミュニティの皆さんがエージェントファーストのワークフローで STerm の構築に参加できます。
sterm-launch-contribute-title = コントリビュート
sterm-launch-contribute-description = STerm のクライアントコードがオープンソースになりました。/feedback スキルで Issue を作成し、こちらのコントリビューションガイドラインに従ってください。
sterm-launch-contribute-link-text = こちら
sterm-launch-oad-title = Open Automated Development
sterm-launch-oad-description = STerm リポジトリは、Oz のローカルエージェント体験を活用したエージェントファーストワークフローで管理されています。
sterm-launch-auto-model-title = 'auto (open-weights)' 登場
sterm-launch-auto-model-description = タスクに最適なオープンウェイトモデル (Kimi、MiniMax など) を選ぶ新しい auto モデルを追加しました。
uri-custom-uri-invalid = カスタム URI が無効です。
context-node-install-nvm = nvm をインストール
context-node-install-node = nvm install node
context-node-installed = インストール済み
context-chip-change-git-branch = Git ブランチを変更
context-chip-view-pull-request = プルリクエストを表示
context-chip-change-working-directory = 作業ディレクトリを変更
context-chip-working-directory = 作業ディレクトリ
settings-working-directory-path-placeholder = ディレクトリパス
settings-startup-shell-executable-path-placeholder = 実行ファイルパス
terminal-warpify-subshell = サブシェルを Warpify
terminal-open-in-warp = STerm で開く
terminal-input-cli-agent-rich-input-hint = 作りたいものをエージェントに伝える...
terminal-input-a11y-label = コマンド入力。
terminal-input-a11y-helper = シェルコマンドを入力し、Enter で実行。Cmd+↑ で過去に実行したコマンドの出力に移動。Cmd+L でコマンド入力に再フォーカス。
terminal-input-ai-command-search-hint = '#' を入力して AI コマンド候補を表示
terminal-input-run-commands-hint = コマンドを実行
terminal-input-agent-hint-deploy-react-vercel = 何でも STerm で。例: React アプリを Vercel にデプロイし環境変数を設定
terminal-input-agent-hint-debug-python-ci = 何でも STerm で。例: CI で Python テストが失敗する原因をデバッグ
terminal-input-agent-hint-setup-microservice = 何でも STerm で。例: Docker で新しいマイクロサービスをセットアップしデプロイパイプラインを作成
terminal-input-agent-hint-fix-node-memory-leak = 何でも STerm で。例: Node.js アプリのメモリリークを発見して修正
terminal-input-agent-hint-backup-postgres = 何でも STerm で。例: PostgreSQL DB のバックアップスクリプトを作成しスケジュール
terminal-input-agent-hint-migrate-mysql-postgres = 何でも STerm で。例: MySQL から PostgreSQL へのデータ移行
terminal-input-agent-hint-monitor-aws = 何でも STerm で。例: AWS インフラの監視とアラートを設定
terminal-input-agent-hint-build-fastapi = 何でも STerm で。例: FastAPI でモバイルアプリ向け REST API を構築
terminal-input-agent-hint-optimize-sql = 何でも STerm で。例: 遅い SQL クエリを最適化
terminal-input-agent-hint-github-actions = 何でも STerm で。例: マージ時に自動デプロイする GitHub Actions ワークフローを作成
terminal-input-agent-hint-redis-cache = 何でも STerm で。例: Web アプリに Redis キャッシュを設定
terminal-input-agent-hint-kubernetes-pods = 何でも STerm で。例: Kubernetes Pod がクラッシュし続ける原因をトラブルシュート
terminal-input-agent-hint-bigquery-pipeline = 何でも STerm で。例: CSV を処理して BigQuery に投入するデータパイプラインを構築
terminal-input-agent-hint-ssl-https = 何でも STerm で。例: SSL 証明書を設定してドメインを HTTPS 化
terminal-input-agent-hint-refactor-legacy-code = 何でも STerm で。例: レガシーコードをモダンな設計パターンにリファクタ
terminal-input-agent-hint-unit-tests = 何でも STerm で。例: 認証サービスのユニットテストを作成
terminal-input-agent-hint-elk-logs = 何でも STerm で。例: 分散システム向けに ELK スタックでログ集約を構築
terminal-input-agent-hint-oauth-express = 何でも STerm で。例: Express.js アプリに OAuth2 認証を実装
terminal-input-agent-hint-optimize-docker = 何でも STerm で。例: ビルド時間とサイズを削減するため Docker イメージを最適化
terminal-input-agent-hint-ab-testing = 何でも STerm で。例: Web アプリ向けに A/B テスト基盤を構築
terminal-input-steer-agent-hint = 実行中のエージェントを誘導
terminal-input-steer-agent-backspace-hint = 実行中のエージェントを誘導、または Backspace で終了
terminal-input-follow-up-hint = フォローアップを質問
terminal-input-follow-up-backspace-hint = フォローアップを質問、または Backspace で終了
terminal-message-to-dismiss = {" "}で閉じる
terminal-message-to-execute = {" "}で実行
terminal-message-to-navigate = {" "}でナビゲート
terminal-message-to-cycle-tabs = {" "}でタブを切り替え
terminal-starting-shell = シェルを起動中...
terminal-filter-block-output-placeholder = ブロック出力をフィルター
# =============================================================================
# SECTION: object-surfaces (Owner: agent-i18n-remaining)
# Files: app/src/code_review/**, app/src/notebooks/**, app/src/workflows/**, app/src/drive/**
# =============================================================================

code-review-tooltip-show-file-navigation = ファイルナビゲーションを表示
code-review-discard-changes = 変更を破棄
code-review-create-pr = PR を作成
code-review-show-saved-comment = 保存済みコメントを表示
code-review-add-comment = コメントを追加
code-review-discard-all = すべて破棄
code-review-open-repository = リポジトリを開く
code-review-open-repository-tooltip = リポジトリに移動してコーディング用に初期化します
code-review-open-file = ファイルを開く
code-review-copy-file-path = ファイルパスをコピー
code-review-no-open-changes = 開いている変更はありません
code-review-header-reviewing-changes = コード変更をレビュー中
code-review-search-diff-placeholder = 比較する diff セットまたはブランチを検索…
code-review-one-comment = コメント 1 件
code-review-copy-text = テキストをコピー
code-review-file-level-comment-cannot-edit = ファイルレベルのコメントは現在編集できません。
code-review-outdated-comment-cannot-edit = 古くなったコメントは編集できません。
code-review-view-in-github = GitHub で表示

# =============================================================================
# SECTION: remaining-settings-tabs-env (Owner: agent-i18n-remaining)
# Files: app/src/settings_view/**, app/src/tab_configs/**, app/src/env_vars/**
# =============================================================================

settings-language-system-default = システム既定
settings-language-english = English

# =============================================================================
# SECTION: onboarding-callout (Owner: agent-i18n-remaining)
# Files: crates/onboarding/src/callout/view.rs
# =============================================================================


# =============================================================================
# SECTION: language (Owner: foundation)
# Files: app/src/settings_view/appearance_page.rs (Language widget + restart modal)
# =============================================================================

language-widget-label = 言語
language-widget-secondary = 変更を完全に反映するには STerm を再起動してください。
language-restart-required-title = 言語が変更されました
language-restart-required-body = STerm の UI 言語が更新されました。一部のテキストは即座に切り替わりますが、すべての箇所に反映するには再起動が必要です。
# =============================================================================
# SECTION: settings (Owner: agent-settings)
# Files: app/src/settings_view/**
# =============================================================================

# --- ANCHOR-SUB-MOD-NAV (agent-settings-mod) ---
# settings_view/mod.rs SettingsSection Display labels + context menu pane actions

# Sidebar / SettingsSection labels (Display impl)
settings-section-about = 概要
settings-section-appearance = 外観
settings-section-features = 機能
settings-section-keybindings = キーボードショートカット
settings-section-warpify = Warpify
settings-section-network = ネットワーク
settings-section-code = コード
settings-section-editor-and-code-review = エディタとコードレビュー
settings-title = 設定

# Context menu items (split / close pane)
settings-pane-split-right = ペインを右に分割
settings-pane-split-left = ペインを左に分割
settings-pane-split-down = ペインを下に分割
settings-pane-split-up = ペインを上に分割
settings-pane-close = ペインを閉じる

# Debug toggle setting descriptions (command palette)
settings-debug-show-init-block = 初期化ブロックを表示
settings-debug-hide-init-block = 初期化ブロックを非表示
settings-debug-show-inband-blocks = インバンドコマンドブロックを表示
settings-debug-hide-inband-blocks = インバンドコマンドブロックを非表示

# --- ANCHOR-SUB-ABOUT (agent-settings-about) ---
# 此锚点下放 settings_view/about_page.rs + main_page.rs 字符串
# 命名前缀:settings-about-* / settings-main-*

# about_page.rs
settings-about-copyright = Copyright 2026 STerm
settings-about-automatic-updates-label = 自動更新
settings-about-automatic-updates-description = 有効にすると、STerm はバックグラウンドで新バージョンを確認しダウンロードします。無効でも手動で更新を確認できます。
settings-about-export-logs = ログをエクスポート…
settings-about-export-logs-description = 最近のアプリログ（および存在する場合は MCP / 自動更新ログ）と診断サマリーを zip にまとめ、保存場所を選択できます。トラブルシューティングのために共有してください。
settings-about-export-logs-success = ログを { $path } にエクスポートしました
settings-about-export-logs-failure = ログのエクスポートに失敗しました：{ $error }

# STerm: main_page.rs 関連の文字列は Account 設定ページとともに削除された。










# --- ANCHOR-SUB-KEYBINDINGS (agent-settings-keybindings) ---
settings-keybindings-search-placeholder = 名前またはキーで検索 (例: "cmd d")
settings-keybindings-conflict-warning = このショートカットは他のキーバインドと競合しています
settings-keybindings-button-default = デフォルト
settings-keybindings-button-cancel = キャンセル
settings-keybindings-button-clear = クリア
settings-keybindings-button-save = 保存
settings-keybindings-press-new-shortcut = 新しいキーボードショートカットを押してください
settings-keybindings-description = 既存のアクションに独自のキーバインドを追加できます。
settings-keybindings-use-prefix = 使用
settings-keybindings-use-suffix = でいつでもサイドペインからこれらのキーバインドを参照できます。
settings-keybindings-subheader = キーボードショートカットを設定
settings-keybindings-command-column = コマンド


# --- ANCHOR-SUB-WARPIFY (agent-settings-warpify) ---
settings-warpify-page-title = Warpify
settings-warpify-description-prefix = STerm が特定のシェルを「Warpify」(ブロック・入力モード等のサポートを追加) するかを設定します。
settings-warpify-learn-more = 詳細
settings-warpify-section-subshells = サブシェル
settings-warpify-section-subshells-subtitle = 対応サブシェル: bash、zsh、fish。
settings-warpify-section-ssh = SSH
settings-warpify-section-ssh-subtitle = 対話的な SSH セッションを Warpify します。
settings-warpify-added-commands = 追加されたコマンド
settings-warpify-denylisted-commands = 拒否リストのコマンド
settings-warpify-denylisted-hosts = 拒否リストのホスト
settings-warpify-command-placeholder = コマンド (正規表現対応)
settings-warpify-host-placeholder = ホスト (正規表現対応)
settings-warpify-enable-ssh = SSH セッションを Warpify
settings-warpify-install-ssh-extension = SSH 拡張をインストール
settings-warpify-install-ssh-extension-description = リモートホストに STerm の SSH 拡張がインストールされていない場合のインストール挙動を制御します。
settings-warpify-use-tmux = Tmux Warpification を使用
settings-warpify-tmux-description = tmux ssh ラッパーは既定のラッパーが動作しない多くの状況で機能しますが、warpify するためにボタン押下が必要な場合があります。新しいタブから有効になります。
settings-warpify-ssh-tmux-toggle-binding-label = Warpification 用 SSH セッション検出

# --- ANCHOR-SUB-NETWORK (network-settings) ---
# グローバル HTTP プロキシ設定ページ (Issue #72)。
settings-network-page-title = ネットワーク
settings-network-header = HTTP プロキシ
settings-network-description = すべての送信 HTTP / WebSocket リクエストにグローバルプロキシを設定します。フィールドを編集後に Enter を押して保存。\n新規リクエスト(BYOP モデル一覧 / 接続テスト / 会話ロード など)は即時に反映されます;autoupdate / changelog など起動時に構築される長期 Client はアプリの再起動が必要です。
settings-network-mode-label = プロキシモード
settings-network-mode-description = System は OS / 環境変数に従う(既定);Custom は下の URL を使用;Off はプロキシを完全に無効化します。
settings-network-mode-system = システム
settings-network-mode-custom = カスタム
settings-network-mode-off = オフ
settings-network-url-label = プロキシ URL
settings-network-url-placeholder = http://proxy.example.com:8080
settings-network-url-description = 例: http://proxy.corp:8080
settings-network-username-label = ユーザー名
settings-network-username-placeholder = ユーザー名 (オプション)
settings-network-username-description = プロキシが Basic Auth を要求する場合にユーザー名を入力します。
settings-network-password-label = パスワード
settings-network-password-placeholder = パスワード (送信後に OS キーチェーンに保存)
settings-network-password-description = 送信されたパスワードは OS キーチェーンに保存されます (settings.toml には書き込まれません)。
settings-network-no-proxy-label = 例外リスト (no_proxy)
settings-network-no-proxy-placeholder = localhost,127.0.0.1,.internal
settings-network-no-proxy-description = カンマ区切りのホストリスト。
settings-network-save = 保存
settings-network-clear = クリア
settings-network-test-button = 接続テスト
settings-network-test-idle-tcp = プロキシの host:port に TCP で接続して到達性を確認します。プロキシ自体の可用性のみテストし、インターネット出口はテストしません — 社内ネットワーク専用プロキシに適しています。
settings-network-test-idle-http = 現在の設定で {$url} に GET を送信します。インターネット出口の接続性をテストします。
settings-network-test-running = テスト中…
settings-network-test-success-tcp = ✅ プロキシ到達可能 ({$latency} ms)
settings-network-test-success-http = ✅ インターネット到達可能 ({$latency} ms)
settings-network-test-failed-tcp = ❌ プロキシに到達できません: {$error}
settings-network-test-failed-http = ❌ 接続失敗: {$error}
















# --- ANCHOR-SUB-FEATURES (agent-settings-features) ---
# settings_view/features_page.rs P0 + P1(category + toggle labels)
# 命名前缀:settings-features-*
settings-features-category-general = 一般
settings-features-category-session = セッション
settings-features-category-keys = キー
settings-features-category-text-editing = テキスト編集
settings-features-category-terminal-input = ターミナル入力
settings-features-category-terminal = ターミナル
settings-features-category-notifications = 通知
settings-features-category-workflows = ワークフロー
settings-features-category-system = システム
settings-features-open-links-in-desktop = リンクをデスクトップアプリで開く
settings-features-open-links-in-desktop-tooltip = 可能な限りリンクを自動的にデスクトップアプリで開きます。
settings-features-restore-session = 起動時にウィンドウ・タブ・ペインを復元
settings-features-persist-conversations = エージェント会話をローカル履歴に保存
settings-features-show-sticky-command-header = 固定コマンドヘッダを表示
settings-features-show-link-tooltip = リンククリック時にツールチップを表示
settings-features-show-quit-warning = 終了/ログアウト前に警告を表示
settings-features-quit-on-last-window-closed = すべてのウィンドウを閉じたら終了
settings-features-mouse-scroll-multiplier = マウスホイール 1 回でスクロールする行数
settings-features-auto-open-code-review = コードレビューパネルを自動で開く
settings-features-max-rows-per-block = ブロック内の最大行数
settings-features-ssh-wrapper = STerm SSH ラッパー
settings-features-ssh-auto-discovery = SSH ホストの自動検出
settings-features-receive-desktop-notifications = STerm からのデスクトップ通知を受信
settings-features-show-in-app-agent-notifications = アプリ内エージェント通知を表示
settings-features-global-hotkey-label = グローバルホットキー:
settings-features-global-hotkey-not-supported-on-wayland = Wayland では未対応です。
settings-features-autocomplete-symbols = クォート・括弧・カッコを自動補完
settings-features-error-underlining = コマンドのエラー下線
settings-features-syntax-highlighting = コマンドの構文ハイライト
settings-features-completions-while-typing = 入力中に補完メニューを開く
settings-features-command-corrections = 修正コマンドの提案
settings-features-expand-aliases = 入力中にエイリアスを展開
settings-features-middle-click-paste = 中クリックで貼り付け
settings-features-at-context-menu = ターミナルモードで '@' コンテキストメニューを有効化
settings-features-slash-commands-in-terminal = ターミナルモードでスラッシュコマンドを有効化
settings-features-show-input-message-bar = ターミナル入力メッセージ行を表示
settings-features-show-autosuggestion-hint = オートサジェストのキーバインドヒントを表示
settings-features-show-autosuggestion-ignore = オートサジェストの無視ボタンを表示
settings-features-enable-mouse-reporting = マウスレポートを有効化
settings-features-enable-scroll-reporting = スクロールレポートを有効化
settings-features-enable-focus-reporting = フォーカスレポートを有効化
settings-features-use-audible-bell = 可聴ベルを使用
settings-features-double-click-smart-selection = ダブルクリックでスマート選択
settings-features-show-help-block-in-new-sessions = 新規セッションでヘルプブロックを表示
settings-features-copy-on-select = 選択でコピー
settings-features-show-global-workflows-in-command-search = コマンド検索 (ctrl-r) にグローバルワークフローを表示
settings-features-linux-selection-clipboard = Linux 選択クリップボードを尊重
settings-features-prefer-low-power-gpu = 新規ウィンドウは内蔵 GPU (低消費電力) で描画する
settings-features-use-wayland = ウィンドウ管理に Wayland を使用
settings-features-use-wayland-tooltip = Wayland の使用を有効化します
settings-features-ctrl-tab-behavior-label = Ctrl+Tab の動作:
settings-features-extra-meta-key-left-mac = 左 Option キーを Meta にする
settings-features-extra-meta-key-right-mac = 右 Option キーを Meta にする
settings-features-extra-meta-key-left-other = 左 Alt キーを Meta にする
settings-features-extra-meta-key-right-other = 右 Alt キーを Meta にする
settings-features-default-shell-header = 新規セッションの既定シェル
settings-features-working-directory-header = 新規セッションの作業ディレクトリ
settings-features-notify-agent-task-completed = エージェントがタスクを完了したら通知
settings-features-notify-needs-attention = コマンドやエージェントが続行のために注意を必要とするときに通知
settings-features-play-notification-sounds = 通知音を鳴らす
settings-features-default-session-mode = 新規セッションの既定モード
settings-features-block-rows-description = 上限を 10 万行を超えて設定するとパフォーマンスに影響する場合があります。サポートされる最大行数は { $max_rows } です。
settings-features-toast-duration-label = トースト通知を表示し続ける時間
settings-features-tab-key-behavior = Tab キーの動作
settings-features-graphics-backend-label = 優先するグラフィックスバックエンド
settings-features-graphics-backend-current = 現在のバックエンド: { $backend }
settings-features-working-dir-home = ホームディレクトリ
settings-features-working-dir-previous = 前回セッションのディレクトリ
settings-features-working-dir-custom = カスタムディレクトリ
settings-features-undo-close-enable = 閉じたセッションの再オープンを有効化
settings-features-undo-close-grace-period = 猶予期間 (秒)
settings-features-configure-global-hotkey = グローバルホットキーを設定
settings-features-make-default-terminal = STerm を既定のターミナルにする
settings-features-pin-top = 上に固定
settings-features-pin-bottom = 下に固定
settings-features-pin-left = 左に固定
settings-features-pin-right = 右に固定
settings-features-default-option = 既定
settings-features-tab-behavior-completions = 補完メニューを開く
settings-features-tab-behavior-autosuggestions = オートサジェストを採用
settings-features-tab-behavior-user-defined = ユーザー定義
settings-features-new-tab-placement-all = すべてのタブの後ろ
settings-features-new-tab-placement-current = 現在のタブの後ろ
settings-features-width-percent = 幅 %
settings-features-height-percent = 高さ %
settings-features-autohide-on-focus-loss = キーボードフォーカスを失ったら自動非表示
settings-features-long-running-prefix = コマンドの完了に
settings-features-long-running-suffix = 秒以上かかるとき
settings-features-keybinding-label = キーバインド
settings-features-click-set-global-hotkey = クリックしてグローバルホットキーを設定
settings-features-cancel = キャンセル
settings-features-save = 保存
settings-features-press-new-shortcut = 新しいショートカットキーを押してください
settings-features-change-keybinding = キーバインドを変更
settings-features-active-screen = アクティブな画面
settings-features-wayland-window-restore-warning = Wayland ではウィンドウ位置は復元されません。
settings-features-see-docs = ドキュメントを参照。
settings-features-allowed-values-1-20 = 許容値: 1〜20
settings-features-supports-floating-1-20 = 1〜20 の浮動小数点値に対応します。
settings-features-auto-open-code-review-description = この設定が有効な場合、会話で最初に受け入れた差分でコードレビューパネルが開きます
settings-features-default-terminal-current = STerm が既定のターミナルです
settings-features-takes-effect-new-sessions = この変更は新規セッションから有効になります
settings-features-seconds = 秒
settings-features-tab-behavior-right-arrow-accepts = → でオートサジェストを採用します。
settings-features-tab-behavior-key-accepts = { $keybinding } でオートサジェストを採用します。
settings-features-completions-open-while-typing-sentence = 入力に応じて補完が開きます。
settings-features-completions-open-while-typing-or-key = 入力に応じて補完が開きます ({ $keybinding } でも可)。
settings-features-open-completions-unbound = 補完メニューを開く操作は割り当てられていません。
settings-features-tab-behavior-key-opens-completions = { $keybinding } で補完メニューを開きます。
settings-features-word-characters-label = 単語の一部とみなす文字
settings-features-new-tab-placement = 新規タブの配置
settings-features-linux-selection-clipboard-tooltip = Linux のプライマリクリップボードをサポートするかどうか。
settings-features-changes-apply-new-windows = 変更は新規ウィンドウに適用されます。
settings-features-wayland-description = この設定を有効にするとグローバルホットキーは使えなくなります。無効の場合、Wayland コンポジタが分数スケーリング (例: 125%) を使用しているとテキストがぼやけることがあります。
settings-features-restart-warp-to-apply = 変更を反映するには STerm を再起動してください。

# --- ANCHOR-SUB-SETTINGS-PAGE-NAV (agent-settings-page-nav) ---
# 此锚点下放 settings_view/{settings_page,nav,delete_environment_confirmation_dialog,directory_color_add_picker,pane_manager}.rs 字符串
# 命名前缀:settings-page-* / settings-nav-* / settings-confirm-* / settings-color-picker-*

# ---- settings_page.rs ----
settings-page-info-icon-tooltip = クリックしてドキュメントで詳細を見る
settings-page-local-only-icon-tooltip = この設定は他のデバイスとは同期されません
settings-page-reset-to-default = 既定値に戻す


# ---- directory_color_add_picker.rs ----
settings-color-picker-add-directory-footer = + ディレクトリを追加…
settings-color-picker-add-directory-color = ディレクトリの色を追加

# ---- settings_file_footer.rs ----
settings-footer-open-file = 設定ファイルを開く
settings-footer-alert-open-file = ファイルを開く

# --- ANCHOR-SUB-CODE (agent-settings-code) ---
settings-code-auto-open-review-panel = コードレビューパネルを自動で開く
settings-code-auto-open-review-panel-desc = この設定が有効な場合、会話で最初に承認された差分時にコードレビューパネルが開きます
settings-code-show-code-review-button = コードレビューボタンを表示
settings-code-show-code-review-button-desc = ウィンドウ右上にコードレビューパネルを切り替えるボタンを表示します。
settings-code-show-diff-stats = コードレビューボタンに差分統計を表示
settings-code-show-diff-stats-desc = コードレビューボタンに追加・削除行数を表示します。
settings-code-project-explorer = プロジェクトエクスプローラー
settings-code-project-explorer-desc = 左側ツールパネルに IDE スタイルのプロジェクトエクスプローラー / ファイルツリーを追加します。
settings-code-folder-colors = フォルダカラー
settings-code-folder-colors-desc = プロジェクトエクスプローラーでフォルダごとに異なる色で描画します。
settings-code-global-search = グローバルファイル検索
settings-code-global-search-desc = 左側ツールパネルにグローバルファイル検索を追加します。





    リンク経由でアクセスできなくなり、STerm サーバーから完全に削除されます。

# --- ANCHOR-SUB-APPEARANCE (agent-settings-appearance) ---
# 此锚点下放 settings_view/appearance_page.rs 剩余字符串(不含已完成的 Language widget)
# 命名前缀:settings-appearance-*

# Categories
settings-appearance-category-themes = テーマ
settings-appearance-category-language = 言語
settings-appearance-category-icon = アイコン
settings-appearance-category-window = ウィンドウ
settings-appearance-category-input = 入力
settings-appearance-category-panes = ペイン
settings-appearance-category-blocks = ブロック
settings-appearance-category-text = テキスト
settings-appearance-category-cursor = カーソル
settings-appearance-category-tabs = タブ
settings-appearance-category-fullscreen-apps = 全画面アプリ

# Theme widget
settings-appearance-theme-create-custom = 独自のカスタムテーマを作成
settings-appearance-theme-mode-light = ライト
settings-appearance-theme-mode-dark = ダーク
settings-appearance-theme-mode-current = 現在のテーマ
settings-appearance-theme-sync-os-label = OS と同期
settings-appearance-theme-sync-os-description = システムに合わせてライトテーマとダークテーマを自動的に切り替えます。

# Custom App Icon widget
settings-appearance-custom-icon-label = アプリアイコンをカスタマイズ
settings-appearance-custom-icon-bundle-warning = アプリアイコンの変更にはアプリがバンドルされている必要があります。
settings-appearance-custom-icon-restart-warning = MacOS で希望のアイコンスタイルを適用するには STerm の再起動が必要な場合があります。

# Window widgets
settings-appearance-window-custom-size-label = カスタムサイズで新規ウィンドウを開く
settings-appearance-window-columns-label = 列数
settings-appearance-window-rows-label = 行数
settings-appearance-window-opacity-label = ウィンドウの不透明度:
settings-appearance-window-opacity-value = ウィンドウの不透明度: { $value }
settings-appearance-window-opacity-not-supported = 透明化はお使いのグラフィックドライバではサポートされていません。
settings-appearance-window-opacity-graphics-warning = 選択中のグラフィック設定では透明ウィンドウのレンダリングがサポートされない場合があります。
settings-appearance-window-opacity-graphics-warning-hint = 機能 > システムでグラフィックバックエンドまたは統合 GPU の設定を変更してみてください。
settings-appearance-window-blur-radius = ウィンドウぼかし半径: { $value }
settings-appearance-window-blur-texture-label = ウィンドウぼかしを使用 (Acrylic テクスチャ)
settings-appearance-window-blur-texture-not-supported = 選択中のハードウェアでは透明ウィンドウのレンダリングがサポートされない場合があります。
settings-appearance-tools-panel-consistent-label = ツールパネルの表示状態をタブ間で統一する

# Input
settings-appearance-input-type-label = 入力タイプ
settings-appearance-input-type-warp = STerm
settings-appearance-input-type-shell = シェル (PS1)
settings-appearance-input-position-label = 入力位置
settings-appearance-input-mode-pinned-bottom = 下部に固定 (STerm モード)
settings-appearance-input-mode-pinned-top = 上部に固定 (リバースモード)
settings-appearance-input-mode-waterfall = 上から開始 (クラシックモード)

# Panes
settings-appearance-pane-dim-inactive-label = 非アクティブなペインを暗くする
settings-appearance-pane-focus-follows-mouse-label = マウスにフォーカスが追従する

# Blocks
settings-appearance-block-compact-label = コンパクトモード
settings-appearance-block-jump-bottom-label = ブロック下部へジャンプボタンを表示
settings-appearance-block-show-dividers-label = ブロックの区切り線を表示

# Text / Fonts
settings-appearance-font-agent-label = エージェントフォント
settings-appearance-font-match-terminal = ターミナルに合わせる
settings-appearance-font-ui-label = UI フォント
settings-appearance-font-terminal-label = ターミナルフォント
settings-appearance-font-view-all-system = 利用可能なシステムフォントをすべて表示
settings-appearance-font-weight-label = フォントの太さ
settings-appearance-font-size-label = フォントサイズ (px)
settings-appearance-font-line-height-label = 行の高さ
settings-appearance-font-reset-default = 既定にリセット
settings-appearance-font-notebook-size-label = ノートブックフォントサイズ
settings-appearance-font-thin-strokes-label = 細いストロークを使用
settings-appearance-font-thin-strokes-never = 使用しない
settings-appearance-font-thin-strokes-low-dpi = 低 DPI ディスプレイで使用
settings-appearance-font-thin-strokes-high-dpi = 高 DPI ディスプレイで使用
settings-appearance-font-thin-strokes-always = 常に使用
settings-appearance-font-min-contrast-label = 最低コントラストを強制
settings-appearance-font-min-contrast-always = 常に
settings-appearance-font-min-contrast-named-only = 名前付き色のみ
settings-appearance-font-min-contrast-never = 適用しない
settings-appearance-font-ligatures-label = ターミナルでリガチャを表示
settings-appearance-font-ligatures-perf-tooltip = リガチャはパフォーマンスを低下させる場合があります

# Cursor
settings-appearance-cursor-type-label = カーソルタイプ
settings-appearance-cursor-blink-label = カーソルを点滅させる

# Tabs
settings-appearance-tab-close-position-label = タブ閉じるボタンの位置
settings-appearance-tab-close-position-right = 右
settings-appearance-tab-close-position-left = 左
settings-appearance-tab-show-indicators-label = タブインジケータを表示
settings-appearance-tab-show-code-review-label = コードレビューボタンを表示
settings-appearance-tab-preserve-active-color-label = 新規タブにアクティブタブの色を引き継ぐ
settings-appearance-tab-vertical-layout-label = 垂直タブレイアウトを使用
settings-appearance-tab-show-vertical-panel-in-restored-windows-label = 復元されたウィンドウで垂直タブパネルを表示
settings-appearance-tab-show-vertical-panel-in-restored-windows-description = 有効にすると、ウィンドウの再オープン・復元時に、最後の保存時に垂直タブパネルが閉じていても開いて表示します。
settings-appearance-tab-show-title-bar-search-bar-label = タイトルバーに検索バーを表示
settings-appearance-tab-show-title-bar-search-bar-description = タイトルバー中央に「セッション、エージェント、ファイルを検索…」検索バーを表示します。クリックでコマンドパレットが開きます。無効化するとスロットが空になります。垂直タブレイアウトのみに適用されます。
settings-appearance-tab-use-prompt-as-title-label = タブ名に最新のユーザープロンプトを会話タイトルとして使用
settings-appearance-tab-use-prompt-as-title-description = 垂直タブのビルトイン AI およびサードパーティエージェントセッションで、生成された会話タイトルの代わりに最新のユーザープロンプトを表示します。
settings-appearance-tab-toolbar-layout-label = ヘッダーツールバーレイアウト
settings-appearance-tab-directory-colors-label = ディレクトリタブの色
settings-appearance-tab-directory-colors-description = 作業中のディレクトリやリポジトリに基づいてタブを自動的に色分けします。
settings-appearance-tab-directory-color-default-tooltip = 既定 (色なし)
settings-appearance-zen-mode-label = タブバーを表示
settings-appearance-zen-decoration-always = 常に
settings-appearance-zen-decoration-windowed = ウィンドウ表示時
settings-appearance-zen-decoration-on-hover = ホバー時のみ

# Full-screen apps
settings-appearance-alt-screen-padding-label = alt-screen でカスタムパディングを使用
settings-appearance-alt-screen-uniform-padding-label = 均一パディング (px)

# Zoom
settings-appearance-zoom-label = ズーム
settings-appearance-zoom-secondary = すべてのウィンドウの既定ズームレベルを調整します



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

banner-dont-show-again = 今後表示しない

# =============================================================================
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
keybinding-desc-workspace-cycle-next-session = 次のタブに切り替え
keybinding-desc-workspace-cycle-prev-session = 前のタブに切り替え
keybinding-desc-workspace-add-window = 新規ウィンドウを作成
keybinding-desc-workspace-new-file = 新規ファイル
keybinding-desc-workspace-zoom-in = 拡大
keybinding-desc-workspace-zoom-out = 縮小
keybinding-desc-workspace-reset-zoom = ズームをリセット
keybinding-desc-workspace-increase-font-size = フォントサイズを大きく
keybinding-desc-workspace-decrease-font-size = フォントサイズを小さく
keybinding-desc-workspace-reset-font-size = フォントサイズを既定にリセット
keybinding-desc-workspace-increase-zoom = ズームレベルを上げる
keybinding-desc-workspace-decrease-zoom = ズームレベルを下げる
keybinding-desc-workspace-reset-zoom-level = ズームレベルを既定にリセット

# Project Explorer / panels
keybinding-desc-workspace-toggle-project-explorer = プロジェクトエクスプローラーを切り替え
keybinding-desc-workspace-toggle-project-explorer-menu = プロジェクトエクスプローラー
keybinding-desc-workspace-show-theme-chooser = テーマピッカーを開く

# Switch to N-th tab
keybinding-desc-workspace-activate-1st-tab = 1番目のタブに切り替え
keybinding-desc-workspace-activate-2nd-tab = 2番目のタブに切り替え
keybinding-desc-workspace-activate-3rd-tab = 3番目のタブに切り替え
keybinding-desc-workspace-activate-4th-tab = 4番目のタブに切り替え
keybinding-desc-workspace-activate-5th-tab = 5番目のタブに切り替え
keybinding-desc-workspace-activate-6th-tab = 6番目のタブに切り替え
keybinding-desc-workspace-activate-7th-tab = 7番目のタブに切り替え
keybinding-desc-workspace-activate-8th-tab = 8番目のタブに切り替え
keybinding-desc-workspace-activate-last-tab = 最後のタブに切り替え
keybinding-desc-workspace-activate-prev-tab = 前のタブをアクティブ化
keybinding-desc-workspace-activate-next-tab = 次のタブをアクティブ化

# Pane navigation
keybinding-desc-pane-group-navigate-prev = 前のペインをアクティブ化
keybinding-desc-pane-group-navigate-next = 次のペインをアクティブ化

# Mouse / Notebooks / Workflows / Folders
keybinding-desc-workspace-toggle-mouse-reporting = マウスレポートを切り替え

# New tab variants
keybinding-desc-workspace-new-tab = 新規タブを作成
keybinding-desc-workspace-new-terminal-tab = 新規ターミナルタブ

# Left / right panel toggles
keybinding-desc-workspace-toggle-left-panel = 左パネルを開く
keybinding-desc-workspace-toggle-right-panel = コードレビューを切り替え
keybinding-desc-workspace-toggle-right-panel-menu = コードレビューを切り替え
keybinding-desc-workspace-toggle-vertical-tabs = 縦タブパネルを切り替え
keybinding-desc-workspace-toggle-vertical-tabs-menu = 縦タブパネルを切り替え
keybinding-desc-workspace-left-panel-project-explorer = 左パネル: プロジェクトエクスプローラー
keybinding-desc-workspace-left-panel-global-search = 左パネル: グローバル検索
keybinding-desc-workspace-open-global-search = グローバル検索を開く
keybinding-desc-workspace-open-global-search-menu = グローバル検索
keybinding-desc-workspace-close-panel = フォーカス中のパネルを閉じる

# Command palette / navigation
keybinding-desc-workspace-toggle-command-palette = コマンドパレットを切り替え
keybinding-desc-workspace-toggle-command-palette-menu = コマンドパレット
keybinding-desc-workspace-toggle-navigation-palette = ナビゲーションパレットを切り替え
keybinding-desc-workspace-toggle-navigation-palette-menu = ナビゲーションパレット
keybinding-desc-workspace-toggle-files-palette = ファイルパレットを切り替え
keybinding-desc-workspace-move-tab-left = タブを左に移動
keybinding-desc-workspace-move-tab-up = タブを上に移動
keybinding-desc-workspace-move-tab-right = タブを右に移動
keybinding-desc-workspace-move-tab-down = タブを下に移動

# Keybindings settings
keybinding-desc-workspace-toggle-keybindings-page = キーボードショートカットを切り替え
keybinding-desc-workspace-show-keybinding-settings = キーバインドエディタを開く
keybinding-desc-workspace-toggle-block-snackbar = スティッキーコマンドヘッダーを切り替え

# Window / tab close
keybinding-desc-workspace-rename-active-tab = 現在のタブをリネーム
keybinding-desc-workspace-terminate-app = STerm を終了
keybinding-desc-workspace-close-window = ウィンドウを閉じる
keybinding-desc-workspace-close-active-tab = 現在のタブを閉じる
keybinding-desc-workspace-close-other-tabs = 他のタブを閉じる
keybinding-desc-workspace-close-tabs-right = 右側のタブを閉じる
keybinding-desc-workspace-close-tabs-below = 下のタブを閉じる

# Notifications
keybinding-desc-workspace-toggle-notifications-on = 通知をオンにする
keybinding-desc-workspace-toggle-notifications-off = 通知をオフにする

# Updates / changelog
keybinding-desc-workspace-update-and-relaunch = アップデートをインストールして再起動
keybinding-desc-workspace-check-for-updates = アップデートを確認

keybinding-desc-workspace-install-cli = Oz CLI コマンドをインストール
keybinding-desc-workspace-uninstall-cli = Oz CLI コマンドをアンインストール



# Focus / import
keybinding-desc-workspace-shift-focus-left = フォーカスを左パネルに切り替え
keybinding-desc-workspace-shift-focus-right = フォーカスを右パネルに切り替え

# Drive / repository / AI rules / MCP
keybinding-desc-workspace-open-repository = リポジトリを開く
keybinding-desc-workspace-open-repository-menu = リポジトリを開く
keybinding-desc-workspace-toggle-notification-mailbox = 通知メールボックスを切り替え

# Settings pages
keybinding-desc-workspace-show-settings = 設定を開く
keybinding-desc-workspace-show-settings-menu = 設定
# STerm: keybinding-desc-workspace-show-settings-account は Account 設定ページとともに削除。
keybinding-desc-workspace-show-settings-appearance = 設定を開く: 外観
keybinding-desc-workspace-show-settings-appearance-menu = 外観...
keybinding-desc-workspace-show-settings-features = 設定を開く: 機能
keybinding-desc-workspace-show-settings-keyboard-shortcuts = 設定を開く: キーボードショートカット
keybinding-desc-workspace-show-settings-keyboard-shortcuts-menu = キーボードショートカットを設定...
keybinding-desc-workspace-show-settings-about = 設定を開く: バージョン情報
keybinding-desc-workspace-show-settings-about-menu = STerm について
keybinding-desc-workspace-show-settings-warpify = 設定を開く: Warpify
keybinding-desc-workspace-show-settings-warpify-menu = Warpify を設定...
keybinding-desc-workspace-show-settings-code = 設定を開く: コード
keybinding-desc-workspace-open-settings-file = 設定ファイルを開く

# Overflow menu / external links
keybinding-desc-workspace-link-to-slack = Slack コミュニティに参加 (外部リンクを開く)
keybinding-desc-workspace-link-to-user-docs = ユーザードキュメントを表示 (外部リンクを開く)
keybinding-desc-workspace-send-feedback = フィードバックを送信 (外部リンクを開く)
keybinding-desc-workspace-view-logs = STerm ログを表示
keybinding-desc-workspace-link-to-privacy-policy = プライバシーポリシーを表示 (外部リンクを開く)

# Input / terminal / project bindings (registered outside workspace/mod.rs)
keybinding-desc-input-edit-prompt = プロンプトを編集

# Workspace debug / crash / heap profile bindings
keybinding-desc-workspace-crash-macos = アプリをクラッシュさせる (ローカルクラッシュレポートのテスト用)
keybinding-desc-workspace-crash-other = アプリをクラッシュさせる (ローカルクラッシュレポートのテスト用)
keybinding-desc-workspace-panic = panic を発生させる (ローカル panic ログのテスト用)
keybinding-desc-workspace-open-view-tree-debugger = ビューツリーデバッガーを開く
keybinding-desc-workspace-open-sterm-launch-modal = [Debug] STerm Launch モーダルを開く
keybinding-desc-workspace-reset-sterm-launch-modal-state = [Debug] STerm Launch モーダル状態をリセット
keybinding-desc-workspace-install-opencode-warp-plugin = [Debug] OpenCode Warp プラグインをインストール
keybinding-desc-workspace-use-local-opencode-warp-plugin = [Debug] ローカル OpenCode Warp プラグインを使用 (テスト専用)
keybinding-desc-workspace-sample-process = プロセスをサンプリング
keybinding-desc-workspace-dump-heap-profile = ヒーププロファイルをダンプ (一度のみ実行可能)

keybinding-desc-input-clear-screen = 画面をクリア
keybinding-desc-input-toggle-classic-completions = (実験的) クラシック補完モードを切り替え
keybinding-desc-input-command-search = コマンド検索
keybinding-desc-input-history-search = 履歴検索
keybinding-desc-input-open-completions-menu = 補完メニューを開く

# Terminal view bindings
keybinding-desc-terminal-alternate-paste = 代替ターミナルペースト
keybinding-desc-terminal-warpify-subshell = サブシェルを Warpify
keybinding-desc-terminal-warpify-ssh-session = SSH セッションを Warpify
keybinding-desc-terminal-cancel-process-windows = テキストをコピーまたは実行中プロセスをキャンセル
keybinding-desc-terminal-cancel-process = 実行中プロセスをキャンセル
keybinding-desc-terminal-focus-input = ターミナル入力にフォーカス
keybinding-desc-terminal-paste = 貼り付け
keybinding-desc-terminal-copy = コピー
keybinding-desc-terminal-reinput-commands = 選択コマンドを再入力
keybinding-desc-terminal-reinput-commands-sudo = 選択コマンドを root として再入力
keybinding-desc-terminal-find = ターミナル内を検索
keybinding-desc-terminal-select-bookmark-up = 上の最も近いブックマークを選択
keybinding-desc-terminal-select-bookmark-down = 下の最も近いブックマークを選択
keybinding-desc-terminal-open-block-context-menu = ブロックコンテキストメニューを開く
keybinding-desc-terminal-copy-git-branch = git ブランチをコピー
keybinding-desc-terminal-clear-blocks = ブロックをクリア
keybinding-desc-terminal-cursor-word-left = 実行中コマンド内でカーソルを 1 単語左へ
keybinding-desc-terminal-cursor-word-right = 実行中コマンド内でカーソルを 1 単語右へ
keybinding-desc-terminal-cursor-home = 実行中コマンド内でカーソルを行頭へ
keybinding-desc-terminal-cursor-end = 実行中コマンド内でカーソルを行末へ
keybinding-desc-terminal-delete-word-left = 実行中コマンド内で左の単語を削除
keybinding-desc-terminal-delete-line-start = 実行中コマンド内で行頭まで削除
keybinding-desc-terminal-delete-line-end = 実行中コマンド内で行末まで削除
keybinding-desc-terminal-backward-tabulation = 実行中コマンド内で逆方向タブ
keybinding-desc-terminal-select-previous-block = 前のブロックを選択
keybinding-desc-terminal-select-next-block = 次のブロックを選択
keybinding-desc-terminal-bookmark-selected-block = 選択ブロックをブックマーク
keybinding-desc-terminal-find-within-selected-block = 選択ブロック内を検索
keybinding-desc-terminal-copy-command-and-output = コマンドと出力をコピー
keybinding-desc-terminal-copy-command-output = コマンド出力をコピー
keybinding-desc-terminal-copy-command = コマンドをコピー
keybinding-desc-terminal-scroll-up-one-line = ターミナル出力を 1 行上にスクロール
keybinding-desc-terminal-scroll-down-one-line = ターミナル出力を 1 行下にスクロール
keybinding-desc-terminal-scroll-to-top-of-block = 選択ブロックの先頭にスクロール
keybinding-desc-terminal-scroll-to-bottom-of-block = 選択ブロックの末尾にスクロール
keybinding-desc-terminal-select-all-blocks = すべてのブロックを選択
keybinding-desc-terminal-expand-blocks-above = 選択ブロックを上方向に展開
keybinding-desc-terminal-expand-blocks-below = 選択ブロックを下方向に展開
keybinding-desc-terminal-insert-command-correction = コマンド訂正を挿入
keybinding-desc-terminal-toggle-block-filter = 選択中または最後のブロックでブロックフィルタを切り替え
keybinding-desc-terminal-toggle-sticky-command-header = アクティブペインのスティッキーコマンドヘッダーを切り替え

# Pane group bindings
keybinding-desc-pane-group-close-current-session = 現在のセッションを閉じる
keybinding-desc-pane-group-split-left = ペインを左に分割
keybinding-desc-pane-group-split-up = ペインを上に分割
keybinding-desc-pane-group-split-down = ペインを下に分割
keybinding-desc-pane-group-split-right = ペインを右に分割
keybinding-desc-pane-group-switch-left = 左のペインに切り替え
keybinding-desc-pane-group-switch-right = 右のペインに切り替え
keybinding-desc-pane-group-switch-up = 上のペインに切り替え
keybinding-desc-pane-group-switch-down = 下のペインに切り替え
keybinding-desc-pane-group-resize-left = ペインのサイズ変更 > 仕切りを左へ
keybinding-desc-pane-group-resize-right = ペインのサイズ変更 > 仕切りを右へ
keybinding-desc-pane-group-resize-up = ペインのサイズ変更 > 仕切りを上へ
keybinding-desc-pane-group-resize-down = ペインのサイズ変更 > 仕切りを下へ
keybinding-desc-pane-group-toggle-maximize = アクティブペインの最大化を切り替え

# Root view bindings
keybinding-desc-root-view-toggle-fullscreen = フルスクリーンを切り替え


# Editor view binding desc (shared by editor/view/mod.rs, code/editor/view/actions.rs, notebooks/editor/view.rs)
keybinding-desc-editor-copy = コピー
keybinding-desc-editor-cut = カット
keybinding-desc-editor-paste = 貼り付け
keybinding-desc-editor-undo = 元に戻す
keybinding-desc-editor-redo = やり直す
keybinding-desc-editor-select-left-by-word = 1 単語左を選択
keybinding-desc-editor-select-right-by-word = 1 単語右を選択
keybinding-desc-editor-select-left = 1 文字左を選択
keybinding-desc-editor-select-right = 1 文字右を選択
keybinding-desc-editor-select-up = 上を選択
keybinding-desc-editor-select-down = 下を選択
keybinding-desc-editor-select-all = すべて選択
keybinding-desc-editor-select-to-line-start = 行頭まで選択
keybinding-desc-editor-select-to-line-end = 行末まで選択
keybinding-desc-editor-select-to-line-start-cap = 行頭まで選択
keybinding-desc-editor-select-to-line-end-cap = 行末まで選択
keybinding-desc-editor-clear-and-copy-lines = 選択行をコピーしてクリア
keybinding-desc-editor-add-next-occurrence = 次の出現箇所を選択に追加
keybinding-desc-editor-up = カーソルを上へ
keybinding-desc-editor-down = カーソルを下へ
keybinding-desc-editor-left = カーソルを左へ
keybinding-desc-editor-right = カーソルを右へ
keybinding-desc-editor-move-to-line-start = 行頭へ移動
keybinding-desc-editor-move-to-line-end = 行末へ移動
keybinding-desc-editor-move-to-line-start-short = 行頭へ移動
keybinding-desc-editor-move-to-line-end-short = 行末へ移動
keybinding-desc-editor-home = Home
keybinding-desc-editor-end = End
keybinding-desc-editor-cmd-down = カーソルを最下部へ
keybinding-desc-editor-cmd-up = カーソルを最上部へ
keybinding-desc-editor-move-to-and-select-buffer-start = 最上部まで選択して移動
keybinding-desc-editor-move-to-and-select-buffer-end = 最下部まで選択して移動
keybinding-desc-editor-move-forward-one-word = 1 単語前進
keybinding-desc-editor-move-backward-one-word = 1 単語後退
keybinding-desc-editor-move-forward-one-word-cap = 1 単語前進
keybinding-desc-editor-move-backward-one-word-cap = 1 単語後退
keybinding-desc-editor-move-to-paragraph-start = 段落の先頭へ移動
keybinding-desc-editor-move-to-paragraph-end = 段落の末尾へ移動
keybinding-desc-editor-move-to-paragraph-start-short = 段落の先頭へ移動
keybinding-desc-editor-move-to-paragraph-end-short = 段落の末尾へ移動
keybinding-desc-editor-move-to-buffer-start = バッファの先頭へ移動
keybinding-desc-editor-move-to-buffer-end = バッファの末尾へ移動
keybinding-desc-editor-cursor-at-buffer-start = カーソルをバッファ先頭に
keybinding-desc-editor-cursor-at-buffer-end = カーソルをバッファ末尾に
keybinding-desc-editor-backspace = 前の文字を削除
keybinding-desc-editor-cut-word-left = 左の単語をカット
keybinding-desc-editor-cut-word-right = 右の単語をカット
keybinding-desc-editor-delete-word-left = 左の単語を削除
keybinding-desc-editor-delete-word-right = 右の単語を削除
keybinding-desc-editor-cut-all-left = 左側すべてをカット
keybinding-desc-editor-cut-all-right = 右側すべてをカット
keybinding-desc-editor-delete-all-left = 左側すべてを削除
keybinding-desc-editor-delete-all-right = 右側すべてを削除
keybinding-desc-editor-delete = 削除
keybinding-desc-editor-clear-lines = 選択行をクリア
keybinding-desc-editor-insert-newline = 改行を挿入
keybinding-desc-editor-fold = 折りたたむ
keybinding-desc-editor-unfold = 展開する
keybinding-desc-editor-fold-selected-ranges = 選択範囲を折りたたむ
keybinding-desc-editor-insert-last-word-prev-cmd = 前のコマンドの最後の単語を挿入
keybinding-desc-editor-move-backward-one-subword = 1 サブワード後退
keybinding-desc-editor-move-forward-one-subword = 1 サブワード前進
keybinding-desc-editor-select-left-by-subword = 1 サブワード左を選択
keybinding-desc-editor-select-right-by-subword = 1 サブワード右を選択
keybinding-desc-editor-accept-autosuggestion = オートサジェストを承認
keybinding-desc-editor-inspect-command = コマンドを検査
keybinding-desc-editor-clear-buffer = コマンドエディタをクリア
keybinding-desc-editor-add-cursor-above = 上にカーソルを追加
keybinding-desc-editor-add-cursor-below = 下にカーソルを追加
keybinding-desc-editor-insert-nonexpanding-space = 非展開スペースを挿入
keybinding-desc-editor-toggle-comment = コメントを切り替え
keybinding-desc-editor-go-to-line = 行へ移動
keybinding-desc-editor-find-in-code-editor = コードエディタ内を検索

# Code editor (Code) binding desc
keybinding-desc-code-save-as = 名前を付けてファイルを保存
keybinding-desc-code-close-all-tabs = すべてのタブを閉じる
keybinding-desc-code-close-saved-tabs = 保存済みタブを閉じる

# Welcome view binding desc
keybinding-desc-welcome-terminal-session = ターミナルセッション
keybinding-desc-welcome-add-repository = リポジトリを追加


# Code review binding desc
keybinding-desc-code-review-save-all = コードレビューの未保存ファイルをすべて保存
keybinding-desc-code-review-show-find = コードレビューに検索バーを表示

# Project buttons binding desc
keybinding-desc-project-buttons-open-repository = リポジトリを開く
keybinding-desc-project-buttons-create-new-project = 新規プロジェクトを作成

# Find view binding desc
keybinding-desc-find-next-occurrence = 検索クエリの次の出現箇所を検索
keybinding-desc-find-prev-occurrence = 検索クエリの前の出現箇所を検索

# Notebook file / notebook binding desc
keybinding-desc-notebook-focus-terminal-input-from-file = ファイルからターミナル入力にフォーカス
keybinding-desc-notebook-reload-file = ファイルを再読み込み
keybinding-desc-notebook-focus-terminal-input = ノートブックからターミナル入力にフォーカス

# Notebook editor binding desc (extra to shared editor keys)
keybinding-desc-nbeditor-deselect-command = シェルコマンドの選択を解除
keybinding-desc-nbeditor-select-command = カーソル位置のシェルコマンドを選択
keybinding-desc-nbeditor-select-previous-command = 前のコマンドを選択
keybinding-desc-nbeditor-select-next-command = 次のコマンドを選択
keybinding-desc-nbeditor-run-commands = 選択コマンドを実行
keybinding-desc-nbeditor-toggle-debug = リッチテキストデバッグモードを切り替え
keybinding-desc-nbeditor-debug-copy-buffer = リッチテキストバッファをコピー
keybinding-desc-nbeditor-debug-copy-selection = リッチテキスト選択をコピー
keybinding-desc-nbeditor-log-state = エディタ状態をログ出力
keybinding-desc-nbeditor-edit-link = リンクを作成または編集
keybinding-desc-nbeditor-inline-code = インラインコードスタイルを切り替え
keybinding-desc-nbeditor-strikethrough = 取り消し線スタイルを切り替え
keybinding-desc-nbeditor-underline = 下線スタイルを切り替え
keybinding-desc-nbeditor-find = ノートブック内を検索
keybinding-desc-nbeditor-next-find-match = 次のマッチにフォーカス
keybinding-desc-nbeditor-previous-find-match = 前のマッチにフォーカス
keybinding-desc-nbeditor-toggle-regex-find = 正規表現検索を切り替え
keybinding-desc-nbeditor-toggle-case-sensitive-find = 大文字小文字を区別する検索を切り替え

keybinding-desc-undo-close-reopen-session = 閉じたセッションを再オープン
keybinding-desc-right-panel-toggle-maximize-code-review = コードレビューパネルの最大化を切り替え

# Workspace sync inputs binding desc
keybinding-desc-workspace-disable-sync-inputs = すべてのペインの同期を停止
keybinding-desc-workspace-toggle-sync-inputs-tab = 現在のタブの全ペイン同期を切り替え
keybinding-desc-workspace-toggle-sync-inputs-all-tabs = すべてのタブの全ペイン同期を切り替え

# Workspace a11y / debug binding desc
keybinding-desc-workspace-a11y-concise = [a11y] アクセシビリティ通知を簡潔に設定
keybinding-desc-workspace-a11y-verbose = [a11y] アクセシビリティ通知を詳細に設定
keybinding-desc-workspace-copy-access-token = アクセストークンをクリップボードにコピー



# Terminal extras binding desc
keybinding-desc-terminal-show-history = 履歴を表示

# Notebook editor extra
keybinding-desc-nbeditor-select-to-paragraph-start = 段落の先頭まで選択
keybinding-desc-nbeditor-select-to-paragraph-end = 段落の末尾まで選択

# Misc binding desc(收尾批次:常量/LazyLock/动态描述去硬编码)
keybinding-desc-save-file = ファイルを保存
keybinding-desc-slash-command = スラッシュコマンド: { $name }

# --- Terminal zero-state block (welcome chips) ---
terminal-zero-state-title = 新規ターミナルセッション
terminal-zero-state-cycle-history = 過去のコマンドと会話を巡回
terminal-zero-state-open-code-review = コードレビューを開く
terminal-zero-state-autodetect-prompts = ターミナルセッションでエージェントプロンプトを自動検出
terminal-zero-state-dismiss = 今後表示しない


agent-zero-state-title-cloud = 新規 Oz ローカルエージェント会話

# --- ANCHOR-SUB-TOGGLE-PAIR (settings-toggle-pair) ---
toggle-setting-enable = { $suffix }を有効化
toggle-setting-disable = { $suffix }を無効化

toggle-suffix-compact-mode = コンパクトモード
toggle-suffix-themes-sync-os = テーマ: OS と同期
toggle-suffix-cursor-blink = カーソル点滅
toggle-suffix-jump-bottom-block = ブロック末尾ジャンプボタン
toggle-suffix-block-dividers = ブロック区切り線
toggle-suffix-dim-inactive-panes = 非アクティブペインを暗くする
toggle-suffix-tab-indicators = タブインジケーター
toggle-suffix-focus-follows-mouse = マウス追従フォーカス
toggle-suffix-zen-mode = 禅モード
toggle-suffix-vertical-tabs = 縦タブレイアウト
toggle-suffix-ligature-rendering = リガチャ描画
toggle-suffix-copy-on-select = ターミナル内での選択時コピー
toggle-suffix-linux-selection-clipboard = Linux 選択クリップボード
toggle-suffix-autocomplete-symbols = クォート・括弧・ブラケットの自動補完
toggle-suffix-restore-session = 起動時にウィンドウ・タブ・ペインを復元
toggle-suffix-left-option-meta = 左 Option キーを Meta として扱う
toggle-suffix-left-alt-meta = 左 Alt キーを Meta として扱う
toggle-suffix-right-option-meta = 右 Option キーを Meta として扱う
toggle-suffix-right-alt-meta = 右 Alt キーを Meta として扱う
toggle-suffix-scroll-reporting = スクロールレポート
toggle-suffix-completions-while-typing = 入力中の補完
toggle-suffix-command-corrections = コマンド訂正
toggle-suffix-error-underlining = エラー下線
toggle-suffix-syntax-highlighting = シンタックスハイライト
toggle-suffix-audible-bell = ターミナル音響ベル
toggle-suffix-autosuggestions = オートサジェスト
toggle-suffix-autosuggestion-keybinding-hint = オートサジェストキーバインドヒント
toggle-suffix-ssh-wrapper = STerm SSH ラッパー
toggle-suffix-ssh-auto-discovery = SSH ホストの自動検出
toggle-suffix-link-tooltip = リンククリック時のツールチップ表示
toggle-suffix-quit-warning = 終了警告モーダル
toggle-suffix-alias-expansion = エイリアス展開
toggle-suffix-middle-click-paste = 中クリックペースト
toggle-suffix-code-as-default-editor = code を既定エディタにする
toggle-suffix-input-hint-text = 入力ヒントテキスト
toggle-suffix-focus-reporting = フォーカスレポート
toggle-suffix-smart-select = スマート選択
toggle-suffix-input-message-line = ターミナル入力メッセージ行
toggle-suffix-slash-commands-terminal = ターミナルモードでのスラッシュコマンド
toggle-suffix-integrated-gpu = 統合 GPU 描画 (低消費電力)
toggle-suffix-wayland = ウィンドウ管理に Wayland を使用
toggle-suffix-settings-sync = 設定同期
toggle-suffix-recording-mode = 記録モード
toggle-suffix-inband-generators = 新規セッションでのインバンドジェネレーター
toggle-suffix-debug-network = ネットワーク状態デバッグ
toggle-suffix-memory-stats = メモリ統計

# Set agent thinking display
agent-thinking-display-show-collapse = エージェント思考表示を設定: 表示して折りたたむ
agent-thinking-display-always-show = エージェント思考表示を設定: 常に表示
agent-thinking-display-never-show = エージェント思考表示を設定: 表示しない

# --- ANCHOR-SUB-EXTERNAL-EDITOR (settings-external-editor) ---
settings-external-editor-choose-default = ファイルリンクを開くエディタを選択
settings-external-editor-choose-code-panels = コードレビューパネル・プロジェクトエクスプローラー・グローバル検索からファイルを開くエディタを選択
settings-external-editor-choose-layout = STerm でファイルを開くレイアウトを選択
settings-external-editor-tabbed-header = ファイルを単一エディタペインにグループ化
settings-external-editor-tabbed-desc = この設定がオンの場合、同じタブで開いたファイルは自動的に単一エディタペインにグループ化されます。
settings-external-editor-font-ligatures = フォントの合字と筆記体字形
settings-external-editor-font-ligatures-desc = 等幅テキストでフォントの合字と代替字形を使います(VS Code の editor.fontLigatures 相当)。以降に配置された文字に適用されます。
settings-external-editor-color-by-name = 名前ごとに色分け
settings-external-editor-color-by-name-desc = オンにすると変数名ごとに色が付き、引数と属性は斜体になります。オフでは通常の VS Code テーマの色になり、コメントのみ斜体です。
settings-external-editor-prefer-markdown = Markdown ファイルを既定で STerm の Markdown ビューアで開く
settings-external-editor-layout-split-pane = ペイン分割
settings-external-editor-layout-new-tab = 新規タブ
settings-external-editor-default-app = 既定アプリ

# =============================================================================
# =============================================================================
# SECTION: context-menu (Owner: agent-context-menu)
# 鼠标右键弹出菜单。surface 前缀:menu-{block,input,ai-block,tab,pane,filetree,codeeditor}-*
# =============================================================================

# --- block 右键菜单(terminal/view.rs) ---
menu-block-copy = コピー
menu-block-copy-url = URL をコピー
menu-block-copy-path = パスをコピー
menu-block-show-in-finder = Finder で表示
menu-block-show-containing-folder = 含まれるフォルダを表示
menu-block-open-in-warp = STerm で開く
menu-block-open-in-editor = エディタで開く
menu-block-insert-into-input = 入力欄に挿入
menu-block-copy-command = コマンドをコピー
menu-block-copy-commands = コマンドをコピー
menu-block-find-within-block = ブロック内を検索
menu-block-find-within-blocks = ブロック内を検索
menu-block-scroll-to-top-of-block = ブロックの先頭へスクロール
menu-block-scroll-to-top-of-blocks = ブロックの先頭へスクロール
menu-block-scroll-to-bottom-of-block = ブロックの末尾へスクロール
menu-block-scroll-to-bottom-of-blocks = ブロックの末尾へスクロール
menu-block-copy-output = 出力をコピー
menu-block-copy-filtered-output = フィルタ済み出力をコピー
menu-block-toggle-block-filter = ブロックフィルタを切り替え
menu-block-toggle-bookmark = ブックマークを切り替え
menu-block-copy-prompt = プロンプトをコピー
menu-block-copy-right-prompt = 右プロンプトをコピー
menu-block-copy-working-directory = 作業ディレクトリをコピー
menu-block-copy-git-branch = git ブランチをコピー
menu-block-edit-prompt = プロンプトを編集
menu-block-split-pane-right = ペインを右に分割
menu-block-split-pane-left = ペインを左に分割
menu-block-split-pane-down = ペインを下に分割
menu-block-split-pane-up = ペインを上に分割
menu-block-close-pane = ペインを閉じる

# --- input 右键菜单(terminal/view.rs) ---
menu-input-cut = 切り取り
menu-input-copy = コピー
menu-input-paste = 貼り付け
menu-input-select-all = すべて選択
menu-input-command-search = コマンド検索
menu-input-hide-hint-text = 入力ヒントを非表示
menu-input-show-hint-text = 入力ヒントを表示


menu-tab-rename = タブの名前を変更
menu-tab-reset-name = タブ名をリセット
menu-tab-move-down = タブを下へ移動
menu-tab-move-right = タブを右へ移動
menu-tab-move-up = タブを上へ移動
menu-tab-move-left = タブを左へ移動
menu-tab-close = タブを閉じる
menu-tab-close-other = 他のタブを閉じる
menu-tab-close-below = 下のタブを閉じる
menu-tab-close-right = 右のタブを閉じる
menu-tab-default-no-color = デフォルト (色なし)


# --- 文件树右键菜单(code/file_tree/view.rs) ---
menu-filetree-open-in-new-pane = 新しいペインで開く
menu-filetree-open-in-new-tab = 新しいタブで開く
menu-filetree-open-file = ファイルを開く
menu-filetree-new-file = 新規ファイル
menu-filetree-cd-to-directory = ディレクトリへ cd
menu-filetree-reveal-finder = Finder で表示
menu-filetree-reveal-explorer = エクスプローラーで表示
menu-filetree-reveal-file-manager = ファイルマネージャーで表示
menu-filetree-rename = 名前変更
menu-filetree-delete = 削除
menu-filetree-copy-path = パスをコピー
menu-filetree-copy-relative-path = 相対パスをコピー



# --- ANCHOR-SUB-SLASH-COMMANDS (agent-slash-commands) ---
# Slash command palette descriptions and argument hints
# (app/src/search/slash_command_menu/static_commands/commands.rs)
slash-cmd-agent-desc = 新しい会話を開始
slash-cmd-pr-comments-desc = GitHub PR レビューコメントを取得
slash-cmd-docker-sandbox-desc = 新しい Docker サンドボックスのターミナルセッションを作成
slash-cmd-create-new-project-desc = Oz と一緒に新しいコーディングプロジェクトを作成
slash-cmd-create-new-project-hint = <作りたいものを記述>
slash-cmd-open-skill-desc = STerm 内蔵エディタでスキルの Markdown ファイルを開く
slash-cmd-skills-desc = スキルを呼び出す
slash-cmd-add-prompt-desc = 新しいエージェントプロンプトを追加
slash-cmd-add-rule-desc = エージェントの新しいグローバルルールを追加
slash-cmd-open-file-desc = STerm のコードエディタでファイルを開く
slash-cmd-open-file-hint = <path/to/file[:line[:col]]> または "@" で検索
slash-cmd-rename-tab-desc = 現在のタブの名前を変更
slash-cmd-rename-tab-hint = <タブ名>
slash-cmd-fork-desc = 現在の会話を新しいペインまたはタブにフォーク
slash-cmd-fork-hint = <フォーク後の会話に送る任意のプロンプト>
slash-cmd-open-code-review-desc = コードレビューを開く
slash-cmd-init-desc = AGENTS.md ファイルを生成または更新
slash-cmd-open-project-rules-desc = プロジェクトルールファイル (AGENTS.md) を開く
slash-cmd-open-settings-file-desc = 設定ファイル (TOML) を開く
slash-cmd-open-repo-desc = 別のインデックス済みリポジトリに切り替え
slash-cmd-open-rules-desc = グローバルおよびプロジェクトのルールをすべて表示
slash-cmd-new-desc = 新しい会話を開始 (/agent のエイリアス)
slash-cmd-model-desc = ベースエージェントモデルを切り替え
slash-cmd-profile-desc = アクティブな実行プロファイルを切り替え
slash-cmd-plan-desc = エージェントに調査させてタスクの計画を作成
slash-cmd-plan-hint = <タスクを記述>
slash-cmd-compact-desc = 会話履歴を要約してコンテキストを解放
slash-cmd-compact-hint = <任意のカスタム要約指示>
slash-cmd-compact-and-desc = 会話を圧縮した後に追加プロンプトを送信
slash-cmd-compact-and-hint = <圧縮後に送信するプロンプト>
slash-cmd-queue-desc = エージェントの応答完了後に送信するプロンプトをキュー
slash-cmd-queue-hint = <エージェント完了時に送信するプロンプト>
slash-cmd-fork-and-compact-desc = 現在の会話をフォークしフォーク先で圧縮
slash-cmd-fork-and-compact-hint = <圧縮後に送信する任意のプロンプト>
slash-cmd-fork-from-desc = 特定のクエリから会話をフォーク
slash-cmd-conversations-desc = 会話履歴を開く
slash-cmd-prompts-desc = 保存済みプロンプトを検索
slash-cmd-rewind-desc = 会話の前の時点まで巻き戻し
slash-cmd-export-to-clipboard-desc = 現在の会話を Markdown 形式でクリップボードにエクスポート
slash-cmd-export-to-file-desc = 現在の会話を Markdown ファイルにエクスポート
slash-cmd-export-to-file-hint = <任意のファイル名>

# --- ANCHOR-SUB-PROMPT-TIPS ---
# Prompt editor modal (app/src/prompt/editor_modal.rs)
prompt-editor-title = プロンプトを編集
prompt-editor-warp-prompt-section = STerm ターミナルプロンプト
prompt-editor-shell-prompt-section = シェルプロンプト (PS1)
prompt-editor-restore-default = デフォルトに戻す
prompt-editor-same-line-prompt = 同一行プロンプト
prompt-editor-separator = 区切り文字
prompt-editor-cancel = キャンセル
prompt-editor-save-changes = 変更を保存



# --- ANCHOR-SUB-SEARCH-PALETTES ---
# Search palettes (app/src/search/command_palette/view.rs, app/src/search/welcome_palette/view.rs)
command-palette-search-placeholder = コマンドを検索
command-palette-no-results = 該当する結果がありません
command-palette-zero-state-recent = 最近
command-palette-zero-state-suggested = 候補
welcome-palette-search-placeholder = コーディング、ビルド、または何でも検索…
welcome-palette-no-results = 該当する結果がありません
search-filter-placeholder-history = 履歴を検索
search-filter-placeholder-natural-language = 例: ファイル内の文字列を置換
search-filter-placeholder-actions = アクションを検索
search-filter-placeholder-sessions = セッションを検索
search-filter-placeholder-files = ファイルを検索
search-filter-placeholder-commands = コマンドを検索
search-filter-placeholder-blocks = ブロックを検索
search-filter-display-history = 履歴
search-filter-display-natural-language = AI コマンド候補
search-filter-display-actions = アクション
search-filter-display-sessions = セッション
search-filter-display-files = ファイル
search-filter-display-commands = コマンド
search-filter-display-blocks = ブロック
search-results-menu-no-results = 該当する結果がありません




workspace-left-panel-project-explorer = プロジェクトエクスプローラ
workspace-left-panel-global-search = グローバル検索
workspace-left-panel-close-panel = パネルを閉じる
workspace-tabs-panel-tooltip = タブパネル
workspace-tools-panel-tooltip = ツールパネル
workspace-code-review-panel-tooltip = コードレビューパネル
workspace-notifications-tooltip = 通知
workspace-new-tab-tooltip = 新しいタブ
workspace-tab-configs-tooltip = タブ設定
workspace-offline-tooltip = オフラインでは一部機能が利用できません
workspace-right-panel-open-repository = リポジトリを開く
workspace-right-panel-open-repository-tooltip = リポジトリに移動してコーディング用に初期化
workspace-right-panel-close-panel = パネルを閉じる
workspace-right-panel-code-review = コードレビュー
workspace-activity-bar-open-folder = フォルダーを開く
workspace-right-panel-minimize = 最小化
workspace-right-panel-maximize = 最大化
terminal-pane-new-cloud-agent-title = 新しいエージェント
terminal-pane-new-agent-conversation-title = 新しいエージェント会話
vertical-tabs-no-tabs-open = 開いているタブはありません
vertical-tabs-untitled-tab = 無題のタブ
vertical-tabs-view-options-tooltip = 表示オプション
vertical-tabs-new-session = 新しいセッション
vertical-tabs-terminal-kind-oz = Oz
vertical-tabs-pane-kind-terminal = ターミナル
vertical-tabs-pane-kind-code = コード
vertical-tabs-pane-kind-code-diff = コード差分
vertical-tabs-pane-kind-file = ファイル
vertical-tabs-pane-kind-other = その他
vertical-tabs-setting-view-as = 表示形式
vertical-tabs-setting-panes = ペイン
vertical-tabs-setting-tabs = タブ
vertical-tabs-setting-tab-item = タブアイテム
vertical-tabs-setting-focused-session = フォーカス中のセッション
vertical-tabs-setting-summary = サマリー
vertical-tabs-setting-density = 密度
vertical-tabs-setting-pane-title-as = ペインタイトル形式
vertical-tabs-setting-command-conversation = コマンド/会話
vertical-tabs-setting-working-directory = 作業ディレクトリ
vertical-tabs-setting-branch = ブランチ
vertical-tabs-setting-additional-metadata = 追加メタデータ
vertical-tabs-setting-show = 表示
vertical-tabs-setting-pr-link-requires-gh = GitHub CLI のインストールと認証が必要です
vertical-tabs-setting-pr-link = PR リンク
vertical-tabs-setting-diff-stats = 差分統計
vertical-tabs-setting-show-details-on-hover = ホバー時に詳細を表示
workspace-right-panel-unknown = 不明
global-search-placeholder = ファイル内を検索
global-search-toggle-case-sensitivity = 大文字小文字を区別を切替
global-search-toggle-regex = 正規表現を切替
global-search-label = 検索
global-search-no-results-gitignore = 結果が見つかりませんでした。gitignore ファイルを確認してください。
global-search-result-count-one = { $files } { $files ->
        [one] 件のファイル
       *[other] 件のファイル
    }内に 1 件
global-search-result-count-many = { $files } { $files ->
        [one] 件のファイル
       *[other] 件のファイル
    }内に { $n } 件
global-search-subset-warning = 結果はすべての一致のうちの一部のみを含んでいます。検索条件をより具体的にして絞り込んでください。
global-search-title = グローバル検索
global-search-description = 現在のディレクトリ全体のファイル内を検索します。
global-search-unavailable-title = グローバル検索を利用できません
global-search-unavailable-description = グローバル検索にはローカルワークスペースへのアクセスが必要です。新しいセッションを開くか、アクティブなセッションに移動してください。
global-search-remote-description = グローバル検索にはローカルワークスペースへのアクセスが必要で、リモートセッションでは未対応です
global-search-unsupported-session-description = グローバル検索は現在 Git Bash や WSL では動作しません。
global-search-failed = グローバル検索に失敗しました。

# Wasm NUX dialog (app/src/wasm_nux_dialog.rs)
wasm-nux-open-desktop-title = STerm デスクトップで開きますか?
wasm-nux-open-desktop-detail = 今後のリンクは自動的にデスクトップで開きます。
wasm-nux-open-desktop-confirm = STerm で開く
wasm-nux-download-title = STerm デスクトップをダウンロードしますか?
wasm-nux-download-description = STerm は AI と開発チームのナレッジを内蔵したインテリジェントなターミナルです。
wasm-nux-learn-more = 詳しく見る
wasm-nux-download-confirm = ダウンロード
wasm-nux-object-kind-drive-objects = Drive オブジェクト
wasm-nux-object-kind-warp-links = STerm リンク
wasm-nux-always-open-on-web-title = { $object_kind } を常に Web で開きますか?
wasm-nux-always-open-on-web-detail = この設定は設定画面でいつでも変更できます。
wasm-nux-yes = はい



# CLI agent plugin instructions
cli-agent-plugin-run-on-remote = これらのコマンドは必ずリモートマシン上で実行してください。
cli-agent-plugin-codex-install-title = Codex の STerm 通知を有効化
cli-agent-plugin-codex-install-subtitle = Codex を最新版に更新し、フォーカス時通知を有効にすることで STerm が作業中に通知を表示できるようにします。
cli-agent-plugin-codex-update-step = Codex を最新版に更新します。
cli-agent-plugin-codex-notification-step = Codex の設定で通知条件を "always" に設定します。~/.codex/config.toml を開くか作成して以下を追加してください:
cli-agent-plugin-codex-restart-note = 変更を反映するため Codex を再起動します。
cli-agent-plugin-deepseek-install-title = DeepSeek の STerm 通知を有効化
cli-agent-plugin-deepseek-install-subtitle = DeepSeek 設定ファイル (~/.deepseek/config.toml) に以下を追加してターン完了通知を有効にします。
cli-agent-plugin-deepseek-notification-step = ~/.deepseek/config.toml で通知条件を "always" に設定します:
cli-agent-plugin-deepseek-restart-note = 変更を反映するため DeepSeek を再起動します。
cli-agent-plugin-claude-install-title = Claude Code 用 Warp プラグインをインストール
cli-agent-plugin-claude-install-subtitle = まずマシンに jq がインストールされていることを確認し、続けて以下のコマンドを実行してください。
cli-agent-plugin-claude-add-marketplace-step = Warp プラグインのマーケットプレイスリポジトリを追加
cli-agent-plugin-install-warp-plugin-step = Warp プラグインをインストール
cli-agent-plugin-claude-restart-note = プラグインを有効化するため Claude Code を再起動します。
cli-agent-plugin-claude-known-issues-note = Claude Code のプラグインシステムには既知の問題があります。手順 1 後にプラグインが見つからない場合は、~/.claude/settings.json に "extraKnownMarketplaces" エントリを手動で追加してみてください。
cli-agent-plugin-claude-update-title = Claude Code 用 Warp プラグインを更新
cli-agent-plugin-run-following-commands = 以下のコマンドを実行してください。
cli-agent-plugin-remove-existing-marketplace-step = 既存のマーケットプレイスを削除 (存在する場合)
cli-agent-plugin-readd-marketplace-step = マーケットプレイスを再追加
cli-agent-plugin-install-latest-version-step = 最新版のプラグインをインストール
cli-agent-plugin-claude-restart-update-note = 更新を有効化するため Claude Code を再起動します。
cli-agent-plugin-gemini-install-title = Gemini CLI 用 Warp プラグインをインストール
cli-agent-plugin-gemini-run-command-restart = 以下のコマンドを実行し、Gemini CLI を再起動してください。
cli-agent-plugin-install-warp-extension-step = Warp 拡張機能をインストール
cli-agent-plugin-gemini-restart-note = プラグインを有効化するため Gemini CLI を再起動します。
cli-agent-plugin-gemini-update-title = Gemini CLI 用 Warp プラグインを更新
cli-agent-plugin-update-warp-extension-step = Warp 拡張機能を更新
cli-agent-plugin-gemini-restart-update-note = 更新を有効化するため Gemini CLI を再起動します。
cli-agent-plugin-opencode-install-title = OpenCode 用 Warp プラグインをインストール
cli-agent-plugin-opencode-install-subtitle = OpenCode の設定に Warp プラグインを追加し、OpenCode を再起動してください。
cli-agent-plugin-opencode-open-config-step = opencode.json を開くか作成します。プロジェクトルートまたはグローバル設定パスに配置できます:
cli-agent-plugin-opencode-add-plugin-step = トップレベル JSON オブジェクトの "plugin" 配列に "@warp-dot-dev/opencode-warp" を追加します:
cli-agent-plugin-opencode-restart-note = プラグインを有効化するため OpenCode を再起動します。
cli-agent-plugin-opencode-update-title = OpenCode 用 Warp プラグインを更新
cli-agent-plugin-opencode-update-subtitle = opencode.json でプラグインを最新バージョンにピン留めします。OpenCode はバージョン指定ごとにプラグインをキャッシュするため、ピンを変更すると再起動時に再取得されます。
cli-agent-plugin-opencode-replace-plugin-step = "plugin" 配列の既存の "@warp-dot-dev/opencode-warp" エントリを明示的なバージョン指定に置き換えます:
cli-agent-plugin-opencode-restart-update-note = 更新されたプラグインを読み込むため OpenCode を再起動します。

terminal-bootstrapping-checking = 確認中...
terminal-bootstrapping-installing-progress = インストール中... ({ $p }%)
terminal-bootstrapping-installing = インストール中...
terminal-bootstrapping-updating = 更新中...
terminal-bootstrapping-initializing = 初期化中...
terminal-bootstrapping-installing-warp-ssh-extension-progress = STerm SSH 拡張をインストール中... ({ $p }%)
terminal-bootstrapping-installing-warp-ssh-extension = STerm SSH 拡張をインストール中...
terminal-bootstrapping-updating-warp-ssh-extension = STerm SSH 拡張を更新中...
terminal-bootstrapping-starting-shell-name = { $shell } を起動中...
agent-tip-create-environment = `/create-environment` でリポジトリをエージェント実行用のリモート Docker 環境に変換できます。
notebook-link-new-session = 新しいセッション
notebook-link-new-session-tooltip = このディレクトリで新しいターミナルセッションを開く
notebook-link-open-terminal-session = ターミナルセッションで開く
notebook-link-open-in-editor = エディタで開く
notebook-link-edit-markdown-file = Markdown ファイルを編集
command-palette-navigation-running = 実行中...
command-palette-navigation-completed-over-hour = 1 時間以上前に完了
command-palette-navigation-completed-minute-ago = { $mins } 分前に完了
command-palette-navigation-completed-minutes-ago = { $mins } 分前に完了
command-palette-navigation-no-timestamp = タイムスタンプが見つかりません
command-palette-navigation-completed = 完了
command-palette-navigation-empty-session = 空のセッション
common-current = 現在
requested-script-expand-to-show = 展開してスクリプトを表示
common-hide = 非表示
# =============================================================================
# SECTION: remaining-ui-surfaces (Owner: codex-i18n-remaining-ui-surfaces)
# Files: onboarding slides, auth modal, voice, launch configs, notebook file state,
#        resource center, theme picker, terminal banners, AI footer/tool output
# =============================================================================

onboarding-agent-upgrade-title = アップグレードでプレミアムモデルにアクセス。
onboarding-agent-upgrade-subtitle = 最先端モデルには有料プランが必要です。
onboarding-agent-paste-token-link = ここをクリック
onboarding-agent-open-page-manually = {" "}し、手動でページを開いてください。{" "}
onboarding-agent-paste-token-suffix = {" "}してブラウザからトークンを貼り付けます。
onboarding-agent-plan-activated = プランを有効化しました。すべてのプレミアムモデルが利用可能です。
onboarding-free-user-title = はじめましょう。
onboarding-free-user-agent-title = STerm 内蔵エージェントによるエージェント駆動開発
onboarding-free-user-agent-description = STerm 内蔵エージェント Oz でローカルに反復・計画・構築。
onboarding-free-user-terminal-title = サードパーティエージェント対応のクラシックターミナル
onboarding-free-user-terminal-description = サードパーティエージェント (Claude Code、Codex、Gemini CLI) と従来型ターミナルワークフローに対応するモダンターミナル。
onboarding-free-user-subscribe-title = サブスクライブして STerm のエージェント駆動開発を利用しましょう。
onboarding-free-user-subscribe-item-credits = 月 1,500 クレジット
onboarding-free-user-subscribe-item-models = OpenAI、Anthropic、Google のフロンティアモデルへのアクセス
onboarding-free-user-subscribe-item-reload = Reload クレジットおよびボリューム割引へのアクセス
onboarding-free-user-subscribe-item-cloud-agents = 拡張エージェントアクセス
onboarding-free-user-subscribe-item-indexing = 最大規模のコードベースインデックス上限
onboarding-free-user-subscribe-item-drive = 無制限の Drive オブジェクトとコラボレーション
onboarding-free-user-subscribe-item-support = プライベートメールサポート
onboarding-free-user-subscribe-item-cloud-storage = ローカル会話保存

auth-browser-not-launched-prefix = ブラウザが起動していない場合、{" "}
auth-copy-url = URL をコピー


theme-creator-theme-name = テーマ名
theme-creator-background-color = 背景色
theme-creator-image-subheader = 画像 (.png、.jpg) から抽出した色を基にテーマを自動生成します。
theme-creator-select-image = 画像を選択
theme-creator-selecting-image = 画像を選択中…
theme-creator-select-new-image = 新しい画像を選択
theme-creator-create-theme = テーマを作成
theme-creator-process-image-failed = 選択した画像の処理に失敗しました。別の画像でもう一度お試しください。
theme-chooser-current-description = 現在のテーマを変更します。
theme-chooser-light-description = システムがライトモードのときのテーマを選びます。
theme-chooser-dark-description = システムがダークモードのときのテーマを選びます。
theme-chooser-no-matching-themes = 一致するテーマがありません！
resource-center-keyboard-shortcuts = キーボードショートカット
resource-center-keybindings-essentials = 基本
resource-center-keybindings-blocks = ブロック
resource-center-keybindings-input-editor = 入力エディタ
resource-center-keybindings-terminal = ターミナル
resource-center-keybindings-fundamentals = 基礎

notebook-file-could-not-read = { $name } を読み込めませんでした
notebook-file-loading = { $name } を読み込み中…
notebook-file-missing-source = ソースファイルがありません

terminal-banner-p10k-supported = Powerlevel10k が STerm に対応しました！{"  "}
terminal-banner-p10k-older-version-prefix = 古い (非対応の) バージョンを実行しているようです。次の手順に従ってください:{" "}
terminal-banner-these-instructions = この手順
terminal-banner-update-latest-suffix = {" "}に従って最新版に更新してください。
terminal-banner-pure-unsupported = Pure はまだ STerm で対応していません。代替として対応プロンプトの利用をご検討ください。{"  "}
terminal-loading-session = セッションを読み込み中…


code-review-discard-uncommitted-changes-title = 未コミットの変更を破棄しますか？
code-review-discard-file-uncommitted-changes-title = ファイルへのすべての未コミット変更を破棄しますか？
code-review-discard-all-changes-title = すべての変更を破棄しますか？
code-review-discard-file-changes-title = ファイルへのすべての変更を破棄しますか？
code-review-discard-uncommitted-changes-description = コミットされていないローカル変更をすべて破棄しようとしています。
code-review-discard-file-uncommitted-changes-description = このファイルを最終コミット版に戻し、ローカル編集を破棄します。
code-review-discard-all-changes-description = コミット済み・未コミットを問わずすべての変更を破棄しようとしています。
code-review-discard-file-main-branch-description = このファイルを main ブランチ版に戻し、コミット済み・未コミットの編集をすべて破棄します。
code-review-discard-file-branch-description = このファイルを { $branch } ブランチ版にリセットし、コミット済み・未コミットの編集をすべて破棄します。
code-review-stash-changes = 変更を stash
code-review-no-changes-to-commit = コミットする変更はありません
code-review-no-git-actions-available = 利用可能な git アクションはありません
settings-import-reset-to-warp-defaults = STerm の既定にリセット
settings-import-type-theme = テーマ
settings-import-type-theme-with-comma = テーマ、
settings-import-type-option-as-meta = Option を Meta として扱う
settings-import-type-mouse-scroll-reporting = マウス/スクロール報告
settings-import-type-font = フォント
settings-import-type-default-shell = 既定のシェル
settings-import-type-working-directory = 作業ディレクトリ
settings-import-type-global-hotkey = グローバルホットキー
settings-import-type-window-dimensions = ウィンドウサイズ
settings-import-type-copy-on-select = 選択時にコピー
settings-import-type-window-opacity = ウィンドウの不透明度
settings-import-type-cursor-blinking = カーソル点滅
settings-import-one-other-setting = その他 1 件の設定
settings-import-other-settings = その他 { $count } 件の設定

# =============================================================================
# SECTION: remaining-ui-surfaces (Owner: agent-i18n-remaining)
# Files: app/src/workspace, app/src/terminal, app/src/code, app/src/notebooks,
#        app/src/ai, app/src/settings_view, app/src/workflows, app/src/view_components
# =============================================================================

common-update = 更新
common-reject = 却下
common-open-link = リンクを開く
common-open-file = ファイルを開く
common-open-folder = フォルダを開く
common-save-changes = 変更を保存
common-do-not-show-again = 今後表示しない
common-dont-show-again-with-period = 今後表示しません。
common-resource-not-found-or-access-denied = リソースが見つからないか、アクセスが拒否されました
workspace-close-session = セッションを閉じる
workspace-notification-permission-denied-toast = STerm にはデスクトップ通知を送る権限がありません。
workspace-troubleshoot-notifications-link = 通知のトラブルシューティング
workspace-update-now = 今すぐ更新
workspace-update-warp = STerm を更新
workspace-app-out-of-date-needs-update = アプリが古く、更新が必要です。
workspace-restart-app-and-update-now = アプリを再起動して今すぐ更新
workspace-sampling-process-toast = プロセスを 3 秒間サンプリング中…
workspace-version-deprecation-banner = アプリが古く、一部機能が想定どおり動作しない可能性があります。直ちに更新してください。
workspace-version-deprecation-without-permissions-banner = 直ちに更新しないと一部の STerm 機能が想定どおり動作しない可能性がありますが、STerm は更新を実行できません。
workspace-new-version-unable-to-update-banner = 新しいバージョンが利用可能ですが、STerm は更新を実行できません。
workspace-unable-to-launch-new-installed-version = STerm はインストール済みの新バージョンを起動できませんでした。
terminal-copy-error = エラーをコピー
terminal-warpify-without-tmux = TMUX なしで Warpify
terminal-continue-without-warpification = Warpification なしで続行
terminal-always-install = 常にインストール
terminal-never-install = インストールしない
terminal-ssh-report-issue-prefix = STerm の SSH 安定性向上に取り組んでいます。次の対応をご検討ください:{" "}
terminal-ssh-report-issue-link = issue を起票
terminal-ssh-report-issue-suffix = {" "}し、GitHub に投稿いただくと問題を特定しやすくなります。
terminal-ssh-why-need-tmux = なぜ tmux が必要ですか？
terminal-ssh-file-uploads-title = ファイルアップロード
terminal-ssh-close-upload-session = アップロードセッションを閉じる
terminal-ssh-view-upload-session = アップロードセッションを表示
terminal-reveal-secret = シークレットを表示
terminal-hide-secret = シークレットを非表示
terminal-copy-secret = シークレットをコピー
terminal-slow-shell-startup-banner-prefix = シェルの起動に時間がかかっているようです…{"  "}
terminal-more-info = 詳細情報
terminal-show-initialization-block = 初期化ブロックを表示
terminal-shell-process-exited = シェルプロセスが終了しました
terminal-shell-process-could-not-start = シェルプロセスを開始できませんでした！
terminal-shell-process-exited-prematurely = シェルプロセスが途中で終了しました！
terminal-shell-premature-subtext = { $shell_detail } の起動と Warpify 中に何らかの問題が発生し、プロセスが終了しました。Warpify スクリプトの出力をここに表示します。原因の特定に役立つ可能性があります。
terminal-file-issue = issue を起票
notifications-banner-troubleshoot = トラブルシューティング
notifications-banner-dismissed-title = このバナーは今後表示しませんが、設定からいつでも通知を有効化できます。
notifications-banner-disabled-title = 通知はオフになっていますが、設定からいつでも有効化できます。
notifications-banner-enable = 有効化
notifications-banner-permissions-accepted-title = 成功！デスクトップ通知を受け取る準備が整いました。
notifications-banner-permissions-denied-title = STerm は通知送信の権限を拒否されました。
notifications-banner-permissions-error-title = 権限のリクエスト中に問題が発生しました。
notifications-banner-allow-permissions-title = 通知のセットアップを完了するため、権限リクエストの「許可」をお忘れなく。
notifications-banner-configure-notifications = 通知を構成
notifications-banner-set-permissions = 権限を設定
agent-zero-state-cloud-agents-description = ローカルエージェントを使い、エージェントを並列実行し、自律的に動作するエージェントを構築し、このマシン上で状況を確認できます。{" "}
ai-execution-profile-always-ask = 常に確認
code-hunk-label = ハンク:
code-discard-this-version = このバージョンを破棄
code-overwrite = 上書き
code-review-open-pr = PR を開く
code-review-pr-created-toast = PR を作成しました。
code-review-tooltip-view-changes = 変更を表示
code-review-diffs-local-workspaces-only = 差分はローカルワークスペースでのみ動作します。
code-review-diffs-git-repositories-only = 差分は git リポジトリでのみ動作します。
code-review-diffs-wsl-unsupported = 差分は現在 WSL では動作しません。
code-review-type-commit-message-placeholder = コミットメッセージを入力
code-review-commit-message-label = コミットメッセージ
code-failed-to-load-file-toast = ファイルの読み込みに失敗しました。
code-failed-to-save-file-toast = ファイルの保存に失敗しました。
code-file-saved-toast = ファイルを保存しました。
notebook-apply-link = リンクを適用
notebook-link-copied-toast = リンクをコピーしました
tooltip-secrets-not-sent-to-warp-server = *シークレットは STerm のサーバーに送信されません。
quit-warning-dont-save = 保存しない
quit-warning-show-running-processes = 実行中のプロセスを表示
status-bar-files-changed = { $count } 件の変更
source-control-commit = コミット
source-control-message-placeholder = メッセージ (ステージ済みの変更をコミット)
source-control-staged-changes = ステージされている変更
source-control-changes = 変更
source-control-graph = グラフ
source-control-no-repository = 現在のフォルダーは git リポジトリではありません。
source-control-detached = HEAD (デタッチ)
workspace-activity-bar-source-control = ソース管理
source-control-title = ソース管理
source-control-timeline = タイムライン
source-control-in-branches = 含まれるブランチ
source-control-loading-branches = ブランチを読み込み中…
source-control-new-branch-placeholder = 新しいブランチ名(Enterで作成)
