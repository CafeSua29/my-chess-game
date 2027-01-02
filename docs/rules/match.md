# Quanh một ván: đồng hồ, hòa, xem lại, phân tích, nhập ván, lưu ván

## Đồng hồ

Roadmap 06. Đồng hồ là của host (`crates/host/src/clock.rs`), core không biết thời gian (quy tắc bất biến 2).

- Thời gian: `initial_ms` từ 10 giây tới 3 giờ, cộng thêm `increment_ms` tối đa 60 giây sau mỗi lượt. Giao diện đưa 7 mức cộng giây: 1+0, 3+0, 3+2, 5+0, 10+0, 15+10, 30+0, vài mức có trễ và byoyomi, và mức tự nhập; mặc định không tính giờ.
- **Lượt đầu của Trắng không tính giờ** và không được cộng thêm; đồng hồ Đen bắt đầu chạy khi Trắng đi nước đầu. Sau đó mỗi lượt trừ thời gian đã dùng rồi cộng `increment_ms`. Một **lượt** nhiều nước chỉ tính một lần, khi lượt xong.
- Đấu bot: thời gian bot nghĩ trừ vào đồng hồ của bot. Bot có thể hết giờ.
- Host xét hết giờ khi nhận `MakeMove`, `GetView` hay khi bot đi. Giao diện tự đếm lùi từ `ClockView` và gửi `GetView` khi một bên chạm 0; host mới là bên quyết định (giao diện không tự kết thúc ván). Nước đi tới sau khi giờ đã hết thì không được đi: ván kết thúc `timeout` và response vẫn là `View` (kèm `outcome`).
- Ván kết thúc (bất kỳ lý do nào) thì đồng hồ dừng.
- **Trễ** (`delay_ms`, roadmap 45, kiểu Mỹ): đầu mỗi lượt đồng hồ đứng yên bấy lâu rồi mới chạy; phần không dùng thì mất, không cộng dồn. Tối đa 60 giây.
- **Byoyomi** (`byoyomi_ms`, `periods`, roadmap 45, kiểu shogi và cờ vây): hết thời gian chính thì có `periods` kỳ (1 tới 10), mỗi kỳ từ 5 giây tới 10 phút. Đi xong trong một kỳ thì không mất gì; nghĩ quá một kỳ thì mất kỳ đó; hết kỳ cuối là hết giờ. Thời gian chính được bằng 0. `ClockView.periods` là số kỳ còn lại sau kỳ đang dùng.
- **Chấp giờ** (`odds = { color, initial_ms }`, roadmap 45): một bên bắt đầu với thời gian khác. Ở ván trên một máy viết trong đồng hồ; trong phòng thì theo người, vì hai bên đổi màu sau mỗi ván ([prepare.md](prepare.md#chấp-trong-phòng)).
- **Tạm dừng** (`Pause`, roadmap 45): chỉ ván ở máy này. Đồng hồ đứng, không ai đi được nước nào, bot cũng vậy; giao diện che bàn. `ClockView.paused` nói ván đang dừng.
- **Hơn hai người** (roadmap 24): mỗi người một đồng hồ, chạy theo lượt, bỏ qua người đã bị loại. Ai hết giờ thì **bị loại** (như đầu hàng), đồng hồ chạy tiếp cho người sau, tới khi còn một người.
- **Người đang mất mạng** (roadmap 35, phòng online): tới lượt một người đã mất kết nối thì đồng hồ của người đó **đứng lại**, tối đa 2 phút cho cả ván (`MAX_AWAY_MS`, mỗi người một phần riêng); hết phần đó thì đồng hồ chạy như thường. Quay lại thì chạy tiếp từ chỗ đứng. Phần chờ còn lại không hồi lại, và đi lại nước cũng không trả lại, nên không ai rút dây mạng để nghĩ thêm được quá 2 phút. `ClockView.waits_ms` nói còn chờ bao lâu; cả hai bên đều thấy.
- Online: đồng hồ chạy trên host của máy tạo phòng; khách mất kết nối thì đồng hồ của khách vẫn chạy.

## Đề nghị hòa, đi lại, xem lại ván

Roadmap 16, 17. Tất cả nằm ở host (`crates/host/src/game.rs`, `Match`); core chỉ có `agree_draw` và `revealed_view`.

- **Đề nghị hòa** (mọi số người từ roadmap 17): ván hòa thỏa thuận khi **mọi người còn trong ván** đồng ý. Mỗi người một lời đề nghị mỗi lượt của mình (đề nghị lại phải đi một nước trước); lời đề nghị của mình đang chờ thì không đề nghị thêm. Trong phòng online lời đề nghị đứng (`Snapshot.draw_offer { by, agreed }`); người kia đồng ý bằng `OfferDraw`, từ chối bằng `DeclineDraw`, và người **chưa đồng ý** đi xong một lượt là từ chối ngầm (người đã đồng ý đi nước thì lời đề nghị vẫn đứng, để ván ba người đợi được người thứ ba). Đấu bot: mọi bot trả lời ngay theo view của nó ([bots.md](bots.md), mục "Đề nghị hòa"); một bot từ chối là lời đề nghị mất. Hòa thì đồng hồ dừng. Ván lưu ghi `outcome` hòa thỏa thuận và nạp lại đúng như thế.
- **Đi lại** trong ván ở máy này: bỏ lượt cuối của người chơi cùng mọi nước bot đi sau nó, kể cả khi ván đã kết thúc bằng đầu hàng hay luật hòa (đầu hàng cũng được rút lại). Ván thua vì hết giờ thì không đi lại được. Host dựng lại ván từ đầu và chơi lại các nước còn giữ (như nạp ván lưu), nên bot nhớ ván đúng như nó đi bây giờ; đồng hồ giữ thời gian đang hiện và chạy tiếp cho bên tới lượt.
- **Xin đi lại** trong phòng online (roadmap 17; mọi số người từ roadmap 24): `Takeback` là lời xin (`Snapshot.takeback_offer { by, agreed }`), người khác `Takeback` là đồng ý (cần mọi người còn trong ván), `DeclineTakeback` là từ chối, có người đi một lượt là từ chối ngầm. Đồng ý thì ván bỏ lượt cuối của người xin (cùng mọi nước đi sau nó) như khi đấu bot, đồng hồ giữ thời gian đang có. Mỗi lượt của mình xin một lần; ván đã kết thúc thì không xin được.
- **Xem lại ván**: `GetPosition { turn }` trả thế cờ sau `turn` lượt đầu của danh sách nước người đó thấy. Khi ván còn chơi, đó đúng là view người đó đã nhận ở cuối lượt ấy (sương, quân ẩn như lúc đó, không có nước hợp lệ); khi ván đã kết thúc, đó là bàn thật không sương (như view cuối ván). Host chơi lại từ đầu, có điểm lưu mỗi 32 nước nên ván dài vẫn nhanh. Chi tiết về sương: [fog.md](fog.md), mục "Xem lại ván".
- **Gợi ý** (chỉ đấu bot, khi tới lượt người): một bot `alphabeta` 1 giây chọn nước từ view của người chơi ([bots.md](bots.md), mục "Gợi ý").

## Phân tích sau ván, bàn phân tích

Roadmap 17 (`crates/host/src/analysis.rs`). Cả hai tìm kiếm trên **bàn thật**, nên chỉ mở khi không còn gì bị che: ván đã kết thúc, hoặc ván đấu bot ở máy này không có sương, không có mai phục (`Snapshot.analysis`). Ván mấy người cũng được (roadmap 32).

- **Chấm từng lượt** (`AnalyzeGame`): mỗi thế trong ván được tìm kiếm alpha-beta 40 000 nút (giới hạn nút, không giới hạn giờ: cùng ván thì cùng kết quả; host nhớ thế đã chấm). Điểm `before` là điểm của thế trước lượt theo người đi, `after` là điểm sau lượt theo cùng người đó. Người đi đúng nước máy chọn: **nước hay nhất** (`best`); không thì xét số điểm mất `before - after` (lời không tính): 0–50 **tốt**, 51–100 **thiếu chính xác**, 101–300 **sai lầm**, hơn 300 **sai lầm nghiêm trọng**. Lượt nhiều nước chấm cả lượt, nước tìm kiếm thích là bước đầu. Thế đã thắng hay thua là ±10 000. Giao diện hỏi từng đợt 4 lượt, hiện tiến độ, rồi tô màu từng nước trong danh sách (`?!`, `?`, `??`), đếm theo người chơi và hiện nước nên đi ở lượt đang xem.
- **Dấu của lượt và giai đoạn** (roadmap 65, v52; `mark_of_best`, `lets_go`, `phase` trong `analysis.rs`). Ở ván hai người, lượt chỉ có một nước còn có thể mang một dấu (`TurnAnalysis.mark`); ngưỡng tính theo **cơ hội thắng** `100 / (1 + e^(-0,004 × điểm))`:
  - Nước hay nhất mà sau đó người đi còn từ 45% trở lên: máy tìm thêm **nước tốt thứ nhì** (`Analyst::runner_up`: engine xin hai dòng, tìm kiếm của mình chấm lại từng nước khác; thế chỉ có một nước hợp lệ thì không có dấu). **Xuất sắc** (`brilliant`, viết `!!`): nước đó thí quân và nước thứ nhì chưa tới 90%. Thí quân (`sacrifices`) là quân vừa đi bị ăn được ở ô nó tới, và mất từ 200 điểm trở lên sau khi trừ quân nó vừa ăn và quân ăn lại được; nước ăn mà bên ăn mất Vua thì không tính. **Nước duy nhất** (`great`, viết `!`): nước thứ nhì kém cơ hội trước lượt từ 15 điểm phần trăm; nước ăn lại đúng quân vừa đi tới ô đó thì không tính, vì ai cũng thấy.
  - **Bỏ lỡ** (`miss`, viết `×`): lượt liền trước của đối thủ là sai lầm hay sai lầm nghiêm trọng, người đi mất từ 10 điểm phần trăm nhưng không đứng kém hơn trước nước sai đó. Kém hơn thì đó là lỗi của chính họ, giữ mức đánh giá thường.
  - Nước hay nhất không có dấu viết `★`. Ván hơn hai người và lượt nhiều nước không có dấu.
  - **Giai đoạn** (`TurnAnalysis.phase`): tàn cuộc khi giá trị các quân không phải Vua còn trên bàn từ 40% lúc đầu trở xuống; không thì 10 vòng đầu là khai cuộc, sau đó là trung cuộc. Tính trên bàn thật, nên chỉ có khi phân tích mở.
- **Ai chấm** (roadmap 40): biến thể Fairy-Stockfish chơi được ([fsf.md](fsf.md#máy-phân-tích)) thì engine đó chấm, 80 000 nút mỗi thế, vì nó mạnh hơn tìm kiếm của mình; còn lại, hay khi không có engine, là `alphabeta`. Tổng kết ghi "Máy chấm: Fairy-Stockfish." (`Analysis.by`). Cả ván chỉ một máy chấm: engine hỏng giữa chừng thì chấm lại từ đầu bằng tìm kiếm của mình.
- **Bàn phân tích** (`AnalysisStart { turn }`…): bàn riêng của mỗi người, bắt đầu từ thế sau `turn` lượt, lộ hết, đi được cho cả hai bên (luật như ván thật), lùi lại, hỏi nước hay nhất (`AnalysisBest`, cùng máy chấm). Ván thật không đổi; trong lúc đang đấu bot, mở bàn phân tích không làm bot đi.
- **Ván hơn hai người** (roadmap 32): điểm của một người là phần hơn của người đó so với **trung bình các đối thủ còn trong ván**, cộng phần tìm kiếm thấy được (tìm kiếm paranoid: mọi người khác cùng chống lại người đi). `before`, `after` tính theo người đi của lượt đó, nên mức đánh giá không đổi nghĩa. Biểu đồ vẽ một đường cho mỗi người. Vì tìm kiếm coi mọi người khác là liên minh, điểm hơi bi quan so với ván thật.
- **Ván trong sương, có mai phục**: không phân tích được khi đang chơi (tìm kiếm trên bàn thật sẽ lộ quân); ván đã kết thúc thì được.

## Nhập PGN, FEN

Roadmap 17 (`crates/host/src/import.rs`, request `ImportGame`). Nội dung dán vào là:

- **FEN**: từ đầu tiên có dấu `/` (`rnbqkbnr/pppppppp/…`) và không bắt đầu bằng `[`. Đọc dòng đầu. Biến thể mặc định `standard`.
- **PGN**, header tùy chọn: `VariantId` (Fog Chess ghi khi chép PGN), `Mode`, `Board`, `Seed` (ván của chế độ ghép: dựng lại đúng biến thể, bàn và bản đồ), `Variant` (id hoặc tên biến thể), `FEN` (thế bắt đầu), `Prepare` (roadmap 28: bộ quân, quân cấm hay thế cờ đã chọn, JSON). Không có header nào nói biến thể thì là `standard`. Phần nước bỏ số thứ tự, kết quả (`1-0`…), chú thích `{…}`, `(…)`, `;`, `$n`. Mỗi nước so với danh sách nước hợp lệ ở thế đó theo cách danh sách nước viết; chấp nhận `0-0`, `e8Q`, thiếu hay thừa dấu `+ # ! ?`, thừa chữ phân biệt, nước thả viết `N@e4`, `@e4` hay `P@e4` (Tốt). Nước "?" (nước bị che của ván trong sương) không chơi lại được: báo lỗi nêu nước thứ mấy. Việc dừng sớm một lượt nhiều bước không được ghi: gặp nước của bên kia thì host tự dừng lượt đó, còn nếu nó là lượt cuối của PGN thì lượt vẫn mở và bên đó đi tiếp được.
- **PGN của chương trình khác** (roadmap 29): tên biến thể so không phân biệt hoa thường với id, tên tiếng Việt, tên tiếng Anh, rồi với bảng tên của chương trình khác (`import::other_name`: `Chess960`, `Fischerandom` → `standard`; `King of the Hill` → `hill`; `Three-check`, `3check` → `three-check`; `Chinese Chess` → `xiangqi`; `Korean chess` → `janggi`; `Thai chess` → `makruk`; `Japanese chess` → `shogi`); header `Game` của chương trình cờ tướng (`[Game "Chinese Chess"]`) cũng được đọc. Chữ trong FEN mà biến thể không có được đổi theo chữ quen dùng (`plain_fen`: `n` là Mã, `b` là Tượng, `k` là Tướng, `p` là Tốt của cờ tướng và janggi), ô nhập thành kiểu Shredder-FEN (`HAha`, chữ là cột của Xe) đổi thành `KQkq` theo vị trí Vua. Nước viết theo ô (`g1f3`, `h2-e2`, `e7e8q`, như engine UCI và ICCS) được so **trước** cách so lỏng (nếu không, `g1f3` bị đọc thành nước Tốt `f3`); không chữ phong cấp thì là nước không phong. Cờ tướng viết kiểu **WXF** (`C2.5`, `H8+7`, `R9.8`; `B`/`E` là Tượng, `N`/`H` là Mã, `=` như `.`; hai quân cùng loại cùng cột viết `+R`/`R+` cho quân trước, `-R`/`R-` cho quân sau) được dịch trên bàn 9x10: cột tính từ tay phải mỗi bên, `+`/`-` là tiến/lùi, số sau là số hàng (Tướng, Xe, Pháo, Tốt đi thẳng) hay cột đích. **Chess960** (roadmap 32): header nói Chess960, hay FEN có quyền nhập thành mà Vua, Xe không ở ô quen thuộc, thì ván là `standard` với `fischer_castling`; `O-O` đi đúng luật Chess960. Từ **ba Tốt cùng cột** trở lên (cờ tướng, roadmap 32), WXF đánh số Tốt từ con gần nhà của người đi nhất: `35+1` là Tốt thứ 3 của cột 5 tiến 1; `+P`, `-P` là Tốt đi xa nhất và Tốt gần nhà nhất.

Ván nhập thành **ván đấu bot** với bot, mức đang chọn trong cài đặt; người cầm bên tới lượt hoặc bên đã chọn; bot đi ngay nếu tới lượt nó. Ván nhập có thể lưu, đi lại, phân tích như ván thường.

## Lưu ván

Roadmap 06. Lưu được ván ở máy này (đấu bot hay nhiều người chung máy) và, từ roadmap 35, ván của phòng online ở máy mở phòng; host ghi file JSON vào thư mục `--saves` (`crates/host/src/saves.rs`):

```json
{
  "format": "fog-chess-save",
  "version": 13,
  "name": "Ván thử",
  "saved_at": 1765800000,
  "variant": "fog",
  "mode": "fog",
  "board": "square-10",
  "human": "White",
  "bot": "alphabeta",
  "level": 4,
  "seed": 42,
  "clock": { "control": { "initial_ms": 180000, "increment_ms": 2000 }, "left_ms": [171000, 175500] },
  "moves": ["e2e4", "e7e5", "g1f3"],
  "outcome": { "type": "Win", "winner": "Black", "reason": "resignation" }
}
```

- `mode`, `board` (roadmap 14) chỉ có khi ván là một chế độ trên một bàn; khi đó `variant` là id của biến thể ghép (`fog-square-10`) và nạp ván ghép lại từ `mode`, `board`, `seed`.
- `moves` là mọi nước của cả hai bên theo ký hiệu ở mục "Ký hiệu" của [game.md](game.md) (kể cả `*ambush`, `*stop`, `=knight*drop`, `=queen`). Nạp ván là **chơi lại từ đầu** với cùng biến thể, bot, cấp và seed, nên bot ở ván nạp có cùng trí nhớ như lúc lưu. Một nước không chơi lại được (dữ liệu quân hay biến thể đã đổi) → `Error` nêu số nước.
- `clock` (khi ván có giờ): thời gian còn lại lúc lưu; đồng hồ chạy lại từ đó khi nạp. `outcome` chỉ cần cho kết thúc không phải nước đi (đầu hàng, hết giờ, phân xử, hòa thỏa thuận); `clock`, `outcome` vắng khi không có.
- `version` 2 (roadmap 24): `people` là mọi màu do người cầm (vắng khi chỉ có `human`; `human` là người đang ngồi), `bots` là các ghế có bot khác `bot`, `level`; `moves` có thêm chỗ một người rời ván giữa chừng (`"resign:Red"`, `"timeout:White"`), để nạp lại loại đúng người đúng chỗ; đồng hồ là `left_ms` theo thứ tự lượt. File `version` 1 vẫn nạp được.
- `version` 3 (roadmap 27): `series` (`{ "game": 2, "earlier": [200, 0] }`) khi ván thuộc một trận hai lượt: ván thứ mấy và điểm Trắng, Đen của ván này mang từ ván trước. Vắng ở ván lẻ; file cũ nạp như ván lẻ. `series` ở biến thể không tính điểm → từ chối.
- `version` 4 (roadmap 28): `prepared` (`bans`, `armies`, `position`), những gì đã chọn trước ván, đúng quân đã bốc. File cũ của ván ghép nạp với cách đặt cổng cũ (`legacy_portals`), nên bản đồ không đổi.
- `version` 5 (roadmap 32): ván có cách chơi `shuffle` nhập thành theo luật Chess960; `prepared.fischer_castling` khi ván nhập từ thế Chess960. File cũ hơn của ván ghép nạp với luật nhập thành cũ (`prepared.legacy_castling`).
- `version` 6 (roadmap 33): bàn của cờ khác ghép sương mù, mai phục hay rừng giữ cách xếp quân và điểm quân còn lại của cờ đó (janggi). File cũ hơn của ván ghép nạp như lúc lưu, không có hai luật này (`prepared.legacy_lineups`). Nhập PGN của ván ghép thử lần lượt luật mới, rồi `legacy_lineups`, rồi thêm `legacy_castling`, rồi thêm `legacy_portals`.
- `version` 7 (roadmap 34): bản đồ của ván ghép và của biến thể `[scatter]` đặt ở chỗ ngẫu nhiên trên cả bàn. File cũ hơn nạp với bản đồ đối xứng lúc lưu (`prepared.legacy_maps`). PGN chép ra có header `[Edition "34"]`; PGN không có header đó thì được thử với bản đồ cũ trước (rồi các cách cũ hơn nữa như trên), không được mới thử cách hiện nay.
- `version` 8 (roadmap 35): `room` (`{ "creator": "White", "guests": [{ "color": "Black", "name": "…" }] }`) khi ván là của một phòng online: ai cầm màu nào, tên khách. File cũ hơn nạp với luật cũ (`prepared.legacy_rules`): khoảng cách trên bàn lục giác đo theo lưới vuông, bàn lục giác hai người là bắt vua, không hòa vì không đủ quân. PGN chép ra có `[Edition "35"]`; PGN cũ hơn được thử với luật cũ trước.
- `version` 9 (roadmap 38): biển của Cờ Tư Lệnh ở bên phải Trắng. File cũ hơn nạp với biển bên trái (`prepared.legacy_sea`), nên nước, bộ quân và thế cờ trong file vẫn đúng ô; lưu lại thì vẫn là bàn cũ. PGN chép ra có `[Edition "38"]`; PGN ghi số nhỏ hơn mở với bàn cũ; PGN không có `Edition` thử bàn mới trước, không đi được mới thử bàn cũ.
- `version` 10 (roadmap 39): bộ quân bốc theo seed không còn ăn được Vua ngay nước đầu. File cũ hơn giữ bộ quân đã bốc (`prepared.legacy_starts`); PGN chép ra có `[Edition "39"]`.
- `version` 11 (roadmap 40): trên bàn Cờ Tư Lệnh, quân bốc theo seed gồm cả quân có cách riêng. File cũ hơn của ván ghép giữ túi quân cũ (`prepared.legacy_guests`), nên vẫn ra đúng bộ quân; PGN chép ra có `[Edition "40"]`, PGN cũ hơn cũng vậy.
- `version` 12 (roadmap 43): bàn tròn nhận mọi quân, và `byzantine` có đủ hai luật riêng. File cũ hơn của bàn tròn giữ túi quân và luật cũ (`prepared.legacy_round`). PGN chép ra có `[Edition "43"]`. PGN của bàn tròn không có `Edition` thì thử luật hôm nay trước, không khớp mới thử luật cũ.
- `deal` (roadmap 44, `version` không đổi): số dùng để xáo quân úp, khi khác `seed` (ván của phòng online). Vắng thì xáo bằng `seed`.
- `version` 13 (roadmap 45): `prepared.handicap` (ô đã bỏ quân), `watched` (chỉ có bot chơi), `clock.control` có thêm `delay_ms`, `byoyomi_ms`, `periods`, `odds` và `clock.periods` là số kỳ còn lại của từng người. Không có gì phải đổi khi nạp file cũ.
- `version` 14 (roadmap 46): `room.odds` (ai chấp ai những gì trong phòng). File cũ nạp như thường.
- `version` 15 (roadmap 50): cách chơi `ambush` thắng bằng chiếu hết. File cũ hơn của ván ghép giữ luật bắt Vua (`prepared.legacy_ambush`). PGN chép ra có `[Edition "50"]`; PGN ghi số nhỏ hơn mở với luật cũ, PGN không có `Edition` thử luật hôm nay trước.
- **Ván dở tự lưu** (roadmap 45): sau mỗi request làm ván ở máy này đổi, host ghi ván vào `autosave.json` trong thư mục lưu. Chưa có nước nào thì chưa ghi, nên ván dở trước đó vẫn còn. Ván xong thì file bị xóa. `Saves.current` là ván đó (không nằm trong `saves`); mở nó bằng `LoadGame` rồi đi tiếp thì vẫn ghi vào file này. File hỏng thì coi như không có. Ván trong phòng không tự lưu.
- `SaveInfo.origin` (roadmap 45): seed, chế độ, bàn và quân đã chấp, để ván mở lại chép ra PGN đúng như lúc mới chơi. Vắng khi header PGN không kể hết được: ván của phòng, ván nhập từ thế cờ, file cũ, hay ván có bộ quân, cấm quân, thế cờ riêng.
- **Ván của phòng** (roadmap 35): chỉ người mở phòng lưu được, vì chỉ máy đó có cả ván. Ván chưa xong mở lại bằng `ResumeRoom`: host mở **phòng mới** với mã mới, chờ khách cũ vào. Khách vào thì được trả đúng ghế có tên mình (không phân biệt hoa thường), tên lạ thì lấy ghế trống đầu tiên. Đủ người thì ván chạy tiếp từ nước cuối với đồng hồ lúc lưu; người mở phòng bắt đầu sớm thì bot ngồi vào ghế còn trống. Mở ván ấy như ván ở máy này (`LoadGame`) bị từ chối, vì người ngồi trước máy sẽ thấy bàn của cả hai bên. Ván của phòng đã xong thì mở ra xem lại được như mọi ván.
- File có cả nước của bot trong sương: nó nằm trên đĩa của người chơi và không bao giờ gửi ra giao diện (giao diện chỉ nhận `SaveInfo` và các `Snapshot` của ván chơi lại).
- `format` khác → không phải file lưu. `version` lớn hơn bản đang chạy → từ chối kèm lý do. Field lạ → từ chối (`deny_unknown_fields`). Tên file do host đặt (`save-<giây>.json`); request chỉ nhận tên dạng `[A-Za-z0-9_-]+.json`, nên không ra được ngoài thư mục lưu.
- Thư mục: `saves/` trong thư mục `userData` của Electron (`app.getPath('userData')`, trên Windows nằm dưới `%APPDATA%`), đổi bằng `FOG_CHESS_SAVES_DIR`.
