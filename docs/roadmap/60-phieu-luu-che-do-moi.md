# Roadmap 60 — Phiêu lưu: thêm chế độ PvE và các hệ thống đi kèm

**Trạng thái**: XONG (01/01/2027). Luật đã làm: [rules/quest-modes.md](../rules/quest-modes.md); nhật ký: [history/60-phieu-luu-che-do-moi.md](../history/60-phieu-luu-che-do-moi.md).

## Yêu cầu của user

"Game đang quá đơn điệu, tôi muốn làm thêm các mode chơi kiểu PvE, roguelike leo tháp… (làm nhiều mode nhất có thể, hai mode trên chỉ là gợi ý, có thể tham khảo thêm các loại, kiểu chơi khác phù hợp với game cờ, tham khảo các tựa game nổi của các dòng này), làm luôn cả các hệ thống đi kèm nữa" (31/12/2026, nói với phiên "Thêm các mode chơi cờ mới"; không cần chốt gì thêm).

Phiêu lưu đã có 10 chế độ (roadmap 51, 55, 57). Roadmap này thêm 10 chế độ nữa và bốn hệ thống quanh chúng. Thể loại chỉ cho **cơ chế chung** (bậc khó tăng dần, tiến trình giữ qua các lượt chơi, cờ tự hành, giải đấu, đặt cược); tên, lời và nội dung đều viết riêng cho game này.

## Thiết kế

Mọi thứ vẫn là dữ liệu trong `data/quest/*.toml`; code chỉ thêm các *loại* mới. Field mới nào cũng có mặc định, nên `quest.json` vẫn `version` 1 và hành trình đang dở ra y như cũ.

### 1. Chế độ mới

| Chế độ | Điểm riêng | Field mới của `[[mode]]` |
|---|---|---|
| `blitz` Chớp nhoáng | Mỗi trận phải bắt được thủ lĩnh địch trong số lượt cho phép; hết lượt hay hòa là thua | `deadline` |
| `melee` Hỗn chiến | Trận nào cũng ba đạo quân đánh lẫn nhau | chỉ dữ liệu (`arenas`), đấu trường `named` |
| `grand` Đại chiến trường | Bàn 10x10 tới 14x14, kẻ địch nào cũng đứng ba hàng | `horde` |
| `squad` Biệt đội | Đội quân tối đa 5 quân tính cả thủ lĩnh, ba đạo quân riêng | `roster` |
| `auto` Cờ tự hành | Người chơi mua quân, ghép quân, xếp đội hình; bot đánh thay cả trận, người chơi xem | `auto` |
| `chaos` Loạn thế | Mỗi trận bốc một luật lạ có sẵn của game (nguyên tử, tái sinh, hai nước mỗi lượt…) | `twists` |
| `league` Giải đấu | Đấu vòng tròn với các kỳ thủ có tên, có bảng điểm; thua không mất mạng, vô địch là thắng | `league` |
| `gamble` Canh bạc | Trước mỗi trận được nâng cược hai lần: địch mạnh hơn, thưởng lớn hơn | `stakes` |
| `weekly` Thử thách tuần | Seed là tuần, giống nhau cho mọi người, kèm hai lời nguyền bốc từ seed | `weekly`, `curses` |
| `gauntlet` Võ đài tinh nhuệ | Chỉ có trận tinh nhuệ (hai lần là "cái bóng") và trùm | chỉ dữ liệu, `FoeDef.mirror` |

- **`deadline`** (số lượt của mỗi bên): `battle::compose` đặt `max_plies`; ván hòa (kể cả hết lượt) của trận có hạn là **thua**. Trận "trụ đủ lượt" của kẻ địch (`survive`) giữ luật của nó.
- **`horde`**: mọi kẻ địch của chế độ đứng ba hàng, như kẻ địch có `ranks = 3`.
- **`roster`**: số quân tối đa của đội (0 = 16). Chiêu mộ, phần thưởng, cửa hàng đều hỏi cùng một chỗ.
- **`auto`**: host cho bot ngồi cả hai ghế. Bot của người chơi cùng loại, cùng bậc với bot địch, và là `Alchemist` khi đội có thuốc. Ván là ván chỉ có bot (roadmap 45): giao diện gửi `PlayBots` từng lượt và chỉ thấy view của Trắng; trong trận của hành trình `TakeSeat` bị từ chối (đổi phía là thấy quân địch trong sương).
- **`twists`**: danh sách id cách chơi của `data/modes`. Trận với kẻ địch không có luật riêng bốc một luật trong đó (`Battle.twist`), ghép vào đấu trường như `FoeDef.rules`. Luật nào không ghép được với đấu trường nào của chế độ thì dữ liệu bị từ chối.
- **`league`**: các kẻ địch có tên trong `pattern` là các kỳ thủ. Thắng 3 điểm, hòa 1, thua 0; thua không mất mạng và không đánh lại. Sau mỗi trận các kỳ thủ còn lại đấu với nhau (kết quả bốc từ seed, theo `budget`). Hết `pattern`, đứng đầu bảng (bằng điểm thì người chơi xếp trên) là thắng hành trình.
- **`stakes`**: `QuestAction::Raise` ở trận chưa bắt đầu, tối đa hai lần: trận được bốc lại với ngân sách địch +30% mỗi mức; thắng thì vàng +60% mỗi mức, phần thưởng hiếm hơn, mức 2 thêm một nhóm di vật.
- **`weekly`**: như `daily`, giao diện gửi seed là năm và số tuần ISO (`yyyyww`). **`curses`**: số lời nguyền host bốc từ seed lúc bắt đầu.
- Kẻ địch **"cái bóng"** (`[[foe]]` có `mirror = true`): đội quân của nó là bản sao đội của người chơi (loại gốc, không trang bị), thủ lĩnh là của nó.

### 2. Lời nguyền và bậc thử thách

- `data/quest/curses.toml`: `[[curse]]` có `order`, `heat` (phần trăm cộng vào điểm) và `effect`. Hiệu ứng dùng chung enum với di vật (`RelicEffect`), thêm các biến thể bất lợi: `enemy_stronger`, `enemy_smarter`, `dearer`, `poorer`, `fewer_choices`, `frail`, `grim` (thương vong nặng thêm một nấc), `no_rest`.
- **Bậc N** của một hành trình = N lời nguyền đầu tiên theo `order` (`QuestBegin.level`). Điểm nhân `(100 + tổng heat) / 100`.
- Bậc mở dần theo từng chế độ: thắng bậc N thì mở bậc N + 1. Như mọi khóa (roadmap 57), khóa nằm ở giao diện cùng kỷ lục; host không từ chối.
- Chế độ theo lịch (`daily`, `weekly`) không nhận bậc và thiên phú: ai cũng phải gặp cùng một hành trình.

### 3. Tinh thạch và thiên phú

- Hành trình kết thúc cho **tinh thạch**: `điểm / 10` (`QuestView.shards`, host tính), giao diện cộng một lần vào ví ở `localStorage`.
- `data/quest/perks.toml`: `[[perk]]` có `cost` và `effect` (cùng enum, thêm `start_gold`). Mua ở trang đầu của Phiêu lưu; đã mua thì mọi hành trình mới (trừ chế độ theo lịch) mang nó (`QuestBegin.perks`, `Run.perks`).
- Di vật, lời nguyền, thiên phú đi qua một chỗ (`Run::effects`): hiệu ứng mới tự có ở cả ba.

### 4. Nhiệm vụ hằng ngày và nhật ký hành trình

- `data/quest/missions.toml`: `[[mission]]` có `goal` (`battles`, `elites`, `bosses`, `steps`, `runs`, `wins`, `score`) và `shards`. Mỗi ngày giao diện chọn ba nhiệm vụ theo ngày; tiến độ tính từ các hành trình **kết thúc trong ngày**; xong thì nhận tinh thạch một lần.
- Nhật ký: 30 hành trình gần nhất (ngày, chế độ, bậc, điểm, thắng hay thua) ở `localStorage`, xem ở trang đầu.

### Không làm

- Chế độ có đồng hồ thật: đồng hồ của trận không nằm trong `quest.json`, đóng mở lại app là có lại đủ giờ.
- Hành trình bằng câu đố, cờ thế: host giữ câu đố tách khỏi hành trình; ghép hai thứ là một roadmap riêng.

## Ảnh hưởng tới code

- `crates/quest`: `data.rs` (field mới, `CurseDef`, `PerkDef`, `MissionDef`, biến thể mới của `RelicEffect`), `run.rs` (`effects`, bậc, cược, bảng điểm, giới hạn đội), `league.rs` (mới), `battle.rs` (hạn lượt, cái bóng, `auto`), `world.rs` (đấu trường theo luật của trận, đấu trường `named`), `view.rs`.
- `crates/host`: `quest.rs` (hai ghế bot, `QuestBegin` nhận bậc và thiên phú), `lib.rs` (`TakeSeat` trong trận).
- Giao thức **v48**: `QuestBegin.level`, `QuestBegin.perks`; `QuestAction::Raise`; field mới của `QuestView`, `QuestStage`, `QuestModeInfo`, `QuestCodex`.
- App: `features/quest` (`QuestPage.tsx`, `QuestMeta.tsx` mới, `quest.ts`, `meta.ts` mới), `shared/board/QuestIcon.tsx`, `shared/i18n/questStrings.ts`, vài dòng quanh `fightQuest` của `App.tsx`.

## Test bắt buộc

- Mọi chế độ mới × mọi đội quân của nó chơi được tới cuối (test có sẵn tự bao).
- Hành trình của chế độ cũ không đổi với cùng seed khi không có bậc và thiên phú.
- Từng loại mới: hạn lượt (hòa là thua), giới hạn đội, luật lạ có đấu trường và ghép thành ván, bảng điểm của giải (tổng điểm mỗi vòng hợp lệ, thua không mất mạng, đứng đầu là thắng), nâng cược (tối đa hai lần, chỉ trước trận), cái bóng (đúng loại quân của người chơi), bậc (N lời nguyền đầu, điểm nhân theo heat), thiên phú (hiệu ứng có thật; chế độ theo lịch từ chối), lời nguyền của tuần bốc từ seed.
- Host: trận của Cờ tự hành không có ghế người, `PlayBots` đánh tới hết và hành trình nhận kết quả; `TakeSeat` bị từ chối; view của người xem không có túi của địch.
- Giao diện: kỷ lục cũ đọc được; tinh thạch cộng một lần mỗi hành trình; nhiệm vụ của ngày; bậc mở dần; e2e `quest.mjs`.

## Cách hiểu của Claude (đổi được)

User không chốt chi tiết nào ngoài yêu cầu ở trên; các điểm dưới là Claude tự chọn (01/01/2027), đổi được bằng dữ liệu hoặc vài dòng code:

- **Chọn mười chế độ nào**: mỗi chế độ đổi một thứ khác nhau của hành trình (thời hạn, số bên, cỡ bàn, cỡ đội, ai đánh, luật của trận, cách tính thắng thua, rủi ro, lịch, loại trận), để chúng không chỉ là "Leo tháp với số khác".
- **Tinh thạch, thiên phú, bậc đã mở, nhiệm vụ, nhật ký nằm ở máy người chơi** (`localStorage`), như kỷ lục và khóa của roadmap 57. Host không giữ ví; ai sửa `localStorage` thì chỉ tự làm dễ trò chơi một người của mình.
- **Chế độ theo lịch không nhận bậc và thiên phú**, để mọi người gặp cùng một hành trình.
- **Thiên phú đã mua thì luôn mang**, không có màn chọn bật tắt từng món.
- **Giải đấu**: thua không mất mạng (mạng chỉ còn là con số cho điểm thưởng), bằng điểm thì người chơi xếp trên, không có vô tận.
- **Cờ tự hành**: bot của người chơi cùng loại, cùng bậc với bot địch, để thắng thua nằm ở đội quân và cách xếp; người chơi không can thiệp giữa trận, chỉ xem (bỏ trận là bỏ hành trình).
- **Canh bạc**: nâng cược bốc lại đội địch; thua thì đánh lại ở cùng mức cược.
- **Các con số** (heat của lời nguyền, giá thiên phú, thưởng nhiệm vụ, 30 lượt của Chớp nhoáng, 85% và 60% sức địch, +30% và +60% mỗi mức cược, 15 điểm mỗi điểm bảng, 10 điểm một tinh thạch) chưa qua chơi thử bằng tay: cần người chơi thật cân lại.

## Việc chơi thử bằng tay

Chưa ai chơi thử bằng tay. Test tự động chơi mọi chế độ × mọi đạo quân tới hết bằng lựa chọn ngẫu nhiên, và e2e mở từng phần mới của giao diện; độ khó và nhịp chơi thì chỉ người chơi mới đánh giá được.
