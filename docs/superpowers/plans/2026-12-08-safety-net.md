# Kế hoạch: lưới an toàn

**Spec:** `docs/superpowers/specs/2026-12-08-safety-net-design.md`
**Cách chạy:** tự làm trong phiên chính, không dùng subagent.

Ràng buộc: không sửa code sản phẩm; không viết test mới; build với `-j 8`,
`CARGO_PROFILE_DEV_DEBUG=0`, `nice`; không commit khi chưa được bảo.

- [ ] 1. Tạo nhánh `chore/lighten-sterm`.
- [ ] 2. Cài `cargo-nextest`.
- [ ] 3. `cargo nextest run --no-run --workspace --exclude command-signatures-v2`,
      ghi thời gian và RAM đỉnh.
- [ ] 4. `cargo nextest run --no-fail-fast --workspace --exclude command-signatures-v2`,
      rồi `cargo nextest run -p warp_completer --features v2`. Test fail chạy lại một lần.
- [ ] 5. Integration test trong `Xvfb`: bootstrapping, input, history, typeahead, file_tree,
      goto_line, workspace, session_restoration, pane_restoration.
- [ ] 6. Build release `-p warp --bin sterm --features release_bundle`, đo RAM 1 tab và 12 tab
      (adapter phải là NVIDIA).
- [ ] 7. Ghi `docs/superpowers/baselines/2026-12-08-baseline.md`.
- [ ] 8. Tạo skill `.agents/skills/sterm-safe-change/` (SKILL.md, script đo RAM),
      liên kết vào `.claude/skills/`.
