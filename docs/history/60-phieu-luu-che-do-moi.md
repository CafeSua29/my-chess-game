# Roadmap 60 — nhật ký

Phiêu lưu: thêm mười chế độ PvE và các hệ thống đi kèm.

Đặc tả: [docs/roadmap/60-phieu-luu-che-do-moi.md](../roadmap/60-phieu-luu-che-do-moi.md). Luật: [docs/rules/quest-modes.md](../rules/quest-modes.md), [docs/rules/quest.md](../rules/quest.md).

## Nhật ký

- **Roadmap 60** (01/01/2027, user yêu cầu "game đang quá đơn điệu, tôi muốn làm thêm các mode chơi kiểu pve, roguelike leo tháp… làm nhiều mode nhất có thể… làm luôn cả các hệ thống đi kèm nữa", không cần chốt). Giao thức **v48**; file lưu `version` 15, PGN `Edition` 50 và `quest.json` `version` 1 không đổi (field mới có mặc định, hành trình của mười chế độ cũ với cùng seed ra y như trước):
  - **quest**: `[[mode]]` có `deadline`, `horde`, `roster`, `auto`, `twists`, `league`, `stakes`, `weekly`, `curses`; `[[foe]]` có `mirror`; `[[arena]]` có `named`; `RelicEffect` thêm tám biến thể bất lợi và `start_gold`; `CurseDef`, `PerkDef`, `MissionDef`; `Run::start` (bậc, thiên phú), `Run::effects` (di vật, lời nguyền, thiên phú qua một chỗ), `Action::Raise`, `league.rs` (bảng của giải), luật của trận (`Battle.twist`, `world::added_rules`, đấu trường dựng cho từng cặp đấu trường và luật thêm), điểm nhân theo heat, tinh thạch.
  - **Dữ liệu**: mười chế độ (`blitz`, `melee`, `grand`, `squad`, `auto`, `chaos`, `league`, `gamble`, `weekly`, `gauntlet`); bốn đấu trường riêng (`greatcross`, `mistcross`, `stonecross`, `steppe`); sáu kẻ địch (năm kỳ thủ của giải, cái bóng); ba đạo quân của Biệt đội; `curses.toml` (10), `perks.toml` (10), `missions.toml` (8).
  - **host**: `QuestBegin` nhận `level`, `perks`; trận của Cờ tự hành có bot ở cả hai ghế và được xem từ phía Trắng; `TakeSeat` sang màu khác bị từ chối trong trận của hành trình.
  - **Giao diện**: trang đầu có bốn tab (chế độ, thiên phú, nhiệm vụ, lịch sử) và ví tinh thạch; hàng chọn bậc với lời nguyền của bậc; trang trước trận nêu luật của trận, hạn lượt, khung nâng cược, nút "Xem trận"; bảng xếp hạng của giải; cột bên nêu lời nguyền, thiên phú; `meta.ts` giữ tiến trình giữa các hành trình ở `localStorage`.
  - → `docs/rules/quest-modes.md` (mới), `docs/rules/quest.md`, `docs/protocol-*.md`, `docs/crates.md`, `docs/core-map.md`, `docs/app-renderer.md`, `docs/dev/testing*.md` (tách `testing-ui.md` khỏi `testing-host.md` vì file quá 45 KB), `.claude/rules/{rust,app}.md`, `README.md`

## Quyết định

- **Một enum cho di vật, lời nguyền, thiên phú** (`RelicEffect`, đọc qua `Run::effects`): hiệu ứng mới tự dùng được ở cả ba, và lời nguyền chỉ là hiệu ứng bất lợi có `heat`.
- **Field mới chỉ bốc khi bật, đấu trường riêng thì `named`**: thêm một lần bốc vào giữa là đổi mọi hành trình đang dở, nên luật của trận chỉ bốc ở chế độ có `twists`, lời nguyền chỉ bốc khi `curses > 0`, và đấu trường mới không vào túi của chế độ cũ. Test `the_grounds_of_the_new_modes_change_nothing_for_the_others` giữ điều này.
- **Luật của trận là cách chơi có sẵn của `data/modes`**, ghép như luật riêng của trùm (roadmap 57): core không đổi dòng nào. Kẻ địch có luật riêng thì giữ luật của nó.
- **Trận tự đánh là ván chỉ có bot của roadmap 45**, không phải một kiểu ván mới: host chỉ thêm bot ở ghế Trắng và giữ phía xem. Vì người xem không ngồi ghế nào, `TakeSeat` phải bị chặn ở trận của hành trình, nếu không đổi sang Đen là thấy quân địch trong sương.
- **Bảng của giải do host xếp hạng và tính điểm** (`QuestStanding.points`): giao diện không tính luật.
- **Tiến trình giữa các hành trình ở `localStorage`** (khóa `fog-chess.quest-meta`), cùng chỗ với kỷ lục và khóa của roadmap 57; host chỉ kiểm thứ nó kiểm được (bậc có tồn tại, thiên phú có thật, chế độ theo lịch không nhận).

## Kiểm tra khi xong

| Lệnh | Kết quả (01/01/2027, Windows 10) |
|---|---|
| `npm run check` | qua cả 8 bước trong 876 giây: 1 503 test Rust, không test nào bị bỏ qua; 589 test vitest (46 file) |
| `npm run host:smoke` | qua (giao thức 48); bước Phiêu lưu kiểm thêm codex mới, bậc 3 với một thiên phú, chế độ theo lịch từ chối bậc, `raise`, tinh thạch, trận tự đánh và `TakeSeat` bị từ chối |
| `npm run e2e` | cả 11 file qua, nhưng không trong cùng một lần chạy: lần 1 dừng ở `play.mjs` (bước "ván dở chờ trong menu"; chạy riêng và ở lần 2 thì qua, chưa rõ nguyên nhân, không thuộc phần roadmap này đụng tới); lần 2 dừng ở `quest.mjs` vì lỗi chập chờn có từ roadmap 57 (dưới); sau khi sửa, `quest`, `study`, `learn`, `online`, `ladder`, `window`, `mobile` chạy riêng đều qua |
| Ảnh | đã xem `app/e2e/out/quest/` 01 và 23–30 (thiên phú, nhiệm vụ, lịch sử, bậc, cược, bảng của giải, luật của trận, trận tự đánh), `app/e2e/out/mobile/small-quest-*` |
| Test mới | data `quest_modes.rs` 13; host `quest_modes.rs` 4; vitest `meta.test.ts` 12; tám bước trong `quest.mjs`, hai bước trong `mobile.mjs`, một bước dài hơn trong `host-smoke.mjs` |

**Lỗi chập chờn của `quest.mjs` đã sửa**: seed của hành trình bốc ngẫu nhiên, nên thỉnh thoảng trùm đầu của Săn trùm là Bạo chúa (bắt buộc ăn) trong khi quân của người chơi ăn được ngay nước đầu; lúc đó không lọ thuốc nào có ô đích (đúng luật) và bước dùng Tường đá quá hạn. `quest.mjs` nay ghim seed của mọi hành trình (`SEED`); bẫy ghi ở `.claude/rules/e2e.md`.

Test cũ phải sửa: `crates/data/tests/quest.rs` (đội không quá `Run::cap`; lựa chọn ngẫu nhiên có nâng cược; test vô tận bỏ qua giải đấu, vì giải không có vô tận), `crates/data/tests/quest_rules.rs` (`without_an_end…` bỏ qua giải đấu), `crates/data/tests/quest_more.rs` (`grounds_of` có thêm tham số luật của trận), `crates/host/tests/quest.rs` (`QuestBegin` có `level`, `perks`), `scripts/host-smoke.mjs` (20 chế độ, 20 đấu trường), `app/e2e/quest.mjs` (20 chế độ, hai thẻ chế độ bị khóa, giải đấu chỉ có một độ dài, seed ghim). Không test nào bị bỏ hay nới ngưỡng.

**Chưa chạy**: Linux; đóng gói (`app/dist/` là của cây mã roadmap 59, chưa có các chế độ này); `npm run e2e:android`.

## Chơi thử bằng tay và việc chỉ user làm được

Chưa ai chơi thử bằng tay; các con số cần người chơi thật cân lại.

- **Chớp nhoáng**: 30 lượt mỗi trận có vừa không, địch 85% có quá nhẹ không.
- **Cờ tự hành**: xem một trận từ đầu tới cuối; tốc độ ở khung "Dừng lại / Đi một nước".
- **Loạn thế**: đọc dòng "Luật của trận" trước khi vào trận; năm luật là nổ, tái sinh, bắt buộc ăn, súng trường, đổi phe.
- **Giải đấu**: bảng xếp hạng sau mỗi vòng; thua một trận không mất mạng.
- **Canh bạc**: nâng cược hai lần ở một trận, xem thưởng.
- **Bậc thử thách**: thắng bậc 0 của một chế độ thì bậc 1 mở; lời nguyền hiện ở cột bên.
- **Thiên phú, nhiệm vụ, lịch sử**: ba tab ở trang đầu của Phiêu lưu; tinh thạch cộng khi một hành trình kết thúc.

## Cách hiểu của Claude (đổi được)

Tám điều ở cuối [đặc tả](../roadmap/60-phieu-luu-che-do-moi.md#cách-hiểu-của-claude-đổi-được).

## Để lại

- **Cân lại các con số** của chế độ mới, lời nguyền, thiên phú, nhiệm vụ: chờ user chơi thử, vì test tự động chỉ chứng minh chơi được tới hết chứ không nói khó hay dễ.
- **Chế độ có đồng hồ thật, hành trình bằng câu đố hay cờ thế**: không làm trong roadmap này (đồng hồ của trận không nằm trong `quest.json`; host giữ câu đố tách khỏi hành trình). Chờ user muốn thì mở roadmap riêng.
