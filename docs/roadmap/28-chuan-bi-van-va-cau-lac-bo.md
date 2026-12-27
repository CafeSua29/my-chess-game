# Roadmap 28 — Chuẩn bị ván, mọi loại cờ một lần bấm, và những gì quanh ván cờ

User yêu cầu (21/12/2026), không cần chốt:

> thêm tất cả/tối đa có thể các tính năng như chess.com
>
> luật mới: mỗi quân cờ có điểm riêng theo độ mạnh/yếu, cho phép build bộ cờ của riêng mình trong 1 khoảng điểm nhất định (cái này bạn tự cân bằng) để mang vào các trận (các trận này có thể cho máy chơi cùng bộ cờ hoặc random)
>
> luật mới: cấm chọn chess piece (như tướng trong các game moba trước khi vào ván, nếu piece đang trong build thì phải đổi sang piece khác)
>
> bỏ cái checkbox ở đầu khi chọn luật hay loại cờ đi cho đỡ xấu
>
> portal random chứ ko cố định giữa bàn
>
> luật random chess piece nhưng quân 2 bên y hệt nhau, thêm opt random cả 2
>
> có 1 bug khi tôi test thử: wolf bên mình ko ăn đc nhưng wolf bên địch ăn đc wolf bên mình
>
> 1 luật cho chọn chess piece xuất hiện trong ván (chess piece nào xuất hiện, vị trí ở đâu như cờ thế) và chơi tiếp từ đó
>
> làm thêm cả bàn cờ tướng cơ bản, custom như đã làm với cờ vua […] (thêm luôn cả bot khó nhất (như stockfish) cho cờ tướng) (tôi muốn user có thể vào game và chơi các loại cờ mà game đã thêm như cờ vua, cờ tướng, shogi, ... cơ bản được)

## Thiết kế

| Phần | Cách làm |
|---|---|
| Bộ quân, cấm quân, thế cờ | `Choices` trong core (`choices.rs`), `compose_with`; host bốc và kiểm (`prepare.rs`); luật ở [prepare.md](../rules/prepare.md) |
| Hai bên khác quân | cách chơi `uneven`, tổng điểm lệch tối đa khoảng nửa Tốt |
| Cổng | hai đầu ở ô bất kỳ giữa hai đội quân, ảnh gương cũng là cổng; ván lưu cũ giữ cổng cũ |
| Lỗi Wolf | luật đúng, giao diện không nói lý do: thêm `Explain`, câu giải thích và viền ô của quân gây ra |
| Cờ tướng và cờ khác | 9 bàn có `base`, ghép được các cách chơi hợp với cờ đó, bộ quân, thế cờ; trang chọn ván bằng thẻ; bàn đường kẻ và bàn gỗ |
| Bot cờ tướng | Fairy-Stockfish ở mức 5 và 6 |
| Như chess.com | câu đố, luyện tập, xem lại ván, hạng, thống kê, thành tích, nhân vật của bot, nhắn tin, khai cuộc, đồng hồ tự đặt, 10 màu bàn, cờ mù: [club.md](../rules/club.md) |
| Giao thức | v24, ván lưu `version` 4 |

## Tiến độ

Xong 22/12/2026.

- **Lỗi Wolf**: Wolf hai bên ăn nhau như nhau (test). Lúc user gặp, Wolf địch đứng cạnh một quân hộ vệ (Guardian, Templar, Aegis), hoặc Wolf mình bị Gorgon, Immobilizer, Mesmer hay Warden làm tê liệt; bàn cờ không nói gì. Nay bấm vào quân không ăn được thì hiện câu giải thích và quân gây ra được tô đỏ.
- **Bot cờ tướng**: Fairy-Stockfish đã có sẵn trong game chơi cờ tướng với đủ sức ở mức 5 và 6. **Pikafish không được kèm** (từ [roadmap 47](47-ky-vien-va-pikafish.md) người chơi tự cài được): file mạng của nó chỉ cho dùng phi thương mại, còn game phát hành như một gói.
- **Điểm của quân**: `cost` trong file quân, đo bằng `chess-cli appraise`; số ở [pieces.md](../rules/pieces.md#điểm-trong-bộ-quân-cost).
- **339 câu đố** sinh bằng `chess-cli puzzles`, mỗi câu đúng một lời giải.

### Cách hiểu của Claude

- Mức điểm 70, 100, 130, 170% của bộ quân thường trên bàn đó. Quân mạnh bị giới hạn số con (từ 800 điểm: 1; từ 450: 2; từ 250: 4), và không đứng được ở hàng Tốt.
- Bộ quân lúc đầu là công khai kể cả khi có sương, vì cấm quân và "chơi cùng bộ quân" chỉ có nghĩa khi biết nó. Vị trí về sau vẫn bị che.
- Bot cấm quân mà không biết bộ quân của người chơi.
- Trong phòng online, bộ quân của chủ phòng là bộ của mọi người.
- Tốt và Binh của hàng đầu không cấm được.
- Ván tự chọn quân, cấm quân hay thế cờ không tính hạng.

### Để lại

- Những gì của chess.com cần server: tài khoản, bạn bè, câu lạc bộ, giải đấu, bảng xếp hạng, ghép cặp với người lạ, xem người khác chơi.
- ~~Khách trong phòng chưa mang được bộ quân riêng, và lượt cấm chưa có trong phòng.~~ Làm ở [roadmap 31](31-phong-mang-quan-va-cam-quan.md).
- ~~Cờ ăn hết để thắng (antichess)~~: đã làm ở roadmap 29.
- Giá quân đo với quân cờ vua trên bàn 8x8; bàn lớn và ván có sương có thể khác.
