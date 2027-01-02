# Roadmap 40 — Các việc còn lại (đợt 4)

User yêu cầu 24/12/2026: "làm nốt các việc còn thiếu/còn lại/chưa làm đi". Không cần chốt. Việc lấy từ mục "Để lại" của các roadmap cũ. Giao thức v34, file lưu `version` 11, PGN `Edition` 40.

## Việc đã làm

| Việc | Kết quả | Từ |
|---|---|---|
| Lịch dời cổng | Ở cách chơi "Cổng dời chỗ" chọn được số chỗ (2, 3, 4, 6) và số ply giữa hai lần dời (4, 6, 10, 16, 24) ([map.md](../rules/map.md#chỉnh-lượng-từng-thứ)) | 36 |
| `[scatter]` rải cổng và bốc sự kiện | Cổng, chỗ cổng dời tới, ô sẽ biến đổi: chỗ bốc theo seed, lịch ghi trong file. Biến thể mới `scattered-gates`, `scattered-gates-hex` ([map.md](../rules/map-boards.md#rải-địa-hình-theo-seed-scatter)) | 37 |
| Sông trên bàn 9 hàng | Bàn shogi có cách chơi Sông, một hàng nước ở giữa ([map.md](../rules/map.md#sông-cửa-và-cần-gạt-của-ván-ghép)) | 33 |
| Bàn hình khác | Bát giác, kim cương, vành khuyên; mỗi hình một bàn hai người, một bàn bốn người ([game.md](../rules/modes.md#bàn-databoardsidtoml)) | 15 |
| Quân khách trên bàn Cờ Tư Lệnh | Quân nhảy qua ngòi, cản chân, phong cấp, có kỹ năng đánh được cạnh quân Cờ Tư Lệnh; loại cờ `legion` chơi được trên bàn này ([game.md](../rules/commander.md#quân-của-cờ-khác-trên-bàn-cờ-tư-lệnh)) | 37 |
| Fairy-Stockfish phân tích sau ván | Chấm 17 biến thể nó chơi được và ván ghép nào nó biểu diễn được; giao diện nói máy nào chấm ([fsf.md](../rules/fsf.md#máy-phân-tích)) | 17 |

## Cách hiểu của Claude

- **Sự kiện theo seed**: seed chỉ chọn *ở đâu*; *khi nào* thì file ghi. Nhờ vậy mô tả của biến thể nói đúng lịch cho mọi ván.
- **"Bàn tròn" làm thành vành khuyên trên ô vuông**, không phải bàn tròn thật (ô chia theo vòng và múi): bàn tròn thật cần luật "đi thẳng", "đi chéo" riêng cho mọi quân.
- **Tốt trước lỗ của vành khuyên không phong cấp**: lỗ không phải mép bàn bên kia. Nó phải ăn chéo để đi vòng.
- **Kim cương bốn người chỉ có 6 tốt mỗi bên**: với 8 tốt, tốt của hai người kề nhau ăn được nhau ngay nước đầu.
- **Quân khách nặng**: quân có cách riêng không lên xe, tàu, máy bay. Nếu lên được thì mỗi kỹ năng phải có luật cho lúc nằm trong nhóm.
- **Vài loại quân vẫn đứng ngoài** bàn Cờ Tư Lệnh: tắc kè, quân lây, quân thu phục, quân ban nước… sẽ biến xe tăng hay tàu thành thứ không có luật. Quân vừa bay vừa có cách riêng cũng vậy, vì phòng không bắn theo đường bay thẳng.
- **Phân tích dùng giới hạn nút, không dùng giờ**: máy nhanh hay chậm thì cùng ván ra cùng nhận xét.

## Lỗi cũ tìm ra

- **Danh sách nước** viết quân ăn mà đứng yên (luật súng trường, Người bắn cung) như chưa ăn gì: `Nd3` thay vì `Nxe5`. Đã sửa; PGN chép trước đây vẫn mở được khi chữ cũ chỉ khớp một nước.
- **Tọa độ quanh bàn** chỉ ghi ở ô sát mép lưới: bàn bị cắt góc thiếu tên hàng và cột (kim cương 12x12 chỉ ghi 2 trong 12 hàng), còn người ngồi hai bên của bàn bốn người thấy mọi hàng cùng một số. Nay hàng ghi ở ô đầu tiên có thật, cột ghi ở ô thấp nhất có thật, đúng với cách bàn đang xoay (`edgeLabels`).

## Để lại

- **Đo Elo với người thật** (công cụ đo có từ [roadmap 41](41-viec-con-lai-5.md)); thử online qua hai mạng khác nhau: chỉ user làm được.
- ~~Fairy-Stockfish trong các lần đoán của bot trong sương~~: xong ở [roadmap 41](41-viec-con-lai-5.md), mạnh hơn nên được dùng.
- ~~Hướng Obscuro (bot suy luận về việc đối thủ đoán gì về mình, roadmap 03)~~: đã thử ở [roadmap 41](41-viec-con-lai-5.md), yếu hơn nên không dùng.
- ~~Bàn tròn thật (ô theo vòng và múi)~~: xong ở [roadmap 41](41-viec-con-lai-5.md).
