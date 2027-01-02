# Roadmap 41 — Các việc còn lại (đợt 5)

User yêu cầu 24/12/2026: "làm nốt các việc để lại của roadmap 40 đi". Không cần chốt. Giao thức v35, file lưu `version` 11, PGN `Edition` 40.

## Việc đã làm

| Việc | Kết quả |
|---|---|
| Bàn tròn thật | Hình học mới `Geometry::Round`: ô chia theo múi và vòng, đi vòng quanh bàn được, băng qua tâm được. Bốn bàn `round-18`, `round-22` (hai người), `round-18-3` (ba người), `round-20-4` (bốn người), ghép với mọi cách chơi hợp số người ([game.md](../rules/players.md#bàn-tròn)) |
| Cờ tròn thời xưa | Biến thể `circular` (circular chess) và `byzantine` (zatrikion) trên vành khăn 64 ô, hai quân mới `circular_pawn_right`, `circular_pawn_left` (tổng 403 quân, 82 biến thể) |
| Bàn thu nhỏ đúng hình | Trang Hướng dẫn trước đây vẽ mọi bàn thành lưới chữ nhật; nay bàn lục giác, Tam Quốc và bàn tròn giữ đúng hình |
| Đo Elo của bot với người thật | Người chơi ghi điểm của mình ở FIDE, chess.com hay lichess trong trang Thống kê; các ván tính hạng cho ra Elo của từng mức trên cùng thang, kèm sai số ([club.md](../rules/club.md#hạng-thống-kê-thành-tích)) |
| Fairy-Stockfish chơi trong sương | Bot `fsf` chọn được ở `fog`, `fantasy-fog`, `xiangqi-fog`, `crazyhouse-fog`, `hill-fog`, `race-fog`: `alphabeta` đoán bàn, engine chấm thêm từng bàn đoán. Cùng thời gian nghĩ, nó thắng `alphabeta` 57–58,5% trên ba biến thể đầu (900 ván), 73% ở `hill-fog`, 82% ở `race-fog`; `crazyhouse-fog` 55% ± 7, chưa kết luận được ([bots.md](../rules/bots-measured.md#fairy-stockfish-chấm-các-bàn-đoán-roadmap-41), [fsf.md](../rules/fsf.md#trong-sương)) |
| Hướng Obscuro | Đã làm thử và đo: **yếu hơn** (43,0% ± 6,9 trên `fog`), nên không đưa vào game ([số đo và lý do](../rules/bots-measured.md#hướng-obscuro-roadmap-41-không-dùng)) |

## Cách hiểu của Claude

- **Tiến là đi vào tâm, qua tâm rồi đi ra**: nhờ vậy mỗi cột của bàn vuông thành một đường kính, Tốt vẫn phong ở mép phía đối thủ, và mọi quân chỉ đi theo ô kề, đi thẳng, đi chéo đều có nghĩa.
- **Kẽ hở `moat` giữa hai đội quân kề nhau**: không có nó thì Xe ở mép ăn được Xe bên kia ngay nước đầu.
- **Bàn bốn người dùng đội 12 quân, 3 hàng** (Xe, Hậu, Vua, Xe; Tượng, Mã, Mã, Tượng; bốn Tốt): mỗi người chỉ có 4 múi trống kẽ. Vì vậy hàng Tốt ở đó chỉ có 4 quân, và không có cách chơi thêm hàng quân.
- **Hai luật cờ Byzantine chưa cài**: thắng khi đối thủ chỉ còn Vua; hai Tốt cùng bên chặn nhau thì đối thủ bỏ cả hai khỏi bàn.
- **Trong sương, bot `fsf` là `alphabeta` có thêm người chấm**, không phải engine tự chơi: FSF không biết sương là gì và không bao giờ được thấy ván thật. Vì vậy mức độ khó và Elo ghi trên thẻ ở đó là của `alphabeta`, không phải "> 2850".
- **Danh sách bản đồ ở trang Hướng dẫn cuộn riêng**: với 82 biến thể, chọn một bản đồ ở cuối danh sách thì bàn thu nhỏ nằm ngoài màn hình.

## Lỗi cũ tìm ra

- Kỹ năng và khoảng cách trên bàn có đường nối (Tam Quốc) hỏi `geometry == Kingdoms` ở nhiều chỗ; nay hỏi `Geometry::has_seams`.
- Bàn bốn người `round-20-4` lúc đầu nhận cả cách chơi 4 hàng quân dù kẽ giữa hai đội chỉ rộng 3 múi, nên quân hai bên ăn được nhau ngay nước đầu. Nay luật thêm hàng quân bị từ chối trên bàn đó, kèm lý do.

## Để lại

- **Ván thật để đo Elo với người**: công cụ đã có, cần người có điểm chơi khoảng 30 ván mỗi mức. **Thử online qua hai mạng khác nhau**: chỉ user làm được.
- ~~Hai luật cờ Byzantine nói trên.~~ Xong ở [roadmap 43](43-viec-con-lai-6.md).
- Kiểu nước `bent`, `path`, `edge`, `jump` và kỹ năng theo đường thẳng (rút lui, kẹp, áp sát, phối hợp, đẩy lùi) trên bàn tròn: hiện bị từ chối kèm lý do. → Xong ở roadmap 43.
- Người chấm ở ngoài cho biến thể có sương **và** bản đồ hay mai phục: Fairy-Stockfish không có những luật đó. → Đã thử và đo ở [roadmap 43](43-viec-con-lai-6.md): không mạnh hơn, nên không dùng.
- ~~Tài khoản, xếp hạng chung và tự ghép trận.~~ Xong ở [roadmap 42](42-tai-khoan-xep-hang.md).
