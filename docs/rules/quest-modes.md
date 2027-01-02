# Phiêu lưu: mười chế độ của roadmap 60, lời nguyền, tinh thạch, nhiệm vụ

Roadmap 60. Luật chung của hành trình (bản đồ, trận, thương vong, cửa hàng, điểm) ở [quest.md](quest.md); file này chỉ nói phần thêm. Đọc khi đụng tới các field `deadline`, `horde`, `roster`, `auto`, `twists`, `league`, `stakes`, `weekly`, `curses` của `[[mode]]`, tới `data/quest/{curses,perks,missions}.toml`, `crates/quest/src/league.rs`, hay `features/quest/{meta.ts,QuestMeta.tsx,QuestTable.tsx}`.

Thể loại chỉ cho cơ chế chung (bậc khó tăng dần, tiến trình giữ qua các lượt chơi, cờ tự hành, giải đấu, đặt cược); tên, lời, kẻ địch đều viết riêng cho game này.

## Chế độ

| Mode | Dạng | Điểm riêng | Field |
|---|---|---|---|
| `blitz` Chớp nhoáng | đường thẳng, 1 hồi | Mỗi trận phải ăn thủ lĩnh địch trong 30 lượt; địch yếu hơn (85%) | `deadline = 30` |
| `melee` Hỗn chiến | nhánh, 2 hồi | Trận nào cũng ba đạo quân trên bàn chữ thập | `arenas` gồm bốn đấu trường chữ thập |
| `grand` Đại chiến trường | nhánh, 2 hồi | Bàn 10×10 tới 14×14, kẻ địch nào cũng đứng ba hàng | `horde`, `arenas` |
| `squad` Biệt đội | nhánh, 2 hồi | Đội tối đa 5 quân tính cả thủ lĩnh; ba đạo quân riêng; địch nhẹ (60%) | `roster = 5` |
| `auto` Cờ tự hành | đường thẳng, nhiều cửa hàng | Người chơi tuyển, xếp, ghép quân; vào trận bot đánh thay | `auto`, `merge`, `leaning = 100` |
| `chaos` Loạn thế | nhánh, 2 hồi | Mỗi trận bốc thêm một luật lạ của game | `twists` |
| `league` Giải đấu | đường thẳng, 5 vòng | Bảng điểm với năm kỳ thủ; thua không mất mạng; đứng đầu là vô địch | `league` |
| `gamble` Canh bạc | nhánh, 2 hồi | Trước trận được nâng cược hai lần; khởi đầu 30 vàng, 2 mạng | `stakes` |
| `weekly` Thử thách tuần | nhánh, 3 hồi | Seed là tuần, giống nhau cho mọi người, kèm hai lời nguyền bốc từ seed | `weekly`, `curses = 2` |
| `gauntlet` Võ đài tinh nhuệ | đường thẳng | Chỉ có tinh nhuệ và trùm, hai lần gặp "cái bóng"; khóa tới khi thắng Đột kích | `pattern`, `level = 1` |

Field mới nào của `[[mode]]` cũng có mặc định (tắt), và lần bốc mới chỉ xảy ra ở chế độ dùng nó: hành trình của mười chế độ cũ với cùng seed ra y như trước (test `the_grounds_of_the_new_modes_change_nothing_for_the_others`), `quest.json` vẫn `version` 1.

- **`deadline`** (số lượt của mỗi bên): `battle::compose` đặt `max_plies = deadline × số bên`. Ván hòa của trận có hạn, kể cả hết lượt, là **thua trận** (mất mạng, đánh lại). Trận "trụ đủ lượt" của kẻ địch (`survive`) giữ luật của nó. `QuestStage.deadline` báo trước trận.
- **`horde`**: mọi kẻ địch của chế độ đứng ba hàng như kẻ địch có `ranks = 3` ([quest.md](quest.md#kẻ-địch-mang-thuốc-có-luật-riêng-đứng-ba-hàng)).
- **`roster`**: số quân tối đa của đội, tính cả thủ lĩnh (0 = 16). Mọi chỗ thêm quân hỏi `Run::cap`; đội đầy thì phải cho một quân ra đi (`Dismiss`) trước. `QuestView.roster_cap`.
- **`twists`**: danh sách id cách chơi của `data/modes` (hiện `atomic`, `circe`, `forced`, `rifle`, `andernach`). Trận với kẻ địch không có `rules` riêng bốc một luật trong đó (`Battle.twist`), ghép thêm vào đấu trường; luật riêng của kẻ địch thắng luật của trận (`world::added_rules`). `World::new` dựng sẵn một ván cho mỗi cặp (đấu trường, luật thêm) hợp nhau và từ chối dữ liệu khi một luật không phải cách chơi của game hay không ghép được với đấu trường nào của chế độ. `QuestStage.twist` và `QuestCodex.twists` (tên, mô tả) cho người chơi đọc trước khi vào trận.
- **`weekly`**: như `daily`, seed do giao diện gửi là năm và số tuần ISO (`yyyyww`, `weeklySeed`). **`curses`**: số lời nguyền bốc từ seed lúc bắt đầu, ngoài các lời nguyền của bậc.
- **Đấu trường `named`** (`[[arena]]` có `named = true`: `greatcross`, `mistcross`, `stonecross`, `steppe`): chỉ chế độ nêu nó trong `arenas` mới đánh ở đó (`QuestModeDef::fights_on`), nên túi đấu trường của các chế độ khác không đổi.
- **Cái bóng** (`[[foe]]` có `mirror = true`, hiện `shadow`): đội quân của nó là các quân khỏe của người chơi, đúng ô, loại gốc không trang bị, quanh thủ lĩnh của chính nó (`Run::shadow`). Ngân sách và `families` không dùng tới.

### Cờ tự hành

`Composed.auto`: host cho bot ngồi cả hai ghế. Bot của người chơi cùng loại, cùng bậc với bot địch (seed khác), và là `Alchemist` khi đội mang thuốc. Ván là ván chỉ có bot (roadmap 45) xem từ phía Trắng (`Match::watched_here`): giao diện gửi `PlayBots` từng lượt, `QuestView.auto` và `QuestModeInfo.auto` báo trước.

**Không rò rỉ**: người chơi chỉ nhận view của Trắng như ở mọi trận. Trong trận của hành trình `TakeSeat` sang màu khác bị từ chối (đổi phía là thấy quân địch trong sương); `Hint`, `Takeback`, `Resign` bị từ chối vì không có ghế người. Bỏ trận thì bỏ cả hành trình (`QuestAbandon`).

### Giải đấu

`crates/quest/src/league.rs`. Các kẻ địch có tên trong `pattern` là các kỳ thủ (`QuestModeDef::rivals`); `Run.table` giữ một dòng cho người chơi và mỗi kỳ thủ.

- Thắng 3 điểm, hòa 1, thua 0. **Thua không mất mạng và không đánh lại**; hòa cũng đi tiếp.
- Sau mỗi trận của người chơi, các kỳ thủ còn lại đấu với nhau (`play_round`): cặp đấu xoay theo vòng, 25% hòa, còn lại bên có `budget` lớn hơn thắng nhiều hơn; kết quả bốc từ seed của hành trình.
- Hết `pattern`, người chơi **đứng đầu bảng** (bằng điểm thì người chơi xếp trên) là thắng hành trình; không thì thua. Mỗi điểm của người chơi thêm 15 vào điểm hành trình.
- Giải đấu không đi vô tận, cũng không "đi tiếp sau khi thắng".
- `QuestView.table` đã xếp hạng và có sẵn `points`: giao diện chỉ vẽ (`QuestTable.tsx`).

### Canh bạc

`QuestAction::Raise` ở trận chưa bắt đầu, tối đa `MAX_STAKE` = 2 lần (`Run::may_raise`). Mỗi lần trận được bốc lại với ngân sách địch +30%. Thắng: vàng +60% mỗi mức, chiến lợi phẩm lấy từ nhóm hiếm hơn một bậc mỗi mức, và ở mức 2 thêm một nhóm di vật để chọn. Thua thì mất mạng như thường và đánh lại với cùng mức cược. `QuestStage.stake` (mức hiện tại), `QuestStage.raises` (còn nâng được nữa không).

## Lời nguyền và bậc thử thách

`data/quest/curses.toml`: `[[curse]]` có `order`, `heat` (phần trăm cộng vào điểm) và `effect`. Hiệu ứng dùng chung enum với di vật (`RelicEffect`), thêm các biến thể bất lợi:

| `effect.kind` | Việc |
|---|---|
| `enemy_stronger { percent }` | ngân sách địch tăng |
| `enemy_smarter { levels }` | bot địch nghĩ sâu thêm (vẫn tối đa bậc 5) |
| `dearer { percent }` | giá cửa hàng tăng |
| `poorer { percent }` | vàng của mỗi trận giảm |
| `fewer_choices` | mỗi phần thưởng bớt một món (không dưới 2) |
| `frail { lives }` | khởi đầu ít mạng hơn (luôn còn 1) |
| `grim` | thương vong nặng thêm một nấc: `none` thành `wound`, `wound` thành `death` (`Run::casualties_rule`) |
| `no_rest` | trại không cho nghỉ (`Run::rests`); luyện, pha thuốc, chiêu mộ vẫn được |

- **Bậc N** = N lời nguyền đầu tiên theo `order` (`QuestBegin.level`, `Start.level`). Hiện có 10 lời nguyền, nên bậc từ 0 tới 10.
- **Điểm** nhân `(100 + tổng heat) / 100` (`Run.heat`, `QuestView.heat`).
- **Bậc mở dần theo từng chế độ**: thắng bậc N thì mở bậc N + 1. Như mọi khóa của Phiêu lưu, khóa nằm ở giao diện (`openLevel`), host không từ chối.
- **Chế độ theo lịch** (`daily`, `weekly`; `QuestModeDef::is_calendar`) không nhận bậc và thiên phú: `Run::start` trả lỗi, vì ai cũng phải gặp cùng một hành trình. `QuestModeInfo.levels` báo chế độ nào chọn được bậc.
- Di vật, lời nguyền, thiên phú đi qua **một chỗ** (`Run::effects`): hiệu ứng mới của `RelicEffect` tự có ở cả ba.

## Tinh thạch và thiên phú

- Hành trình kết thúc cho **tinh thạch**: `điểm / 10` (`Run::shards`, `QuestView.shards`, chỉ khác 0 ở chặng `over`). Giao diện cộng một lần vào ví.
- `data/quest/perks.toml`: `[[perk]]` có `cost` (tinh thạch) và `effect` (cùng enum, thêm `start_gold { amount }`). Mua ở tab "Thiên phú" của trang đầu; đã mua thì mọi hành trình mới, trừ chế độ theo lịch, mang nó (`QuestBegin.perks`, `Run.perks`). Host từ chối id lạ và id lặp.
- **Ví, thiên phú đã mua, bậc đã mở, nhật ký và nhiệm vụ đã nhận nằm ở máy người chơi** (`localStorage`, khóa `fog-chess.quest-meta`, tách khỏi kỷ lục `fog-chess.quest`). Host không giữ và không kiểm ví: đây là tiến trình của trò chơi một người, cùng chỗ với kỷ lục.
- Hành trình "đi tiếp sau khi thắng" kết thúc hai lần: lần hai chỉ cộng phần tinh thạch hơn lần đầu (`QuestMeta.paid`).

## Nhiệm vụ hằng ngày và nhật ký

- `data/quest/missions.toml`: `[[mission]]` có `goal = { kind, count }` (`battles`, `elites`, `bosses`, `steps`, `runs`, `wins`, `score`) và `shards`.
- Mỗi ngày giao diện chọn **ba** nhiệm vụ theo ngày (`missionsOf`); tiến độ tính trên các hành trình **kết thúc trong ngày** của nhật ký (`missionDone`); `score` là điểm cao nhất của một hành trình, các loại khác là tổng. Xong thì nhận tinh thạch một lần (`withClaim`).
- **Nhật ký**: 30 hành trình gần nhất (ngày, chế độ, vô tận hay không, bậc, điểm, số trận, số trùm, thắng hay thua), tab "Lịch sử".

## Giao diện

- Trang đầu có bốn tab (`[data-quest-tab]`): chế độ, thiên phú, nhiệm vụ, lịch sử; ví tinh thạch ở góc. Chọn chế độ có `levels` thì hiện hàng bậc (`LevelPicker`) với các lời nguyền của bậc đó và phần trăm điểm cộng.
- Trang trước trận nêu luật của trận, hạn lượt, khung nâng cược; trận của Cờ tự hành có nút "Xem trận". Bảng xếp hạng của giải hiện suốt hành trình. Cột bên nêu lời nguyền và thiên phú của hành trình; đầu đội quân nêu giới hạn số quân.
- Trong trận tự đánh, thanh tên của Trắng là "Đội quân của bạn" (`PlayerBar` nhận `title`), không phải tên nhân vật của bot.
- Hàm thuần ở `meta.ts` (test `meta.test.ts`); thành phần ở `QuestMeta.tsx`, `QuestTable.tsx`; chữ ở `questMetaStrings.ts`.

## Test

- `crates/data/tests/quest_modes.rs`: hạn lượt (hòa là thua), giới hạn đội, luật lạ có đấu trường và ghép thành ván, bảng điểm của giải, nâng cược, cái bóng, bậc và heat, lời nguyền làm địch mạnh và khôn hơn, thiên phú, chế độ theo lịch từ chối bậc, lời nguyền của tuần, trận tự đánh, hành trình của chế độ cũ không đổi.
- `crates/data/tests/quest.rs` tự bao mọi chế độ × mọi đạo quân của nó (có nâng cược ngẫu nhiên).
- `crates/host/tests/quest_modes.rs`: bậc và thiên phú qua request, nâng cược qua request, trận tự đánh xem tới hết với `TakeSeat`, `Hint`, `Takeback`, `Resign` bị từ chối, đóng mở lại giữa trận tự đánh.
- `scripts/host-smoke.mjs` (bước Phiêu lưu), `app`: `meta.test.ts`, e2e `quest.mjs` (ảnh 23–30) và `mobile.mjs` (các tab, bảng của giải trên màn hình hẹp).

## Không làm

- Chế độ có đồng hồ thật: đồng hồ của trận không nằm trong `quest.json`, đóng mở lại app là có lại đủ giờ.
- Hành trình bằng câu đố, cờ thế: host giữ câu đố tách khỏi hành trình.
