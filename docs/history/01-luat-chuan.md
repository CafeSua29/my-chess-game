# Lịch sử — Roadmap 01: luật chuẩn (14/12/2026)

Luật đã cài: `docs/rules/game.md`. Đặc tả gốc và chỗ làm khác: `docs/roadmap/01-luat-chuan.md`.

## Nhật ký

- `chess-core`: nhập thành và bắt tốt qua đường là dữ liệu của quân (`castling`, `castle_partner`, `en_passant`); `win = "checkmate"` (lọc nước theo `movegen::is_attacked`, chiếu hết, hết nước); luật 50 nước và lặp thế 3 lần bằng hash kiểu Zobrist; `GameState::from_fen`; `PlayerView.in_check`.
- Dữ liệu: `king.toml`, `rook.toml`, `pawn.toml` thêm cờ tương ứng; biến thể mới `standard`.
- CLI: `perft --fen`, in "Check!" và lý do kết thúc mới. Giao diện: tô ô vua bị chiếu, chuỗi kết quả mới.
- Giao thức: `PROTOCOL_VERSION` 1 → 2 (`in_check`, `win = "checkmate"`, `checkmate`, `fifty_moves`, `repetition`).
- Test mới: `crates/core/tests/standard.rs` (16 test).

## Số đo

| Thế | Kết quả |
|---|---|
| `standard` từ đầu, d1..d5 | 20, 400, 8902, 197281, 4865609 |
| Kiwipete, d1..d4 | 48, 2039, 97862, 4085603 |
| Thế 3, d1..d5 | 14, 191, 2812, 43238, 674624 |
| Thế 4, d1..d4 | 6, 264, 9467, 422333 |
| Thế 5, d1..d3 | 44, 1486, 62379 |
| `open` từ đầu, d4 (không đổi) | 197742 |

Tốc độ bản release: `standard` d5 trong 9,33 giây (khoảng 0,5 triệu nút/giây); Kiwipete d4 trong 2,71 giây.

`greedy` đấu `random` trên `standard`, 200 ván, seed 1: +55 −2 =143 (63,2%), trung bình 187,3 ply.

## Quyết định

- **Nhập thành theo khoảng cách, không theo cột**: vua đi 2 ô về phía xe chưa đi cùng hàng, cách ít nhất 3 cột. Dùng được cho bàn lớn hơn của roadmap 08.
- **`en_passant` lưu cả ô đích lẫn ô con tốt bị bắt** (`EnPassant { target, victim }`), để hiện con tốt đó dưới sương.
- **Nhập thành và bắt tốt qua đường có ở mọi biến thể** dùng vua, xe, tốt (kể cả `fog`, `open`, `fantasy-fog`). Perft `open` d4 vẫn là 197742 vì hai nước này chưa xuất hiện ở độ sâu 4.
- **`checkmate` không đi cùng `fog`**: đúng đặc tả. Danh sách nước hợp lệ sẽ làm lộ quân đang chiếu.
- **`standard` có `max_plies = 0`**: ván kết thúc bằng luật 50 nước và lặp thế, không cần giới hạn riêng.
- **Hash lặp thế** chỉ tính quyền nhập thành còn dùng được và ô bắt tốt qua đường có nước ăn thật. Bản đầu tính cả cờ `moved` thô, test lặp thế bắt được lỗi này.
- **"Đi tốt" trong luật 50 nước** = quân có `promotes_to` khác rỗng.
- **FEN**: quân chưa đi khi đứng đúng ô của thế ban đầu trong biến thể; chữ cái là symbol của biến thể nên FEN dùng được cho quân tùy biến.
- **Không cài hòa do thiếu quân**: không định nghĩa được với quân tùy biến.
