# Roadmap 63 — Phiêu lưu: cờ thế, thử thách, thuốc và di vật đa dạng, dấu ấn quân

**Trạng thái**: XONG 02/01/2027. Luật đã làm ở [rules/quest-trials.md](../rules/quest-trials.md) và [rules/quest.md](../rules/quest.md); nhật ký ở [history/63-leo-thap-co-the-thu-thach.md](../history/63-leo-thap-co-the-thu-thach.md). File này giữ thiết kế, đã sửa cho khớp thứ làm thật.

## Yêu cầu của user

"Chế độ leo tháp của game đã có các tính năng sau chưa, nếu chưa có thì làm thêm/sửa:

- như Slay the Spire hay các game leo tháp khác, bắt đầu từ 1 điểm và chọn được đường đi tiếp theo (node);
- mỗi node có thể là phòng đánh quái (với game cờ thì có thể là các ván cờ ngắn/nhỏ/nhanh, giải cờ thế, yêu cầu đạt được một cái gì đó (giống cờ thế nhưng không yêu cầu thắng, ví dụ như ăn xe trong 3 nước…)), có thể là node event, hồi máu, quái tinh anh, boss ở cuối mỗi tầng…, endless thì cho leo vô hạn nhưng độ khó tăng dần (nhưng cũng phải có một cách gì đó để user có thể thăng tiến sức mạnh để theo kịp với độ khó tăng dần đó, ví dụ như hệ thống joker/nâng cấp quân của Balatro…);
- có hệ thống potion (làm thật đa dạng, ví dụ dùng xong thì cho đi thêm 1 lần, nhận 1 quân bất kỳ…), item (làm thật đa dạng, ví dụ cho đi thêm ô, thêm cách đi…), equipment (cho từng chess) (làm thật đa dạng), tộc (làm thật đa dạng), hệ (làm thật đa dạng), nâng cấp quân, các quân đặc biệt như Balatro…" (01/01/2027; user dặn chờ các phiên chạy trước xong rồi mới làm, không cần chốt gì thêm.)

Các game được nhắc tới chỉ cho **cơ chế chung** (bản đồ rẽ nhánh, phòng thử thách, vật phẩm dùng một lần, dấu trên quân bài); tên, lời và nội dung đều viết riêng cho game này.

## Đã có và còn thiếu

| User hỏi | Trước roadmap này | Roadmap này |
|---|---|---|
| Bắt đầu từ một điểm, chọn đường | Có: bản đồ rẽ nhánh 2–4 chặng mỗi tầng (roadmap 51) | giữ |
| Phòng đánh quái, sự kiện, hồi máu, tinh nhuệ, trùm cuối mỗi hồi | Có, thêm cửa hàng và kho báu | giữ |
| Ván ngắn, nhanh | Có một phần: chế độ Chớp nhoáng, kẻ địch "trụ đủ lượt" | chặng **thử thách** là ván có hạn lượt |
| Giải cờ thế | Chưa | chặng **cờ thế** |
| Đạt một mục tiêu, không cần thắng | Chưa | chặng **thử thách** |
| Vô tận, khó dần | Có cho mọi chế độ (roadmap 55) | giữ |
| Cách để người chơi mạnh lên theo | Có trần: 16 quân, 24 di vật rồi chỉ còn túi vàng | **dấu ấn** trên từng quân (15 loại), di vật tăng sức cả đội, 18 di vật mới (42) |
| Potion đa dạng | 16 loại, 5 kiểu hiệu ứng | 4 kiểu hiệu ứng mới trong trận, **thuốc uống ngoài trận**, 21 loại mới (13 của trận, 8 thuốc uống; 37 tất cả) |
| Item cho thêm ô, thêm cách đi | Chưa: 24 di vật chỉ đổi vàng, mạng, cửa hàng, sức địch | di vật **ban sức mạnh cho quân** (thêm cách đi, tầm nhìn, kỹ năng) |
| Trang bị cho từng quân | 29 món, 9 kiểu sức mạnh | trang bị dùng được mọi sức mạnh của mốc tộc hệ (`Boon`), 15 món mới (44 tất cả) |
| Tộc, hệ | Có: 10 tộc, 8 hệ, 18 huy hiệu (roadmap 52, 56) | giữ, số đã đo bằng `chess-cli tiers` |
| Nâng cấp quân | Có: luyện ở trại, ghép ba thành một | giữ, thêm thuốc luyện |
| Quân đặc biệt kiểu Balatro | Chưa | **dấu ấn** |

## Thiết kế

Mọi thứ vẫn là dữ liệu trong `data/quest/*.toml`; code chỉ thêm các *loại* mới. Field mới nào cũng có mặc định và chỉ bốc khi bật, nên `quest.json` vẫn `version` 1 và hành trình của chế độ không bật chặng mới ra y như cũ.

### 1. Chặng thử thách (`trial`)

Một ván ngắn với một kẻ địch thường, có **mục tiêu** và **hạn lượt**. Đạt mục tiêu thì ván dừng ngay (địch xin thua) và nhận thưởng; hết lượt, hòa hay mất thủ lĩnh thì không được gì. Thử thách là buổi tập: **không mất mạng, không đánh lại, quân ngã trong đó trở về nguyên vẹn**; thuốc đã dùng thì mất.

Khai báo `[[trial]]` (`data/quest/trials.toml`): `goal`, `turns`, `budget` (phần trăm sức một trận thường), `gold`, `loot` (loại thưởng được chọn một).

| `goal.kind` | Đạt khi |
|---|---|
| `take { count }` | đã ăn đủ số quân địch |
| `worth { value }` | tổng giá các quân địch đã ăn đủ `value` (phần trăm Tốt) |
| `hunt` | ăn được quân đắt nhất của địch không phải thủ lĩnh (nêu tên trước trận) |
| `hold { losses }` | hết hạn lượt mà mất không quá `losses` quân |
| `slay` | bắt được thủ lĩnh địch trong hạn lượt |

Bắt được thủ lĩnh địch thì mục tiêu nào cũng tính là đạt. Mục tiêu do `chess-quest` xét (`Run::judge_trial`) từ thứ host đếm trên bàn thật sau mỗi nước; khi đạt, host cho địch xin thua, nên ván kết thúc bằng một `Outcome` thường và mọi thứ sau đó đi đường cũ. Quân địch đã mất là bộ quân lúc đầu trừ quân còn đứng trên bàn: quân bị mê hoặc (`charm`) tính là đã mất, quân bị `hex` thì chưa (nó còn đứng đó và giữ `origin`). Thử thách chỉ đánh ở đấu trường hai đạo quân.

**Sương**: người chơi chỉ được báo "đạt" hay "chưa" (qua việc ván kết thúc), nhưng chính lúc ván kết thúc cũng là tin: nó nói về quân chết ngoài tầm nhìn. Nên `take`, `worth`, `hunt` chỉ đánh ở đấu trường không che gì; ở đấu trường có sương hay mai phục chỉ có `hold` và `slay`, xét lúc ván xong (tìm ra khi tự rà trước lúc báo xong, 02/01/2027). Tên quân bị săn là một loại quân của địch, vốn công khai trước trận (`enemy`).

### 2. Chặng cờ thế (`puzzle`)

Một câu đố của kho có sẵn (`data/puzzles`), độ khó theo độ sâu: `rating = start + per_step × bước`, tối đa `most`. Bảng `[puzzles]` (`data/quest/trials.toml`) ghi các biến thể được bốc, số nước sai cho phép (`tries`) và phần thưởng. Hành trình chỉ giữ biến thể, độ khó và seed (`Stage::Puzzle`); host chọn câu đố bằng `puzzles::pick` như trang Câu đố và chấm bằng `puzzles::Running` có sẵn. Giải xong: vàng và một lựa chọn thưởng. Sai quá `tries` nước hay bỏ qua: đi tiếp, không mất gì. Không có gợi ý, không xem lời giải khi câu đố thuộc hành trình.

### 3. Chặng mới trên bản đồ

`NodeKind` thêm `trial`, `puzzle`. `[[mode]]` thêm `trials`, `puzzles` (phần trăm chặng giữa của bản đồ rẽ nhánh, lấy từ phần của trận thường; mặc định 0 nên bản đồ của chế độ khác không đổi một chặng nào); `pattern` của chế độ đi thẳng nhận thêm hai từ đó. Bật ở: `tower`, `sprint`, `mist`, `ironman`, `chaos`, `gamble` (rẽ nhánh) và `endless` (đi thẳng).

### 4. Hiệu ứng vật phẩm mới trong core

Như năm kiểu cũ: ô đích tính trên bàn bên đi **tin** và phần họ thấy, `apply` đối chiếu bàn thật, quân chết qua `settle`; chỉ đi với `capture_royal`.

| `effect.kind` | Ô đích | Việc làm | Gặp quân ẩn |
|---|---|---|---|
| `haste { moves }` | ô của một quân royal của mình | sau khi dùng, bên đó đi `moves` nước liền bằng quân bất kỳ (`Pending.any_piece`) | không có (ô của mình) |
| `blast { radius, max_value }` | ô đang thấy mà trong tầm có một quân địch đang thấy sẽ chết | mọi quân không royal, không `bomb_proof`, không ở thánh địa, giá tối đa `max_value`, trong tầm `radius`, của **cả hai bên**, đều chết | quân ẩn và quân trong sương trong tầm cũng chết, người dùng không được báo gì về chúng |
| `hex { piece, max_value }` | quân địch đang thấy (như `strike`, không xét `bomb_proof`) | quân đó thành `piece` | quân thấy được thì có thật |
| `swap` | quân của mình không royal, đang thấy | đổi chỗ với quân royal của mình (cả hai phải đứng được ở ô kia, không ô nào "làm gì đó") | không có |

Bot: `Alchemist` định giá `blast`, `hex`; `haste`, `swap` chỉ người chơi dùng (kẻ địch khai chúng thì dữ liệu bị từ chối khi nạp, như thuốc đặt ô).

### 5. Thuốc uống ngoài trận

`PotionDef` có `effect` (vật phẩm trong trận) **hoặc** `drink` (danh sách `EventEffect`, uống ở ngoài trận bằng `Action::Drink`). `EventEffect` thêm `recruit { lift }`: một quân ngẫu nhiên gia nhập ngay ("nhận một quân bất kỳ"); sự kiện cũng dùng được. Thuốc uống không mang `loot` (nó mở màn chọn thưởng, đè lên màn đang đứng). Thuốc uống không vào túi của trận.

### 6. Di vật và trang bị dùng `Boon`

- `RelicEffect::Boon { to, kin, boon }`: quân của người chơi thuộc nhóm `to` (`army`, `leader`, `soldiers` = hàng trước, `officers` = hàng sau) và, khi có `kin`, thuộc tộc hay hệ đó, nhận `boon` trong mọi trận. `boon` là `Boon` của core (roadmap 52): thêm rule đi (`moves`), đi như quân khác (`moves_of`), tầm nhìn, `moves_again`, `respawns`, `converts`, `returns`, `approaches`, `tags`…; áp bằng `Boon::given_to`, phần không hợp với quân thì tự bỏ. `after_capture`, `revives_as` (cần `add_synergy` làm loại quân phụ) bị từ chối khi nạp.
- `GearDef.boon`: trang bị nhận thêm một `Boon` như trên, bên cạnh các field cũ.
- Hiệu ứng di vật khác: `shop_wares { count }` (cửa hàng bày thêm), `trial_turns { turns }`, `puzzle_tries { tries }`, `mark_gold { percent }`.
- Quân của trận có id `<quân>[__<trang bị>][__<dấu ấn>][__blessed]` (`blessed` khi di vật đổi quân đó). Một chỗ duy nhất (`outfit::fielded`, `outfit::fielded_id`) dựng quân và viết id này cho cả lúc ghép trận lẫn lúc đếm thương vong.

### 7. Dấu ấn

Mỗi quân mang được **một dấu ấn** bên cạnh trang bị; khắc rồi thì không gỡ, khắc cái mới thay cái cũ. `[[mark]]` (`data/quest/marks.toml`): `boon` (sức mạnh trong trận), `gold` (vàng sau mỗi trận thắng mà quân đó ra trận), `lasting` (không bị thương, không mất sau trận thắng). Thủ lĩnh cũng khắc được.

Nguồn: trận tinh nhuệ và trùm (thêm một nhóm chọn, bốc sau cùng để thưởng cũ không đổi), cửa hàng (một món), thử thách có `loot = "mark"`, sự kiện. Trùm nào cũng để lại dấu ấn, nên ở hành trình vô tận khi di vật đã hết vẫn còn thứ để mạnh lên. Đây là đường mạnh lên không có trần thấp cho vô tận: 16 quân, mỗi quân một trang bị và một dấu ấn.

### Không làm

- Tộc, hệ mới: 10 tộc và 8 hệ đã có, số của các mốc đã đo; thêm nữa phải đo lại cả bảng.
- Mục tiêu cần luật riêng của ván (chiếm ô, hộ tống): `[goal]` của core áp cho cả hai bên, cần đấu trường riêng.
- Thuốc ở trận ba đạo quân (việc để lại của roadmap 57).
- Di vật `roster` (thêm chỗ trong đội) và dấu ấn `spare` (không chiếm chỗ) của thiết kế ban đầu: đội hình chỉ có 16 ô của hai hàng nhà, và chỉ chế độ `squad` có giới hạn quân dưới 16, nên ở mọi chế độ khác chúng vô dụng.

## Ảnh hưởng tới code

- `crates/core`: `items.rs` (bốn hiệu ứng), `game.rs` (`next_turn_move` cho lượt nhiều nước do vật phẩm), `compose`/`variant` nếu `map_may_change` cần biết `blast`; test `tests/items_more.rs`.
- `crates/quest`: `data.rs` (`TrialDef`, `PuzzleRules`, `MarkDef`, `Who`, hiệu ứng mới), `map.rs`, `run.rs` (`Stage::Puzzle`, thử thách, `Action::Drink`, dấu ấn), `outfit.rs` (mới: `fielded`, `fielded_id`), `battle.rs`, `view.rs`, `world.rs`.
- `crates/data`: kiểm `[puzzles]` với kho câu đố; test `quest_trials.rs`, `quest_growth.rs`.
- `crates/brain`: `alchemist.rs`.
- `crates/host`: `quest.rs` (xét mục tiêu sau mỗi nước, `QuestPuzzle`), `puzzles.rs`, `protocol.rs`, `lib.rs`; giao thức **v50**.
- App: `features/quest/*`, `shared/lib/itemUse.ts`, `sound.ts`, `shared/i18n/questStrings.ts`, vài dòng quanh `inBattle` của `App.tsx`, `e2e/quest.mjs`.
- Tài liệu: `docs/rules/quest.md`, `quest-modes.md`, file mới `docs/rules/quest-trials.md`, `docs/protocol*.md`, `docs/core-map.md`, `.claude/rules/rust.md`, `app.md`.

## Test bắt buộc

1. Core: mỗi hiệu ứng mới có test ô đích, test việc làm, và test không rò rỉ (hai thế chỉ khác nhau trong sương cho cùng view và cùng danh sách nước); ván ngẫu nhiên có vật phẩm mới giữ bí mật.
2. Quest: mọi chế độ chơi tới cùng với chặng mới; chế độ không bật `trials`, `puzzles` có bản đồ y như trước; thử thách đạt và trượt đều không đổi mạng và đội quân; cờ thế giải và trượt; thuốc uống; di vật `boon` làm ra quân đi được nước mới; thương vong đếm đúng với id mới; dấu ấn `lasting`, `gold`.
3. Host: thử thách `take` kết thúc ngay khi đủ quân (địch xin thua) và hành trình sang màn thưởng; trận nạp lại giữa chừng vẫn ra cùng kết quả; cờ thế của hành trình từ chối gợi ý; view không nêu số quân hay chỗ đứng của địch.
4. App: vitest cho hàm thuần mới, khóa hình mới trong `quest.test.ts`; e2e `quest.mjs` đi qua một chặng cờ thế và một chặng thử thách, có ảnh.

## Cách hiểu của Claude (đổi được)

1. "Ăn xe trong 3 nước" làm thành mục tiêu của một **ván thật với bot** (săn quân đắt nhất trong hạn lượt), không phải thế cờ dựng sẵn: kho câu đố chỉ có bài chiếu hết và giành ưu thế của các loại cờ chuẩn.
2. Thử thách và cờ thế là chặng **không rủi ro** (không mất mạng, không mất quân): phần thưởng nhỏ hơn trận thường.
3. Cờ thế bốc từ cờ vua và cờ tướng (`[puzzles].variants`); đổi bằng dữ liệu.
4. "Quân đặc biệt như Balatro" hiểu là dấu ấn khắc lên quân (như ấn và phiên bản của lá bài), không phải loại quân mới.
5. "Thêm ô, thêm cách đi" là việc của di vật (cả đội) và trang bị (một quân); thuốc "đi thêm một lần" là `haste`.
6. Không thêm tộc, hệ: đã có 18 cái cùng huy hiệu.
7. Dấu ấn khắc rồi thì không gỡ; dấu mới thay dấu cũ. Trận tinh nhuệ và trùm **nào** cũng cho chọn một dấu ấn (không chỉ khi di vật đã hết).
8. Cờ thế không cho gợi ý và chỉ tha một nước sai (`tries = 1`); bỏ qua hay sai quá thì không mất gì ngoài phần thưởng.
9. Số của nội dung mới (giá dấu ấn 60, 90, 130 vàng; 8% thử thách, 7% cờ thế; vàng và hạn lượt của từng thử thách) là số Claude đặt, chưa chơi thử bằng tay để cân.
