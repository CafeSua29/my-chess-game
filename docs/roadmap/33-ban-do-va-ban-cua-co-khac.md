# Roadmap 33 — Sông và cần gạt, bản đồ theo seed, bàn Tam Quốc, quân lục giác, janggi trong sương, bàn Cờ Tư Lệnh

User yêu cầu (22/12/2026), không cần chốt:

> làm nốt các việc còn lại/chưa làm đi

Đây là các mục "Để lại" của [roadmap 29](29-viec-con-lai.md) và [roadmap 30](30-co-tu-lenh-ghep-luat.md) mà [roadmap 32](32-viec-con-lai-2.md) không làm. Hai roadmap chia việc với nhau: roadmap 32 làm nhập thành Chess960, WXF, phân tích nhiều người, bot `crazyhouse`/`shogi`, bot trong sương với hơn hai người và FSF cho bốn luật; roadmap 33 làm sáu việc dưới đây. Luật ở các file `docs/rules/` được nêu trong bảng.

## Thiết kế

| Việc | Cách làm | Luật |
|---|---|---|
| 1. Sông, cửa và cần gạt | Cách chơi `river`: hai hàng sông chảy (`river_east`, `river_west`, như nước và trôi như dòng chảy), cùng hướng cho hai bên, chừa chỗ cạn; bàn vuông từ 10 hàng. Cách chơi `gates`: cần gạt và cửa mở mỗi nửa một ô, 15% cửa đóng; bắt vua | [map.md](../rules/map.md#sông-cửa-và-cần-gạt-của-ván-ghép) |
| 2. Bản đồ theo seed trong biến thể viết tay | Bảng `[scatter]` (`terrain`, `percent`, `objects`): ô rải giữa hai hàng quân trước, đối xứng gương, từ seed của ván (`Catalog::variant_for`). Biến thể `scattered`, `scattered-fog` | [map.md](../rules/map-boards.md#rải-địa-hình-theo-seed-scatter) |
| 3. Cách chơi trên bàn Tam Quốc | Bàn `kingdoms` (3 người, nền `three-kingdoms`): sương, địa hình, bắt buộc ăn, súng trường, hết nước là thua, đổi phe, bẫy, cửa và cần gạt; ô giống nhau trong ba nửa; ba nước giữ quân | [game.md](../rules/players.md#cờ-tam-quốc), [map.md](../rules/map-boards.md#bàn-tam-quốc) |
| 4. Quân tùy biến trên bàn lục giác | 12 quân họ `hex_fairy`; `custom` trên bàn lục giác bốc trong họ này | [pieces.md](../rules/pieces-list.md#hex_fairy-12) |
| 5. Janggi với sương, mai phục | Cách xếp Mã, Tượng công khai (`PlayerView.lineups`), điểm quân còn lại tính nhưng chỉ hiện khi hết ván; bot trong sương đặt quân ma theo cách xếp | [fog.md](../rules/fog.md#luật-thi-đấu-trong-sương), [game.md](../rules/game.md) |
| 6. Bàn Cờ Tư Lệnh với bộ quân, cấm quân, thế cờ | Chỉ quân của Cờ Tư Lệnh; ô biển, đất liền ở chỗ xuất phát chặn quân không đứng được (`Muster.barred`); nhóm `[[losses]]` chỉ giữ khi cả hai bên có quân của nó | [prepare.md](../rules/prepare.md#bàn-cờ-tư-lệnh) |
| Giao thức | v29: `PlayerView.lineups`; `PlayerView.points` rỗng giữa ván khi có gì bị che; ván lưu `version` 6 | [protocol.md](../protocol.md) |

## Tiến độ

Xong 22/12/2026. Làm trên một bản sao của repo trong lúc roadmap 32 chạy, rồi ghép vào sau khi roadmap 32 xong.

### Cách hiểu của Claude

- **Sông**: một con sông giữa bàn như cờ tướng, nhưng là ô thật: quân trượt vào phải dừng, cuối lượt trôi một ô theo dòng. Hai hàng cùng hướng để không bên nào được dòng chảy đẩy về phía mình; chỗ cạn ở cùng cột ở hai hàng để lội qua được trong hai nước. Bàn 8 hàng không có sông: hai hàng sông giữa hai hàng Tốt chỉ còn hai hàng trống.
- **Cửa và cần gạt**: đặt như vật thể của cách chơi `objects`, mỗi nửa một cần gạt và một cửa mở, phần còn lại là cửa đóng; ai gạt cần cũng đổi mọi cửa, cả cửa ở nửa bên kia. Luật cần gạt không đi với chiếu hết (một nước gạt có thể mở đường tới vua mà luật chiếu không xét trước), nên cách chơi này bắt vua.
- **Bản đồ theo seed**: không đổi biến thể viết tay sẵn có (ván lưu cũ không đổi bản đồ); hai biến thể mới dùng nó. Bản đồ của một ván là hàm của seed, như ván ghép, nên ván lưu, PGN, phòng online và xem lại ra cùng bản đồ.
- **Bàn Tam Quốc**: các luật "lan ra ô quanh" (rừng, tháp canh, bom, dòng chảy) đo theo cột, hàng; trên đường nối giữa ba nửa bàn chúng không có nghĩa rõ ràng, nên bị từ chối kèm lý do thay vì đoán. Mai phục bị từ chối vì cùng lý do (tầm dò của quân). Ba nước giữ quân của mình: bộ quân, cấm quân, thế cờ chưa có cách chia cho ba người.
- **Quân lục giác**: quân `custom` trên bàn vuông đi theo ô vuông, nên trên bàn lục giác cần quân riêng. 12 quân là các tổ hợp quen thuộc của fairy chess (Amazon, Chancellor, Archbishop, Long vương, Long mã, Kỵ sĩ đêm, Pháo…) viết theo tọa độ trục.
- **Janggi trong sương**: trong ván thật hai người chơi thấy nhau dàn quân, nên cách xếp là công khai. Điểm thì khác: biết điểm là biết quân nào ngoài tầm nhìn đã mất, nên chỉ hiện khi hết ván. Bỏ lượt vẫn được; hai bên bỏ lượt liền nhau thì ván hết và tính điểm. Ván lưu cũ (`version` < 6) của bàn `janggi` ghép sương nạp như lúc lưu (`legacy_lineups`).
- **Bàn Cờ Tư Lệnh**: quân cờ khác vẫn không đi chung được (không có luật chở, bắn, phòng không), nên bộ quân, cấm quân, thế cờ chỉ dùng quân của Cờ Tư Lệnh. Cấm cả hai Hải quân thì nhóm Hải quân không còn là điều kiện thua.

## Để lại

- ~~Bàn Cờ Tư Lệnh với quân của cờ khác~~: xong ở [roadmap 37](37-quan-khach-va-ban-do-theo-seed.md).
- ~~Bàn Tam Quốc: mai phục, rừng, tháp canh, bom, cổng; bộ quân, cấm quân, quân tùy biến cho ba nước~~: xong ở [roadmap 35](35-luc-giac-tam-quoc-va-phong.md). ~~Còn dòng chảy (không có một hướng trên ba nửa bàn quay vào nhau) và thế cờ xếp tay cho ba người~~: xong ở [roadmap 39](39-viec-con-lai-3.md).
- ~~Bàn lục giác: loại cờ `arcane`, `legion`, `eastern`, trộn loại cờ và `uneven`~~: xong ở [roadmap 35](35-luc-giac-tam-quoc-va-phong.md), 32 quân mới.
- ~~`[scatter]` với hơn hai người, bàn không vuông, sự kiện địa hình hay cổng dời chỗ~~: xong ở [roadmap 37](37-quan-khach-va-ban-do-theo-seed.md).
- ~~Sông trên bàn của cờ khác (cờ tướng đã có sông riêng; bàn 9 hàng của shogi thì lẻ)~~: shogi xong ở [roadmap 40](40-viec-con-lai-4.md).
