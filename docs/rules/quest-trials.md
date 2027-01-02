# Phiêu lưu: chặng thử thách, chặng cờ thế, thuốc uống, dấu ấn

Roadmap 63. Phần chung của hành trình ở [quest.md](quest.md), các chế độ ở [quest-modes.md](quest-modes.md). Đọc file này khi đụng tới `data/quest/trials.toml`, `marks.toml`, `crates/quest/src/outfit.rs`, phần thử thách và cờ thế của `crates/quest/src/run.rs`, `crates/host/src/quest.rs`, hay `QuestPuzzleStage.tsx`, `QuestTrialCard.tsx` của app.

## Ý chính

- Đường đi của hành trình có thêm hai loại chặng không phải một trận thắng thua: **thử thách** (một trận ngắn có mục tiêu riêng, không cần thắng) và **cờ thế** (giải một câu đố của kho câu đố). Cả hai **không lấy mạng, không lấy quân**: đạt thì có vàng và một món để chọn, không đạt thì đi tiếp tay trắng.
- Người chơi mạnh lên theo thêm ba đường: **thuốc uống** (dùng ngay trên đường đi), **di vật và trang bị cho sức mạnh của quân** (`Boon`, cùng loại sức mạnh với mốc tộc hệ), và **dấu ấn** khắc lên từng quân.
- Mọi thứ là dữ liệu; code chỉ biết các loại mục tiêu và loại hiệu ứng.

## Chặng trên đường

`[[mode]]` có hai field, mặc định 0:

| Field | Nghĩa |
|---|---|
| `trials` | phần trăm số chặng ở các tầng giữa của đường nhánh là thử thách |
| `puzzles` | phần trăm là cờ thế |

- Chỉ cho `layout = "branch"`; đường thẳng (`line`) thì viết `"trial"`, `"puzzle"` thẳng vào `pattern`. Tổng hai số tối đa 40 (`MOST_SIDE_STEPS`).
- Chúng lấy chỗ của **trận thường** (các số bốc đầu tiên của khoảng dành cho trận thường), nên chế độ để 0 bốc đường đi y như trước. Tầng đầu vẫn toàn trận đánh, tầng cuối vẫn toàn trại nghỉ.
- Chế độ có thử thách mà thiếu `[[trial]]`, có cờ thế mà thiếu `[puzzles]`, hay là giải đấu (`league`) hoặc đấu tự động (`auto`) mà có thử thách: dữ liệu bị từ chối lúc nạp.
- Hiện có ở sáu chế độ đường nhánh: `tower`, `sprint`, `mist`, `ironman`, `chaos`, `gamble` (8% thử thách, 7% cờ thế), và trong `pattern` của `endless` (mỗi hồi một cờ thế, một thử thách).

## Thử thách

`data/quest/trials.toml`, `[[trial]]`: `id`, `name`, `description`, `icon`, `goal`, `turns`, `budget` (phần trăm sức của địch so với một trận thường ở tầng đó, mặc định 100), `gold`, `loot` (loại món được chọn thêm: `unit`, `relic`, `potion`, `gear`, `mark`; vắng = chỉ có vàng).

| `goal` | Đạt khi |
|---|---|
| `take { count }` | đã ăn chừng ấy quân địch |
| `worth { value }` | tổng giá các quân địch đã ăn đạt `value` (phần trăm Tốt) |
| `hunt` | đã ăn **quân săn**: quân đắt nhất của địch không phải thủ lĩnh, nêu loại trước trận (`stage.quarry`) |
| `hold { losses }` | hết hạn lượt mà mình mất không quá chừng ấy quân |
| `slay` | ăn thủ lĩnh địch trong hạn |

- Trận của thử thách là một trận thường: kẻ địch loại `battle` của hồi đó (không lấy kẻ địch "trụ đủ lượt" hay kẻ địch soi gương), đấu trường hai đạo quân (với mục tiêu đếm quân địch mất: đấu trường không che gì, xem "Ai biết gì" dưới đây), hạn `turns` lượt mỗi bên (di vật `trial_turns` cộng thêm). Chặng vẫn là `battle` với `trial` là id của thử thách.
- **Phán xử**: `take`, `worth`, `hunt` xét sau mỗi nước có quân địch mất; đạt là địch **xin thua** ngay và ván kết thúc. Ăn thủ lĩnh địch (thắng ván) đạt mọi mục tiêu trừ `hold`; `hold` xét lúc ván xong, thắng hay hết lượt đều theo số quân mình mất. Mất thủ lĩnh hay bỏ ván là không đạt. Quân địch đã mất là bộ quân lúc đầu trừ quân còn đứng trên bàn: quân bị mê hoặc (`charm`) tính là đã mất, quân bị `hex` thì chưa.
- **Sau trận**: không mất mạng, quân ngã trong trận trở lại nguyên vẹn, trận không đánh lại. Thuốc đã dùng thì vẫn mất. Đạt: `gold` vàng và một nhóm món loại `loot` để chọn.
- **Ai biết gì**: `take`, `worth`, `hunt` được xét trên **bàn thật** trong host và kết thúc ván ngay khi đạt. Lúc ván kết thúc (hay chưa kết thúc) là tin gửi cho người chơi: nó nói cả về quân chết ngoài tầm nhìn (một vụ `blast` giết quân trong sương, quân địch chết vì địa hình). Vì vậy ba loại mục tiêu đó (`TrialGoal::is_judged_in_play`) **chỉ đánh ở đấu trường không che gì** (không sương, không mai phục: `Ground::takes_trial`); ở đấu trường có sương chỉ có `hold` và `slay`, hai loại xét lúc ván xong bằng thứ người chơi tự biết (quân mình mất, thủ lĩnh địch bị bắt). Chế độ chỉ có đấu trường che quân (`mist`) vì thế chỉ gặp `hold` và `slay` (`World::offers_trial`); chế độ không còn thử thách nào đánh được thì dữ liệu bị từ chối lúc nạp, và `quest.json` ghi một thử thách đếm quân trên đấu trường có sương thì không được đọc (`Run::check`). `stage.quarry` nêu **loại** quân phải săn, không nêu nó đứng đâu. `QuestView` không nói gì về tiến độ khi trận đang đánh (test `the_run_tells_nothing_of_a_trial_that_is_still_fought`).

## Cờ thế

`[puzzles]` trong `trials.toml`: `variants` (câu đố của những loại cờ nào: hiện `standard`, `xiangqi`), `rating` (độ khó ở bước đầu), `per_step` (mỗi bước đã đi cộng thêm), `most` (trần), `tries` (số nước sai được tha), `gold`, `loot`.

- Vào chặng, hành trình bốc loại cờ, độ khó và một seed; **câu đố nào thì do host chọn** từ kho (`puzzles::pick`, gần độ khó đó nhất) khi giao diện hỏi `QuestPuzzle`. Hỏi lại bao nhiêu lần cũng ra đúng câu đó, từ nước đầu.
- Người chơi đi bằng `PuzzleMove` như mọi câu đố. Nước giải xong: nhận `gold` và một nhóm món `loot`. Nước sai: tính một lần sai, nước bị rút lại; sai quá `tries` (di vật `puzzle_tries` cộng thêm) thì câu đố khép lại, không có gì. `next` bỏ qua câu đố.
- Khi câu đố là của hành trình, `PuzzleHint` và `PuzzleTry` bị từ chối. Câu đố mở từ trang Câu đố trong lúc hành trình đứng ở chặng này không phải câu của hành trình (`a_puzzle_beside_the_run_is_not_the_puzzle_of_the_run`).
- Loại cờ nêu trong `variants` phải có câu đố trong kho (`check_puzzles` lúc nạp catalog).

Điểm của hành trình cộng 15 cho mỗi thử thách đạt và mỗi cờ thế giải được (`QuestStats.trials`, `puzzles`).

## Thuốc uống

`[[potion]]` có **một trong hai**: `effect` (vật phẩm dùng trong trận, như trước) hoặc `drink` (danh sách hiệu ứng của sự kiện: `gold`, `life`, `hurt`, `heal`, `upgrade`, `recruit`…).

- Thuốc uống chiếm một ô thuốc như mọi lọ, nhưng **không vào túi của trận**. Uống bằng `QuestAct { kind: "drink", potion }` (số thứ tự trong `potions`) ở mọi chặng ngoài trận đang đánh.
- Bị từ chối, lọ còn nguyên: lọ đó là thuốc của trận; lọ **không đổi được gì lúc này** (hồi mạng khi đang đủ mạng, chiêu mộ khi đội đã đủ quân); đang chọn quân thăng cấp dở.
- `drink` không nhận `loot` (uống là có tác dụng ngay, không mở màn chọn). Kẻ địch không mang thuốc uống; di vật `battle_potion` không cho thuốc uống.
- `recruit { lift }`: một quân mới vào đội, `lift` bậc hiếm cao hơn lính thường. Sự kiện cũng dùng được.
- `QuestCodex.tonics` liệt kê id các lọ loại này để giao diện vẽ nút "Uống".

Bốn hiệu ứng vật phẩm mới của core (`haste`, `blast`, `hex`, `swap`) ở [quest.md](quest.md#vật-phẩm-trong-ván-core).

## Sức mạnh cho quân: di vật, trang bị

- Di vật `boon { to, kin, boon }`: mọi quân thuộc nhóm `to` (`army`, `leader`, `soldiers` = quân hàng trước không royal, `officers` = quân hàng sau không royal), và thuộc tộc hay hệ `kin` nếu có nêu, nhận `boon`. Lời nguyền và thiên phú cũng dùng được loại này.
- Trang bị có thêm `boon` bên cạnh các field cũ.
- `boon` là `chess_core::Boon`, cùng loại với mốc tộc hệ ([synergy.md](synergy.md)), áp qua `Boon::given_to`: phần không hợp với quân thì tự bỏ. Ở đây không dùng được `after_capture` và `revives_as` (chúng tạo loại quân riêng, chỉ mốc tộc hệ làm): `Boon::check_alone` từ chối lúc nạp.
- Bốn loại di vật khác: `shop_wares { count }` (cửa hàng bày thêm món), `trial_turns { turns }`, `puzzle_tries { tries }`, `medal_gold { percent }` (vàng của huân chương; trước roadmap 67 là `mark_gold`). Các loại thêm ở roadmap 67: [quest-growth.md](quest-growth.md#di-vật-68-cái).

## Dấu ấn

`data/quest/marks.toml`, `[[mark]]`: `id`, `name`, `description`, `icon`, `rarity`, và `boon` (sức mạnh cho quân mang nó). Roadmap 67 thêm `wild`, `brittle`, `fades` và chuyển `gold`, `lasting` sang **huân chương**, lớp thứ ba của một quân: [quest-growth.md](quest-growth.md).

- Mỗi quân mang **một** dấu ấn, thủ lĩnh cũng mang được; dấu mới thay dấu cũ. Dấu không cho quân đó thêm gì (`MarkDef::suits`) thì bị từ chối kèm lý do.
- Nguồn: cửa hàng bán một dấu (60, 90, 130 vàng theo độ hiếm); trận tinh nhuệ và trùm cho thêm một nhóm dấu để chọn (từ roadmap 67 kèm một huân chương); thử thách có `loot = "mark"`; sự kiện (`engraver`, `rune_stone`); hiệu ứng `engrave`.
- Quân chiêu mộ hay ghép mới thì chưa có dấu; quân luyện ở trại giữ dấu của nó.

## Quân ra trận là quân gì

`outfit::fielded(world, run, unit, bans)` là **điểm duy nhất** dựng loại quân một đơn vị mang vào trận: quân gốc, rồi trang bị, rồi dấu ấn, rồi kết minh của thủ lĩnh, rồi mọi `boon` và `kin` của di vật, lời nguyền, thiên phú hợp với nó; lớp nào kẻ địch cấm (`bans`, lấy từ `outfit::bans_of`) thì bỏ qua ([quest-growth.md](quest-growth.md#cấm-chế-của-kẻ-địch)). Id của nó là `<quân>[__<trang bị>][__<dấu ấn>][__blessed]` (`blessed` khi có di vật áp vào; không trang bị hay dấu ấn nào được tên là `blessed`, và id trang bị không trùng id dấu ấn). `fielded_id` là id đó: `battle::compose` và việc đếm thương vong sau trận cùng dùng nó, nên hai nơi luôn gọi một quân bằng một tên.

## Host và giao thức

- `QuestPuzzle` (v50) trả `Response::Puzzle` của câu đố ở chặng đang đứng; `settle_puzzle` ghi nước giải xong và mỗi nước sai vào hành trình trước khi trả lời `PuzzleMove`.
- `judge_trial` chạy sau mỗi request làm trận đi tiếp: quân địch đã mất tính bằng loại quân lúc đầu trừ quân còn đứng trên bàn thật; không có gì mất thêm thì không dựng lại `World`.
- Các type: [protocol-types.md](../protocol-types.md#hành-trình-v43-v44-v45-v47-v48-v50-v53).

## Giao diện

- Đường đi vẽ hai loại chặng mới bằng hình `target` và `puzzle` (`NODE_ICONS`).
- Chặng thử thách: trang trước trận có thẻ `QuestTrialCard` (mục tiêu viết bằng `trialGoalText`, hạn lượt lấy từ `stage.deadline`, quân phải săn). Trong trận, khung `.quest-return` nêu mục tiêu và `Lượt n/hạn` (`turnNumber` từ `view.ply`).
- Chặng cờ thế: `QuestPuzzleStage` hỏi `QuestPuzzle`, vẽ `TrialBoard` ngay trong trang, gửi `PuzzleMove`; sau nước sai thì hỏi lại `QuestState` ngay, sau khi giải xong thì chờ người chơi bấm "Đi tiếp" (để kịp nhìn thế cờ cuối).
- Cột đội quân: quân mang dấu ấn có hình nhỏ ở góc dưới trái (`.quest-engraving`); món loại `mark` hỏi quân nhận như trang bị, nhưng thủ lĩnh cũng chọn được. Lọ thuốc uống có nút "Uống".
- Vật phẩm `haste` làm lượt dài thêm: dòng trạng thái nói số nước còn lại và rằng lượt này không ăn được quân royal (`Continuation.spares_royals`).

## Test

- `crates/core/tests/items_more.rs`: bốn hiệu ứng mới, từ chối, không rò rỉ (nổ trong sương chỉ báo ô đang thấy, quân ẩn, lượt dài không ăn Vua đang thấy).
- `crates/data/tests/quest_trials.rs`: đường đi có chặng mới mà chế độ cũ không đổi, từng loại mục tiêu, thử thách đếm quân không bao giờ đánh ở đấu trường che quân (`a_trial_that_counts_what_the_enemy_loses_is_fought_where_nothing_is_hidden`), thử thách không lấy mạng hay quân, cờ thế trả thưởng và khép lại, dữ liệu sai bị từ chối.
- `crates/data/tests/quest_growth.rs`: thuốc uống (uống, giữ lại khi vô ích, không vào trận), `fielded` trên mọi đấu trường hai đạo quân, di vật chỉ áp cho nhóm nó nêu, hành trình nhận lại quân của mình sau trận, dấu ấn (khắc), huân chương trả vàng và bền, nguồn dấu ấn, di vật của thử thách và cờ thế, dữ liệu sai bị từ chối.
- `crates/host/tests/quest_trials.rs`: thử thách kết thúc ở nước đạt mục tiêu, hết lượt không mất gì, view không lộ tiến độ, file ghi thử thách đếm quân trong sương bị bỏ qua, đóng mở lại giữa trận; cờ thế của hành trình trả thưởng, khép lại sau nước sai, không lẫn với câu đố ngoài.
- `crates/brain/tests/alchemist.rs`: bot mang thuốc dùng `blast`, `hex` theo lợi, không dùng `haste`, `swap`.
- `app`: `quest.test.ts` (hình của mọi chặng, lời của mục tiêu, số lượt, món loại dấu ấn), `itemUse.test.ts` (tiếng của mọi loại vật phẩm), e2e `quest.mjs` (uống thuốc, giải cờ thế sau một nước sai, mua dấu ấn, vào thử thách và bỏ giữa chừng mà không mất mạng).

## Thêm nội dung

- Thử thách, dấu ấn, thuốc, di vật, trang bị mới: thêm mục vào file tương ứng của `data/quest/`. `icon` mới thì vẽ trong `QuestIcon.tsx`.
- Loại mục tiêu mới: biến thể của `TrialGoal` (`data.rs`), nhánh trong `Run::judge_trial` và `finish_trial`, một dòng `questTrialGoal` ở hai ngôn ngữ; phải trả lời "người chơi biết gì khi mục tiêu đạt trong sương" bằng nhánh của nó trong `TrialGoal::is_judged_in_play`.
- Sức mạnh mới cho quân: một field của `Boon` trong core (`synergy.rs`), khi đó mốc tộc hệ, trang bị, dấu ấn và di vật đều dùng được.
