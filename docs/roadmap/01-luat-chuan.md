# 01 — Luật chuẩn còn thiếu

**XONG (14/12/2026).** Luật đã cài mô tả ở `docs/rules/game.md`; con số test ở `docs/dev/testing.md`.

## Đặc tả gốc

Nhập thành (khai báo bằng dữ liệu: `castling = true` ở vua, `castle_partner = true` ở xe; nước đi vẫn là `Move{king from → to}`, core tự dời xe; ở `capture_royal` được nhập thành qua hoặc khi đang bị khống chế). Bắt tốt qua đường (`en_passant: Option<Square>` trong GameState; khai báo `en_passant = true` ở pawn). `win = "checkmate"` (lọc nước để vua không bị chiếu; hết nước khi bị chiếu là thua, không bị chiếu là hòa; cấm kết hợp với `fog = true`). Luật 50 nước và lặp thế 3 lần (Zobrist) chỉ cho checkmate. Biến thể `standard`. Test perft chuẩn: startpos d1..d5 = 20, 400, 8902, 197281, 4865609; Kiwipete d1..d4 = 48, 2039, 97862, 4085603 (thêm `perft --fen`).

## Đã làm khác đặc tả ở đâu

- `GameState.en_passant` là `Option<EnPassant { target, victim }>` thay vì `Option<Square>`: cần cả ô con tốt bị bắt để hiện nó dưới sương và để hỗ trợ bàn có tốt đi xa hơn 2 hàng sau này.
- Nhập thành không gắn với cột cố định: vua đi 2 ô về phía một xe chưa đi cùng hàng, cách ít nhất 3 cột. Bàn 10x10 hay thế Chess960 kiểu "vua ở giữa hai xe" vì thế dùng được mà không sửa code.
- Thêm `GameState::from_fen` (cần cho `perft --fen` và cho test), `PlayerView.in_check`, ba thế perft tham chiếu nữa (thế 3, 4, 5).
- "Đi tốt" trong luật 50 nước được định nghĩa bằng dữ liệu: quân có `promotes_to` khác rỗng.

## Việc để lại

- `perft` còn chậm (khoảng 0,5 triệu nút/giây): engine nhanh là roadmap 02.
- Hòa do không đủ quân chiếu hết (vua đấu vua) chưa cài: với quân tùy biến thì "đủ quân" không định nghĩa được bằng luật cờ vua. Ván như vậy kết thúc bằng luật 50 nước hoặc lặp thế.
- Bot chưa biết chiếu hết: `greedy` hòa 143/200 ván với `random` trên `standard`.
