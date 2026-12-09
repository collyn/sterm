---
name: sterm-safe-change
description: Use before changing or removing any code in STerm - impact check with codegraph, one change at a time, regression against the recorded baseline
---

# Sửa STerm an toàn

Phạm vi giữ và cắt: xem `docs/superpowers/specs/`. Mốc: `docs/superpowers/baselines/`.

## Trước khi sửa (bắt buộc)

1. `codegraph sync`
2. Với **mỗi** symbol sắp sửa hoặc xoá, kể cả helper của test:
   `codegraph impact <symbol>` (xem sâu hơn: `-d 4`), và `codegraph callers <symbol>`.
3. Khi gỡ cả module: liệt kê mọi file ngoài module còn nhắc tới nó. `codegraph` bỏ sót
   macro, feature flag và `Cargo.toml`, nên grep thêm.
4. Ghi ra: tính năng giữ nào nằm trong vùng ảnh hưởng. Có thì nói với người dùng trước.

## Khi sửa

- Mỗi lần một món. Món sau chỉ bắt đầu khi món trước đã so xong với mốc.
- Test của tính năng bị cắt: xoá cùng đợt với code, không xoá trước, không `#[ignore]`.
- Test của tính năng giữ bị fail: tìm nguyên nhân. App lỗi thật thì báo, không nới test.
- Giữ `app/src/notebooks/file` và những gì nó dùng (xem Markdown rendered).

## Sau khi sửa

1. `.agents/skills/sterm-safe-change/run-tests.sh <thư-mục-kết-quả>`
2. So từng danh sách `*.failed` với mốc:
   `comm -13 docs/superpowers/baselines/<mốc>-unit.failed <kết-quả>/workspace.failed`
   Có dòng nào hiện ra là test **mới** fail: dừng và sửa.
3. Test pass nhưng số lượng test giảm: đối chiếu đúng bằng số test đã chủ ý xoá.
4. Đo RAM khi món vừa cắt có thể ảnh hưởng bộ nhớ.
5. Kiểm tay 4 thứ: gợi ý lệnh, chip, history phím lên, cây file kèm xem code và Markdown.

Viết test: dùng skill `rust-unit-tests` và `warp-integration-test`.

## Commit

- Commit liên tục: so mốc xong, không có test mới fail thì commit ngay, rồi mới sang món sau.
- Mỗi commit một việc, tách hợp lý để dễ theo dõi và revert riêng. Mỗi commit phải compile được.
- Món lớn (ví dụ AI core): chia nhiều commit nhỏ theo từng phần tự đứng được.
- Việc không liên quan nhau (docs, rules, sửa test) đi commit riêng.
- Luật chung (attribution, push, kiểm trước PR): `AGENTS.md` mục 5.

## Điều kiện build

- `Cargo.lock` bị gitignore. Tạo mới:
  `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo generate-lockfile`
- `CARGO_PROFILE_DEV_DEBUG=0`, `-j 8`.
- Bỏ qua `examples` (`crates/onboarding/examples` không compile sẵn).
