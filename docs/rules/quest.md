# Phiêu lưu: hành trình PvE, vật phẩm, di vật, thuốc, trang bị

Roadmap 51, 52, 55, 57; mười chế độ, lời nguyền, tinh thạch, nhiệm vụ của roadmap 60 ở [quest-modes.md](quest-modes.md); chặng thử thách, chặng cờ thế, thuốc uống, dấu ấn của roadmap 63 ở [quest-trials.md](quest-trials.md); huân chương, cấm chế của kẻ địch, lối vòng, đổi hàng của roadmap 67 ở [quest-growth.md](quest-growth.md). Đọc file này khi đụng tới `crates/quest`, `data/quest`, `crates/core/src/items.rs`, `crates/host/src/quest.rs` hay trang "Phiêu lưu" của app.

Thể loại (roguelike leo tháp) chỉ cho **cơ chế chung**: bản đồ nhiều nhánh, đội quân lớn dần, di vật, thuốc, cửa hàng, trại nghỉ, sự kiện, trùm. Tên, lời, kẻ địch và nội dung đều là của game này; không chép tên, nhân vật, màn chơi của game nào.

## Ý chính

- Một **hành trình** (run) là một chuỗi bước: trận đánh, trận tinh nhuệ, trùm, cửa hàng, trại nghỉ, sự kiện, kho báu, [thử thách và cờ thế](quest-trials.md).
- Người chơi mang một **đội quân** (tối đa 16 quân, trong đó một **thủ lĩnh** là quân royal), **di vật** (hiệu ứng suốt hành trình), **thuốc** (dùng một lần: trong trận, hay uống trên đường đi), **trang bị** (mỗi quân mặc một món), **dấu ấn** (mỗi quân mang một dấu), **huân chương** (mỗi quân trừ thủ lĩnh mang một cái), vàng và mạng.
- **Mỗi trận là một ván cờ thật**: ghép từ một cách chơi có sẵn trên một bàn chữ nhật (8×8 tới 12×12) với hai đội quân, hoặc trên bàn chữ thập với ba đội; luật thắng ép thành `capture_royal`, đấu với bot. Mọi luật, bản đồ, sương, mai phục, quân và bot đã có đều dùng lại; các quy tắc bất biến giữ nguyên (chỉ host giữ `GameState`, bot chỉ nhận `PlayerView`).
- Mọi thứ của hành trình là dữ liệu trong `data/quest/*.toml`; code chỉ biết các **loại** hiệu ứng.

## Các phần

| Phần | Ở đâu | Việc |
|---|---|---|
| Vật phẩm trong ván | `crates/core/src/items.rs` | Hành động `use`: dùng một vật phẩm lên một ô, tốn cả lượt (trừ `haste`) |
| Bộ máy hành trình | `crates/quest` (`chess-quest`, thuần như core) | `Run`: bản đồ, đội quân, phần thưởng, cửa hàng, trại, sự kiện; `battle::compose` dựng ván của một trận |
| Dữ liệu | `data/quest/*.toml`, đọc bởi `crates/data/src/quest.rs` | mode, đạo quân, di vật, thuốc, trang bị, dấu ấn, sự kiện, thử thách, kẻ địch, đấu trường |
| Host | `crates/host/src/quest.rs` | Giữ `Run`, lưu `quest.json`, mở trận như một ván, ghi kết quả trận vào hành trình |
| Giao diện | `QuestPage.tsx`, `QuestPuzzleStage.tsx`, `QuestTrialCard.tsx`, `quest.ts`, `QuestIcon.tsx`, `questStrings.ts`, `quest.css` | Trang "Phiêu lưu"; túi thuốc cạnh bàn trong trận |

## Mode

Hiện có 20 mode (`data/quest/modes.toml`); thêm mode = thêm một mục `[[mode]]`. Bảng dưới là mười mode đầu; mười mode của roadmap 60 và field của chúng ở [quest-modes.md](quest-modes.md#chế-độ).

| Mode | Dạng | Điểm riêng |
|---|---|---|
| `tower` Leo tháp | 3 hồi × 6 tầng + trùm, bản đồ nhánh | Quân bị ăn nghỉ trận sau; 3 mạng; có chặng thử thách và cờ thế |
| `sprint` Đột kích | 1 hồi × 4 tầng + trùm | Bản ngắn; 2 mạng |
| `mist` Tháp sương mù | như Leo tháp | Mọi trận có sương, mai phục hay rừng |
| `ironman` Sinh tử | như Leo tháp | 1 mạng, quân bị ăn mất hẳn, bot nghĩ sâu hơn một bậc |
| `endless` Vô tận | đường thẳng, không có hồi cuối | Địch mạnh dần; kỷ lục là số bước |
| `bossrush` Săn trùm | các trùm liên tiếp | Chọn thêm quân lúc đầu |
| `draft` Đấu trường tuyển quân | đường thẳng | Bắt đầu với thủ lĩnh và vài lính, chọn nhiều lần một trong ba quân |
| `siege` Thủ thành | đường thẳng | Địch đông; thắng bằng cách **trụ đủ số lượt** |
| `daily` Thử thách hằng ngày | 2 hồi | Seed là ngày (`yyyymmdd`, do giao diện gửi): ai cũng gặp cùng hành trình |
| `clans` Hội tộc | đường thẳng, 2 hồi, nhiều cửa hàng | Quân được mời luôn thuộc tộc, hệ đang gom (`leaning = 100`); ba quân giống nhau [ghép](#ghép-quân) được (`merge`) |

Mọi mode có hồi cuối đều chơi được **không có hồi cuối** ([mục "Vô tận"](#vô-tận)), trừ `league`.

Field của `[[mode]]`: `id`, `name`, `name_en`, `description`, `description_en`, `icon`, `order`, `acts` (0 = không có hồi cuối), `layout` (`branch` hoặc `line`), `floors` (với `branch`), `pattern` (với `line`: danh sách `battle`, `elite`, `boss`, `shop`, `camp`, `event`, `treasure`; trận có thể nêu kẻ địch, như `boss:emperor`), `lives`, `casualties` (`none`, `wound`, `death`), `gold`, `warbands` (rỗng = mọi đạo quân không `named`), `arenas` (rỗng = mọi đấu trường không `named`), `draft` (số lượt chọn quân trước bước đầu), `daily`, `strength` (phần trăm sức địch), `level` (bậc bot cộng thêm), `leaning` (phần trăm số lần bốc quân nghiêng về tộc, hệ đang gom; mặc định 35), `merge` (cho ghép quân), `unlock` ([mở khóa](#mở-khóa-và-thành-tích)), `trials` và `puzzles` ([phần trăm chặng thử thách, cờ thế](quest-trials.md#chặng-trên-đường)).

## Vô tận

Roadmap 55. Trước khi bắt đầu, người chơi chọn đi tới trùm cuối hay đi vô tận (`QuestBegin.endless`, `Run::without_end`, `Run.endless`). Mode `endless` vốn không có hồi cuối nên không có lựa chọn này.

- **Tới hết hồi cuối của mode, hai kiểu là cùng một hành trình** với cùng seed: cùng đường đi, kẻ địch, phần thưởng. Khác nhau từ trùm cuối: đi vô tận thì có chiến lợi phẩm của trùm và sang hồi mới, tới khi hết mạng hay bỏ cuộc. Vì vậy hành trình vô tận không bao giờ "thắng".
- Luật của mode giữ nguyên ở mọi hồi (thương vong, đấu trường, `pattern` với kẻ địch có tên, trụ đủ lượt). Từ hồi 4, kẻ địch và đấu trường bốc như ở hồi 3.
- **Sức địch từ bước 21** (`DEEP` = 20 trong `run.rs`; mode có hồi cuối không bao giờ xuống sâu hơn, test kiểm):
  - ngân sách cộng thêm `3 × (số bước quá 20)²` phần trăm Tốt, tính tới bước 200;
  - phần ngân sách mà đội quân thường không tiêu hết thì dùng để **thuê quân mạnh** (`battle::hire_officers`): thay lính hàng trước, rồi tới hàng sau; ưu tiên quân của chính kẻ địch đó, hết thì lấy trong cả túi quân. Thủ lĩnh và quân hộ vệ (`guards`) giữ nguyên. Tiêu được bao nhiêu phần tăng đều từ bước 21 tới bước 40;
  - bot nghĩ sâu thêm một bậc mỗi 15 bước, tối đa bậc 5.
  - từ bước 41 (roadmap 57), phần ngân sách vẫn còn thừa sau khi thuê quân mạnh dùng cho **hàng thứ ba** của địch (`battle::deepen`): hàng lính lùi lên hàng ba, hàng hai nhận thêm quân mạnh. Phần được tiêu tăng đều tới bước 70 (`THIRD_RANK_FULL`). Hành trình có hồi cuối không xuống sâu tới đó.
- **Trần**: địch có tối đa 24 ô, nên từ khoảng bước 90–100 đội địch đã toàn quân mạnh nhất và không mạnh thêm.
- **Đi tiếp sau khi thắng** (roadmap 57): ở trang thắng của một hành trình có hồi cuối, `QuestAction::Continue` biến nó thành vô tận (`QuestStage` `over` có `continues`). Người chơi nhận chiến lợi phẩm của trùm cuối (di vật của trùm, quân hiếm) rồi sang hồi mới; điểm thưởng thắng hành trình giữ nguyên và không cộng lần hai. Lần thắng đã ghi vào kỷ lục thường; khi hành trình kết thúc hẳn, giao diện ghi thêm nó vào kỷ lục vô tận.
- Đã có đủ di vật thì chỗ của di vật là một túi 60 vàng.
- **Kỷ lục** vô tận tách khỏi kỷ lục thường của cùng mode (`recordKey`: `tower/endless`), kèm số bước đi xa nhất (`far`). Mode `endless` vẫn dùng khóa cũ.

## Luật của hành trình

- **Bản đồ**: mode nhánh có 2–4 bước mỗi tầng, mỗi bước nối sang 1–2 bước của tầng trên; tầng đầu toàn trận đánh, tầng cuối toàn trại nghỉ, ở giữa có ít nhất một cửa hàng và một trận tinh nhuệ, trên cùng là trùm; mode có `trials`, `puzzles` thì một phần trận thường ở các tầng giữa thành [thử thách, cờ thế](quest-trials.md). Mode đường thẳng đi theo `pattern`. Bản đồ của hồi sau chỉ bốc khi hồi trước xong.
- **Kẻ địch** bốc theo hồi (`[[foe]]`: `kind`, `acts`, `named`); đội quân của nó bốc từ `families` và `pieces` của nó với sức theo độ sâu (`900 + 160 × số bước đã qua` phần trăm Tốt, tinh nhuệ ×1,25, trùm ×1,45, nhân với `budget` của kẻ địch và `strength` của mode). Bot: `greedy` (bậc 0) ở ba bước đầu, sau đó `alphabeta` sâu thêm một bậc mỗi ba bước, tối đa bậc 3 (sâu hơn bước 20 thì xem ["Vô tận"](#vô-tận)); tinh nhuệ, trùm, `level` của kẻ địch và của mode cộng thêm; tối đa bậc 5.
- **Đấu trường** (`[[arena]]`: `mode`, `board`, `from_act`, `weight`) là một chuỗi cách chơi của game (`classic`, `fog`, `terrain`, `fog+ambush`…). Luật thắng luôn là ăn thủ lĩnh (`capture_royal`): nhờ vậy mọi quân có kỹ năng và mọi thuốc đều dùng được.
- **Thắng trận**: nhận vàng và chọn một trong ba chiến lợi phẩm (mỗi nhóm lấy một món; lấy xong nhóm cuối thì hành trình tự đi tiếp, không lấy thì bấm "Đi tiếp"); tinh nhuệ thêm một di vật và một [dấu ấn](quest-trials.md#dấu-ấn); trùm cho di vật của trùm, quân hiếm và một dấu ấn. Thắng trùm của hồi cuối là thắng hành trình (đi vô tận thì đi tiếp).
- **Thua trận**: mất một mạng và đánh lại chính kẻ địch đó (ván mới, seed khác). Hết mạng thì hành trình kết thúc. Bỏ ván giữa trận là thua trận.
- **Hòa**: không có chiến lợi phẩm, đi tiếp; hòa với trùm thì đánh lại, không mất mạng. Ở trận "trụ đủ lượt" (`survive`), đủ số lượt là thắng.
- **Thương vong** (theo mode), tính ở trận thắng: `none` (quân bị ăn trở lại ngay), `wound` (nghỉ đúng một trận kế tiếp), `death` (mất hẳn). Thủ lĩnh không bao giờ tính. Quân còn sống tính theo loại gốc (`origin`), nên Tốt đã phong cấp vẫn là Tốt đó. Quân còn trên bàn nhưng không khớp loại nào của đội (bị biến đổi) được tính thay cho quân thiếu.
- **Cửa hàng**: quân, di vật, thuốc, trang bị, một dấu ấn và mạng; giá theo độ hiếm và di vật giảm giá. **Trại nghỉ** (chọn một): nghỉ (hồi 1 mạng, chữa thương), luyện (một quân thành quân mạnh hơn, chọn một trong ba), pha thuốc, chiêu mộ một lính.
- **Sự kiện** (`[[event]]`): một đoạn lời và các câu trả lời (`[[event.options]]`: `label`, `gold`, `effects`); luôn có một câu không tốn vàng. Loại hiệu ứng: `gold`, `life`, `hurt` (không bao giờ lấy mạng cuối), `wound`, `lose`, `heal`, `upgrade`, `loot`, `recruit { lift }` (một quân mới vào đội, `lift` bậc hiếm trên lính thường).
- **Đội hình**: 16 ô của hai hàng nhà (`slot = hàng × 8 + cột`, nhìn từ phía người chơi); người chơi tự xếp bằng `Place`. Trên bàn rộng hơn 8 cột, cả đội đứng giữa (`battle::square_on`, lệch `(rộng − 8) / 2` cột); màn xếp quân vẫn gọi tên ô như bàn 8×8. Đội hình để một bên ăn được thủ lĩnh bên kia ngay nước đầu bị từ chối: host bốc lại quân địch (tối đa 24 lần), vẫn không được thì báo người chơi đổi chỗ quân.
- **Điểm**: `10 × số bước + 20 × trận thắng + 30 × tinh nhuệ + 100 × trùm`, thắng hành trình thêm `300 + 25 × số mạng còn`; giải đấu thêm 15 mỗi điểm của bảng, mỗi thử thách đạt và mỗi cờ thế giải được thêm 15, và cả tổng nhân theo [lời nguyền](quest-modes.md#lời-nguyền-và-bậc-thử-thách) của hành trình. Kỷ lục theo mode lưu ở máy người chơi (`localStorage`, khóa `fog-chess.quest`).
- **Cùng seed, cùng lựa chọn thì cùng hành trình** (`chess-quest` thuần, mỗi lần bốc dùng một bước riêng của `Rng`).
- **Mã hành trình** (roadmap 64): trang hành trình ghi seed của nó (`.quest-seed[data-quest-seed]`, bấm một lần là chọn cả số), và lúc bắt đầu có ô "Mã hành trình" (`input[name="quest-seed"]`) để gõ lại một mã: số nguyên từ 0 tới 4294967295 (`typedSeed`), để trống thì bốc ngẫu nhiên. Cùng mã, cùng chế độ, đội quân, bậc và thiên phú thì ra đúng hành trình đó. Chế độ theo lịch (ngày, tuần) lấy seed của ngày nên không có ô này. Hành trình từ mã gõ tay được tính như mọi hành trình khác (kỷ lục, tinh thạch, nhiệm vụ): game chơi offline, không có bảng xếp hạng chung để giữ công bằng.

## Vật phẩm trong ván (core)

`VariantDef.items` (`[[items]]`) khai báo vật phẩm của ván. **Ai mang gì không nằm trong biến thể** (bot và khách nhận `Variant`): authority trao bằng `GameState::equip(variant, color, &ids)` (tối đa 16 món mỗi bên, 64 loại mỗi ván).

Dùng một vật phẩm là một **hành động** `use`: `Move { from = to = ô đích, promotion = id vật phẩm, action = "use" }`, viết `e4e4=lightning*use`. Nó tốn cả lượt, như thả quân; riêng `haste` thì lượt đi tiếp.

| Hiệu ứng | Ô đích | Việc |
|---|---|---|
| `summon { piece }` | ô trống cạnh quân royal của mình | đặt một quân |
| `strike { max_value }` | quân địch đang thấy, không royal, không `bomb_proof`, không đứng trên thánh địa, giá trị tối đa `max_value` | quân đó chết (qua `settle`: nổ, chết theo, hồi sinh vẫn chạy) |
| `tile { tile }` | ô trống, ô thường, đang thấy, không phải đầu cổng | ô thành loại ô đó |
| `transform { piece, max_value }` | quân mình, không royal, giá trị tối đa `max_value` | quân đó thành loại `piece` |
| `charm { max_value }` | như `strike` | quân đó đổi phe (`event.turned`) |
| `haste { moves }` | quân royal của mình | bên dùng đi tiếp `moves` nước liền (từ 2) bằng quân nào cũng được; trong lượt đó không ăn được quân royal đang thấy (`Continuation.spares_royals`) |
| `blast { radius, max_value }` | ô đang thấy mà trong tầm `radius` có một quân địch đang thấy chết được | mọi quân trong tầm chết, **cả quân mình**; chừa quân royal, `bomb_proof`, quân trên thánh địa, quân đắt hơn `max_value` |
| `hex { piece, max_value }` | như `strike` (quân `bomb_proof` cũng trúng) | quân địch đó thành loại `piece` |
| `swap` | quân mình, không royal | quân đó đổi chỗ với quân royal của mình |

**Không rò rỉ**:

- Ô đích tính trên bàn người dùng **tin** (`ambush::believed_board`) và phần họ **thấy**.
- `PlayerView.items` chỉ có túi của chính người xem; túi của đối thủ không bao giờ có, kể cả sau ván. Người xem (`watched_view`) không thấy túi của ai, trừ ván không che gì.
- `summon` hay `tile` lên ô có quân ẩn: quân ẩn lộ ra, vật phẩm không mất, lượt vẫn mất (như thả quân lên quân ẩn).
- Ký hiệu nước dùng vật phẩm (`rock_wall@e4`) chỉ gửi cho đối thủ khi nước đó công khai.
- `blast` trong sương: ô đích chỉ tính quân địch đang thấy, và người dùng chỉ được báo các quân chết ở ô họ đang thấy. Quân ẩn hay quân trong sương nằm trong tầm nổ vẫn chết, nhưng view của người dùng giống hệt khi ở đó không có gì (`a_blast_brings_no_concealed_piece_to_light`).

**Giới hạn**: `Variant::build` từ chối vật phẩm khi luật thắng không phải `capture_royal`, ván không phải hai người, hay có thả quân, cờ úp, cờ nửa bàn, con vịt, hai bàn, Cờ Tư Lệnh, xếp quân trước ván. Vật phẩm `tile` làm bản đồ "đổi được" (`map_may_change`).

**Bot**: bot thường không biết vật phẩm. Host đưa cho bot và cho gợi ý một view đã bỏ nước `use` và túi đồ (`chess_brain::without_items`), trừ khi đó là những nước duy nhất. Ngoại lệ là bot có `Brain::uses_items()`: hiện chỉ `Alchemist` của [kẻ địch mang thuốc](#kẻ-địch-mang-thuốc-có-luật-riêng-đứng-ba-hàng). `search::is_plain` trả `false` khi ván có vật phẩm (không tìm kiếm chọn lọc); `chess_fsf` từ chối ván có vật phẩm.

## Di vật, thuốc, trang bị

- **Di vật** (`[[relic]]`, `effect.kind`): `gold_per_win`, `gold_percent`, `interest`, `discount`, `extra_choice`, `potion_slots`, `max_lives`, `boss_heal`, `reinforce` (thêm một quân mỗi trận nếu còn ô), `battle_potion` (mỗi trận có sẵn một lọ), `enemy_budget`, `enemy_level`, `sabotage` (địch thiếu quân hàng đầu), `takebacks` (số nước được đi lại mỗi trận), `medic`, `bounty`, `flawless`; roadmap 63 thêm `boon` (sức mạnh cho một nhóm quân), `shop_wares`, `trial_turns`, `puzzle_tries`, `medal_gold` ([quest-trials.md](quest-trials.md#sức-mạnh-cho-quân-di-vật-trang-bị)); roadmap 67 thêm di vật đếm việc đã làm, di vật chép di vật, di vật có `drawback` ([quest-growth.md](quest-growth.md#di-vật-68-cái)). Độ hiếm: `common`, `uncommon`, `rare`, `boss` (chỉ trùm để lại).
- **Thuốc** (`[[potion]]`) là một `ItemDef` của core với một trong chín hiệu ứng trên, hoặc là [thuốc uống](quest-trials.md#thuốc-uống) (`drink`, dùng trên đường đi, không vào trận). Thuốc đặt ô che quân (rừng) chỉ vào trận ở đấu trường có sương (`World::works_on`); lọ không vào trận được thì ở lại hành trình. Thuốc đã dùng tính bằng túi mang vào trừ túi còn lại lúc hết trận.
- **Trang bị** (`[[gear]]`) biến quân mặc nó thành một loại quân riêng của ván, id `<quân>__<trang bị>`: `sight`, `detect`, `bomb_proof`, `warded`, `kills_captor`, `explodes`, `respawns`, `moves_again`, `tags`, `moves_of` (đi thêm như một quân khác), `value`, `boon` (sức mạnh cùng loại với mốc tộc hệ). Thủ lĩnh không mặc trang bị. Quân còn mang dấu ấn hay nhận `boon` của di vật thì id dài thêm: [quest-trials.md](quest-trials.md#quân-ra-trận-là-quân-gì).
- **Ấn** (`data/quest/emblems.toml`, roadmap 52) là trang bị có `emblem = "<tộc hay hệ>"`: quân đeo nó được tính thêm vào tộc, hệ đó và nhận mốc của nó. Quân vốn thuộc tộc, hệ đó thì không đeo được (`Run::act` từ chối kèm lý do).

## Mốc tộc, hệ (roadmap 52)

Luật chung, bảng mốc: [synergy.md](synergy.md). Mọi trận của hành trình đều tính mốc, cả hai bên.

- Đội của người chơi đếm các quân **khỏe** (quân bị thương không ra trận). `QuestView.traits` là mốc hiện có; trước trận `QuestStage.enemy_traits` là mốc của địch.
- Phần thưởng nghiêng về thứ đang gom: 35% số lần bốc quân ưu tiên quân đưa một tộc, hệ đã có từ hai loại tới gần mốc kế (`LEANING`); 30% số trang bị là ấn (`EMBLEMS`), ưu tiên ấn của tộc, hệ đã bắt đầu.
- `battle::compose` gọi `add_synergy` sau khi mặc trang bị. Trận đang đánh dở của bản app cũ thì chơi tiếp không mốc (`Battle.synergy`), vì các nước đã đi được chơi lại từ đầu.

## Kẻ địch mang thuốc, có luật riêng, đứng ba hàng

Roadmap 57. Ba field của `[[foe]]`:

- **`potions`**: túi thuốc của địch trong trận (trao cho Đen bằng `GameState::equip`), không tính vào ngân sách quân. Bot của trận được bọc trong `chess_brain::Alchemist`: tới lượt, nó xét các nước `use` trong `view.legal_moves` và dùng món lợi nhất nếu lợi từ 3 Tốt trở lên (`strike`: giá quân bị diệt; `charm`: gấp đôi; `transform`: chênh lệch giá; `summon`: 3 Tốt; `blast`: giá quân địch chết trừ giá quân mình chết; `hex`: giá quân địch trừ giá loại nó biến thành), không thì để bot bên trong đi trên view đã bỏ vật phẩm. Khi nó ăn được quân royal hay quân royal của nó đang bị chiếu trên phần nó thấy thì nó không dùng thuốc. Nó chỉ nhận `PlayerView`: không dùng thuốc vào thứ nó không thấy. Thuốc đặt ô (`tile`), `haste`, `swap` và thuốc uống không có luật dùng, nên kẻ địch khai chúng thì dữ liệu bị từ chối. Hiện có: `archmage`, `nightmare_king`, `warlocks`, `conclave_foe`.
- **`rules`**: id của **một** cách chơi trong `data/modes` (`forced`, `circe`), ghép thêm vào đấu trường của trận (`fog` thành `fog+circe`). Đấu trường nào đụng luật đó (`ModeDef::clash`) hay bàn của nó không hợp thì kẻ địch đó không đánh ở đó (`World::ground(id, foe)`, `grounds_of`); không còn đấu trường nào thì `World::new` từ chối dữ liệu. Hiện có: `tyrant` (bắt buộc ăn), `shogun` (tái sinh).
- **`ranks = 3`**: một bầy đông đứng ba hàng. 70% ngân sách cho đội hai hàng như thường, 30% mua thêm quân cho hàng hai sau khi hàng lính lùi lên hàng ba (`HORDE_SHARE`). Hiện có: `khan`.

Trước trận, `QuestStage` của trận nêu **loại** thuốc địch mang (`enemy_potions`), và `QuestCodex.foes` nêu `potions`, `ranks`, `rules` (tên và mô tả của luật). Lúc nào địch dùng thuốc thì người chơi không được báo trước; trong trận, túi của địch không có trong view của người chơi, và nước dùng thuốc của địch chỉ hiện khi nó công khai (luật có sẵn của `items.rs`).

## Bàn rộng và trận ba đạo quân

Roadmap 57. `[[arena]]` nhận hai kiểu bàn (`world::offset_on`):

- **Bàn chữ nhật hai người rộng từ 8 cột** (`square-10`, `square-12`): hai đội đứng giữa hai hàng nhà. Hiện có `plain`, `moor` (10×10), `highlands` (12×12).
- **Bàn chữ thập ba người có nhánh rộng từ 8 cột** (`cross-14-3`, đấu trường `crossroads`): người chơi và **hai** đội địch, ai cũng đánh ai. Đội địch thứ hai là cùng kẻ địch đó với đội quân bốc riêng; mỗi đội địch có 70% ngân sách (`RIVAL_SHARE`), mỗi bot một seed. Còn lại cuối cùng là thắng. Thủ lĩnh của người chơi bị bắt thì thua **ngay**: host không để hai bot đánh nốt (`Match::end_without_people`), và `settle_quest` ghi trận là thua. Vật phẩm của core chỉ có ở ván hai người, nên trong trận này không ai mang thuốc: thuốc của người chơi ở lại hành trình, thuốc của địch không vào trận (`QuestStage.sides` = 3 báo trước). Trận "trụ đủ lượt" không diễn ra ở đây.

Bàn lục giác, bàn tròn, Tam Quốc, Cờ Tư Lệnh không làm đấu trường: quân của hành trình là quân bàn ô vuông, ở các bàn đó chúng đi khác hẳn hoặc không đi được.

## Ghép quân

Roadmap 57. Ở mode có `merge = true` (hiện chỉ `clans`), `QuestAction::Merge { piece }` biến **ba quân cùng loại** thành một quân mạnh hơn:

- Quân mới có giá từ 1,5 tới 2,6 lần quân cũ (`MERGED_COST`), cùng tộc hay hệ với quân cũ nếu có quân như vậy, bốc từ seed của hành trình. Loại quân không có quân nào trong khoảng giá đó thì không ghép được.
- Nó đứng ở ô của quân đầu tiên trong ba quân, hết bị thương, và giữ trang bị của quân đó nếu vẫn mặc được; hai quân kia rời đội cùng trang bị của chúng. Thủ lĩnh không ghép.
- `QuestView.merges` liệt kê các loại quân đang ghép được. Không ghép khi trận đang đánh, hay khi một trong các quân đó đang luyện ở trại.

## Mở khóa và thành tích

Roadmap 57. `[[mode]]` và `[[warband]]` có `unlock`:

| `unlock` | Mở khi |
|---|---|
| `{ kind = "wins", count = 1 }` | thắng chừng đó hành trình, ở mode nào cũng được |
| `{ kind = "wins", mode = "tower", count = 1 }` | thắng chừng đó hành trình của mode đó (không tính hành trình vô tận) |
| `{ kind = "bosses", count = 2 }` | hạ chừng đó trùm, cộng mọi hành trình |
| `{ kind = "steps", count = 10 }` | đi chừng đó bước trong một hành trình |

- Hiện khóa: mode `ironman` (thắng một lần Leo tháp), đạo quân `rabble` (10 bước), `caravan` (2 trùm). Dữ liệu phải luôn còn ít nhất một mode mở có một đạo quân mở.
- **Giao diện là bên khóa**: kỷ lục nằm ở máy người chơi, nên điều kiện đi theo `QuestCodex` và trang bắt đầu so với kỷ lục (`isOpen`, `unlockText`); host bắt đầu mọi hành trình được hỏi. Di vật, thuốc, trang bị không khóa: nếu chúng phụ thuộc máy thì "Thử thách hằng ngày" không còn giống nhau cho mọi người.
- Kỷ lục (`fog-chess.quest`) có thêm `feats`: số trùm đã hạ (đếm ngay khi hạ, kể cả ở hành trình bỏ dở; `seen` nhớ hành trình đang đếm để không đếm hai lần), số bước xa nhất, mốc cao nhất và số tộc, hệ cùng đạt mốc của một đội (`withSight`, tính trên `QuestView.traits`).
- **Thành tích** (trang Thống kê, `ACHIEVEMENTS` trong `shared/lib/progress.ts`): năm thành tích của Phiêu lưu (thắng một hành trình, thắng ở 3 mode, hạ 10 trùm, đi 30 và 60 bước) và ba của tộc hệ (đạt mốc 3, hai tộc hệ cùng ở mốc 3, sáu tộc hệ cùng đạt mốc). Trang Phiêu lưu báo tổng (`questFeats`) cho `Progress.quest` qua `withQuestFeats`.

## Host

- Hành trình nằm trong `Host.quest` và file `<thư mục lưu>/quest.json` (`format: "fog-chess-quest"`, `version: 1`; ghi qua file tạm rồi đổi tên). File viết trước roadmap 55 không có `run.endless`: hành trình đó có hồi cuối như cũ. File không đọc được hay không khớp dữ liệu hiện tại thì bị bỏ qua, không xóa.
- Request: `QuestCodex` (mọi tên và mô tả), `QuestState`, `QuestBegin { mode, warband, seed, endless, level, perks }`, `QuestAct { action }`, `QuestFight`, `QuestAbandon`, `QuestPuzzle` (câu đố của chặng cờ thế, trả `Response::Puzzle`). Trả `Response::Quest { quest }` (`QuestView`), riêng `QuestFight` trả `Response::Game`.
- `QuestFight` mở trận như một ván một người (Trắng là người chơi, Đen là bot, trận ba đạo quân thêm một bot nữa; bot của kẻ địch mang thuốc là `Alchemist`); gọi lại khi trận đang dở thì đi tiếp ván đó, kể cả sau khi đóng app (các nước đã đi nằm trong `quest.json`).
- Sau mỗi request của ván, host chép nước đi vào hành trình; ván xong thì dựng `Report` (kết quả, quân còn sống, quân địch bị ăn, thuốc đã dùng) và gọi `Run::finish_battle` đúng một lần.
- Trận của hành trình **không lưu thành ván riêng** (`SaveGame` bị từ chối, không tự lưu "ván đang dở"), **không đấu lại** bằng `Rematch` (hành trình quyết định trận kế tiếp), và chỉ **đi lại** được số lần di vật cho phép (`QuestStage` của trận có `takebacks`: số lần còn lại).
- Trận đang đánh **không có máy giúp**: `Hint` bị từ chối và `Snapshot.analysis` tắt (không bàn phân tích, không cột lợi thế) tới khi trận xong; xong rồi thì xem lại và phân tích như mọi ván. Ván của trận không tính hạng, không vào thống kê.
- `QuestView` không có seed của các lần bốc sau, và trước trận chỉ nêu **loại quân** của địch, không nêu số lượng hay chỗ đứng.

## Giao diện

- Trang "Phiêu lưu" (`QuestPage.tsx`, mục `quest` của menu và thanh bên) chỉ vẽ `QuestView` và gửi `QuestAct`; nó hỏi lại `QuestState` mỗi lần mở, nên luôn theo host. Tên, mô tả, hình (`icon`) lấy từ `QuestCodex`; hình là các nét vẽ trong `QuestIcon.tsx`.
- Vào trận: `App.fightQuest` gửi `QuestFight`, nhận ván như mọi ván một người và ghi nhớ nó là trận của hành trình (`battle`, `inBattle`): khi đó không có nút lưu ván, ván mới, gợi ý, máy giúp; nút đi lại chỉ hiện khi di vật còn cho; khung `.quest-return` và nút `.end-quest` của hộp kết thúc đưa về trang hành trình. Lời trong hộp kết thúc là `notes` của hành trình (host đã ghi kết quả trước khi trả lời).
- **Túi thuốc** (`.satchel`, trong cột bên phải): vẽ từ `view.items` và `info.items` (`satchelOf`). Bấm một lọ (`using`) rồi bấm ô: ô đích là các nước `use` của lọ đó trong `view.legal_moves` (`usesOf`), gửi qua `submit` như mọi nước. Lọ đang cầm, quân đang chọn và quân cầm từ tay loại trừ nhau.
- Kỷ lục từng mode nằm ở `localStorage` (`fog-chess.quest`); hành trình đã xong chỉ được đếm một lần (`withRun`).
- **Roadmap 57**: thẻ mode và đạo quân chưa mở có hình ổ khóa, dòng nói điều kiện kèm tiến độ (`(1/2)`), và không bấm được. Trang trước trận nêu thuốc của địch, luật của trùm, bàn rộng, trận ba đạo quân, bầy ba hàng. Trang thắng có nút "Đi tiếp vô tận" khi `continues`; cột đội quân có nút "Ghép 3 …" cho từng loại trong `merges`.
- **Âm thanh** (`shared/lib/sound.ts`, tổng hợp bằng Web Audio như mọi tiếng của game): mỗi loại hiệu ứng của vật phẩm một tiếng (`itemSound`), tiếng nhận di vật và mua hàng ở trang hành trình (`runNews`), tiếng thắng và thua khi một trận kết thúc (`battleSound`). **Hoạt cảnh**: ô vừa có vật phẩm được dùng lóe sáng một lần theo màu của loại hiệu ứng (`itemUsed` đọc `my_last_move` và `opponent_last_move`, nên nước của địch trong sương không lóe; `Board` nhận `flash`); di vật vừa nhận nảy lên trong danh sách. Tiếng theo cài đặt âm thanh, ô lóe sáng theo cài đặt hoạt cảnh; cả hai hoạt cảnh tắt khi hệ điều hành yêu cầu giảm chuyển động.

## Test

- `crates/core/tests/items.rs`: từng hiệu ứng, từ chối, không rò rỉ (túi đối thủ, ô đích trong sương, quân ẩn ở ô đích), ván ngẫu nhiên có vật phẩm.
- `crates/data/tests/quest.rs`: mọi mode × mọi đạo quân chơi tới cuối với lựa chọn ngẫu nhiên trên catalog thật; cùng seed cùng kết quả; mọi lọ thuốc vào trận được ở mọi đấu trường nó dùng được.
- `crates/data/tests/quest_rules.rs`: từng luật một: thương vong theo mode, thủ lĩnh không tính, thua mất mạng và đánh lại, hòa, trận trụ đủ lượt, trang bị, di vật, hình của đường đi (40 seed mỗi mode nhánh), cùng seed cùng hành trình, chặng trận chỉ nêu loại quân địch.
- `crates/host/tests/quest.rs`: bắt đầu, vào trận, thua mất mạng, thắng nhận thưởng, đóng mở lại giữa trận, không lưu được, đi lại theo di vật, không đấu lại, không gợi ý hay phân tích khi trận đang đánh.
- `crates/brain/tests/alchemist.rs`: bot mang thuốc dùng món lợi nhất, không phí thuốc vào quân rẻ, không dùng khi đang nguy, bot bên trong không thấy vật phẩm, ván sương ngẫu nhiên chỉ có nước hợp lệ.
- `crates/data/tests/quest_more.rs` (roadmap 57): thuốc của địch và view của hai bên, ván với địch mang thuốc chơi tới cuối, kẻ địch có luật riêng, bầy ba hàng, hàng ba ở sâu, bàn rộng, trận ba đạo quân, đi tiếp sau khi thắng, ghép quân, codex.
- `crates/host/tests/quest_more.rs`: địch dùng thuốc qua host và người chơi không bao giờ cầm thuốc của địch, trận ba đạo quân thua ngay khi người chơi rời ván, `merge` và `continue` qua JSON.
- Roadmap 63 (bốn hiệu ứng vật phẩm mới, thử thách, cờ thế, thuốc uống, dấu ấn): danh sách ở [quest-trials.md](quest-trials.md#test).
- `app`: `quest.test.ts` (mọi `icon` trong `data/quest` có hình; kỷ lục; đội hình; mở khóa; tổng cho thành tích; tiếng của hành trình), `itemUse.test.ts` (ô lóe sáng), `progress.test.ts` (thành tích), e2e `quest.mjs`.

## Thêm nội dung

- Mode, đạo quân, di vật, thuốc, trang bị, sự kiện, kẻ địch, đấu trường (hiện 20, 12, 42, 37, 44, 17, 28, 20), lời nguyền, thiên phú, nhiệm vụ (10, 10, 8), thử thách, dấu ấn (9, 15): thêm mục vào file tương ứng trong `data/quest/`; `icon` mới thì thêm hình vào `QuestIcon.tsx` (test báo khi thiếu).
- Loại hiệu ứng di vật hay sự kiện mới: thêm vào `RelicEffect`/`EventEffect` (`crates/quest/src/data.rs`) và nơi dùng trong `run.rs`.
- Hiệu ứng vật phẩm mới: thêm vào `ItemEffect` và `items.rs` (ô đích, `apply_use`, va chạm với quân ẩn), kèm test không rò rỉ.
