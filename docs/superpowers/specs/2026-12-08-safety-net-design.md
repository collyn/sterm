# Lưới an toàn trước khi giảm RAM

## Vì sao

Bước tiếp theo sẽ cắt AI, agent, model đoán input, voice và SSH manager để STerm nhẹ hơn.
Các tính năng phải còn chạy đúng như trước:

1. Menu gợi ý khi gõ lệnh
2. Chip phiên bản Node, thư mục, nhánh git, số file đổi
3. Phím mũi tên lên ra history
4. Cây file, xem code có tô màu, tab file, Markdown rendered

Cần có mốc "trước khi sửa" để biết thay đổi nào làm hỏng gì và giảm được bao nhiêu RAM.

## Mục tiêu

- Build được STerm từ source trên máy này.
- Ghi lại kết quả test hiện tại (pass, fail, skip) làm mốc.
- Ghi lại RAM mốc của bản tự build.
- Có skill `sterm-safe-change` để mọi lần sửa sau đi theo cùng một quy trình.

## Không làm

- Không viết test mới (đã chọn cách A).
- Không sửa code sản phẩm. Test đang fail thì ghi vào mốc, không sửa ở bước này.
- Chưa cắt tính năng, chưa đổi giao diện.

## Cách làm đã cân nhắc

- **A. Chỉ dùng test có sẵn.** Nhanh. Chỗ chưa có test thì hỏng cũng không biết.
- **B. Thêm test còn thiếu và checklist kiểm tay.** Bảo vệ tốt hơn, lâu hơn.

**Chọn A** (người dùng quyết định). Rủi ro chấp nhận: phần nào của 4 tính năng trên không có
test thì chỉ phát hiện được khi dùng thật.

## Thiết kế

**Môi trường**
- Cài `libgit2-dev`, `libfontconfig1-dev`, `protoc` (>= 3.15) và `cargo-nextest`.
  Các gói hệ thống cần `sudo`, người dùng tự chạy.
- Rust `1.92.0` theo `rust-toolchain.toml`.

**Mốc test**
- Unit test: `cargo nextest run --no-fail-fast --workspace --exclude command-signatures-v2`,
  và `cargo nextest run -p warp_completer --features v2`.
- Integration test (`crates/integration`): các nhóm `bootstrapping`, `input`, `history`,
  `typeahead`, `file_tree`, `goto_line`, `workspace`, `session_restoration`, `pane_restoration`.
  Framework tự đặt `$HOME` vào thư mục tạm. Chạy trong `Xvfb` để không chiếm màn hình.
  Chưa kiểm `Xvfb` chạy được phần render hay không.
- Test fail thì chạy lại một lần để tách test chập chờn khỏi test fail thật.

**Mốc RAM**
- Build bản release với đúng feature của bản đang phát hành (`release_bundle`).
- Đo RSS, PSS, private dirty, số thread của process chính ở 1 tab và 12 tab, sau 30 giây.
- Adapter phải là GPU NVIDIA. Nếu rơi về `llvmpipe` thì bỏ số đo đó.

**Kết quả ghi ở** `docs/superpowers/baselines/2026-12-08-baseline.md`: commit, danh sách test
fail, bảng RAM.

**Skill** `.agents/skills/sterm-safe-change/SKILL.md`, liên kết sang `.claude/skills/`:
1. Trước khi sửa: xem blast radius bằng `codegraph explore`.
2. Sau khi sửa: build, chạy lại test, so với mốc. Test mới fail thì dừng.
3. Đo RAM bằng script đi kèm, so với mốc.
4. Mỗi lần chỉ cắt một món.

Dùng lại `rust-unit-tests` và `warp-integration-test` có sẵn thay vì chép nội dung.

## Người thực hiện tự quyết

Số job build song song, cách viết script đo, cách gom log test.
