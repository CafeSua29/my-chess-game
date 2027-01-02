# Roadmap 51 — nhật ký

Phiêu lưu: chín chế độ PvE kiểu roguelike (leo tháp, săn trùm, vô tận…), vật phẩm dùng trong ván, di vật, thuốc, trang bị, cửa hàng, trại nghỉ, sự kiện.

Đặc tả: [docs/roadmap/51-pve-roguelike.md](../roadmap/51-pve-roguelike.md). Luật: [docs/rules/quest.md](../rules/quest.md).

## Nhật ký

- **Roadmap 51 — Phiêu lưu** (27–31/12/2026, user yêu cầu "làm thêm các mode chơi kiểu pve, roguelike leo tháp… làm nhiều mode nhất có thể… làm luôn cả các hệ thống item, relic, potion", không cần chốt), giao thức v43, file lưu `version` vẫn 15, PGN `Edition` vẫn 50:
  - **Vật phẩm trong ván** (`chess-core`, `items.rs`): biến thể khai `[[items]]`, authority trao túi cho từng bên (`GameState::equip`), dùng một món là hành động `use` lên một ô và tốn cả lượt. Năm hiệu ứng: gọi quân, đánh chết một quân, đổi ô, biến quân, thu phục. Túi của đối thủ không có trong view; ô đích chỉ tính trên bàn người dùng tin và phần họ thấy.
  - **Crate `chess-quest`** (thuần, không I/O): `Run` giữ đường đi, đội quân, di vật, thuốc, trang bị, vàng, mạng; mọi lần bốc từ seed của lượt chơi. Mỗi trận là một ván thật ghép từ cách chơi có sẵn trên bàn 8x8 với hai đội quân (`battle::compose`), đấu với `greedy` hay `alphabeta`.
  - **Dữ liệu** (`data/quest/*.toml`): 9 chế độ (Leo tháp, Đột kích, Tháp sương mù, Sinh tử, Vô tận, Săn trùm, Đấu trường tuyển quân, Thủ thành, Thử thách hằng ngày), 9 đội quân, 24 di vật, 16 thuốc, 11 trang bị, 14 sự kiện, 22 kẻ địch (trong đó 6 trùm có tên), 12 đấu trường.
  - **Host**: sáu request `Quest*`; lượt chơi tự lưu ở `<saves>/quest.json` sau mỗi việc và mỗi nước của trận, nên đóng app giữa trận rồi mở lại vẫn chơi tiếp. Trận không lưu thành ván, không có gợi ý, phân tích hay đấu lại; đi lại chỉ nhờ di vật.
  - **Giao diện**: trang "Phiêu lưu" (thẻ thứ hai của menu): chọn chế độ và đội quân, đường đi nhiều nhánh, xếp đội hình, phần thưởng, cửa hàng, trại nghỉ, sự kiện, luyện quân, kỷ lục từng chế độ. Trong trận có túi thuốc ở cột phải: bấm một lọ rồi bấm ô.
  - → `docs/rules/quest.md`, `docs/protocol.md`, `docs/architecture.md`, `docs/dev/testing.md`, `docs/rules/game.md`, `fog.md`, `ambush.md`, `fsf.md`, `bots.md`

## Quyết định

- **Mỗi trận là một ván của core, không có bộ luật riêng cho PvE**: nhờ đó 412 quân, bản đồ, sương, mai phục và bot đã có đều dùng được, và các quy tắc bất biến giữ nguyên (bot chỉ nhận view, host giữ sự thật, giao diện chỉ vẽ).
- **Thể loại chỉ cho cơ chế chung** (đường đi nhiều nhánh, di vật, thuốc, cửa hàng, trại, sự kiện, trùm). Tên, lời, kẻ địch, di vật đều viết riêng cho game này; không lấy tên, nhân vật, hình hay màn chơi của game nào.
- **Mọi trận thắng bằng bắt thủ lĩnh** (`capture_royal`), kể cả đấu trường không sương: luật chiếu hết không đi cùng nhiều kỹ năng của quân lạ và không đi cùng vật phẩm.
- **Ai mang vật phẩm gì không nằm trong `Variant`**, vì bot và khách nhận `Variant`: chỉ `GameState` giữ. Bot không bao giờ dùng vật phẩm; host đưa cho bot view đã bỏ túi và các nước `use`.
- **Trận không có máy giúp** (đổi so với bản nháp đầu, từng cho gợi ý): gợi ý, máy giúp cả ván, bàn phân tích bị host từ chối khi trận đang đánh; xong trận thì xem lại và phân tích được.
- **Lượt chơi lưu riêng** (`quest.json`, `version` 1), không vào danh sách ván đã lưu, nên `VERSION` của file lưu và `Edition` của PGN không đổi. Kỷ lục nằm ở `localStorage` của app.
- **Chế độ, đội quân, di vật, thuốc, trang bị, sự kiện, kẻ địch, đấu trường đều là dữ liệu**; code chỉ biết các *loại* hiệu ứng (`RelicEffect`, `EventEffect`, trường của `GearDef`, `ItemEffect`). Thêm nội dung = thêm một mục TOML.
- **Lỗi tìm ra khi viết test luật** (`quest_rules.rs`): ở chế độ ngắn (4 tầng), trận tinh nhuệ bắt buộc có thể đè lên cửa hàng bắt buộc cùng tầng. Nay hai thứ không đè nhau.

## Kiểm tra khi xong

| Lệnh | Kết quả (31/12/2026) |
|---|---|
| `npm run check` | qua cả 7 bước trong 779,7 giây: 1 417 test Rust (kể cả test sinh type), không test nào bị bỏ qua; 529 test vitest (41 file) |
| `npm run host:smoke` | qua trong 10 giây (giao thức 43), có bước hành trình: `QuestCodex`, `QuestBegin`, `QuestAct`, `QuestFight`, dùng một lọ thuốc, các request bị từ chối trong trận, `quest.json`, thua trận, `QuestAbandon` |
| `npm run e2e` | qua cả chín file (173 bước), kể cả `quest.mjs` mới (9 bước, 14 ảnh trong `app/e2e/out/quest/`); đã xem ảnh trang chọn chế độ, trận có sương với túi thuốc, ô đá sau khi dùng Tường đá, hộp kết thúc trận, đường đi nhánh |
| Test mới | core `tests/items.rs` 19; data `tests/quest.rs` 4, `tests/quest_rules.rs` 12; host `tests/quest.rs` 8; vitest `quest.test.ts` 10 và 2 test trong `logic.test.ts` (`usesOf`, `satchelOf` cùng `itemMoveText`) |

- Lần chạy `check` đầu dừng ở `cargo clippy` (một vòng lặp theo chỉ số trong `map.rs`, một `assert_eq!` với `true` trong test): đã sửa, bảng trên là của lần chạy sau.
- `quest.mjs` lần đầu dừng ở bước tuyển quân: test chờ nhóm cuối hiện "đã lấy", nhưng lấy xong nhóm cuối thì hành trình tự đi tiếp. Test sai, không phải app; đã sửa test.
- **Chưa đóng gói lại**: các file trong `app/dist/` là của ngày 30/12/2026, trước roadmap 51.

## Chơi thử bằng tay và việc chỉ user làm được

- Menu → **Phiêu lưu** → Đột kích (ngắn nhất, khoảng 5 trận) với Cận vệ hoàng gia; rồi Leo tháp hay Săn trùm với Hội pháp sư (có sẵn hai lọ thuốc: bấm lọ ở cột phải rồi bấm ô).
- Thử đóng app giữa một trận rồi mở lại: trang Phiêu lưu cho vào lại đúng trận đó.
- **Độ khó và cân bằng chưa được người chơi thật thử**: giá quân, vàng, sức địch theo tầng, mức bot (ba tầng đầu là `greedy`) đều là số trong `data/quest/*.toml` và `crates/quest/src/run.rs`; thấy dễ hay khó quá thì nói, đổi nhanh.

## Cách hiểu của Claude (đổi được)

- Dùng thuốc **tốn một lượt** (như mai phục), không miễn phí.
- Mọi trận thắng bằng ăn thủ lĩnh, không chiếu hết. Bàn là 8x8, từ roadmap 57 có thêm bàn 10x10, 12x12 và bàn ba đội.
- Quân bị ăn ở Leo tháp chỉ **nghỉ một trận**; mất hẳn chỉ ở Sinh tử; ở Vô tận, Săn trùm thì về đủ.
- Thua một trận thì mất một mạng và **đánh lại** trận đó (ván mới), không đi tiếp.
- Kẻ địch chỉ dùng thuốc khi dữ liệu của nó khai `potions` (từ roadmap 57, bốn kẻ địch); còn lại chỉ người chơi có.
- Trận đang đánh không có gợi ý, máy giúp hay bàn phân tích; đi lại chỉ nhờ di vật.
- Ở trận "trụ đủ lượt" (Thủ thành), ván hòa kiểu nào cũng tính là thắng.
- Quân lạ còn trên bàn cuối trận (bị biến đổi, bị thu phục) được tính thay cho quân đã mất của đội.
- Trận đầu có thể mất quân ngay nước đầu nếu đội hình để hở đường (chỉ thủ lĩnh được bảo đảm không bị ăn ngay): người chơi tự xếp đội hình trước trận.
- Thử thách hằng ngày lấy ngày trên máy làm seed; không có bảng xếp hạng chung (game chưa có máy chủ).

## Để lại

Cả bốn việc đã làm ở [roadmap 57](57-phieu-luu-viec-de-lai.md): âm thanh và hoạt cảnh cho thuốc, di vật; mở khóa và thành tích; bàn rộng và trận ba đạo quân; kẻ địch dùng thuốc, trùm có luật riêng. Còn lại sau đó (bàn lục giác, di vật không khóa) ghi ở mục "Để lại" của roadmap 57.
