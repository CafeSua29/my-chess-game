---
name: add-content
description: Thêm hoặc sửa nội dung bằng dữ liệu TOML trong Fog Chess - quân cờ, loại ô, biến thể, cách chơi hay loại cờ (modes), bàn (boards), câu đố, bài học, khai cuộc - kèm test và tài liệu của nó. Dùng khi user yêu cầu thêm quân, thêm biến thể, thêm cách chơi, thêm bàn, thêm một loại cờ, hoặc gõ /add-content.
---

# Thêm nội dung

## 1. Đọc trước (chỉ phần liên quan)

| Thêm | Đọc |
|---|---|
| Quân | `docs/rules/pieces.md` (định dạng, validate), `abilities.md` (kỹ năng), `pieces-list.md` (đã có chưa) |
| Loại ô | `docs/rules/map.md` |
| Biến thể | `docs/rules/variants.md`, `rules-special.md`, `variants-list.md` |
| Loại cờ, cách chơi, bàn | `docs/rules/modes.md`; bàn nhiều người thêm `players.md` |
| Câu đố, bài học | `docs/rules/club.md` |
| Khai cuộc, tàn cuộc | `docs/rules/study.md` |

Nguyên tắc chọn luật và nguồn: `.claude/rules/design-principles.md`.

## 2. Dữ liệu trước, code sau

1. Tìm xem quân hay luật đó đã có dưới tên khác chưa (`cargo run --release -p chess-cli -- list`, bảng trong `docs/rules/*-list.md`).
2. Viết TOML theo file gần giống nhất. Có `name_en` khi tên có chữ tiếng Việt; biến thể có `description_en`.
3. Chỉ sửa Rust khi cần một *kiểu* nước, kỹ năng hay hiệu ứng mới. Khi đó đi hết danh sách này:
   - field mới trong `piece.rs`, `tile.rs` hay `variant.rs`, kèm validate từ chối tổ hợp chưa hỗ trợ;
   - cài ở điểm duy nhất của nó (`docs/core-map.md`), gồm cả khi có sương và quân ẩn;
   - `explain.rs`, `crates/host/src/notation.rs`, `crates/fsf/src/config.rs`;
   - `PieceInfo`, `VariantInfo` để giao diện nói được thành lời: `/change-protocol`.

## 3. Những chỗ phải sửa theo

- **Quân**: một dòng ở `EMPTY_BOARD` (`crates/core/tests/pieces.rs`: số nước ở d4, a1 trên bàn 8x8 và f6 trên bàn 10x10, **tính tay từ luật** rồi mới so với test, không chép số test in ra); tên file vào `PIECE_FILES` (`tests/common/mod.rs`); dòng ở `docs/rules/pieces-list.md`; `cost` theo `docs/rules/pieces.md`.
- **Loại ô**: chữ cho `tileRule`, `tileBrief`, `strings.tileTip` ở cả hai ngôn ngữ; hình ở `shared/board/ground.css`.
- **Biến thể**: số nước mở đầu vào `docs/rules/variants-list.md` và test; không ai ăn được vua ở nước đầu.
- **Cách chơi, loại cờ, bàn**: `ModeDef::clash` nếu đụng cách chơi khác; `chess-data` tự ghép thử mọi tổ hợp khi nạp.
- Các con số đếm (số quân, ô, biến thể) trong test, e2e và `docs/progress.md`: chạy test sẽ chỉ ra.
- **Đổi quân, biến thể, chế độ đã có** làm ván lưu cũ ra khác: `/change-protocol`, mục "File lưu".

## 4. Kiểm

1. `cargo test -p chess-core --test pieces`, `cargo test -p chess-data` trong lúc làm.
2. Biến thể mới: một trận bot đấu bot tới hết, không lỗi: `cargo run --release -p chess-cli -- selfplay --variant <id> --a greedy --b random --games 20`.
3. Có sương hay mai phục: test không rò rỉ.
4. `/finish`.
