# Roadmap 16 — Những gì một game cờ thường có

User yêu cầu (17/12/2026), không cần chốt:

> xem game hiện tại chưa có tính năng j mà 1 game cờ bình thường có/nên có thì làm luôn cho tôi

**XONG** 17/12/2026. Luật: [docs/rules/game.md](../rules/game.md), mục "Đề nghị hòa, đi lại, xem lại ván". Bot: [docs/rules/bots.md](../rules/bots.md), mục "Đề nghị hòa" và "Gợi ý". Sương khi xem lại: [docs/rules/fog.md](../rules/fog.md), mục "Xem lại ván". Giao thức v13: [docs/protocol.md](../protocol.md). Giao diện: [docs/architecture.md](../architecture.md), mục "App Electron".

## Chọn việc

Claude so với các game cờ phổ biến (chess.com, lichess) và với mục "Để lại" của roadmap 06 cùng dòng "Âm thanh, đề nghị hòa, xin đi lại, xem lại ván, premove" ở bảng ý tưởng. Những thứ còn thiếu và đã làm:

| Tính năng | Ở đâu |
|---|---|
| Âm thanh (đi quân, ăn quân, nhập thành, chiếu, hết ván, bắt đầu, lời đề nghị hòa, sắp hết giờ) | `app/src/renderer/src/sound.ts`, tự tổng hợp bằng Web Audio |
| Đề nghị hòa: với bot (bot trả lời theo view của nó) và trong phòng online (đồng ý, từ chối) | host, `chess_brain::draw`, core `agree_draw` |
| Đi lại (với bot) | host `Takeback` |
| Xem lại ván từng nước (nút, phím, bấm vào danh sách nước) | host `GetPosition`, core `revealed_view` |
| Gợi ý (với bot) | host `Hint` |
| Nước của người hiện ngay, bot nghĩ sau | `MakeMove.hold_bots` + `PlayBots` |
| Premove (xếp hàng nhiều nước từ 17/12/2026) | giao diện |
| Xoay bàn | giao diện |
| Mũi tên và tô màu ô bằng chuột phải (kiểu chess.com từ 17/12/2026), ô có quân ăn được tô đỏ | giao diện |
| Hiệu ứng quân trượt | giao diện |
| Chênh lệch vật chất trên thanh người chơi | giao diện |
| Hộp thoại hết ván, chép PGN | giao diện |
| Phím tắt (← → Home End F Esc) | giao diện |
| Màn Cài đặt: màu bàn, tọa độ, ô đi được, hiệu ứng, âm thanh, premove, tự phong cấp | `SettingsPanel.tsx`, `settings.ts` |

Sửa thêm một lỗi có từ trước: rê chuột lên ô cờ làm ô thành màu xám (luật `button:hover` chung đè màu ô), và bấm ô làm ô nhích xuống 1px.

## Thiết kế

- **Không rò rỉ**: mọi thứ mới đi ra từ host vẫn là `PlayerView` của người nhận. Thế xem lại khi ván còn chơi là đúng view người đó đã nhận ở cuối lượt ấy (`view_for` trên trạng thái lúc đó, bỏ `legal_moves`, `continuation`); sau khi hết ván là `revealed_view` (như view cuối ván, vốn đã lộ hết). Gợi ý là một bot `Brain` chỉ nhận view của người chơi. Bot trả lời lời đề nghị hòa chỉ từ view của nó. Chênh lệch vật chất chỉ hiện khi view thấy mọi quân.
- **Core thuần**: core chỉ thêm `DrawReason::Agreement`, `GameState::agree_draw` và `revealed_view`; lời đề nghị hòa, đi lại, điểm lưu để xem lại, gợi ý nằm ở host (`Match`).
- **Đi lại = chơi lại**: host dựng lại ván như khi nạp ván lưu (bot nhớ lại qua `observe`), nên không cần "hoàn tác" trong core.
- **Giao thức v13**: request mới là biến thể mới của `Request`; `MakeMove.hold_bots` và `Snapshot.draw_offer` là field tùy chọn; `DrawReason` thêm `agreement` (app cũ không đọc được, nên tăng phiên bản).

## Cách hiểu của Claude (đổi được)

- **Bot nhận hòa** khi nó chỉ còn quân royal, khi nó kém ít nhất 150 (một quân nhẹ rưỡi) theo những quân nó thấy, hoặc khi ván không sương đã qua 80 ply mà hai bên chênh không quá 50. Trong sương bot hay từ chối hơn (quân địch khuất không được đếm). Mức 6 "Bất công" không bao giờ nhận. Mỗi lượt chỉ đề nghị được một lần.
- **Trong phòng**, lời đề nghị hòa đứng tới khi người kia trả lời hoặc đi xong một lượt (đi nước là từ chối ngầm).
- **Đi lại**: chỉ với bot, không giới hạn số lần, mỗi lần bỏ lượt cuối của người chơi cùng nước bot đáp; rút lại được cả đầu hàng và ván hòa theo luật; không rút được ván thua vì hết giờ; đồng hồ giữ thời gian đang hiện.
- **Gợi ý**: bot `alphabeta` 1 giây, không giới hạn số lần, mọi mức độ khó; trong sương nó chỉ biết những gì người chơi đã thấy, nên gợi ý có thể đi vào quân ẩn như người.
- **Premove**: chỉ ván hai người, bật mặc định; chọn được mọi ô (giao diện không tự tính nước hợp lệ), tới lượt mà không hợp lệ thì bỏ im lặng; phong cấp bằng premove luôn là quân giá trị nhất. Lúc đầu chỉ một nước; **từ 17/12/2026 xếp hàng nhiều nước như chess.com** (user hỏi "tính toán trước nước đi ... như chess.com"): mỗi lượt đi một nước, nước không hợp lệ bỏ cả hàng, chuột phải hủy cả hàng.
- **Âm thanh** bật mặc định, không có thanh âm lượng; nước của đối thủ trong sương vẫn có tiếng đi quân (việc đối thủ đã đi là công khai).
- **Mũi tên**: lúc đầu màu như lichess (xanh lá; Shift đỏ, Alt xanh dương, Ctrl vàng) và bấm một ô thì vẽ vòng tròn. **Từ 17/12/2026 như chess.com** (user yêu cầu): bấm một ô thì tô cả ô đỏ, kéo thì mũi tên cam; Shift xanh lá, Alt xanh dương, Ctrl đổi đỏ ↔ cam. Mất khi bấm chuột trái hay khi có nước mới.
- **Ô có quân ăn được tô đỏ** (thêm 17/12/2026, user yêu cầu "như chess.com"): khi chọn quân, ô của quân địch nó ăn được tô đỏ, vẫn giữ vòng tròn; theo cài đặt "Hiện ô đi được".
- **Xoay bàn** trở về đúng chiều ở mỗi ván mới; ván hơn hai người không xoay (bàn đã xoay theo người chơi).
- **PGN** viết từ danh sách nước của người chép: nước bị che là "?", lượt nhiều nước nối bằng "→", header `Variant` là tên biến thể. Đó là PGN để người đọc và lưu lại, không phải để mọi chương trình cờ đọc được (biến thể lạ, nước "?").
- **Hộp thoại hết ván** chỉ hiện khi ván kết thúc trong lúc chơi (không hiện khi nạp ván lưu đã xong); "Xem lại ván" mở thế ban đầu.
- Màu bàn có 5 bộ: xanh lá (mặc định), nâu gỗ, xanh dương, xám, tím.

## Test

`crates/host/tests/basics.rs` (12), `crates/brain/tests/draw.rs` (2), core `a_draw_by_agreement_ends_the_game`, `a_revealed_view_lifts_the_fog_and_has_no_moves`, `more_than_two_players_cannot_agree_to_a_draw`; vitest `basics.test.ts` (18); `host:smoke` (bước giao thức 13); e2e `smoke.mjs` (ảnh `37`–`42`) và `online.mjs` (đề nghị hòa bị từ chối, xem lại trong sương, hòa thỏa thuận qua relay; ảnh `online-03b-draw-offer.png`). Chi tiết: [docs/dev/testing.md](../dev/testing.md).

## Để lại

- **Đi lại trong phòng online** (xin đi lại, người kia đồng ý): cần luồng hỏi–đáp như đề nghị hòa và dựng lại ván phòng.
- **Phân tích sau ván** (bot chấm từng nước, đánh dấu nước hớ), bàn phân tích tự do (đi thử nước khác từ một thế xem lại).
- Đề nghị hòa trong ván hơn hai người.
- ~~Thanh âm lượng~~ (đã làm ở roadmap 29), bộ âm thanh khác; bộ hình quân khác. (Xếp hàng nhiều premove: đã làm 17/12/2026.)
- Nhập PGN/FEN để mở ván.
