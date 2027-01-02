# Chuẩn bị ván: bộ quân theo điểm, cấm quân, thế cờ

Roadmap 28. Mọi thứ người chơi chọn **trước** ván ghép (`mode` + `board`), ngoài loại cờ, cách chơi và bàn. Code: `crates/core/src/choices.rs` (luật thuần), `crates/core/src/compose.rs` (`compose_with`), `crates/host/src/prepare.rs` (biến lời yêu cầu thành quân cụ thể), `app/src/renderer/src/shared/lib/prepare.ts` (đếm điểm trong lúc xếp; host luôn kiểm lại).

Giao diện gửi `Preparation` trong `NewGame.prepare`, `OpenRoom.prepare`, `PreviewGame.prepare`:

| Field | Nghĩa |
|---|---|
| `bans` | id các quân bị cấm |
| `budget` | mức điểm, phần trăm của bộ quân thường; vắng = 100 |
| `armies` | `[{ color, army: [{ square, piece }] }]`, ô viết theo phía Trắng dù ai cầm |
| `others` | bên không mang quân thì dùng gì: `same` (giống bộ đầu tiên được mang, mặc định), `random` (mỗi bên bốc một bộ khác nhau), `ordinary` (quân thường của bàn) |
| `position` | thế cờ xếp tay; không đi cùng các field khác |
| `handicap` | chấp quân (roadmap 45): các ô bị bỏ quân, xem [Chấp quân](#chấp-quân) |

Host biến nó thành `Choices` (đúng quân, đúng ô, đã bốc xong). Ván lưu và PGN giữ `Choices`, không giữ lời yêu cầu, nên đổi giá quân về sau không làm hỏng ván cũ.

## Bộ quân theo điểm

- Điểm của quân là `cost` trong file TOML, không có thì là `value` (100 = một Tốt); Vua 0 điểm. `value` là số bot dùng để tính nước, **không đổi nó để cân bằng**: sửa `cost`. Cách đo ở [pieces.md](pieces.md#điểm-trong-bộ-quân-cost).
- Mức điểm = phần trăm của bộ quân thường trên bàn đó, làm tròn lên nửa Tốt. Giao diện mời 70, 100, 130, 170%; host nhận 50 tới 200%.
- Bộ quân có nhiều nhất bằng số quân của bộ thường, mỗi quân một ô trong các ô xuất phát, đúng một quân vua.
- Quân từ 800 điểm: 1 con; từ 450: 2 con; từ 250: 4 con; rẻ hơn thì không giới hạn. Bộ thường được phép giữ số con nó vốn có.
- Hàng đầu (hàng Tốt, Binh) chỉ nhận quân tới 260 điểm (`FRONT_COST`), trừ quân của bộ thường ở đúng ô của nó. Quân mạnh ở hàng đầu ăn được quân địch trước khi bên kia kịp đi.
- Lúc bắt đầu không bên nào được bắt ngay vua bên kia (`check_start`); lỗi nói quân nào, ở ô nào. Bộ `random` bị vướng thì host bốc lại, tối đa 16 lần. Từ roadmap 39 mọi bộ quân **bốc theo seed** cũng phải qua kiểm này: bốc lại bốn lần (`OTHER_ARMIES`), vẫn vướng thì bỏ những loại quân ăn được Vua khỏi túi rồi bốc tiếp. Trước đó `arcane`, `legion`… trên bàn nhỏ có lúc cho Trắng ăn Vua ngay nước đầu. Ván lưu và PGN cũ vẫn ra đúng bộ quân cũ (`Choices.legacy_starts`).
- Quân được mang (`stands_alone`): tự đứng được, không cần quân, vùng hay loại ô mà biến thể không có; quân cần sương chỉ khi ván có sương; ván chiếu hết thì bỏ quân không ăn được vua. Bàn của cờ khác dùng quân của cờ đó và các quân hợp với nó.
- **Bộ quân lúc đầu là công khai**, kể cả ván có sương: `GameStart` trả thế ban đầu cho mọi người chơi. Trong phòng, bộ quân của chủ phòng là bộ của mọi người không tự mang ([Trong phòng online](#trong-phòng-online)).
- Không dùng được với cách chơi tự bốc hay xáo quân (`shuffle`, `uneven`, `front`: `ModeInfo.arranges`, `ArmyRules.builds = false`). Giao diện khóa các cách chơi đó khi đã tự xếp quân, và báo ở bước chuẩn bị khi đã chọn một cách chơi như thế (roadmap 34).
- Với `ranks3` … `ranks7` bộ thường là đội quân đã thêm hàng, nên có thêm ô xuất phát và mức điểm tăng theo (từ roadmap 36 cả trên bàn chữ thập và bàn của cờ khác).
- **Lượng địa hình** (`Preparation.map`, roadmap 36, [map.md](map.md#chỉnh-lượng-từng-thứ)) đi cùng được với mọi lựa chọn ở trang này: bộ quân, cấm quân, thế cờ, hay một mình. Chọn ở bước cách chơi, không ở bước chuẩn bị.
- Cấm quân vẫn dùng được với các cách chơi đó.
- **Tộc hệ** (`synergy`, roadmap 52, [synergy.md](synergy.md)): mốc tính trên bộ quân cuối cùng, kể cả bộ tự xếp và quân thế chỗ quân bị cấm. `ArmyRules.traits` cho màn xếp quân đếm mốc ngay khi xếp, theo bảng mốc của bàn đang chọn. Mốc không tốn điểm.
- **Bàn tròn** (roadmap 41): bộ quân riêng, cấm quân và thế cờ dùng được như trên bàn vuông; từ roadmap 43 mọi quân của bàn vuông đều đi vòng được, trừ quân nhập thành kiểu Chess960 ([game.md](players.md#bàn-tròn)).
- **Bàn lục giác** (roadmap 39): mang bộ quân riêng và cấm quân như mọi bàn. Ô xuất phát là các ô bộ thường đứng; "hàng đầu" ở đó là các ô của Tốt (`Muster.front`), vì đội quân không xếp thành hàng. Quân mang được là quân lục giác hợp với bàn. Ván ba, năm, sáu người: mỗi người một bộ, viết theo phía Trắng rồi quay sang góc của người đó.
- Ô quân xuất phát có loại ô của bàn cờ khác (biển, đất liền của Cờ Tư Lệnh) thì chỉ quân đứng được ở đó mới đặt vào được (`Muster.barred`, roadmap 33): lỗi nói quân nào không đứng được ở ô nào; bộ bốc ngẫu nhiên và quân thế chỗ quân bị cấm cũng tránh các ô đó.

## Cấm quân

Mỗi bên cấm lần lượt 0, 1, 2, 3 hay 5 quân (`banTurn`), như cấm tướng. Bot cấm bằng `DraftBan`: host đưa cho nó danh sách quân và các quân đã cấm, **không đưa bộ quân của người chơi**; nó chọn trong nửa đắt hơn của danh sách, thiên về quân đắt. Xong lượt cấm, ai có quân bị cấm trong bộ thì phải đổi quân khác trước khi bắt đầu; hết giờ không ép, ván chỉ mở khi bộ quân hợp lệ.

- Không cấm được vua và quân của hàng đầu bộ thường (Tốt, Binh): không quân nào thế được trên từng ấy ô.
- Tối đa 24 quân một ván (`MAX_BANS`).
- Ván không ai mang quân: loại cờ bốc quân thì tránh quân bị cấm; quân thường bị cấm thì thay bằng quân gần điểm nhất mà không đắt hơn.

## Chấp quân

Roadmap 45 (`Variant::with_handicap`). Người mạnh hơn bắt đầu thiếu một hay vài quân, còn lại ván như thường; ai cũng biết thiếu gì.

- Khác các lựa chọn khác ở trang này, `handicap` dùng được với **cả biến thể viết tay** (`variant`), không chỉ ván ghép. Đi cùng được với lượng địa hình; không đi cùng bộ quân, cấm quân hay thế cờ riêng.
- Từ chối kèm lý do: ô không có quân, ô có quân royal, bên bị bỏ hết quân, mất hết một loại quân mà luật bắt phải còn (`[[losses]]`, `[points]`), biến thể xếp quân trước ván (janggi), cờ úp. Phòng online không nhận `prepare.handicap`; nó có cách riêng, [bên dưới](#chấp-trong-phòng).
- Giao diện (`handicaps.ts`, `HandicapField.tsx`) đọc thế ban đầu do host gửi rồi mời các mức có tên của cờ vua (Tốt f, Mã, Tượng, Xe, Hậu, Xe và Mã…), cờ tướng (Mã, Pháo, Xe, Xe và Mã…) và shogi (Thương, Tượng, Xe, Xe và Thương, hai, bốn, sáu, tám quân); cờ khác thì mời từng loại quân có không quá hai con. Người chấp là bot hay người chơi. Chỉ mời ở ván hai bên, khi thế ban đầu không phụ thuộc seed.
- File lưu giữ `prepared.handicap`; PGN giữ trong header `[Prepare "…"]`, kể cả khi ván không có `Mode`, `Board`.
- Ván chấp quân không tính hạng và không có tên khai cuộc.

### Chấp nước

Roadmap 49 ("chấp tiên" của cờ tướng; `tempo.ts`, `TempoDialog.tsx`). Bên yếu hơn đi 1 tới 3 nước trước khi ván bắt đầu. Ở cờ tướng và cờ vua, ván trên một máy.

- Chỉ đi trên nửa bàn của mình, không ăn quân, không chiếu. Bot được chấp thì đi theo vài cách vào trận quen thuộc.
- Người chơi đi các nước đó trong một hộp riêng; host chỉ nhận thế cờ sau cùng (`prepare.position`) và kiểm như mọi thế xếp tay. Sau đó bên cầm quân tiên đi như thường.
- Đấu lại đổi bên thì các nước được soi sang bên kia. Ván không tính hạng.

### Chấp trong phòng

Roadmap 46 (`OpenRoom.odds`, `RoomOdds`). Trong phòng hai người đổi màu sau mỗi ván, nên lời chấp đi theo **người**, không theo màu: `creator` nói chủ phòng chấp hay khách chấp, `white` và `black` là những ô bỏ quân khi người đó cầm Trắng, cầm Đen.

- Chấp quân, chấp giờ (`initial_ms`: thời gian ban đầu của người chấp, thay cho của đồng hồ), hay cả hai.
- Chỉ ở phòng hai người. Từ chối kèm lý do: chỉ nêu ô cho một màu, ô không có quân của người chấp, phòng không có đồng hồ mà chấp giờ, đi cùng bộ quân riêng, cấm quân hay thế cờ, và mọi lý do của chấp quân ở trên. Kiểm cả hai màu ngay lúc mở phòng, nên ván đấu lại không thể hỏng giữa chừng.
- Khách thấy lời chấp trong phòng (`RoomView.odds`) trước khi ván bắt đầu và trong suốt ván.
- Ván của phòng lưu được như thường (`room.odds` trong file); mở lại thì người ngồi ghế cũ vẫn là người chấp.
- Ván xếp hạng không có chấp: app của khách từ chối phòng có `odds`.

## Trong phòng online

Roadmap 31. Chủ phòng chọn thêm hai thứ khi mở phòng (`OpenRoom.own_armies`, `OpenRoom.ban_turns`); có một trong hai thì trước **mỗi trận** phòng vào phần chuẩn bị, ván chưa bắt đầu ngay khi đủ người. Code: `crates/host/src/room_draft.rs`, `app/src/renderer/src/features/online/RoomDraft.tsx`.

1. **Cấm quân** (`ban_turns` = 1, 2, 3 hay 5 mỗi người): lần lượt theo thứ tự màu của ván, Trắng trước, mỗi lượt một quân (`RoomBan`) hoặc bỏ lượt. Ghế bot cấm ngay khi tới lượt, như bot trong ván đấu bot. Luật cấm như ở trên; số người × `ban_turns` không quá `max_bans`.
2. **Chốt bộ quân** (`BringArmy`), khi đã cấm xong. Mỗi người chốt lại ở mỗi trận, kể cả chủ phòng, để danh sách "sẵn sàng" không cho biết ai có quân vừa bị cấm. Ai không tự mang (gửi bộ rỗng) thì chơi bộ của chủ phòng; chủ phòng cũng không mang thì chơi quân thường của bàn (quân bị cấm được thay như ở trên). Không có `own_armies` thì chỉ chủ phòng chốt; bộ đó là bộ của cả phòng.
3. Mọi người sẵn sàng thì host ghép ván với các bộ quân đó. Các bộ vướng nhau (một bên bắt được vua bên kia ngay nước đầu, `check_start`) thì ván không bắt đầu: `RoomPrepare.problem` nói lý do và mọi người chốt lại.

- **Bộ quân chỉ người mang biết** cho tới khi ván bắt đầu: `RoomPrepare.army` là bộ của chính người nhận, `ready` chỉ nói ai đã chốt. Trước ván đầu, biến thể của phòng (`Joined.info`) là biến thể trơn của cách chơi, không có bộ quân chủ phòng mang. Test `nobody_sees_an_army_but_their_own_before_the_game`: những gì một người nhận không đổi khi người kia mang bộ khác.
- Quân cấm là công khai. Bot cấm không biết bộ quân của ai.
- Trận mới (đấu lại, khách mới vào, chủ phòng bắt đầu sớm) thì cấm lại từ đầu. Lượt về của trận hai lượt giữ nguyên quân cấm và bộ quân, chỉ đổi màu.
- Ai rời phòng giữa phần chuẩn bị thì phần đó dừng, quân cấm bỏ hết; đủ người lại thì làm lại.
- Mọi ván của phòng dùng cùng một seed (bản đồ, bộ quân bốc), như trước.
- Thế cờ xếp tay không đi cùng cấm quân hay bộ quân riêng.
- Bàn `kingdoms` (Cờ Tam Quốc) có phần chuẩn bị từ roadmap 35, cho ba nước (mục "Bàn Tam Quốc"); bàn `commander` từ roadmap 33, thêm quân của cờ khác từ roadmap 37 (mục "Bàn Cờ Tư Lệnh"). Bàn lục giác có từ roadmap 39.
- Ván của phòng lưu được (roadmap 35, [game.md](match.md#lưu-ván)): mở lại thì không chuẩn bị lại, ván chạy tiếp với đúng bộ quân và quân cấm lúc lưu.

## Thế cờ xếp tay

`PositionDef { pieces, to_move, tiles? }`: quân nào, của ai, ở ô nào, ai đi trước, và (tùy chọn) ô địa hình. Mọi bàn, mọi số người từ roadmap 39: bàn chữ nhật, chữ thập, lục giác, bàn Tam Quốc, bàn của cờ khác (trước đó chỉ hai người trên bàn chữ nhật).

- Quân được đặt: `ArmyRules.placeable`, rộng hơn quân được mang (có cả quân phong cấp). Quân cần loại ô hay vùng mà bàn không có thì không có trong danh sách.
- Một quân coi như chưa đi chỉ khi nó đứng đúng ô ban đầu của bàn thường: Tốt đặt giữa bàn không được đi hai ô, Vua và Xe đúng ô thì vẫn nhập thành được.
- Từ chối: thiếu vua (mỗi người chơi một vua), hai quân một ô, quân đứng ở ô không có trên bàn (góc bàn chữ thập, ngoài hình lục giác), bên vừa đi xong đang bị chiếu, thế đã kết thúc.
- Hơn hai người: `to_move` là ai cũng được; người sau đi theo thứ tự lượt thường.
- Trên bàn Tam Quốc màn xếp quân gọi các bên là Thục, Ngụy, Ngô. Vào bằng Tùy chỉnh → 3 người → bàn Cờ Tam Quốc; thẻ "Cờ Tam Quốc" vẫn vào thẳng ván, không có bước chuẩn bị.
- Ván cờ úp (roadmap 44) không nhận thế xếp tay: nó chỉ bắt đầu từ cách xáo của chính nó ([facedown.md](facedown.md)). Bộ quân tự chọn và cấm quân thì vẫn được; bộ quân đó được xáo và đặt úp.
- `Drill` của trang Luyện tập (`app/src/renderer/src/features/club/drills.ts`) cũng là các thế này.

## Hai bên khác quân (`uneven`)

Cách chơi `uneven` ghép với loại cờ bốc quân (`custom`, `arcane`, `legion`, `eastern` hay trộn): mỗi bên bốc một bộ riêng. Host bốc lại nhiều lần để tổng điểm lệch tối đa khoảng nửa Tốt (`UNEVEN_GAP`). Từ roadmap 34 cũng ghép được với `front` (mỗi bên bốc hàng Tốt riêng). Đi với `classic` một mình mà không có `front` thì bị từ chối, vì không có gì để bốc; đi với `shuffle` thì ván mới bị từ chối, vì xáo hàng sau là giống nhau cho hai bên. Không có `uneven` thì hai bên vẫn cùng một bộ như trước.

## Bàn của cờ khác

File bàn có `base = "<biến thể>"` thay cho `back`: bàn lấy cỡ, quân, vùng và luật của biến thể đó, và ghép được với các loại cờ, cách chơi, bộ quân, thế cờ như bàn vuông. Có 11 bàn: `xiangqi`, `janggi`, `shogi`, `minishogi`, `chu-shogi`, `makruk`, `shatranj`, `courier`, `capablanca`, `commander` (Cờ Tư Lệnh, roadmap 30) và `kingdoms` (Cờ Tam Quốc, ba người, roadmap 33).

- Ghép được cách chơi nào thì `chess-data` thử thật lúc nạp (`playable_on_based`) và ghi vào `ModeInfo.boards`: `circe` không đi với bàn có thả quân, chẳng hạn. Mọi loại cờ phải ghép được với mọi bàn này, trừ bàn Cờ Tư Lệnh.
- Bộ quân thường của ván là quân của cờ đó. Chỉ chọn `classic` thì ván là đúng cờ đó.
- **Bàn Cờ Tư Lệnh** (`commander`, roadmap 30, 33): mục riêng bên dưới.
- **Bàn Tam Quốc** (`kingdoms`, roadmap 33, 35): mục riêng bên dưới.
- `ListModes` xếp các bàn này sau các bàn vuông, chữ thập, lục giác; `BoardInfo.base` cho giao diện biết tên biến thể.
- Bot `fsf` chơi ván ghép chỉ khi Fairy-Stockfish biểu diễn được cả ván ([fsf.md](fsf.md)).

### Bàn Tam Quốc

Roadmap 35 (bàn `kingdoms`, ba người):

- **Bộ quân**: mỗi nước 45 ô của nửa bàn mình, tối đa 18 quân, đúng một Chúa công. Mang riêng từng nước, hay bốc cho mỗi nước một bộ khác nhau. Quân mang được là quân của Cờ Tam Quốc và mọi quân tìm được đường qua sông (chỉ `leap`, `slide`, `hop`, không có kỹ năng đi theo hướng); Tốt cờ vua, Vua khác và quân lục giác thì không.
- **Cấm quân**: như mọi bàn. Quân bị cấm thì quân gần điểm nhất thế chỗ.
- **Không ai ăn được Chúa công ở nước đầu tiên**; các bộ vướng nhau thì bị báo, bộ bốc ngẫu nhiên thì bốc lại.
- **Thế cờ xếp tay** từ roadmap 39: mỗi nước đúng một Chúa công, quân đặt được ở cả ba nửa bàn.
- Cách chơi đi được: [game.md](players.md#cờ-tam-quốc).

### Bàn Cờ Tư Lệnh

Roadmap 30 ghép bàn `commander` với cách chơi khác nhưng giữ nguyên quân. Roadmap 33 (user yêu cầu "bàn Cờ Tư Lệnh với bộ quân, cấm quân, thế cờ") mở cả ba với quân của Cờ Tư Lệnh. Roadmap 37, 40 cho **quân của cờ khác** đánh chung, theo luật hiệp đồng ở [game.md](commander.md#quân-của-cờ-khác-trên-bàn-cờ-tư-lệnh).

- **Loại cờ**: `classic`, `custom`, `arcane`, `legion` (roadmap 40), `eastern`, trộn chúng, và `uneven`. Quân bốc ra chỉ thế chỗ các quân bàn nêu trong `stand_ins` (Bộ binh, Dân quân, Xe tăng, Pháo binh: 7 quân mỗi bên); tàu, máy bay, phòng không, công binh, sở chỉ huy và Tư lệnh ở lại. Không bên nào ăn được gì ngay nước đầu: quân nào làm được thế bị loại và bốc lại. `shuffle`, `front`, `ranks` vẫn bị từ chối. Quân mà một quân bốc được sẽ biến thành hay để lại (Tốt thành Hậu…) được thêm vào danh sách quân của ván, không đứng trên bàn lúc đầu.
- **Bộ quân theo điểm**: túi quân là các quân của bộ Cờ Tư Lệnh (trừ Tư lệnh) và mọi quân cờ khác đánh chung được (roadmap 40: cả Pháo cờ tướng, Tốt, quân có kỹ năng; hơn 200 quân), cùng luật điểm, số con, hàng đầu như mọi bàn. Ô xuất phát trên biển chỉ nhận tàu, ô đất liền không nhận tàu (`Muster.barred`). Quân không đánh chung được (royal, lục giác, nhập thành, truyền bản chất như tắc kè) bị từ chối kèm lý do ("'chameleon' does not go here: … fight with combined arms"). Quân cần sương (ẩn thân, tung khói) chỉ có trong ván có sương.
- **Cấm quân**: cấm trong túi quân đó. Ván không ai mang quân: quân bị cấm được thay bằng quân Cờ Tư Lệnh gần điểm nhất không bị cấm (không phải Tư lệnh), ở ô nó đứng được. Phòng online có cấm quân và bộ quân riêng như mọi bàn (test `the_commander_board_drafts_its_own_pieces`).
- **Thế cờ xếp tay**: đặt được mọi quân của Cờ Tư Lệnh, cả anh hùng, và quân cờ khác trong túi quân.
- **Mất một nhóm quân là thua** (`[[losses]]`) chỉ giữ những nhóm mà cả hai bên lúc đầu đều có quân: cấm hết Hải quân thì mất Hải quân không còn là thua. Quân của nhóm bị bỏ khỏi bộ thì nhóm vẫn tính với quân còn lại.
- Ô của cách chơi vẫn chỉ rải trên đất liền và nằm trên nó (`over`, [map.md](map.md#ô-nằm-trên-ô-khác)); "Vật thể" không có kho báu.

## Vì sao nước này không đi được (`Explain`)

`chess_core::explain` nói quy tắc nào chặn quân ở `from` không tới được `to`, và quân nào gây ra: tê liệt (`frozen`), bùn (`slowed`), hộ vệ (`guarded`), che vua (`shielded`), thánh địa (`sanctuary`), chỉ vua được ăn (`royal_only`), không ăn được vua (`spares_royal`), không ăn được quân bậc đó (`not_prey`, banqi), quân chưa lật (`covered`), hở vua (`check`), bắt buộc ăn (`must_capture`), quân khác đang đi dở (`go_on`), đổi Lion (`trade`), lượt dài thêm nhờ vật phẩm không ăn quân royal (`turn_spares_royals`, roadmap 63), không có ô nào (`no_move`).

Tính trên bàn người hỏi tin, và không bao giờ nêu tên thứ họ không thấy: câu trả lời suy ra được từ view (test `answers_follow_from_the_view`, `in_the_fog_nothing_unseen_is_named`). Giao diện hỏi khi người chơi bấm vào một ô mà quân đang chọn trông như tới được, rồi viện dẫn câu đó và viền ô của quân gây ra.

Bắt nguồn từ lỗi user báo "Wolf bên mình không ăn được Wolf địch nhưng ngược lại thì được": luật của Wolf giống nhau cho hai bên (test `two_wolves_take_each_other_whoever_moves`). Lệch là do quân đứng cạnh: Guardian, Templar hay Aegis canh Wolf địch, hoặc Gorgon, Immobilizer, Mesmer, Warden làm Wolf mình tê liệt. Trước đây giao diện không nói gì.
