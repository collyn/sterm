# Giao diện kiểu VS Code cho STerm: thiết kế

Ngày: 2026-12-14. Nhánh: `chore/lighten-sterm`. Trạng thái: người dùng yêu cầu "giống hệt UI VS Code" và cho làm (2026-12-14). Phạm vi đã mở rộng so với bản đầu: thêm status bar, breadcrumbs, kích thước theo VS Code. Icon file giữ nguyên như hiện tại.

## Mục đích

Người dùng muốn STerm trông và dùng giống VS Code, cả bố cục lẫn màu sắc. Terminal là vùng làm việc chính. Mở một file từ cây file thì file đó thành **một tab ở khung chính**, cùng thanh tab với các tab terminal. Các tab terminal phải sắp xếp hợp lý bên cạnh tab file (người dùng giao phần "hợp lý" cho mình quyết).

Lý do chung: app đã được cắt gọn (không còn AI), người dùng chỉ còn terminal, file tree, xem code và Markdown, nên muốn một giao diện quen tay và gọn.

## Mục tiêu

1. Một thanh tab duy nhất ở khung chính. Mỗi tab là terminal hoặc file.
2. Mở file từ cây file, từ link trong terminal hoặc từ code review thì ra tab file trong thanh tab đó.
3. Hành vi tab kiểu VS Code: tab xem trước, không mở trùng, chấm "chưa lưu", mở cạnh tab đang dùng.
4. Activity bar: cột icon dọc ở mép trái, luôn hiện (Explorer, Search, Code review).
5. Giống hệt VS Code về hình thức, đo bằng ảnh chụp cạnh nhau ở cùng kích thước cửa sổ: kích thước (activity bar 48 px, thanh tab 35 px, status bar 22 px, sidebar mặc định 300 px), khoảng cách, viền 1 px, cỡ chữ UI 13 px và font như mục Thiết kế 4, hiệu ứng rê chuột và chọn.
6. Status bar ở đáy cửa sổ (nền accent xanh trong Dark Modern): bên trái nhánh git và số thay đổi; bên phải dòng:cột, mã hoá, kiểu xuống dòng, ngôn ngữ của file đang xem. Với tab terminal chỉ hiện nhánh git và thư mục.
7. Breadcrumbs phía trên nội dung tab file (đường dẫn file, bấm từng đoạn để mở cây thư mục tương ứng).
8. Màu sắc giống VS Code: bộ màu "Dark Modern" (mặc định của VS Code) và "Light Modern", chọn được trong Settings. Màu cho từng bề mặt (activity bar, sidebar, thanh tab, editor, terminal) và màu cú pháp code.

## Không làm (v1)

- Đổi kiến trúc `pane_group` (giữ nguyên cây pane).
- Minimap và editor group nhiều cột kéo thả: phạm vi kỹ thuật quá lớn so với `pane_group` hiện tại. Đây là chỗ duy nhất "giống hệt" không đạt; chia đôi vẫn dùng chia pane có sẵn trong tab.
- Command palette hay phím tắt mới. Giữ phím hiện có.
- Đổi cách lưu session. Restore phải tiếp tục chạy.
- Title bar tuỳ biến và menu bar trong cửa sổ (giữ khung cửa sổ gốc của hệ điều hành).

## Hiện trạng (đã đọc code)

- Mỗi tab ở thanh trên (`app/src/tab.rs`, `TabData`) là một `PaneGroup`. Trong đó có terminal, file hoặc chia đôi cả hai.
- Cài đặt mở file có `EditorLayout::SplitPane` hoặc `NewTab` (`util/openable_file_type.rs`). Cây file mở bằng `NewTab` (`code/file_tree/view.rs:2419`). `open_file_notebook` (`workspace/view.rs`) tôn trọng `NewTabPlacement` (`AfterAllTabs` hoặc `AfterCurrentTab`).
- `CodeView` (`code/view.rs`) đã có: tab file bên trong một pane (`open_or_focus_existing`, cài đặt `PreferTabbedEditorView`), chế độ xem trước (`new_preview`, `open_in_preview_or_promote`), chỉ báo chưa lưu ở tab (`tab.rs`, `has_active_code_pane_with_unsaved_changes`).
- Panel trái (`workspace/view/left_panel.rs`) có `ToolPanelView::{ProjectExplorer, GlobalSearch}`. Nút chuyển view hiện là một hàng nút nhỏ trên đầu panel, ẩn khi chỉ có một view. Code review nằm ở panel phải (`right_panel.rs`).
- Theme (`themes/*.yaml`, `app/src/themes/default_themes.rs`) chỉ có `background`, `foreground`, `accent`, `details` (darker/lighter) và 16 màu ANSI. Màu sidebar, thanh tab suy ra từ nền, không có token riêng cho từng bề mặt.

Hệ quả: phần "file là tab" và "xem trước" phần lớn đã có logic. Việc chính là nối lại, đổi mặc định, vẽ lại thanh tab, thêm activity bar, và **mở rộng hệ theme** để có màu từng bề mặt. Không có token màu riêng thì không thể giống VS Code chính xác.

## Các cách làm đã cân nhắc

- **A. Chỉnh trên khung tab sẵn có.** Giữ tab = `PaneGroup`. Chọn.
- **B. Thêm activity bar.** Chọn, làm sau A.
- **C. Dựng lại editor group như VS Code.** Bỏ: phải viết lại `pane_group`, dễ vỡ restore, lợi ích không tương xứng.

Người dùng chọn A + B. Mình bổ sung phần màu (mục Thiết kế 4), vì người dùng yêu cầu giống cả màu.

## Thiết kế

### 1. Thanh tab thống nhất (A)

- Mặc định `EditorLayout::NewTab` cho mọi đường mở file (cây file, link terminal, code review). `SplitPane` vẫn chọn được trong Settings.
- Mỗi tab mở từ file là một `PaneGroup` chứa một `CodeView` hoặc `FilePane` (Markdown). Khi nhóm chỉ có một file, **ẩn thanh tab file bên trong `CodeView`** để chỉ còn một thanh tab ở khung chính. (Nếu người dùng bật `PreferTabbedEditorView` thì giữ hành vi cũ. Builder xác nhận cách hai cài đặt này tương tác.)
- Mở file đã mở ở bất kỳ tab nào: chuyển sang tab đó (và nhảy tới dòng nếu có), không tạo tab mới. Cần tra theo đường dẫn trên mọi `PaneGroup` của cửa sổ.
- Tab xem trước: một lần bấm trong cây file mở tab xem trước (chữ nghiêng), chỉ có một tab xem trước tại một thời điểm và lần bấm tiếp theo thay thế nó. Bấm đúp, sửa nội dung hoặc lưu thì giữ lại thành tab thường. Dùng lại `new_preview` và `open_in_preview_or_promote`.
- Vị trí tab mới: mặc định `AfterCurrentTab`.
- Giao diện tab: icon theo loại (icon terminal và icon file giữ nguyên bộ icon hiện có, không đổi sang codicon), tiêu đề (terminal: lệnh đang chạy hoặc thư mục; file: tên file, thêm thư mục cha nếu trùng tên), chấm khi chưa lưu thay cho nút đóng, nút đóng hiện khi rê chuột. Nút `+` tạo terminal mới.
- Tab terminal: giữ chia pane trong tab. Quy tắc đặt tab (mình quyết): terminal mới mở cạnh tab đang dùng, cùng quy tắc với file.

### 2. Activity bar (B)

- Cột icon rộng cố định (khoảng 48 px) ở mép trái cửa sổ, luôn hiện.
- Nút: Explorer, Search, Code review. Bấm nút của view đang mở sẽ thu panel trái lại (giống VS Code). Nút đang mở có vạch accent bên trái.
- Code review: bấm thì mở hoặc đóng panel code review (hiện ở panel phải). Giữ nguyên chỗ nó nằm, chỉ thêm nút kích hoạt. Builder xem việc đặt nó ở panel trái có đơn giản hơn không và báo lại, không tự đổi.
- Thay hàng nút nhỏ hiện tại ở đầu `LeftPanelView` (`toolbelt_buttons`). Phím tắt và binding `workspace:left_panel_*` giữ nguyên.
- Cài đặt bật hoặc tắt activity bar (mặc định bật).

### 3. Layout tổng

```
┌──┬──────────┬───────────────────────────────────────────┐
│▤ │ EXPLORER │ [▣ zsh] [📄 lib.rs ●] [📄 view.rs] [+]    │
│🔍│ ▾ sterm  ├───────────────────────────────────────────┤
│⎇ │  ▸ app   │                                           │
│  │  ▸ crates│   terminal hoặc code (khung chính)        │
│  │  lib.rs  │                                           │
└──┴──────────┴───────────────────────────────────────────┘
```

- Panel trái kéo rộng được như hiện tại, đóng mở bằng activity bar.
- Thanh tab ngang là mặc định. Tab dọc (`VerticalTabs`) vẫn là cài đặt tuỳ chọn, hưởng cùng quy tắc mở file.

### 3b. Status bar và breadcrumbs

- Status bar là một view mới ở đáy `Workspace`, cao 22 px, nền theo token `status_bar` (accent xanh `#007ACC`-họ trong Dark Modern, bản Modern dùng giá trị chính thức khi builder đối chiếu). Mỗi mục là một nút nhỏ rê chuột có nền sáng hơn.
- Dữ liệu: nhánh git và số thay đổi lấy từ chip context hiện có; dòng:cột, mã hoá, kiểu xuống dòng, ngôn ngữ lấy từ `CodeView`/editor của tab đang chọn. Chưa có thì ẩn mục đó.
- Breadcrumbs là hàng cao 22 px phía trên nội dung tab file, chỉ cho tab file.

### 4. Màu sắc (giống VS Code)

- Thêm token màu cho từng bề mặt vào hệ theme: `activity_bar`, `side_bar`, `tab_bar`, `tab_active`, `tab_inactive`, `editor_background`, `terminal_background`, `border`, `selection`, `accent`/`focus_border`, `badge` và chữ tương ứng. Token là tuỳ chọn trong file theme `.yaml`; thiếu thì suy ra từ `background`/`foreground` như hiện nay, nên theme cũ không đổi.
- Thêm hai theme gốc: **Dark Modern** và **Light Modern**, lấy giá trị từ theme VS Code mặc định. Dark Modern là theme mặc định của STerm. Bảng màu ANSI terminal theo VS Code.
- Màu cú pháp code: bảng màu token của Dark Modern/Light Modern cho code viewer và editor (tên token theo hệ highlight sẵn có của `syntax_tree`/`editor`).
- Giữ các theme cũ chọn được. Bộ chọn theme tự thấy theme mới.
- Font giống VS Code (người dùng yêu cầu, thay cho bản đầu định giữ nguyên):
  - Font UI (tab, sidebar, status bar, menu): font hệ thống như VS Code, cỡ 13 px. macOS `-apple-system`/SF, Windows `Segoe UI`, Linux `system-ui`, rồi `Ubuntu`, `Droid Sans`, `sans-serif`.
  - Font editor và terminal: cùng chuỗi font mặc định của VS Code: macOS `Menlo`, Windows `Consolas`, Linux `Droid Sans Mono`, rồi `monospace`; cỡ 14 px, chiều cao dòng theo VS Code (`lineHeight` tự tính, khoảng 1.35 lần cỡ chữ), terminal cũng 14 px.
  - Chỉ tham chiếu font cài sẵn trên máy theo tên, không đóng gói font có bản quyền (Consolas, Segoe UI, SF, Menlo). Máy không có thì rơi về mục kế trong chuỗi.
  - Là mặc định mới. Người dùng đã tự chọn font trong Settings thì giữ lựa chọn đó (không ghi đè).
- Độ chính xác màu: lấy hex từ theme VS Code chính thức. Builder đối chiếu bằng ảnh chụp so với VS Code ở cùng kích thước cửa sổ.

## Ràng buộc

- Giữ mọi tính năng trong phạm vi "giữ": completion menu, chip, history phím lên, tab/pane, restore session/block, file tree, code viewer, Markdown, Settings, global search, command palette, code review, Warpify/remote server, autoupdate, notification, zh/ja.
- i18n: chuỗi UI mới có trong `app/i18n/{en,zh-CN,ja}`.
- Restore session: tab file, tab xem trước và tab terminal phải lưu và khôi phục như cũ. Tab xem trước không cần khôi phục là xem trước.
- Quy trình repo: mỗi bước một commit nhỏ compile được; chạy `codegraph impact` trước khi sửa; không có test mới fail so với mốc; test mới cho logic mới (tra file đã mở, xem trước, thay thế).

## Phần để builder quyết

- Tra file đã mở trên mọi `PaneGroup` (chỉ mục theo đường dẫn hay duyệt).
- Cách ẩn thanh tab trong `CodeView` khi chỉ còn một file, và tương tác với `PreferTabbedEditorView`.
- Cách vẽ activity bar trong khung layout của `workspace/view.rs`.
- Tên và vị trí token màu trong `WarpTheme` / `ThemeYaml`, cách đọc giá trị mặc định.
- Thứ tự thực hiện (gợi ý: màu và theme, thanh tab, activity bar), mỗi phần một nhóm commit.

## Rủi ro

- `workspace/view.rs` rất lớn (14 000 dòng). Sửa ở đó dễ gây xung đột logic restore.
- Token màu mới chạm nhiều view dùng màu suy ra; cần kiểm bằng ảnh chụp.
- `PreferTabbedEditorView` và quy tắc mới có thể mâu thuẫn; phải định rõ cái nào thắng.
