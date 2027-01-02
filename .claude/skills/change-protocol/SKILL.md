---
name: change-protocol
description: Quy trình khi đổi giao thức host ↔ giao diện hoặc định dạng file lưu của Fog Chess - PlayerView, Snapshot, Request, Response, VariantInfo, PROTOCOL_VERSION, version của file lưu, EDITION của PGN. Dùng khi thêm hay đổi type đi qua giao thức, đổi luật hay dữ liệu làm ván lưu cũ ra khác, hoặc gõ /change-protocol.
---

# Đổi giao thức và file lưu

Luật không rò rỉ và luật của type: `.claude/rules/protocol.md`. Tài liệu: `docs/protocol.md` và các file `docs/protocol-*.md`.

## Giao thức

1. Sửa type Rust (`crates/host/src/protocol.rs`, hoặc `chess-core` với `feature = "ts"`). Số nguyên tối đa `u32`/`i32`. `Option` cần cả `serde(default, skip_serializing_if)` lẫn `ts(optional)`.
2. `npm run gen:types`, rồi sửa TypeScript cho khớp. Không sửa tay `app/src/shared/protocol/`.
3. **Không tương thích** (đổi tên, bỏ field, đổi nghĩa, thêm field bắt buộc) thì tăng `PROTOCOL_VERSION` ở **ba chỗ**: `crates/host/src/protocol.rs`, `app/src/shared/protocol-version.ts`, `scripts/host-smoke.mjs`.
4. Thứ gì thêm vào `PlayerView`, `Snapshot`, `Response`: viết test hai thế cờ chỉ khác nhau ở phần bị che phải cho cùng một view. Xét cả người xem, đồng đội, lúc xem lại ván, ván mấy người ở một máy.
5. Request mới: sai thì trả `Response::Error` và ván không đổi; thêm một bước vào `scripts/host-smoke.mjs`.
6. Tài liệu: `docs/protocol-messages.md` hay `protocol-types*.md`, và một dòng ở `docs/protocol-history.md`.

## File lưu

Ván lưu là thiết lập cộng danh sách nước, nạp bằng cách chơi lại. Vì vậy **đổi luật, đổi cách rút ván từ seed, đổi quân hay chế độ đã có** đều có thể làm ván cũ ra khác.

1. Ván mới và ván cũ ra khác nhau thì tăng `VERSION` của file lưu (`crates/host/src/saves.rs`) **và** `EDITION` (`crates/host/src/import.rs`).
2. Giữ cách cũ sau một mức của phiên bản (`Choices.legacy_*`), để ván lưu trước đó vẫn nạp được.
3. Thêm test nạp một ván của phiên bản cũ (`crates/host/tests/old_rules.rs`).
4. Ghi vào `docs/rules/match.md`, mục "Lưu ván".

Cuối cùng: `npm run check`, `npm run host:smoke`, rồi `/finish`.
