# 51. Phiêu lưu: các chế độ PvE (leo tháp…), vật phẩm, di vật, thuốc, trang bị

**Trạng thái: XONG** 31/12/2026. User yêu cầu 27/12/2026: "game đang quá đơn điệu, tôi muốn làm thêm các mode chơi kiểu pve, roguelike leo tháp… (làm nhiều mode nhất có thể…), làm luôn cả các hệ thống item, relic, potion… đi kèm". Không có câu hỏi nào phải chốt; những chỗ Claude tự hiểu nằm ở cuối file. Giao thức v43; file lưu `version` vẫn 15 (trận đánh không lưu thành ván), lượt chơi ở `<saves>/quest.json` (`version` 1). Luật đầy đủ: [rules/quest.md](../rules/quest.md); nhật ký: [history/51-pve-roguelike.md](../history/51-pve-roguelike.md).

Tham khảo thể loại (Slay the Spire, The Ouroboros King…) chỉ lấy **cơ chế chung của thể loại**: bản đồ nhiều nhánh, đội quân lớn dần, di vật, thuốc, cửa hàng, trại nghỉ, sự kiện, trùm. Không lấy tên, nhân vật, hình, lời hay màn chơi của game nào; mọi tên và nội dung dưới đây là của game này.

## Ý chính

Một **hành trình** (run) là một chuỗi bước: trận đánh, trận tinh nhuệ, trùm, cửa hàng, trại nghỉ, sự kiện, kho báu. Người chơi mang theo một **đội quân** (tối đa 16 quân, một thủ lĩnh là quân royal), **di vật** (hiệu ứng suốt hành trình), **thuốc** (dùng một lần trong trận), **trang bị** (mỗi quân mặc một món), vàng và mạng.

**Mỗi trận là một ván cờ thật của game**: ghép từ một cách chơi có sẵn (`fog`, `terrain`, `objects`…) trên bàn 8x8 với hai đội quân, đấu với bot. Nhờ đó mọi luật, bản đồ, sương, mai phục, 412 quân và bot đã có đều dùng được, và các quy tắc bất biến (sương không rò rỉ, bot chỉ nhận view, luật nằm trong Rust) giữ nguyên.

## Các phần

| Phần | Ở đâu | Việc |
|---|---|---|
| Vật phẩm trong ván | `chess-core` (`items.rs`) | Hành động `use`: dùng một vật phẩm lên một ô, tốn cả lượt. Năm hiệu ứng: `summon`, `strike`, `tile`, `transform`, `charm` |
| Bộ máy hành trình | crate mới `chess-quest` (thuần, không I/O) | `Run`: bản đồ, đội quân, phần thưởng, cửa hàng, trại, sự kiện; `compose` dựng ván của một trận |
| Dữ liệu | `data/quest/*.toml` | 9 mode, 9 đạo quân, 24 di vật, 16 thuốc, 11 trang bị, 14 sự kiện, 22 kẻ địch, 12 đấu trường |
| Host | `crates/host/src/quest.rs` | Giữ `Run`, lưu `quest.json`, mở trận như một ván, ghi kết quả trận vào hành trình |
| Giao thức | v43 | `QuestCodex`, `QuestBegin`, `QuestState`, `QuestAct`, `QuestFight`, `QuestAbandon`; `PlayerView.items` |
| Giao diện | trang "Phiêu lưu" | Chọn mode và đạo quân, bản đồ, đội hình, trận, phần thưởng, cửa hàng, trại, sự kiện, kỷ lục |

## Chín mode

| Mode | Dạng | Điểm riêng |
|---|---|---|
| Leo tháp (`tower`) | 3 hồi x 6 tầng + trùm, bản đồ nhánh | Quân bị ăn nghỉ trận sau; 3 mạng |
| Đột kích (`sprint`) | 1 hồi x 4 tầng + trùm | Bản ngắn; 2 mạng |
| Tháp sương mù (`mist`) | như Leo tháp | Mọi trận có sương, mai phục, rừng |
| Sinh tử (`ironman`) | như Leo tháp | 1 mạng, quân bị ăn mất hẳn, bot nghĩ sâu hơn một bậc |
| Vô tận (`endless`) | đường thẳng, không có hồi cuối | Địch mạnh dần; kỷ lục là số bước |
| Săn trùm (`bossrush`) | 6 trùm liên tiếp | Chọn thêm 3 quân lúc đầu |
| Đấu trường tuyển quân (`draft`) | đường thẳng 10 bước | Bắt đầu với thủ lĩnh và 2 lính, chọn 6 lần một trong ba quân |
| Thủ thành (`siege`) | đường thẳng 11 bước | Địch đông gấp đôi; thắng bằng cách **trụ đủ số lượt** |
| Thử thách hằng ngày (`daily`) | 2 hồi x 5 tầng | Seed là ngày: ai cũng gặp cùng hành trình |

Mode là dữ liệu: thêm mode = thêm một mục `[[mode]]`.

## Luật của hành trình

- **Bản đồ**: mode nhánh có 2–4 bước mỗi tầng, mỗi bước nối sang 1–2 bước tầng trên; tầng đầu toàn trận đánh, tầng cuối toàn trại nghỉ, giữa có ít nhất một cửa hàng và một trận tinh nhuệ, trên cùng là trùm. Mode đường thẳng đi theo `pattern`.
- **Trận**: kẻ địch bốc theo hồi; đội quân của nó bốc từ các họ quân của nó với sức mạnh theo độ sâu (`900 + 160 x số tầng đã qua`, tinh nhuệ x1,25, trùm x1,45). Bot: `greedy` ở ba tầng đầu, sau đó `alphabeta` sâu thêm một bậc mỗi ba tầng (tối đa bậc 3), tinh nhuệ và trùm thêm một bậc.
- **Thắng trận bằng cách ăn thủ lĩnh địch** (`capture_royal`) ở mọi đấu trường, kể cả đấu trường không sương: nhờ vậy mọi quân có kỹ năng và mọi thuốc đều dùng được (luật chiếu hết không đi cùng nhiều kỹ năng).
- **Thắng**: nhận vàng và chọn một trong ba chiến lợi phẩm (quân, thuốc, trang bị); tinh nhuệ thêm một di vật; trùm cho di vật của trùm và quân hiếm.
- **Thua**: mất một mạng, đánh lại chính kẻ địch đó (ván mới, seed khác). Hết mạng thì hành trình kết thúc.
- **Hòa**: không có chiến lợi phẩm, đi tiếp; hòa với trùm thì đánh lại, không mất mạng. Ở trận "trụ đủ lượt", hết số lượt là thắng.
- **Thương vong** (theo mode): `none` (quân bị ăn trở lại ngay), `wound` (nghỉ đúng một trận kế tiếp), `death` (mất hẳn). Thủ lĩnh không bao giờ tính. Tốt đã phong cấp tính là còn sống.
- **Cửa hàng**: 3 quân, 2 di vật, 3 thuốc, 2 trang bị, và mua mạng. **Trại nghỉ** (chọn một): nghỉ (hồi 1 mạng, chữa thương), luyện (một quân thành quân mạnh hơn, chọn một trong ba), pha thuốc, chiêu mộ một lính.
- **Sự kiện**: một đoạn lời và các câu trả lời; luôn có một câu không tốn vàng.
- **Đội hình**: 16 ô của hai hàng nhà; người chơi tự xếp. Đội hình để một bên ăn được thủ lĩnh bên kia ngay nước đầu bị từ chối: host bốc lại quân địch, vẫn không được thì báo người chơi đổi chỗ quân.

## Vật phẩm trong ván (core)

`VariantDef.items` khai báo vật phẩm; ai mang gì do authority trao (`GameState::equip`), không nằm trong biến thể. Dùng một vật phẩm là một **hành động** `use` (`Move { from = to = ô đích, promotion = id vật phẩm, action = "use" }`), tốn cả lượt như mai phục.

| Hiệu ứng | Ô đích | Việc |
|---|---|---|
| `summon { piece }` | ô trống cạnh quân royal của mình | đặt một quân |
| `strike { max_value }` | quân địch đang thấy, không royal, giá trị tối đa `max_value` | quân đó chết (qua `settle`) |
| `tile { tile }` | ô trống, ô thường, đang thấy | ô thành loại ô đó |
| `transform { piece, max_value }` | quân mình, không royal, giá trị tối đa `max_value` | quân đó thành loại `piece` |
| `charm { max_value }` | như `strike` | quân đó đổi phe |

Không rò rỉ: ô đích chỉ tính trên bàn người dùng **tin** và phần họ **thấy**; túi đồ của đối thủ không có trong view; ô đích hóa ra có quân ẩn thì quân ẩn lộ ra, vật phẩm không mất, lượt vẫn mất (như thả quân). Chỉ chạy với `capture_royal`, hai người, không đi cùng thả quân, cờ úp, cờ nửa bàn, con vịt, hai bàn, Cờ Tư Lệnh, xếp quân trước ván: `Variant::build` từ chối kèm lý do.

## Di vật, trang bị

- **Di vật** chỉ có các loại hiệu ứng code biết (`RelicEffect`): vàng mỗi trận, phần trăm vàng, lãi, giảm giá, thêm lựa chọn, thêm ô thuốc, thêm mạng, hồi mạng sau trùm, quân tăng viện, thuốc có sẵn mỗi trận, địch yếu đi, bot địch nông đi, địch thiếu quân hàng đầu, đi lại, quân y, tiền thưởng theo quân ăn được, thưởng trận không mất quân.
- **Trang bị** biến quân mặc nó thành một loại quân riêng của ván (`<quân>__<trang bị>`): thêm tầm nhìn, dò mai phục, chống bom, chống dịch chuyển, giết quân ăn nó, nổ khi chết, hồi sinh, đi thêm sau khi ăn, thêm tag (`flying`), hay **đi thêm như một quân khác** (`moves_of`). Thủ lĩnh không mặc trang bị.

## Test bắt buộc

- core: mỗi hiệu ứng vật phẩm; từ chối khi sai ô, hết vật phẩm, sai luật thắng; **không rò rỉ** (túi đồ đối thủ, ô đích trong sương, quân ẩn ở ô đích); ván ngẫu nhiên có vật phẩm giữ bí mật.
- quest: mọi mode chơi tới cuối với lựa chọn ngẫu nhiên trên catalog thật; cùng seed cùng lựa chọn cho cùng hành trình; mọi trang bị mặc được cho mọi quân trong túi; thương vong đúng theo mode.
- host: một hành trình qua giao thức (bắt đầu, đi, đánh, thắng, nhận thưởng), lưu và mở lại giữa trận, thua trận mất mạng, bỏ trận là thua, view không lộ chỗ đứng của quân địch.
- app: vitest cho hàm thuần; e2e mở trang, bắt đầu hành trình, đánh một trận.

## Cách hiểu của Claude (đổi được)

- Dùng thuốc **tốn một lượt** (như mai phục), không phải miễn phí.
- Mọi trận thắng bằng ăn thủ lĩnh, không chiếu hết.
- Quân bị ăn ở Leo tháp chỉ **nghỉ một trận**, không chết; mất hẳn chỉ ở Sinh tử.
- Thua một trận thì đánh lại trận đó chứ không đi tiếp.
- Bàn của mọi trận là 8x8.
- Bot không bao giờ dùng thuốc; chỉ người chơi có.
- Trận đang đánh không có gợi ý, máy giúp hay bàn phân tích; xong trận thì xem lại và phân tích được. Đi lại chỉ nhờ di vật.
- Ở trận "trụ đủ lượt", ván hòa kiểu nào cũng tính là thắng.
- Quân lạ còn trên bàn cuối trận (bị biến đổi, bị thu phục) được tính thay cho quân đã mất của đội.
