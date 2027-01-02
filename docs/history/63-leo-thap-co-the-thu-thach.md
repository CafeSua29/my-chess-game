# Roadmap 63 — nhật ký

Phiêu lưu: chặng cờ thế, chặng thử thách, thuốc và di vật đa dạng, dấu ấn quân.

Đặc tả: [docs/roadmap/63-leo-thap-co-the-thu-thach.md](../roadmap/63-leo-thap-co-the-thu-thach.md). Luật: [docs/rules/quest-trials.md](../rules/quest-trials.md), [docs/rules/quest.md](../rules/quest.md).

## Nhật ký

- **Roadmap 63** (02/01/2027; user hỏi chế độ leo tháp đã có những gì của một game leo tháp, thiếu thì làm, và dặn chờ các phiên chạy trước xong; không cần chốt gì thêm). Bảng "đã có và còn thiếu" ở file roadmap. Giao thức **v50**; file lưu `version` 15, PGN `Edition` 50 và `quest.json` `version` 1 không đổi: field mới có mặc định, và hành trình của chế độ không bật chặng mới với cùng seed ra đường đi y như trước.
  - **Phần A, chặng thử thách và chặng cờ thế** (`crates/quest`): `NodeKind::Trial`/`Puzzle`, `[[trial]]` và `[puzzles]` (`data/quest/trials.toml`, 9 thử thách), `[[mode]]` có `trials`, `puzzles` (phần trăm số chặng giữa, lấy từ phần của trận thường; bật ở `tower`, `sprint`, `mist`, `ironman`, `chaos`, `gamble`; `endless` thêm hai bước vào `pattern`), `Battle.trial`, `Stage::Puzzle`, `Run::judge_trial`, `Run::answer_puzzle`, `StageView::Puzzle`, `QuestCodex.trials`. Host: `Journey::judge_trial` sau mỗi nước của người chơi và của bot (đạt mục tiêu thì địch xin thua ngay), request `QuestPuzzle`, `PuzzleMove` báo cho hành trình, `PuzzleHint`/`PuzzleTry` bị từ chối với câu đố của hành trình. **Sửa tiện tay**: `Report.taken` đếm quân địch mất theo từng loại (trước đó địch gọi thêm quân thì số này bị hụt).
  - **Phần B, bốn kiểu vật phẩm mới của core** (`crates/core/src/items.rs`): `haste` (dùng lên quân royal của mình rồi đi `moves` nước liền, từ 2 trở lên; lượt đó không ăn quân royal đang thấy: `Pending.spares_royals`, `Continuation.spares_royals`), `blast` (nổ quanh một ô đang thấy, giết mọi quân trong tầm trị giá tối đa `max_value`, cả quân mình và quân trong sương; chỉ được dùng khi có quân địch **đang thấy** sẽ chết), `hex` (quân địch thành một quân yếu, giữ `origin`), `swap` (một quân của mình đổi chỗ với quân royal). `Alchemist` chấm `blast` và `hex`, không dùng `haste`, `swap`: kẻ địch khai hai lọ đó thì dữ liệu bị từ chối. 13 lọ mới.
  - **Phần C, thuốc uống ngoài trận**: `PotionDef` có `effect` **hoặc** `drink` (danh sách `EventEffect`, không có `loot`); `Action::Drink { potion }` (từ chối khi lọ đó là thuốc của trận, khi mọi hiệu ứng của nó không đổi gì, khi đang chọn quân luyện, khi trận đang đánh); `EventEffect::Recruit { lift }`; vòng hiệu ứng của sự kiện tách thành `Run::take_effects` dùng chung. `World::works_on` trả `false` cho thuốc uống nên nó không vào túi của trận; kẻ địch và di vật `battle_potion` khai thuốc uống thì dữ liệu bị từ chối. `QuestCodex.tonics`. 8 lọ (37 lọ tất cả).
  - **Phần D, E, sức mạnh cho quân và dấu ấn**: `crates/quest/src/outfit.rs` (mới) là chỗ duy nhất làm ra quân của một đơn vị trong trận: `fielded` (quân + trang bị + dấu ấn + `Boon` của di vật) và `fielded_id` (id `<quân>[__<trang bị>][__<dấu ấn>][__blessed]`, dùng cho cả lúc ghép trận lẫn lúc đếm thương vong). `RelicEffect` thêm `boon { to, kin, boon }` (`to`: `army`, `leader`, `soldiers`, `officers`), `shop_wares`, `trial_turns`, `puzzle_tries`, `mark_gold`; `GearDef.boon`; `Boon::check_alone` ở core. Dấu ấn: `[[mark]]` (`data/quest/marks.toml`, 15 cái; `boon`, `gold`, `lasting`), `Unit.mark`, `Loot::Mark`; nguồn: trận tinh nhuệ và trùm (thêm một nhóm, bốc **sau cùng** để thưởng cũ không đổi), cửa hàng (một món), thử thách `harvest`, `hold_line`, ba sự kiện mới (`engraver`, `lost_patrol`, `rune_stone`). 18 di vật mới (42), 15 trang bị mới (26 + 18 huy hiệu).
  - **Phần F, giao thức v50**: `npm run gen:types` (156 type), `PROTOCOL_VERSION` 50 ở Rust, `protocol-version.ts`, `host-smoke.mjs`; bước mới của smoke (codex có 9 thử thách, 8 thuốc uống, 15 dấu ấn; `QuestPuzzle` ngoài chặng cờ thế và `drink` một lọ của trận là `Error`).
  - **Sửa khi tự rà**: lý do "lượt đi thêm không ăn quân royal" cho câu hỏi vì sao không đi được (`ObstacleKind::TurnSparesRoyals`; trước đó trả lời sai là "bắt buộc ăn"); thử thách đếm quân không còn đánh trong sương (mục "Quyết định").
  - **Phần G, giao diện**: `QuestPuzzleStage.tsx` (bàn câu đố ngay trong trang hành trình), `QuestTrialCard.tsx` (thẻ mục tiêu), `quest.ts` (`trialGoalText`, `turnNumber`, hình của hai loại chặng, món loại dấu ấn), `QuestPage.tsx` (nút "Uống", dấu ấn trên ô quân, chọn quân nhận dấu), `App.tsx` (khung trong trận nêu mục tiêu và `Lượt n/hạn`; dòng trạng thái của lượt `haste`), bảy hình mới trong `QuestIcon.tsx`, tiếng `haste`, `blast` và màu lóe của bốn hiệu ứng mới, chữ hai ngôn ngữ trong `questStrings.ts`. e2e: `quest.mjs` thêm hồ sơ `profile-quest-trials` (app mở hai lần, giữa hai lần viết lại ba chặng đầu của `quest.json` bằng `e2e/quest-way.mjs`), `mobile.mjs` xem chặng cờ thế và thử thách trên màn hình nhỏ nhất.
  - **Test cũ đổi**: `without_an_end_a_run_goes_on_where_its_mode_is_won` đếm 3 nhóm thưởng của trùm thay vì 2 (nhóm dấu ấn); `every_potion_goes_into_battle_on_every_ground_it_works_on` chia thuốc của trận thành từng túi 16 lọ (có nhiều hơn 16 loại).
  - → `docs/rules/quest-trials.md` (mới), `docs/rules/quest.md`, `docs/rules/bots.md`, `docs/protocol-*.md`, `docs/crates.md`, `docs/core-map.md`, `docs/app.md`, `docs/app-renderer.md`, `docs/app-mobile.md`, `docs/dev/testing*.md`, `.claude/rules/{rust,app,e2e}.md`

## Quyết định

- **Thử thách là một trận thường có `trial`**, không phải một kiểu ván mới: mục tiêu đạt thì host cho địch xin thua, nên ván kết thúc bằng một `Outcome` thường và mọi thứ sau đó (ghi kết quả, đóng mở lại app giữa trận) đi đường cũ.
- **Mục tiêu đếm quân địch mất chỉ đánh ở đấu trường không che gì** (`take`, `worth`, `hunt`): chúng xét trên bàn thật và kết thúc ván ngay khi đạt, mà lúc ván kết thúc hay chưa là tin về cả quân chết ngoài tầm nhìn (vụ `blast` giết quân trong sương). Bản đầu cho chúng đánh ở mọi đấu trường; kẽ hở tìm ra khi tự rà rò rỉ trước lúc báo xong, sửa bằng `TrialGoal::is_judged_in_play`, `Ground::takes_trial`, `World::offers_trial`, kèm test đỏ trước xanh sau. Ở đấu trường có sương chỉ còn `hold` và `slay`, xét lúc ván xong. `QuestView` của trận đang đánh không đổi theo tiến độ (có test).
- **Câu đố nào do host chọn, hành trình chỉ giữ loại cờ, độ khó, seed**: `chess-quest` vẫn thuần và không biết kho câu đố; hỏi lại luôn ra cùng một câu.
- **Một chỗ dựng quân ra trận** (`outfit::fielded`): trang bị, dấu ấn và `boon` của di vật chồng lên nhau theo một thứ tự, và id của quân là một hàm của đơn vị, nên việc đếm thương vong sau trận không phụ thuộc trận đã ghép thế nào.
- **Sức mạnh cho quân dùng lại `Boon` của mốc tộc hệ**: một field mới ở đó thì mốc, trang bị, dấu ấn và di vật đều có.
- **Lần bốc mới đặt cuối bước** (nhóm dấu ấn sau thưởng cũ) và chặng mới lấy các số đầu của khoảng dành cho trận thường: chế độ không bật thì không đổi một lần bốc nào.
- **Bỏ di vật `roster` và dấu ấn `spare`** của thiết kế ban đầu: đội hình chỉ có 16 ô, và chỉ chế độ `squad` giới hạn quân dưới 16, nên ở chế độ khác chúng vô dụng.

## Cách hiểu của Claude (user chưa duyệt, đổi được)

Chín mục ở cuối [file roadmap](../roadmap/63-leo-thap-co-the-thu-thach.md#cách-hiểu-của-claude-đổi-được). Đáng nói nhất: "ăn xe trong 3 nước" thành mục tiêu của một **ván thật với bot** có hạn lượt (không phải thế cờ dựng sẵn); thử thách và cờ thế **không rủi ro**; "quân đặc biệt như Balatro" là **dấu ấn** khắc lên quân; không thêm tộc, hệ (đã có 10 và 8).

## Kiểm tra khi xong

| Lệnh | Kết quả (02/01/2027, Windows 10) |
|---|---|
| `npm run check` | qua cả 8 bước trong 1 017 giây: 1 561 test Rust, không test nào bị bỏ qua; 600 test vitest (48 file) |
| `npm run host:smoke` | qua (giao thức 50); bước Phiêu lưu kiểm thêm codex có 9 thử thách, 8 thuốc uống, 15 dấu ấn, `QuestPuzzle` ngoài chặng cờ thế và `drink` một lọ của trận là `Error` |
| `npm run e2e` | qua cả 11 file; `quest.mjs` thêm bốn bước (uống thuốc, cờ thế sau một nước sai, mua và khắc dấu ấn, thử thách bỏ giữa chừng không mất mạng), `mobile.mjs` thêm một phần (cờ thế và thử thách trên màn hình 360×640) |
| Sau lượt e2e đó | ảnh `mobile/small-quest-puzzle.png` cho thấy bàn cờ tướng của chặng cờ thế đè lên dòng chữ dưới nó trên điện thoại dựng đứng: sửa `quest.css`, thêm kiểm tra vào `mobile.mjs`, chạy lại `npm run e2e -- mobile` và `quest.mjs` (qua), `npm run lint`, `npm run docs:check` (qua) |

Ảnh đã xem: `app/e2e/out/quest/40-new-steps.png` tới `46-trial-battle.png`, `app/e2e/out/mobile/small-quest-puzzle.png`, `small-quest-trial.png`.

**Chưa kiểm được**: chơi thử bằng tay (các con số của nội dung mới); bản Android thật (`npm run e2e:android`) và các gói đóng gói chưa làm lại với roadmap này.

## Việc để lại

Ghi ở [roadmap/README.md](../roadmap/README.md), mục "Ý tưởng chưa xếp lịch": cân các con số của nội dung mới bằng chơi thử; mục tiêu cần luật riêng của ván (chiếm ô, hộ tống); bot biết dùng `haste`, `swap`; cờ thế của các loại cờ khác.
