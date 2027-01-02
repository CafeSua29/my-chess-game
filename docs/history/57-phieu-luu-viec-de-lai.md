# Roadmap 57 — nhật ký

Phiêu lưu: các việc để lại của roadmap 51, 52, 55.

Đặc tả: [docs/roadmap/57-phieu-luu-viec-de-lai.md](../roadmap/57-phieu-luu-viec-de-lai.md). Luật: [docs/rules/quest.md](../rules/quest.md).

## Nhật ký

- **Roadmap 57** (31/12/2026–01/01/2027, user yêu cầu "làm nốt các việc còn thiếu/còn lại/chưa làm đi", không cần chốt). Giao thức **v47**; file lưu `version` 15, PGN `Edition` 50 và `quest.json` `version` 1 không đổi (field mới có mặc định):
  - **brain**: `Alchemist` bọc một bot và dùng vật phẩm theo luật đơn giản; `Brain::uses_items`; `without_items` chuyển từ host sang đây.
  - **quest**: `[[foe]]` có `potions`, `rules` (id một cách chơi của `data/modes`), `ranks`; đấu trường theo kẻ địch (`World::ground(id, foe)`, `battle::ground_of`), bàn rộng (`Ground.offset`, `battle::square_on`), ba đội (`Ground.players`, `Battle.others`); hàng thứ ba của địch ở bước 41–70 của hành trình vô tận; `Action::Continue`, `Action::Merge`; `[[mode]]` có `leaning`, `merge`, `unlock`; `[[warband]]` có `unlock`.
  - **Dữ liệu**: chế độ `clans` "Hội tộc"; đấu trường `plain`, `moor` (10x10), `highlands` (12x12), `crossroads` (ba đội); Bạo chúa đánh với "Bắt buộc ăn", Tướng quân với "Tái sinh (Circe)", Đại hãn đứng ba hàng; bốn kẻ địch mang thuốc; khóa Sinh tử, Nghĩa quân, Đoàn lữ hành.
  - **host**: trận có nhiều ghế bot, bot của địch mang thuốc là `Alchemist`; người chơi bị loại ở trận ba đội thì thua ngay.
  - **Giao diện**: trang trước trận nêu thuốc, luật riêng, cỡ bàn, số đội; nút "Đi tiếp vô tận" ở trang thắng; nút ghép quân; thẻ bị khóa kèm tiến độ; tám thành tích ở trang Thống kê; chín tiếng mới (năm loại vật phẩm, di vật, mua hàng, thắng, thua trận); ô dùng vật phẩm lóe sáng, di vật mới nảy lên.
  - → `docs/rules/quest.md`, `docs/rules/bots.md`, `docs/protocol-*.md`, `docs/crates.md`, `docs/core-map.md`, `docs/app-renderer.md`, `.claude/rules/{rust,app,bots}.md`

## Quyết định

- **Bot dùng vật phẩm là một lớp bọc, không phải nước của tìm kiếm.** Tìm kiếm của `alphabeta` không biết nước `use`; dạy nó thì mọi luật cắt nhánh (`is_plain`) phải xét lại. `Alchemist` chỉ chấm lợi về quân trên view của nó, còn lại đưa view đã bỏ vật phẩm cho bot bên trong.
- **Luật riêng của trùm là một cách chơi có sẵn**, không phải luật viết riêng cho Phiêu lưu: core không đổi dòng nào. Đấu trường nào đụng với luật đó (`ModeDef::clash`) thì trùm không đánh ở đó.
- **Hàng thứ ba chỉ từ bước 41 của vô tận**: hành trình có hồi cuối ra y như cũ với cùng seed. Hành trình vô tận đang dở ở sâu hơn bước 40 thì trận kế tiếp khác trước.
- **Khóa ở giao diện, kỷ lục ở `localStorage`**: host không biết người chơi đã mở gì. `feats` và `seen` là field mới của `fog-chess.quest`; kỷ lục cũ đọc được, số bước lấy từ `far` cũ.
- **Hiện một luật, không hiện cả ván ghép**: `World` giữ `modes` của catalog để `rules_of` trả đúng tên của luật trùm mang (trước đó trang ghi "Cờ vua cổ điển + Bắt buộc ăn").

## Kiểm tra khi xong

| Lệnh | Kết quả (01/01/2027, Windows 10) |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 886 giây (máy đang có phiên khác chạy cùng): 1 484 test Rust, không test nào bị bỏ qua; 571 test vitest (44 file) |
| `npm run host:smoke` | qua (giao thức 47), bước Phiêu lưu kiểm thêm codex mới, `continue` bị từ chối ở hành trình đã thua, ghép ba Tốt |
| `npm run e2e` | `smoke`, `club`, `boards`, `play`, `learn`, `online`, `ladder`, `quest`, `window` qua. **`study` dừng** ở bước tàn cuộc theo chủ đề (`study.mjs` dòng 338 chờ 9 thẻ chủ đề Xe): một phiên khác đang thêm thế tàn cuộc (108 thành 288) và chưa sửa xong test của nó; các bước trước đó của `study` qua. Không thuộc roadmap này, đã báo phiên đó |
| Ảnh | đã xem `app/e2e/out/quest/` 01 (thẻ Sinh tử bị khóa, thẻ Hội tộc), 06 (luật của trùm), 19–22 (ghép quân, mở khóa, thành tích) |
| Test mới | brain `alchemist.rs` 6; data `quest_more.rs` 10; host `quest_more.rs` 3; vitest `quest.test.ts` 6, `itemUse.test.ts` 4, `progress.test.ts` 1 nhóm; bốn bước trong `quest.mjs`; một bước dài hơn trong `host-smoke.mjs` |

Test cũ phải sửa: `crates/host/tests/quest.rs` (`StageView::Over` có thêm `continues`), `crates/data/tests/quest_rules.rs` (tính ô bằng `square_on`, đấu trường bằng `ground_of`), `crates/data/tests/quest.rs` (test thuốc chỉ chạy ở đấu trường hai đội), `quest.test.ts` ("reads back what it wrote" đếm như trang đếm, qua `withSight`), `quest.mjs` (danh sách chế độ có `clans`, thẻ bị khóa). Không test nào bị bỏ hay nới ngưỡng.

**Chưa chạy**: Linux; đóng gói (`app/dist/` là của ngày 30/12/2026, chưa có Phiêu lưu); đo sức `Alchemist`.

## Chơi thử bằng tay và việc chỉ user làm được

- **Nghe tiếng**: dùng một bình thuốc, nhận di vật sau trận tinh nhuệ, mua ở cửa hàng, thắng và thua một trận. Tiếng do Web Audio tổng hợp; test chỉ kiểm không lỗi, chưa ai nghe.
- **Kẻ địch dùng thuốc**: Leo tháp, gặp Đại pháp sư (trùm) hay Hội phù thủy; trang trước trận ghi thuốc nó mang.
- **Trùm có luật riêng**: Bạo chúa (phải ăn khi ăn được), Tướng quân (quân bị ăn sống lại ở ô xuất phát); Đại hãn đứng ba hàng.
- **Bàn rộng và ba đạo quân**: đấu trường Đồng rộng, Đồng hoang mù sương, Cao nguyên, Ngã ba. Ở Ngã ba thuốc không dùng được.
- **Hội tộc**: gom ba quân cùng loại rồi bấm ghép ở cột đội quân.
- **Thắng rồi đi tiếp**: Đột kích là ngắn nhất; ở trang thắng bấm "Đi tiếp vô tận".
- **Mở khóa**: thẻ Sinh tử, Nghĩa quân, Đoàn lữ hành có ổ khóa và dòng tiến độ.

## Cách hiểu của Claude (đổi được)

Mười điều ở cuối [đặc tả](../roadmap/57-phieu-luu-viec-de-lai.md#cách-hiểu-của-claude-đổi-được).

## Để lại

Bốn việc ở mục "Để lại" của [đặc tả](../roadmap/57-phieu-luu-viec-de-lai.md#để-lại): đấu trường trên bàn không phải ô vuông, thuốc ở trận ba đạo quân, tên ô ở màn xếp đội hình trên bàn rộng, đo sức kẻ địch mang thuốc.
