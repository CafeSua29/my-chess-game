# Phiêu lưu: huân chương, dấu ấn mới, di vật đếm việc, cửa hàng, cấm chế, lối vòng

Roadmap 67 (tham khảo Balatro: chỉ lấy cơ chế, tên và nội dung viết riêng). Luật chung của hành trình: [quest.md](quest.md); dấu ấn, thuốc uống, `boon` của di vật: [quest-trials.md](quest-trials.md). Code: `crates/quest/src/{medal,shop,detour,outfit}.rs`, dữ liệu `data/quest/`.

## Ý chính

- Một quân có **ba lớp nâng cấp**: trang bị và dấu ấn nói quân **là gì trong trận** (chúng làm ra loại quân riêng của ván), huân chương nói **trận mang lại gì cho hành trình** (vàng, quà, mạng, quân hộ tống). Huân chương không đổi gì trên bàn.
- Mọi thứ là dữ liệu. Field mới nào cũng mặc định tắt; lần bốc mới đặt sau các lần bốc cũ của cùng bước, nên chế độ không bật thì hành trình của nó giữ nguyên.
- Kẻ địch chỉ cấm thứ của **người chơi** và cấm chế là điều công khai của **loại** kẻ địch: view không nói gì thêm về số quân hay chỗ đứng.

## Sức mạnh mới của `Boon` (core)

Tám field, đều là kỹ năng `PieceDef` đã có: `guards`, `shields` (số bước Vua; lấy số lớn hơn), `steps` (lấy số lớn hơn), `paralyzes`, `withdraws`, `pinches`, `mirrors`, `perishes`. Áp qua `Boon::given_to`: phần làm quân không hợp lệ thì tự bỏ (`steps` với quân đã `moves_again`, `mirrors` với quân phong cấp khi ăn…). `Boon::unheard_of` từ chối `withdraws`, `pinches` ở Tam Quốc và `mirrors` ở Cờ Tư Lệnh. Bảng ở [synergy.md](synergy.md).

## Dấu ấn: 44 loại

`[[mark]]` có `boon` và ba field mới; phải có `boon` hoặc `wild`, nếu không catalog không nạp.

| Field | Việc làm |
|---|---|
| `wild = "races"` hay `"classes"` | quân tính vào **mọi tộc** (hay mọi hệ) khi đếm mốc của trận (`Wild::given_to` thêm mọi trait của trục đó vào loại quân ra trận) |
| `brittle = true` | quân bị ăn trong trận **thắng** thì mất hẳn, kể cả khi có quân y hay huân chương `lasting`; tính vào `stats.lost` |
| `fades = n` | sau `n` trận thắng mà quân ra trận, dấu ấn tự mất (`Unit.marked_for` đếm; khắc dấu mới thì đếm lại) |

`gold` và `lasting` của dấu ấn (roadmap 63) nay là của huân chương; ba dấu ấn `gilded`, `golden`, `veteran` thành huân chương cùng id. Hành trình lưu trước đó có quân mang chúng: host gọi `Run::renew` lúc nạp, dấu ấn đó chuyển sang ô huân chương của quân (thủ lĩnh từng mang thì vẫn giữ, dù từ nay thủ lĩnh không nhận huân chương mới).

## Huân chương: 18 loại

`data/quest/medals.toml`, `[[medal]]`. Mỗi quân mang **một**, cái mới thay cái cũ; **thủ lĩnh không mang**; huân chương `trains_after` chỉ cho quân còn bậc để luyện (`Run::takes_medal`).

| Field | Việc làm |
|---|---|
| `gold`, `grows` | vàng sau mỗi trận thắng mà quân ra trận; `grows` cộng thêm cho mỗi trận trước đó (`Unit.decorated_for`) |
| `bounty` | vàng cho mỗi quân địch bị ăn trong trận thắng đó |
| `lasting` | quân bị ăn trong trận thắng trở lại ngay, không bị thương, không chết |
| `takebacks` | thêm lượt đi lại trong trận quân đó ra trận |
| `escort` | một quân loại đó ra trận cùng khi còn ô (như `reinforce`); không tính là quân của đội |
| `lends` | một bình thuốc loại đó vào túi của trận, ngoài thuốc mang theo |
| `saves` | thua trận mà quân đó ra trận: không mất mạng, huân chương mất |
| `trains_after` | sau chừng đó trận thắng quân tự luyện lên một bậc, huân chương mất |
| `feat { when, effects, spent }` | `when`: `falls` (quân bị ăn trong trận thắng), `flawless` (thắng không mất quân), `triumph` (thắng tinh nhuệ hay trùm), `boss`; `effects` là hiệu ứng sự kiện; `spent` thì huân chương mất sau lần đó |

Vàng của huân chương nhân với di vật `medal_gold { percent }` (trước là `mark_gold`). Chiến công không làm được (hết chỗ cho quân mới) thì bỏ qua, hành trình giữ nguyên. Nguồn: cửa hàng bày một huân chương (50, 80, 120 vàng theo độ hiếm); trận tinh nhuệ và trùm thêm một huân chương vào nhóm dấu ấn; sự kiện và thuốc `decorate`; lối vòng.

## Di vật: 68 cái

`effect.kind` mới:

| Loại | Việc làm |
|---|---|
| `gold_per { count, amount }` | sau trận thắng, `amount` vàng cho mỗi đơn vị của `count` |
| `weaker_per { count, percent, most }` | địch yếu đi `percent`% cho mỗi đơn vị, nhiều nhất `most`% |
| `boon { to = "twins" }`, `"loners"` | quân có (hay không có) quân cùng loại trong đội; thủ lĩnh không bao giờ là quân lẻ |
| `boon { few = n }` | chỉ khi cả đội có nhiều nhất `n` quân |
| `kin { to, wild }` | nhóm quân `to` tính vào mọi tộc hay mọi hệ |
| `copy` | làm thêm một lần việc của di vật **đầu tiên** trong túi mà có hai thì gấp đôi (`RelicEffect::adds_up`); chỉ di vật mới dùng được loại này |
| `unbound` | cấm chế của kẻ địch không có hiệu lực |
| `last_stand` | thua trận lần đầu ở mỗi hồi không mất mạng |
| `cheaper { loot, percent }` | một loại hàng rẻ hơn |
| `restocks { free }` | số lần đổi hàng không mất vàng ở mỗi cửa hàng |
| `find_potion { percent }` | cơ may nhặt một bình thuốc sau trận thắng (bốc cuối cùng) |

`count`: `bosses`, `sides` (thử thách và cờ thế đã qua), `relics`, `room` (chỗ trống của đội), `lost`, `detours`, `decorated` (quân mang huân chương). `[[relic]]` có thêm `drawback`: một hiệu ứng thứ hai có hiệu lực chừng nào còn giữ di vật (thường là hiệu ứng của lời nguyền). `Run::effects` đã gồm `drawback` và bản chép của `copy`: code đọc hiệu ứng vẫn chỉ đi qua đó.

## Cửa hàng

- `restock`: bày lại toàn bộ hàng. 15 vàng, mỗi lần trong cùng cửa hàng đắt thêm 10 (`Stage::Shop.restocks`); di vật `restocks` cho các lần đầu miễn phí.
- `sell { potion }`: bán một bình đang mang lấy 40% giá của nó.
- Phiếu (`Run.coupons`, từ hiệu ứng `coupon`): còn phiếu thì `Run::price` là 0, mỗi lần mua tiêu một phiếu.
- Huân chương của cửa hàng bốc sau dấu ấn và **trước** các món di vật `shop_wares` thêm vào: có di vật đó thì cửa hàng bày đúng các món cũ và thêm món.

## Cấm chế của kẻ địch

`[[foe]]` có `bans`, danh sách trong:

| Cấm | Trong trận đó |
|---|---|
| `potions` | túi thuốc của người chơi trống; thuốc ở lại hành trình, không mất |
| `gear`, `marks` | quân ra trận không có lớp đó (id của nó cũng không có phần đó) |
| `blessings` | `boon` và `kin` của di vật không áp cho quân nào |
| `tiers` | mốc tộc hệ của đội người chơi không kích; địch vẫn có mốc |
| `takebacks` | `Run::takebacks` là 0 |

`outfit::bans_of(world, run, battle)` là điểm duy nhất hỏi cấm chế đang có hiệu lực (rỗng khi hành trình có `unbound`); `fielded` nhận danh sách đó. Kết minh của thủ lĩnh, quân `reinforce` và quân hộ tống không bị cấm. Dấu ấn `brittle` không vỡ ở trận cấm dấu ấn. Năm kẻ địch mang cấm chế: tinh nhuệ `inquisitors` (dấu ấn), `rust_monks` (trang bị); trùm `silent_abbot` (thuốc, đi lại), `leveller` (mốc, phúc lành), `iconoclast` (trang bị, dấu ấn).

## Lối vòng

`[[mode]]` có `detours` (phần trăm trận **thường** có lối vòng; mặc định 0; Giải đấu không nhận). `[[detour]]` (`data/quest/detours.toml`, 11 cái) là một món quà viết bằng hiệu ứng sự kiện. Lối vòng bốc ngay sau khi trận được dựng, bằng cùng bộ số của bước đó, và đi theo trận qua `raise` và khi trận phải dựng lại. Chừng nào trận chưa đánh lần nào (`tries == 0`, chưa bắt đầu), `detour` bỏ trận: nhận quà, không vàng, không chiến lợi phẩm, không tính là trận thắng; `stats.detours` đếm. Bật ở Leo tháp, Đột kích, Tháp sương mù (25), Sinh tử (20), Loạn thế (35), Canh bạc (30).

## Hiệu ứng sự kiện và thuốc uống mới

`ally` (thủ lĩnh nhập tộc hay hệ đông quân nhất mà nó chưa thuộc, tới hết hành trình; `Run.allies`), `double_gold { most }`, `coupon`, `pledge { amount }` (nhận sau trận trùm kế tiếp), `engrave` và `decorate` (một dấu ấn hay huân chương ngẫu nhiên cho một quân chưa có), `clone` (bản sao trần của quân đắt nhất không phải thủ lĩnh), `broke` (mất hết vàng). Thuốc: 44 loại (15 thuốc uống); sự kiện: 22.

## Host và giao thức (v53)

- `load_quest` gọi `Run::renew` rồi `Run::check`; id huân chương hay lối vòng lạ thì file bị bỏ qua như mọi file hỏng.
- `QuestView` thêm `allies`, `coupons`, `pledged`, `bans`, `detour?`; `QuestUnit` thêm `medal?`, `fades_in`, `trains_in`; chặng `shop` thêm `restock`, `sells`; `QuestCodex` thêm `medals`, `detours`, `QuestFoe.bans`. Chi tiết: [protocol-types.md](../protocol-types.md#hành-trình-v43-v44-v45-v47-v48-v50-v53).
- Không rò rỉ: `bans` và `detour` là điều của loại kẻ địch và của bước đi, không phụ thuộc đội hình địch (`the_view_of_a_battle_says_nothing_of_where_the_enemy_stands`).

## Giao diện

- Ô quân trong đội hình: huân chương ở góc trên phải (`.quest-medal-mark`); món loại `medal` hỏi quân nhận, thủ lĩnh không chọn được. Thẻ quân đang chọn nêu huân chương, số trận tới khi dấu ấn phai (`fades_in`) hay quân tự luyện (`trains_in`), và kết minh của thủ lĩnh.
- Thẻ trận: `QuestBans` (cấm chế đang có hiệu lực), `QuestDetourCard` (món quà và nút "Đi lối vòng") ở `QuestTerms.tsx`.
- Cửa hàng: nút "Đổi hàng" kèm giá, nút "Bán" ở từng bình thuốc trong cột bên; thanh trên nêu phiếu và vàng được hứa.
- Tab **Bộ sưu tập** ở trang đầu của Phiêu lưu (`QuestCollection.tsx`): di vật, thuốc, trang bị, dấu ấn, huân chương, kẻ địch; món chưa gặp hiện mờ. "Đã gặp" là thứ một `QuestView` từng cho thấy (đang giữ, được bày, kẻ địch của trận), ghi ở `localStorage` khóa `fog-chess.quest-seen` (`collection.ts`), theo máy chứ không theo hành trình.

## Test

- `crates/core/tests/synergy.rs`: tám field mới của `Boon`, phần không hợp tự bỏ, bàn không có thì từ chối.
- `crates/data/tests/quest_medals.rs`: từng field của huân chương, `wild`, `brittle`, `fades`, di vật đếm việc, `drawback`, `copy`, quân có đôi, quân lẻ, đội ít quân, giữ mạng, nhặt thuốc, đổi hàng và bán thuốc, từng cấm chế (và chỉ nó), view không lộ đội hình địch, lối vòng, chế độ không bật lối vòng giữ nguyên hành trình, hiệu ứng sự kiện mới, hành trình lưu cũ, dữ liệu sai bị từ chối.
- `crates/data/tests/quest_growth.rs`: mọi dấu ấn ra trận được ở mọi đấu trường hai đạo quân; cửa hàng có thẻ chợ bày các món cũ và thêm món.
- `crates/host/tests/quest_medals.rs`: cấm chế có hiệu lực trong ván của trận (túi thuốc trống, không đi lại), huân chương cho đi lại, hành trình lưu cũ đi tiếp và đi lối vòng.
- App: `collection.test.ts`, `quest.test.ts` (món loại huân chương); e2e `quest.mjs` (đổi hàng, bán thuốc, gắn huân chương, cấm chế, lối vòng, bộ sưu tập), `mobile.mjs` (tab mới trên hai cỡ màn hình).

## Thêm nội dung

- Dấu ấn, huân chương, lối vòng, di vật, kẻ địch có cấm chế: thêm mục vào file của nó trong `data/quest/`; sửa các con số của `scripts/host-smoke.mjs` và của file này.
- Loại việc mới của huân chương là một field của `MedalDef` (nhớ `is_idle`); lúc chiến công xảy ra là một biến thể của `Feat`; thứ để đếm là một biến thể của `Count`; điều cấm là một biến thể của `Ban` (thêm dòng vào `strings.questBan`, kiểu `Record` báo khi thiếu).
- Hiệu ứng di vật mới phải chọn nhánh trong `RelicEffect::adds_up`: có hai cái thì có gấp đôi không.
