# Roadmap 36 — Số hàng quân và hàng Tốt ngẫu nhiên trên mọi bàn, chỉnh lượng địa hình

User yêu cầu (22/12/2026), không cần chốt: "làm nốt các việc để lại của roadmap 34 đi". Đó là ba mục "Để lại" của [roadmap 34](34-ban-do-ngau-nhien-va-luat-khong-dung-nhau.md).

## Việc đã làm

| Việc | Kết quả | Luật |
|---|---|---|
| 1. Số hàng quân trên mọi loại bàn | `ranks3` … `ranks7` có thêm trên bàn chữ thập, lục giác, và bàn của cờ khác (cờ tướng, janggi, shogi, chu shogi, makruk, shatranj, courier, Capablanca, Tam Quốc) khi bàn đủ sâu. Ba bàn mới đủ sâu: `cross-16`, `cross-16-3`, `hex-15` | [game.md](../rules/modes.md#cách-ghép) |
| 2. Hàng Tốt ngẫu nhiên trên mọi loại bàn | `front` có trên bàn lục giác (họ quân mới `hex_light`, 5 quân) và bàn của cờ khác, trừ `minishogi` và `commander` | [game.md](../rules/modes.md#cách-ghép), [pieces.md](../rules/pieces.md) |
| 3. Chỉnh lượng địa hình | Từng loại địa hình: không, ít, vừa, nhiều. Từng vật thể và cổng: 0 tới 3 mỗi bên. Dùng được khi đấu bot, nhiều người một máy và trong phòng online | [map.md](../rules/map.md#chỉnh-lượng-từng-thứ) |
| Giao thức | v32: `Preparation.map`; `ModeInfo.portals` thành số; `ModeInfo.portals_move`; `ModeTile.part`, `ModeTile.needs`. File lưu vẫn `version` 8, PGN vẫn `Edition "35"` | [protocol.md](../protocol.md) |

## Bàn nào nhận bao nhiêu hàng

| Số hàng | Bàn |
|---|---|
| 3 | `square-8`, `square-10`, `square-12`, `square-14`, `square-16`, `cross-16`, `cross-16-3`, `hex-11-3`, `hex-15`, `capablanca`, `courier`, `makruk`, `shatranj`, `shogi` |
| 4 | `square-10` tới `square-16`, `hex-15`, `janggi`, `xiangqi` |
| 5 | `square-12` tới `square-16`, `chu-shogi`, `kingdoms` |
| 6 | `square-14`, `square-16` |
| 7 | `square-16` |

Các bàn không nhận hàng thêm, kèm lý do host trả:

- `cross-12`, `cross-14`: đội quân sâu hơn góc cắt thì chạm nhau ở góc.
- `hex-11`, `hex-13-5`, `hex-13-6`: thêm một hàng thì hai đội quân đứng sát nhau.
- `minishogi`: 5 hàng, không còn chỗ trống.
- `commander`: đội quân Cờ Tư Lệnh không đứng thành hàng.

## Cách hiểu của Claude

- **"Hàng đầu vẫn là Tốt"** trên bàn của cờ khác là Tốt, Binh hay Lính của cờ đó. Các quân đứng rải rác phía sau (Pháo cờ tướng, Xe và Tượng shogi) giữ đúng ô; ô trống giữa hàng sau và hàng đầu được lấp bằng quân ở hàng sau cùng cột. Ô phía trước Tướng, và cột mà hàng sau để trống, là quân mạnh nhất của cờ đó.
- **Trên lục giác** đội quân không đứng thành hàng ngang. "Thêm một hàng" là Tốt tiến lên một ô và quân lấp vào ô Tốt vừa rời.
- **Thêm ba bàn mới** vì bàn chữ thập và lục giác cũ quá chật: `cross-16` có góc 4×4 (đội quân 3 hàng lọt giữa hai góc), `hex-15` có 169 ô.
- **Hàng Tốt của bàn cờ khác** bốc cả Tốt của cờ đó lẫn quân yếu của các loại cờ tùy biến, nhưng không bốc quân có phong cấp: hàng cuối của bàn cờ tướng, shogi không phải chỗ các quân đó phong.
- **Lượng địa hình** tính theo phần của từng loại, để tắt một loại không làm loại khác nhiều lên. "Nhiều" là gấp đôi, "Ít" là một nửa. Tổng địa hình không quá 50% số ô trống.
- **Vật thể và cổng tối đa 3 mỗi bên**; hết chỗ thì bớt cho cả hai bên như nhau.
- **Mỗi luật phải còn đặt thứ gì đó**: tắt hết thì bỏ luật đi cho đúng. Cần gạt và cửa phải có cả hai. Tháp canh chỉ tính khi có sương.
- **Sông không chỉnh được**: nó là một dòng liền, luôn nguyên vẹn.
- **Lựa chọn lượng được nhớ** cho ván sau, theo từng loại ô; bấm "Về như thường" để bỏ.

## Ván cũ

`version` của file lưu và `Edition` của PGN không tăng. Đã so bản cũ và bản mới trên 14 490 tổ hợp (chế độ × bàn × seed) cũ: ván nào trước đây ghép được thì nay ra giống hệt; chỉ khác ở những tổ hợp trước đây bị từ chối.

## Lỗi cũ tìm ra khi làm

- Test `a_random_colour_is_drawn_for_the_creator` nạp lại cả thư mục `data/` 40 lần, làm bộ test của host mất nhiều phút. Nay nạp một lần.

## Để lại

- ~~Bộ quân tự xếp, cấm quân và thế cờ trên bàn lục giác~~: xong ở [roadmap 39](39-viec-con-lai-3.md).
- ~~Lịch dời cổng (`portal_every`) và số chỗ cổng dời chưa chỉnh được~~: xong ở [roadmap 40](40-viec-con-lai-4.md).
