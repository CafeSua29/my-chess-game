# Roadmap 35 — Bàn lục giác và bàn Tam Quốc đủ luật, ván của phòng lưu được, hòa vì không đủ quân, bot

User yêu cầu (22/12/2026), không cần chốt:

> làm nốt các việc còn lại đi

Đây là các mục "Để lại" của roadmap [06](06-ui.md), [15](15-nhieu-nguoi-choi.md), [29](29-viec-con-lai.md), [32](32-viec-con-lai-2.md), [33](33-ban-do-va-ban-cua-co-khac.md) và bảng "Ý tưởng chưa xếp lịch" mà Claude làm được một mình. Hai việc khác trong bảng đó do hai phiên khác làm sau roadmap này: hàng quân và lượng địa hình trên các bàn khác (roadmap 36), Cờ Tư Lệnh với quân của cờ khác (roadmap 37).

## Thiết kế

| Việc | Cách làm | Luật |
|---|---|---|
| A. Khoảng cách đúng theo hình bàn | "Quanh nó", "cách n bước" hỏi `Variant::apart`: ô lục giác có sáu ô kề, bàn Tam Quốc kề nhau qua sông. Bảng tính sẵn lúc dựng biến thể | [game.md](../rules/players.md#nhiều-người-chơi-bàn-nhiều-hình), [map.md](../rules/map-boards.md#bàn-lục-giác) |
| B. Bàn Tam Quốc | Ghép được mai phục, rừng, tháp canh, bom, nguyên tử, cổng; mọi loại cờ; bộ quân và cấm quân cho ba nước | [prepare.md](../rules/prepare.md#bàn-tam-quốc), [map.md](../rules/map-boards.md#bàn-tam-quốc) |
| C. Bàn lục giác | Mọi loại cờ, trộn loại cờ, "Hai bên khác quân"; 32 quân mới (họ `hex_arcane`, `hex_legion`, `hex_eastern`); hai người thì chiếu hết | [pieces.md](../rules/pieces.md), [game.md](../rules/players.md#nhiều-người-chơi-bàn-nhiều-hình) |
| D. Hòa vì không đủ quân | Cờ vua thuần: hai bên không còn chiếu hết được thì hòa ngay (`material`) | [game.md](../rules/game.md#luật) |
| E. Phòng online | Người mở phòng lưu được ván, hôm khác mở phòng mới chơi tiếp (`ResumeRoom`); đồng hồ chờ người mất kết nối tối đa 2 phút | [game.md](../rules/match.md#lưu-ván) |
| F. Bot | Trong sương với hơn hai người: nhớ và đoán từng đối thủ. Gợi ý kèm khả năng thắng (`Hint.chance`) | [bots.md](../rules/bots.md#nhiều-người-chơi) |
| Giao thức | v31, file lưu `version` 8, PGN `Edition "35"` | [protocol.md](../protocol.md) |

Ván lưu, PGN cũ chơi lại đúng luật lúc chúng được chơi (`Choices.legacy_rules`): khoảng cách lục giác đo theo lưới vuông, bàn lục giác hai người là bắt vua, không hòa vì thiếu quân.

## Tiến độ

Xong 22/12/2026.

- **A**: lỗi cũ tìm ra khi làm: trên bàn lục giác, vụ nổ, tháp canh, hào quang và dò đo theo lưới vuông lưu bàn nên lan tới tám ô, có ô cách nhau hai bước. Nay đúng sáu ô.
- **B**: bàn Tam Quốc từ 8 cách chơi thành mọi cách chơi hợp với ba người, trừ dòng chảy và sự kiện địa hình. Quân bốc thăm và quân mang theo chỉ gồm quân tìm được đường qua sông.
- **C**: 32 quân lục giác: 12 huyền thuật, 11 quân đoàn, 9 phương Đông (tổng 396 quân). Mã cờ tướng có bản sáu chân, Pháo bắn theo đường của ô lục giác.
- **D**: chỉ khi chắc chắn không ai chiếu hết được nữa, nên hầu hết ván ghép không có luật này.
- **E**: lưu, đóng phòng, mở phòng mới từ file: mỗi người thấy đúng view, danh sách nước và đồng hồ cũ của mình. Mở file ấy như ván ở máy này bị từ chối.
- **F**: ba người trong sương, bot được 66,0% điểm trước hai `greedy` (cách cũ 39,2%, phần công bằng 33,3%). `crazyhouse`, `shogi`: cho quiescence xét nước thả chiếu thì yếu đi rõ (28,3%), nên bỏ; tìm chiếu hết trước khi nghĩ thì hơn bản không có (63,8% và 64,1%). Test bàn đoán tìm ra một lỗi cũ của bot trong sương: quân hết chỗ đứng được đặt vào ô bot đang thấy là trống.
- **Lỗi cũ tìm ra khi xem ảnh e2e**: trên bàn Tam Quốc, quân vẽ hình (Staunton, huy hiệu) và ảnh bot vẫn mặc ba màu trắng, đen, đỏ của bàn cờ vua, nên quân trắng là Thục mà quân đỏ là Ngô. Nay mặc màu của nước mình. Trong "Ván đã lưu", ván ghép hiện mã (`classic-square-8`); nay hiện tên như lúc chơi (`ModeDef::title_on`).

### Cách hiểu của Claude

- **Hòa vì không đủ quân chỉ ở cờ vua thuần**: có địa hình, thả quân, luật ghép hay quân lạ thì không xét, vì không tính chắc được là không thể chiếu hết. Hai Mã với một Vua không hòa ngay (vẫn chiếu hết được nếu bên kia đi sai), như FIDE.
- **Hết giờ khi đối thủ chỉ còn một mình Vua thì hòa**, không thua.
- **Bàn lục giác hai người là chiếu hết**, như cờ Gliński, trừ khi có sương, mai phục hay quân có kỹ năng không đi cùng chiếu hết. Hơn hai người vẫn là bắt vua.
- **Đồng hồ chờ tối đa 2 phút mỗi người cho cả ván**, không hồi lại: đủ cho một lần rớt mạng, không đủ để rút dây mà nghĩ thêm mãi.
- **Chỉ người mở phòng lưu được ván**, vì chỉ máy đó có cả ván. Khách cũ nhận lại ghế theo **tên**; tên lạ thì lấy ghế trống đầu tiên. Không xem được bàn của người kia khi ván chưa xong.
- **Bàn Tam Quốc giữ hai chỗ không có**: sự kiện địa hình và dòng chảy, vì ba nửa bàn quay đầu vào nhau nên dòng chảy không có một hướng. Thế cờ xếp tay vẫn chỉ cho hai người.

## Để lại

- ~~Thế cờ xếp tay cho ba người trở lên~~: xong ở [roadmap 39](39-viec-con-lai-3.md).
- ~~Người xem trong phòng online~~: xong ở [roadmap 39](39-viec-con-lai-3.md).
- ~~Dòng chảy và sự kiện địa hình trên bàn Tam Quốc~~: xong ở [roadmap 39](39-viec-con-lai-3.md), hướng tính theo chủ của mỗi nửa bàn.
- ~~Bàn Cờ Tư Lệnh với quân của cờ khác~~: xong ở [roadmap 37](37-quan-khach-va-ban-do-theo-seed.md). ~~Số hàng quân, hàng Tốt ngẫu nhiên, lượng địa hình trên các bàn khác~~: xong ở [roadmap 36](36-so-hang-quan-moi-ban-va-luong-dia-hinh.md).
- **Đo Elo với người thật** (ở biến thể khác `standard`: [roadmap 39](39-viec-con-lai-3.md)); **FSF trong các lần đoán của bot trong sương**: như roadmap 29.
