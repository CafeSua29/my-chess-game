# Lịch sử roadmap 02: bot alpha-beta

Xong 15/12/2026. Đặc tả gốc: [roadmap/02-bot-alpha-beta.md](../roadmap/02-bot-alpha-beta.md). Cách bot chơi và số đo: [rules/bots.md](../rules/bots.md).

## Đã làm

- **View có sổ sách công khai** (giao thức v5): `unmoved`, `en_passant`, `halfmove_clock`. Ở biến thể có sương hoặc mai phục chỉ có `unmoved` của quân mình. Test chống rò rỉ: `the_bookkeeping_of_the_enemy_stays_in_the_fog`.
- **Lõi**: `GameState::from_board` (dựng ván từ một bàn bất kỳ, có validate), `movegen::mobility`, `movegen::play` (đi một nước trên bàn trần), `EnPassant` đi được qua giao thức.
- **`chess-brain`**: `position` (dựng `GameState` từ view, khóa Zobrist), `search` (negamax, alpha-beta, PVS, đào sâu dần, quiescence, bảng chuyển vị, MVV-LVA, killer), `eval` (vật chất, vị trí, tiến quân phong cấp, độ cơ động, dồn vua), `sight` (bàn nhìn thấy khi vua địch khuất), bot `alphabeta` đứng đầu `AVAILABLE` nên là bot mặc định của giao diện.
- **CLI**: `selfplay --movetime <ms>` và `--nodes <n>`.
- Kết quả: thắng `greedy` 99,2–100% trên 9 biến thể không sương (200 ván, 100 ms/nước); trong sương 48–70%.

## Quyết định

- **Không viết bitboard hay bộ sinh nước riêng.** Tìm kiếm gọi thẳng `GameState::legal_moves` và `apply` của core. Lý do: luật của game có bản đồ, cổng, vùng, mai phục, 6 kiểu nước; một bộ sinh nước thứ hai phải khớp perft trên mọi biến thể và sẽ phải sửa theo mỗi luật mới (roadmap 04). Tốc độ hiện tại (30 000–120 000 nút/giây kèm lượng giá) đã đủ thắng 99–100%. Perft vì thế không nhanh hơn (vẫn khoảng 0,5 triệu nút/giây).
- **Trong sương bot không đoán vị trí vua địch.** Thử đặt một vua "ma" ở ô xuất phát (hoặc ô sương gần nhất) rồi tìm kiếm: 35–45% trước `greedy`, kém hơn. Thay vào đó bot tìm nước ăn quân trên bàn nhìn thấy, chỉ tính vật chất và giữ vua đứng yên (48–70%). Các bản thử khác ghi ở `rules/bots.md`.
- **Repetition trong tìm kiếm** chỉ tính là hòa ở biến thể `checkmate`; khóa thế cờ của bot gồm cả cờ `moved` thô (an toàn cho bảng chuyển vị; chỉ làm bot nhận ra lặp thế muộn hơn một chút).
- **Giới hạn của test** theo số nút, không theo thời gian, để test giống nhau trên mọi máy. Thời gian cho người chơi: 500 ms/nước.
- **`halfmove_clock` vắng mặt** trong view thì bot coi là 0.
