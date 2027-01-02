# Roadmap 67 — nhật ký

Phiêu lưu, tham khảo Balatro: huân chương, dấu ấn mới, di vật đếm việc đã làm, đổi hàng và bán thuốc ở cửa hàng, cấm chế của kẻ địch, lối vòng, bộ sưu tập.

Đặc tả: [docs/roadmap/67-phieu-luu-tham-khao-balatro.md](../roadmap/67-phieu-luu-tham-khao-balatro.md). Luật: [docs/rules/quest-growth.md](../rules/quest-growth.md), [docs/rules/quest-trials.md](../rules/quest-trials.md), [docs/rules/quest.md](../rules/quest.md).

## Nhật ký

- **Roadmap 67** (02/01/2027; user yêu cầu tham khảo Balatro đã cài trên máy, cơ chế nào hợp thì làm, và làm tiếp phần nâng cấp quân vì "15 loại nâng cấp đang quá ít"; dặn chờ các phiên chạy trước xong; không cần chốt gì thêm). Bảng "Balatro có gì, game lấy gì" ở file roadmap. Từ Balatro chỉ lấy cơ chế chung; tên, lời, số và nội dung đều viết riêng, không chép tài nguyên hay chữ nào của game đó vào repo. Giao thức **v53**; file lưu `version` 15, PGN `Edition` 50 và `quest.json` `version` 1 không đổi: field mới có mặc định, hành trình lưu trước đó nạp được (`Run::renew`).
  - **Phần A, sức mạnh mới của `Boon`** (`crates/core/src/synergy.rs`): tám field `guards`, `shields`, `steps`, `paralyzes`, `withdraws`, `pinches`, `mirrors`, `perishes`, đều là kỹ năng `PieceDef` đã có và movegen đã chạy; áp qua `Boon::given_to`, `Boon::unheard_of` nêu bàn không có chúng. Mốc tộc hệ, di vật, trang bị, dấu ấn đều dùng được.
  - **Phần B, dấu ấn từ 15 lên 44** (`data/quest/marks.toml`, `outfit.rs`): `[[mark]]` thêm `wild` (quân tính vào mọi tộc hay mọi hệ khi đếm mốc), `brittle` (bị ăn là mất hẳn), `fades` (tự mất sau một số trận thắng; `Unit.marked_for`). Vàng và độ bền rời dấu ấn: ba dấu ấn cũ `gilded`, `golden`, `veteran` thành huân chương cùng id, 12 dấu ấn cũ giữ nguyên, 32 dấu ấn mới.
  - **Phần C, huân chương** (`crates/quest/src/medal.rs` mới, `data/quest/medals.toml`, 18 loại): lớp thứ ba trên một quân, thủ lĩnh không mang. `gold`, `grows`, `lasting`, `bounty`, `takebacks`, `escort`, `lends`, `saves`, `trains_after`, `feat { when, effects, spent }`. Nguồn: cửa hàng bày một cái, trận tinh nhuệ và trùm thêm một cái vào nhóm dấu ấn, sự kiện, thuốc uống, lối vòng, chiến công của huân chương khác.
  - **Phần D, di vật từ 42 lên 68**: `RelicEffect` thêm `gold_per`, `weaker_per` (đếm bằng `Count`: trùm đã hạ, chặng phụ đã qua, di vật đang có, chỗ trống, quân đã mất, lối vòng đã đi, quân mang huân chương), `boon` cho quân có đôi, quân lẻ, đội ít quân, `kin`, `copy` (làm thêm một lần việc của di vật đầu tiên mà `adds_up`), `unbound`, `last_stand`, `cheaper`, `restocks`, `find_potion`, `medal_gold`; `[[relic]]` thêm `drawback`.
  - **Phần E, cửa hàng** (`crates/quest/src/shop.rs` mới): `Action::Restock` (15 vàng, mỗi lần trong cùng cửa hàng đắt thêm 10), `Action::Sell { potion }` (40% giá), phiếu (`Run::price` trả 0 cho món kế tiếp).
  - **Phần F, cấm chế**: `[[foe]]` thêm `bans` (`potions`, `gear`, `marks`, `blessings`, `tiers`, `takebacks`); `outfit::bans_of`, `bans_now`, `fielded(world, run, unit, bans)`; năm kẻ địch mới mang cấm chế (33 kẻ địch). Host: trận cấm thuốc không có túi thuốc, cấm đi lại thì `Takeback` là `Error`.
  - **Phần G, lối vòng** (`crates/quest/src/detour.rs` mới, `data/quest/detours.toml`, 11 cái): `[[mode]]` thêm `detours` (Leo tháp, Đột kích, Tháp sương mù 25%, Sinh tử 20%, Loạn thế 35%, Canh bạc 30%), `Action::Detour` bỏ một trận thường chưa đánh để lấy món quà nêu trước.
  - **Phần H, hiệu ứng sự kiện mới**: `ally`, `double_gold`, `coupon`, `pledge`, `engrave`, `decorate`, `clone`, `broke`; 7 thuốc uống mới (44 thuốc, 15 là thuốc uống), 5 sự kiện mới (22).
  - **Phần I, giao thức v53**: `QuestView` thêm `allies`, `coupons`, `pledged`, `bans`, `detour`; `QuestUnit` thêm `medal`, `fades_in`, `trains_in`; chặng `shop` thêm `restock`, `sells`; `QuestLoot` thêm `medal`; `QuestAction` thêm `restock`, `sell`, `detour`; `QuestCodex` thêm `medals`, `detours`; `QuestFoe.bans`; `QuestStats.detours`; type mới `QuestBan`. `npm run gen:types` (159 type), `PROTOCOL_VERSION` 53 ở ba chỗ, bước mới của `host-smoke.mjs`.
  - **Phần J, giao diện**: `QuestTerms.tsx` (thẻ cấm chế, thẻ lối vòng), `QuestCollection.tsx` và `collection.ts` (tab Bộ sưu tập, sáu ngăn, ghi ở `localStorage` khóa `fog-chess.quest-seen`), `QuestPage.tsx` (huy hiệu huân chương trên ô quân, màn chọn quân nhận huân chương, nút "Đổi hàng", nút bán ở từng bình thuốc khi đứng ở cửa hàng, phiếu và vàng hứa trên thanh trên, số trận còn lại của dấu ấn sớm phai và của huân chương tự luyện), chữ hai ngôn ngữ trong `questStrings.ts`.
  - **Sửa khi kiểm**: huân chương của cửa hàng bốc trước phần hàng di vật thêm vào (bản đầu bốc sau, nên cửa hàng có di vật `shop_wares` không còn bày đúng hàng cũ cộng thêm; test cũ `an_elite_and_a_boss_leave_a_mark_and_a_shop_sells_one` báo); `Stage::Battle` giữ `Box<Battle>` và `bans`, `detour` chuyển từ chặng `battle` lên gốc `QuestView` (clippy `large_enum_variant`; không tắt lint).
  - **Test cũ đổi** (`crates/data/tests/quest_growth.rs`): test về vàng và độ bền đặt `gilded`, `golden`, `veteran` vào ô huân chương thay cho ô dấu ấn (`a_mark_pays…` đổi tên thành `a_medal_pays_after_every_battle_its_unit_fought_and_won`); test mua dấu ấn dùng `keen_eyed` thay cho `gilded`; nhóm dấu ấn của tinh nhuệ và trùm nay kèm một huân chương; `what_units_wear_and_bear_takes_the_field_on_every_ground` đi hết 44 dấu ấn (ngưỡng từ 15 lên 40); `the_run_knows_its_units_again_after_a_battle` dùng một di vật nêu tên, vì "mọi di vật có `boon`" nay gồm cả di vật có `drawback` làm quân bị thương; vòng thử thuốc uống có nhánh cho các hiệu ứng mới. `quest.rs`: `Stage::Shop { stock, .. }`. `host-smoke.mjs`: số di vật, thuốc, thuốc uống, dấu ấn của codex.
  - → `docs/rules/quest-growth.md` (mới), `docs/rules/quest.md`, `quest-trials.md`, `synergy.md`, `docs/protocol-*.md`, `docs/core-map.md`, `docs/crates.md`, `docs/app-renderer.md`, `docs/dev/testing*.md`, `.claude/rules/{rust,app}.md`

## Quyết định

- **Ba lớp trên một quân, mỗi lớp một việc**: trang bị (gỡ ra đổi được), dấu ấn (quân là gì trong trận), huân chương (trận của quân mang về gì cho hành trình). Vì vậy vàng và độ bền rời dấu ấn sang huân chương, và một quân mang được cả một dấu ấn sức mạnh lẫn một huân chương vàng.
- **Huân chương không nằm trong id của quân ra trận**: nó không đổi quân trong trận, nên việc đếm thương vong sau trận không đổi.
- **Thủ lĩnh không nhận huân chương**: huân chương nói về quân ra trận rồi có thể ngã, thủ lĩnh ngã là thua. Hành trình cũ có thủ lĩnh mang `gilded`, `golden`, `veteran` thì vẫn giữ nó như huân chương sau khi nạp (không lấy mất thứ người chơi đã mua).
- **Cấm chế là điều công khai của loại kẻ địch**, chỉ cấm thứ của người chơi: `bans` và `detour` không phụ thuộc đội hình địch, view của hai đội hình khác nhau giống hệt nhau (test không rò rỉ).
- **Lần bốc mới đặt sau mọi lần bốc cũ của bước đó, và chỉ bốc khi bật**: chế độ không bật `detours` có hành trình y như trước với cùng seed. Mỗi bước bốc từ seed và số bước của nó, nên một huân chương thêm vào cửa hàng không đổi các bước sau. Thứ vẫn đổi, như mọi lần thêm nội dung: di vật, thuốc, dấu ấn mới nằm chung bể bốc với cái cũ, nên cùng một seed nay ra món và kẻ địch khác bản trước.
- **`copy` chỉ chép hiệu ứng "có hai thì gấp đôi"** (`RelicEffect::adds_up`): chép một di vật chỉ bật hay tắt thì không làm gì, nên không cho chép.
- **Không làm**: cấp của mốc tộc hệ (bảng mốc đã đo, `ally` và `wild` là hai núm chỉnh thay cho nó), gói bài, phiếu mua một lần, bán di vật, đếm số quân địch từng quân của mình đã ăn. Lý do ở file roadmap, mục "Không làm".

## Cách hiểu của Claude (user chưa duyệt, đổi được)

Bảy mục ở cuối [file roadmap](../roadmap/67-phieu-luu-tham-khao-balatro.md#cách-hiểu-của-claude-đổi-được). Đáng nói nhất: "nâng cấp quân cờ" hiểu là các lớp gắn lên từng quân, 15 loại thành 62 (44 dấu ấn, 18 huân chương); "đổi chất" là đổi tộc hay hệ, "toàn chất" là dấu ấn `wild`, "steel, golden" là huân chương và các dấu ấn bền, dễ vỡ; lối vòng chỉ có ở trận thường; mọi con số là số Claude đặt.

## Kiểm tra khi xong

| Lệnh | Kết quả (02/01/2027, Windows 10) |
|---|---|
| `npm run check` | qua cả 8 bước trong 1 243 giây: 1 604 test Rust, không test nào bị bỏ qua; 641 test vitest (55 file) |
| `npm run host:smoke` | qua (giao thức 53); bước Phiêu lưu kiểm thêm codex có 18 huân chương, 11 lối vòng, 44 dấu ấn, 68 di vật, 44 thuốc (15 thuốc uống), cấm chế của hai kẻ địch, hành trình mới không có huân chương, phiếu, cấm chế hay lối vòng, `restock`, `sell`, `detour` trên đường đi là `Error` |
| `npm run e2e` | qua cả 11 file; `quest.mjs` thêm bốn bước trên hồ sơ `profile-quest-medals` (đổi hàng và bán thuốc, mua và gắn huân chương, cấm chế và lối vòng, tab Bộ sưu tập), `mobile.mjs` chụp thêm tab Bộ sưu tập trên bốn màn hình |

Ảnh đã xem: `app/e2e/out/quest/50-restock.png` tới `53-collection.png`, `app/e2e/out/mobile/small-quest-collection.png`.

**Chưa kiểm được**: chơi thử bằng tay (các con số của nội dung mới); bản Android thật (`npm run e2e:android`) và các gói đóng gói chưa làm lại với roadmap này.

## Việc để lại

Ghi ở [roadmap/README.md](../roadmap/README.md), mục "Ý tưởng chưa xếp lịch", và ở [file roadmap](../roadmap/67-phieu-luu-tham-khao-balatro.md#để-lại): cân các con số của nội dung mới bằng chơi thử; bán di vật; huân chương đếm số quân địch một quân đã ăn; hình riêng cho huân chương và dấu ấn mới.
