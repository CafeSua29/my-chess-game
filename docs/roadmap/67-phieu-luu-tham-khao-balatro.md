# Roadmap 67 — Phiêu lưu: huân chương, dấu ấn mới, di vật kiểu joker, lối vòng, cấm chế của trùm

**Trạng thái**: **XONG** 02/01/2027 (phiên Claude Code "Chế độ leo tháp cờ"; mở sau khi roadmap 65, 66 và việc số cột cờ tướng đã xong, theo lời user dặn). `npm run check`, `host:smoke`, `e2e` đã qua. Nhật ký: [history/67-phieu-luu-tham-khao-balatro.md](../history/67-phieu-luu-tham-khao-balatro.md). Luật: [rules/quest-growth.md](../rules/quest-growth.md).

## Yêu cầu của user

"tham khảo balatro (game đã cài sẵn trên máy), xem nó có cơ chế/tính năng/... j mà hợp với game cờ của mình thì làm luôn. ngoài ra tham khảo luôn phần các nâng cấp bài (như đổi chất, đổi loại thành steel, golden, bài có thể coi là toàn chất, ...) và joker của nó để làm tiếp phần nâng cấp quân cờ của mình, 15 loại nâng cấp đang quá ít. có 1 (vài) session khác đang chạy trước bạn, đợi nó làm xong r làm tiếp" (02/01/2027.)

Balatro chỉ cho **cơ chế chung** (ba lớp nâng cấp trên một lá bài, joker lớn dần, bỏ qua một vòng để lấy quà, trùm cấm một thứ, đổi hàng ở cửa hàng); tên, lời, số và nội dung đều viết riêng cho game này. Nguồn đã đọc: mã Lua trong bản cài của user (`game.lua`, `card.lua`, `blind.lua`, `tag.lua`, `back.lua`, `challenges.lua`, `localization/en-us.lua`), đọc trong bộ nhớ, không chép gì vào repo.

## Balatro có gì, game lấy gì

| Balatro | Ở đây | Trước roadmap này |
|---|---|---|
| Ba lớp trên một lá: cường hóa, phiên bản, ấn | ba lớp trên một quân: **trang bị**, **dấu ấn**, **huân chương** | có hai lớp đầu |
| Lá "mọi chất" | dấu ấn `wild`: quân tính vào **mọi tộc** hoặc **mọi hệ** khi đếm mốc | chưa |
| Lá thủy tinh (mạnh, dễ vỡ) | dấu ấn `brittle`: quân bị ăn thì mất hẳn, kể cả khi thắng và có quân y | chưa |
| Nhãn "sắp hỏng", joker hao dần | dấu ấn `fades`: tự mất sau một số trận | chưa |
| Lá thép, lá vàng, các ấn (trả thưởng quanh ván bài) | **huân chương**: vàng sau trận, vàng lớn dần, thưởng theo quân địch bị ăn, thêm lượt đi lại, quân hộ tống, cho mượn thuốc, giữ một mạng, việc xảy ra khi quân ngã, khi thắng không mất quân, khi thắng tinh nhuệ hay trùm, tự luyện lên sau vài trận | hai dấu ấn vàng và một dấu ấn bền |
| Đổi chất bằng bài tarot | trang bị huy hiệu (đã có); thuốc và sự kiện **kết minh**: thủ lĩnh nhập tộc hay hệ đông nhất của đội | chỉ huy hiệu |
| Joker lớn dần theo việc đã làm | di vật `gold_per`, `weaker_per`: đếm trùm đã hạ, chặng phụ đã qua, di vật đang có, chỗ trống, quân đã mất, lối vòng đã đi, quân mang huân chương | chưa |
| Joker theo hình dạng tay bài (đôi, ít lá) | di vật ban sức cho **quân có đôi**, **quân lẻ**, hay khi **đội ít quân** | chưa |
| Joker chép joker bên cạnh | di vật `copy` | chưa |
| Joker vô hiệu hóa trùm | di vật `unbound`: cấm chế của kẻ địch không có tác dụng | chưa |
| Joker cứu một ván thua | di vật `last_stand`, huân chương `saves` | chưa |
| Joker mạnh kèm giá phải trả | di vật có `drawback` (một hiệu ứng của lời nguyền) | chưa |
| Phiếu giảm giá theo loại hàng | di vật `cheaper` | chỉ giảm giá chung |
| Đổi hàng (reroll), bán lại | cửa hàng: **đổi hàng** (giá tăng dần), **bán thuốc** | chưa |
| Bỏ qua vòng thường để lấy thẻ quà | **lối vòng**: một trận thường có thể né để lấy món quà nêu trước | chưa |
| Trùm cấm một chất, một loại bài | **cấm chế** của kẻ địch: thuốc, trang bị, dấu ấn, phúc lành của di vật, mốc tộc hệ, đi lại | chưa |
| Bài phép (nhân đôi tiền, chép lá, thêm ấn, đổi lấy joker hiếm) | hiệu ứng sự kiện và thuốc: `double_gold`, `clone`, `engrave`, `decorate`, `broke`, `coupon`, `pledge`, `ally` | chưa |
| Bộ sưu tập | trang **Bộ sưu tập**: mọi di vật, thuốc, trang bị, dấu ấn, huân chương, kẻ địch, món nào đã gặp | chưa |
| Bộ bài khởi đầu, mức cược, seed, vô tận, thử thách, lãi, phiếu mua một lần | đạo quân, lời nguyền 0–10, ô seed, vô tận, 20 chế độ, di vật lãi, thiên phú | đã có |

## Thiết kế

Mọi thứ vẫn là dữ liệu trong `data/quest/*.toml`; code chỉ thêm các *loại* mới. Field mới nào cũng có mặc định và chỉ bốc khi bật; lần bốc mới đặt **cuối** bước. `quest.json` vẫn `version` 1.

### 1. Sức mạnh mới cho `Boon` (core)

`Boon` thêm tám field, đều là kỹ năng `PieceDef` đã có và movegen đã chạy: `guards`, `shields` (số bước Vua), `paralyzes`, `withdraws`, `pinches`, `mirrors`, `perishes`, `steps`. Áp qua `Boon::given_to` như các field cũ (phần làm quân không hợp lệ hay không đứng được trên bàn đó thì tự bỏ); `Boon::unheard_of` nêu thêm `withdraws`, `pinches` ở Tam Quốc và `mirrors` ở Cờ Tư Lệnh. Mốc tộc hệ, di vật, trang bị, dấu ấn đều dùng được.

### 2. Dấu ấn: 44 loại

`[[mark]]` giữ `boon` và thêm:

- `wild = "races" | "classes"`: quân tính vào mọi tộc (hay mọi hệ) khi đếm mốc của trận.
- `brittle = true`: quân bị ăn trong trận thì mất hẳn, dù thắng, dù có quân y hay huân chương bền.
- `fades = n`: sau `n` trận thắng mà quân ra trận, dấu ấn tự mất (`Unit.marked_for` đếm).

`gold` và `lasting` rời dấu ấn sang huân chương: dấu ấn nói **quân là gì trong trận**, huân chương nói **trận mang lại gì**. Ba dấu ấn cũ `gilded`, `golden`, `veteran` thành huân chương cùng id; hành trình đang dở có quân mang chúng thì lúc nạp chúng tự chuyển sang ô huân chương. 12 dấu ấn cũ còn lại giữ nguyên, thêm 32 dấu ấn mới (rút lui ăn quân, kẹp, bắt chước, đổi chỗ, nhảy ăn, pháo, dịch chuyển, hộ vệ, che chắn, tê liệt, hai bước một lượt, bơi, xuyên quân, mọi tộc, mọi hệ, các dấu ấn mạnh mà dễ vỡ hay sớm phai…).

### 3. Huân chương: lớp thứ ba, 18 loại

Mỗi quân mang **một huân chương** bên cạnh trang bị và dấu ấn; gắn rồi không gỡ, cái mới thay cái cũ; **thủ lĩnh không mang huân chương** (huân chương nói về quân ra trận rồi có thể ngã, thủ lĩnh ngã là thua). Huân chương không đổi quân trong trận, nên không nằm trong id của quân ra trận. `[[medal]]` (`data/quest/medals.toml`):

| Field | Việc làm |
|---|---|
| `gold`, `grows` | vàng sau mỗi trận thắng mà quân ra trận; `grows` cộng thêm mỗi trận (`Unit.decorated_for` đếm) |
| `lasting` | không bị thương, không mất sau trận thắng |
| `bounty` | vàng cho mỗi quân địch bị ăn trong trận thắng |
| `takebacks` | thêm lượt đi lại trong trận quân đó ra trận |
| `escort` | một quân loại đó ra trận cùng (như `reinforce` của di vật) |
| `lends` | một bình thuốc loại đó vào túi của trận |
| `saves` | thua trận mà quân còn trong đội: không mất mạng, huân chương mất |
| `trains_after` | sau chừng đó trận thắng, quân tự luyện lên một bậc, huân chương mất |
| `feat { when, effects, spent }` | `when = falls | flawless | triumph | boss`: quân ngã trong trận, thắng không mất quân nào, thắng tinh nhuệ hay trùm, thắng trùm; `effects` là hiệu ứng sự kiện; `spent` thì huân chương mất sau lần đó |

Nguồn: cửa hàng bày một huân chương (bốc sau mọi món cũ); trận tinh nhuệ và trùm thêm **một huân chương vào nhóm dấu ấn** của chiến lợi phẩm (bốc sau cùng, không thêm nhóm thứ tư); sự kiện, thuốc uống, lối vòng và chiến công của huân chương khác. Giá 50, 80, 120 vàng theo độ hiếm. Di vật `mint` nay nhân vàng của huân chương (`medal_gold`).

### 4. Di vật kiểu joker: 26 cái mới (68)

| `effect.kind` | Việc làm |
|---|---|
| `gold_per { count, amount }` | sau mỗi trận thắng, `amount` vàng cho mỗi đơn vị của `count` |
| `weaker_per { count, percent, most }` | địch yếu đi `percent`% cho mỗi đơn vị, tối đa `most`% |
| `boon { to = "twins" | "loners" }` | quân có (hay không có) quân cùng loại trong đội |
| `boon { few = n }` | chỉ khi đội có nhiều nhất `n` quân |
| `copy` | làm thêm một lần việc của di vật đầu tiên trong túi mà **có hai thì gấp đôi** (`RelicEffect::adds_up`: vàng, giảm giá, địch yếu đi, lượt đi lại…; không chép thứ chỉ bật hay tắt) |
| `unbound` | cấm chế của kẻ địch không có tác dụng |
| `last_stand` | thua trận lần đầu ở mỗi hồi không mất mạng |
| `cheaper { loot, percent }` | một loại hàng rẻ hơn |
| `restocks { free }` | số lần đổi hàng không mất tiền ở mỗi cửa hàng |
| `kin { to, wild }` | nhóm quân đó tính vào mọi tộc hay mọi hệ |
| `find_potion { percent }` | cơ may nhặt một bình thuốc sau trận thắng |

`count = bosses | sides | relics | room | lost | detours | decorated` (trùm đã hạ, chặng thử thách và cờ thế đã qua, di vật đang có, chỗ trống trong đội, quân đã mất, lối vòng đã đi, quân mang huân chương). `[[relic]]` thêm `drawback`: một hiệu ứng thứ hai, lấy từ các hiệu ứng của lời nguyền, để có di vật mạnh mà phải trả giá.

### 5. Cửa hàng: đổi hàng, bán thuốc

- `Action::Restock`: bày lại toàn bộ hàng. Giá 15 vàng, mỗi lần trong cùng cửa hàng đắt thêm 10; di vật `restocks` cho lần đầu miễn phí.
- `Action::Sell { potion }`: ở cửa hàng, bán một bình thuốc lấy 40% giá.

### 6. Cấm chế của kẻ địch

`[[foe]]` thêm `bans`: danh sách trong `potions` (túi thuốc của trận trống, thuốc ở lại hành trình), `gear`, `marks`, `blessings` (phúc lành của di vật) — quân ra trận không có lớp đó —, `tiers` (mốc tộc hệ của người chơi tắt), `takebacks`. Cấm chế là điều công khai của kẻ địch: nêu ở thẻ trận trước khi đánh và ở bộ sưu tập. Năm kẻ địch mới mang cấm chế (hai tinh nhuệ, ba trùm); di vật `unbound` hóa giải.

### 7. Lối vòng

`[[mode]]` thêm `detours` (phần trăm trận thường có lối vòng, mặc định 0); `[[detour]]` (`data/quest/detours.toml`) là một món quà viết bằng hiệu ứng sự kiện. Trận thường có lối vòng nêu món quà trước; chưa đánh lần nào thì `Action::Detour` bỏ trận, nhận quà và đi tiếp: không vàng, không chiến lợi phẩm của trận. 11 lối vòng. Bật ở Leo tháp, Đột kích, Tháp sương mù (25%), Sinh tử (20%), Loạn thế (35%), Canh bạc (30%); Giải đấu không nhận `detours`.

### 8. Hiệu ứng sự kiện mới, thuốc uống và sự kiện mới

`ally` (thủ lĩnh nhập tộc hay hệ đông nhất của đội cho tới hết hành trình), `double_gold { most }`, `coupon` (món mua kế tiếp ở cửa hàng không mất vàng), `pledge { amount }` (vàng nhận sau trận trùm kế tiếp), `engrave` và `decorate` (một dấu ấn hay huân chương ngẫu nhiên lên một quân chưa có), `clone` (bản sao trần của quân đắt nhất không phải thủ lĩnh), `broke` (mất hết vàng). 7 thuốc uống mới (44 thuốc), 5 sự kiện mới (22).

### 9. Giao diện

- Thẻ quân: ba huy hiệu nhỏ (trang bị, dấu ấn, huân chương); màn chọn quân để gắn huân chương như màn khắc dấu ấn.
- Cửa hàng: nút "Đổi hàng" kèm giá, nút bán ở từng bình thuốc.
- Thẻ trận: cấm chế của kẻ địch; món quà của lối vòng và nút "Đi lối vòng".
- Trang "Bộ sưu tập" trong Phiêu lưu: mọi món theo loại, món chưa gặp hiện mờ; ghi nhận món đã gặp mỗi khi nó hiện ra trong một hành trình.

### Không làm

- Cấp của "tay bài" (hành tinh): mốc tộc hệ là bảng cố định đã đo; `ally` và `wild` là hai núm chỉnh thay cho nó.
- Gói bài: sự kiện và chiến lợi phẩm đã là "chọn một trong ba".
- Phiếu mua một lần: di vật và thiên phú đã làm việc đó.
- Bán di vật, đếm số quân địch từng quân của mình đã ăn (cần host theo dõi từng quân qua mọi biến đổi trong trận).

## Ảnh hưởng tới code

- `crates/core`: `synergy.rs` (field mới của `Boon`), test trong `tests/synergy*.rs`.
- `crates/quest`: `data.rs` (`MedalDef`, `DetourDef`, `Ban`, `Count`, hiệu ứng mới), `run.rs` (huân chương, đổi hàng, bán, lối vòng, hiệu ứng sự kiện mới, chuyển ba dấu ấn cũ), `outfit.rs` (`wild`, cấm chế), `battle.rs` (hộ tống, thuốc cho mượn, mốc khi bị cấm), `view.rs`, `world.rs`.
- `crates/data`: nạp `medals.toml`, `detours.toml`; test `quest_growth.rs` và một file test mới.
- `crates/host`: `quest.rs` (lượt đi lại, túi thuốc theo cấm chế), `protocol.rs`; giao thức **v53**.
- App: `features/quest/*`, `shared/board/QuestIcon.tsx`, `shared/i18n/questStrings.ts`, `e2e/quest.mjs`, `e2e/mobile.mjs`.
- Tài liệu: `docs/rules/quest.md`, `quest-trials.md`, file mới `docs/rules/quest-growth.md`, `docs/rules/synergy.md`, `docs/protocol*.md`, `docs/core-map.md`, `.claude/rules/rust.md`, `app.md`.

## Test bắt buộc

1. Core: mỗi field mới của `Boon` cho một quân ra đúng kỹ năng; phần không hợp tự bỏ; `check` từ chối ở bàn không có nó.
2. Quest: mọi dấu ấn ghép được ở mọi đấu trường hai đạo quân; `wild` đổi số đếm mốc; `brittle`, `fades`; từng field của huân chương; ba dấu ấn cũ trong một hành trình lưu cũ thành huân chương; từng hiệu ứng di vật mới, `drawback`, `copy`; đổi hàng và bán thuốc; cấm chế bỏ đúng lớp và thương vong vẫn đếm đúng; lối vòng; chế độ không bật `detours` có hành trình y như trước; mọi chế độ chơi tới cùng.
3. Host: trận có cấm chế `potions` không có túi thuốc và thuốc còn nguyên sau trận; `takebacks` bị cấm; huân chương `takebacks`; view không nêu số quân hay chỗ đứng của địch.
4. App: vitest cho hàm thuần mới, khóa hình mới trong `quest.test.ts`; e2e `quest.mjs` đi qua đổi hàng, gắn một huân chương, một lối vòng, trang bộ sưu tập, có ảnh; `mobile.mjs` chụp trang mới.

## Cách hiểu của Claude (đổi được)

1. "Nâng cấp quân cờ" hiểu là các lớp gắn lên từng quân (dấu ấn, huân chương), không phải bậc luyện quân: 15 loại thành 62 (44 dấu ấn, 18 huân chương).
2. "Đổi chất" là đổi tộc hay hệ của quân: huy hiệu đã làm việc đó cho một quân, `ally` làm cho thủ lĩnh. "Toàn chất" là dấu ấn `wild`. "Steel, golden" là huân chương (trả thưởng quanh trận) và các dấu ấn bền, dễ vỡ.
3. Vàng và độ bền rời dấu ấn sang huân chương, nên một quân nay mang được cả một dấu ấn sức mạnh lẫn một huân chương vàng.
4. Lối vòng chỉ có ở trận thường, như Balatro không cho bỏ qua trùm; tinh nhuệ là chặng tự chọn nên không cần.
5. Cấm chế chỉ cấm thứ của **người chơi**; kẻ địch vẫn dùng thuốc và mốc của nó.
6. Bộ sưu tập ghi theo máy, không theo hành trình.
7. Mọi con số (giá, phần trăm, vàng) là số Claude đặt, chưa chơi thử bằng tay để cân.

## Để lại

- **Cân các con số bằng chơi thử**: giá và vàng của 18 huân chương, sức của 32 dấu ấn mới và 26 di vật mới, phần trăm trận có lối vòng, giá đổi hàng (15 vàng, thêm 10 mỗi lần), giá bán thuốc (40%). Chờ user chơi thử vài hành trình; test chỉ bảo đảm mọi chế độ chơi được tới cùng.
- **Bán di vật; huân chương đếm số quân địch một quân đã ăn**: cái sau cần host theo dõi từng quân của người chơi qua mọi biến đổi trong trận (phong cấp, đổi loại) mà không để lộ gì thêm. Chờ user muốn làm.
- **Hình riêng cho từng huân chương và dấu ấn mới**: chúng dùng lại các hình đã có của `QuestIcon.tsx`. Chờ user chọn bộ hình.
