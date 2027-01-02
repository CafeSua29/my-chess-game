# Roadmap 44 — Cờ úp

User yêu cầu 24/12/2026: "game hiện tại chưa có luật cờ úp (cho tất cả các loại cờ (cờ tướng/cờ vua/...)), làm luôn cho tôi". Không cần chốt. Giao thức v37, file lưu `version` 12 (thêm field tùy chọn `deal`), PGN `Edition` 43.

Luật đầy đủ: [facedown.md](../rules/facedown.md).

## Việc đã làm

| Việc | Kết quả |
|---|---|
| Luật cờ úp cho mọi loại cờ | Quân của mỗi bên được xáo rồi đặt úp, trừ Vua (Tướng). Quân úp đi như quân vốn đứng ở ô đó, đi xong nước đầu thì lật. Chạy với mọi bàn (cờ tướng, janggi, shogi, makruk, cờ cổ, lục giác, bàn tròn, Tam Quốc, Cờ Tư Lệnh…), 2 tới 6 người |
| Cách chơi "Cờ úp" (`facedown`) | Ghép với mọi loại cờ và mọi cách chơi khác, kể cả sương mù, mai phục, thả quân |
| Thẻ "Cờ úp" ở màn hình chọn ván | Hai biến thể viết tay: `xiangqi-facedown` (Cờ tướng úp, chọn sẵn), `standard-facedown` (Cờ vua úp) |
| Giữ bí mật | Không ai biết quân úp là gì, kể cả chủ của nó. Người ăn biết mình đã ăn gì, bên mất quân không được báo. Khách trong phòng online và người xem cũng vậy |
| Giao diện | Lưng quân có hình mờ của quân nó đi như; bảng "còn úp" của hai bên và những quân mình đã ăn úp; thẻ quân nói nó có thể là gì; hết ván thì đánh dấu quân nào còn úp |
| Bot | `alphabeta` chia những quân còn lại xuống dưới các quân úp nhiều lần, chấm mọi nước trên mỗi lần chia rồi lấy trung bình ([bots.md](../rules/bots-fog.md#cờ-úp-roadmap-44)); `greedy` tính giá trị trung bình. `fsf` từ chối kèm lý do |
| Lưu, PGN | Lưu, nạp, chép và nhập PGN dựng lại đúng cách xáo. Danh sách nước viết quân vừa lật trong ngoặc: `Ra4(N)` |

## Cách hiểu của Claude

Lấy cờ tướng úp phổ biến ở Việt Nam (jieqi) làm gốc, phần còn lại suy ra cho các cờ khác:

- **Sĩ, Tượng đã lật đi được khắp bàn**, như luật jieqi thường chơi. Tướng vẫn ở trong cung. Tốt vẫn phải qua sông mới đi ngang.
- **Bên bị ăn quân úp không được biết đã mất gì.** Có nơi cho cả hai bên xem; ở đây theo luật chỉ người ăn được xem.
- **Tốt cũng úp**, ở cả cờ vua. Tốt lật lên ở hàng cuối thì thành Hậu ngay, vì nó không còn nước nào khác.
- **Vua hở vì quân vừa lật thì bị ăn là thua.** Không ai biết trước quân lật ra gì, nên không cấm nước đó được mà không làm lộ quân.
- **Ván trong phòng online xáo lại mỗi ván**, và số xáo không gửi cho ai.

## Không làm

- **Cờ úp nửa bàn** (banqi: 32 quân úp trên nửa bàn, lật quân là một nước). Đó là một trò khác với luật ăn theo cấp bậc; muốn có thì làm thành một roadmap riêng.
- Không nhận FEN hay thế cờ xếp tay cho ván cờ úp: thế viết sẵn không nói được quân nào nằm dưới mà không làm lộ nó.
