# Roadmap 45 — Những gì một game cờ cần mà game chưa có

User yêu cầu 25/12/2026: "xem 1 game cờ cần thêm các cơ chế/tính năng j mà game chưa có thì bổ sung". Không cần chốt. Giao thức v38, file lưu `version` 13, PGN `Edition` vẫn 43.

Claude so game với các app cờ thường dùng (chess.com, lichess, app cờ tướng, app shogi) sau 44 roadmap, rồi làm mọi thứ còn thiếu mà chạy được không cần server.

## Việc đã làm

| Việc | Kết quả |
|---|---|
| Ba biến thể phổ biến còn thiếu | **Đua Vua** (`racing-kings`): không ai được chiếu, Vua tới hàng 8 trước thì thắng. **Bầy Tốt** (`horde`): 36 Tốt không Vua đấu đội quân thường. **Cờ vịt** (`duck`): đi xong thì dời con vịt chắn đường; cũng là cách chơi ghép được với mọi loại cờ hai người. Luật: [game.md](../rules/game.md) |
| Ván dở tự lưu | Đóng app giữa ván thì lần sau menu chính có "Tiếp tục ván dở" |
| Đồng hồ | Byoyomi, trễ đầu lượt, chấp giờ, nút tạm dừng (che bàn) |
| Chấp quân | Bỏ bớt quân của bên mạnh hơn, có các mức quen thuộc của cờ vua, cờ tướng, shogi ([prepare.md](../rules/prepare.md#chấp-quân)) |
| Xem máy đấu máy | Chọn hai bot rồi xem: ba tốc độ, dừng, đi từng nước, đổi phía nhìn |
| Điều khiển | Gõ nước đi bằng bàn phím (`Nf3`, `e2e4`, `O-O`), đọc nước đi thành tiếng, hỏi lại trước khi đi |
| Xem lại ván | Tự chạy ván từng lượt; "Học từ nước sai": đưa lại từng thế đã đi sai để tìm nước tốt hơn |
| Bài học cho người mới | 20 bài đi thử trên bàn: quân cờ, luật, chiếu hết, cờ tướng, sương mù và những thứ riêng của game ([club.md](../rules/club.md#bài-học)) |
| Hình thức | Năm kiểu vẽ quân cờ vua; chép ảnh bàn cờ vào clipboard |

## Cách hiểu của Claude

- **Cờ vịt**: vịt chưa ở trên bàn cho tới khi Trắng đi xong nước đầu. Không có chiếu, thắng bằng bắt Vua. Bên tới lượt mà hết nước thì thắng.
- **Cờ vịt không đi cùng sương, rừng, mai phục**: vịt chỉ đặt được vào ô trống, nên danh sách ô đặt được sẽ lộ quân bị che.
- **Đua Vua**: Trắng tới đích trước thì Đen, vì đi sau, còn một lượt; cũng tới được thì hòa.
- **Ván chấp quân, chấp giờ không tính hạng.**
- **Tạm dừng** chỉ có ở ván trên máy này, và che bàn để không ai dừng lại mà nghĩ.
- **Bot trong ván máy đấu máy** vẫn chỉ nhận view của chính nó. Ván có sương thì người xem thấy một phía, đổi phía được.

## Không làm

- **Phép chủ động có hồi chiêu**: roadmap 04 đã chốt (Q6) là kỹ năng không có hồi chiêu.
- **Giải đấu, câu lạc bộ**: cần server, xem [club.md](../rules/club.md#không-làm-vì-cần-server).

## Để lại

Mọi việc để lại ở đây (cờ úp nửa bàn, cờ bốn người hai bàn, chấp trong phòng online, bạn bè, đo bot và câu đố cho ba biến thể mới) đã làm ở [roadmap 46](46-viec-de-lai-cua-45.md).
