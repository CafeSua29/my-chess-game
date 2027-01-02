# Roadmap 16 — nhật ký

Những gì một game cờ thường có: âm thanh, đề nghị hòa, đi lại, xem lại ván, gợi ý, premove, xoay bàn, mũi tên, PGN, cài đặt

Đặc tả và việc để lại: [docs/roadmap/16-tinh-nang-co-ban.md](../roadmap/16-tinh-nang-co-ban.md).

## Nhật ký

- **Roadmap 16 — tính năng cơ bản của game cờ** (17/12/2026, user yêu cầu "game cờ bình thường có/nên có thì làm luôn"): host có đi lại (với bot), đề nghị hòa (bot quyết định từ view của nó, trong phòng người kia nhận hoặc từ chối; lý do hòa mới `agreement`), xem lại ván (`GetPosition`: đúng view người đó đã nhận ở lượt ấy; hết ván thì lộ cả bàn bằng `revealed_view`), gợi ý (bot `alphabeta` 1 giây trên view người chơi), `MakeMove hold_bots` + `PlayBots` (nước của mình hiện trước khi bot nghĩ); giao diện có âm thanh (Web Audio, không file), quân trượt, xoay bàn, mũi tên và vòng tròn chuột phải, premove, chênh lệch quân trên thanh người chơi, hộp thoại hết ván, chép PGN, phím tắt, danh sách nước bấm được và thanh xem lại, trang Cài đặt (5 màu bàn, bật/tắt âm thanh, hiệu ứng, ô đi được, tọa độ, premove, tự phong Hậu), nút đề nghị hòa, đi lại, gợi ý; giao thức v13. Sửa thêm lỗi cũ: rê chuột lên ô làm ô xám đi (luật `button:hover` chung đè màu ô). → `docs/roadmap/16-tinh-nang-co-ban.md`
- **Ô ăn quân tô đỏ, chuột phải và premove kiểu chess.com** (17/12/2026, user hỏi "khi nước đi ăn được quân thì ô của quân đó thành màu đỏ" và "tính toán trước nước đi, plan move bằng chuột phải như chess.com"; premove một nước và mũi tên/vòng tròn chuột phải đã có từ roadmap 16, còn ô ăn quân chỉ có vòng tròn tối): chỉ giao diện, không đổi giao thức. (1) Chọn quân thì ô của quân địch nó ăn được tô đỏ (`<span class="capture-tint">`, vẫn giữ vòng tròn; ẩn khi tắt "Hiện ô đi được"). (2) Chuột phải như chess.com: bấm một ô thì tô cả ô (đỏ; Shift xanh lá, Alt xanh dương, Ctrl cam) thay cho vòng tròn kiểu lichess; kéo thì mũi tên cam (Ctrl đỏ). (3) Premove **xếp hàng nhiều nước**: bàn vẽ quân ở chỗ các nước đi trước đặt nó (`premoveView`), mỗi lượt đi một nước, nước không còn hợp lệ thì bỏ cả hàng; chuột phải khi đang có premove thì hủy cả hàng (không vẽ). 2 test vitest mới, e2e thêm bước. Kiểm tra: `npm run check` pass (135 test vitest); `npm run e2e` pass cả `smoke.mjs` và `online.mjs`, đã xem ảnh `37-premove.png` (Mã vẽ sẵn ở f3, tốt ở d3, 4 ô xanh), `39-arrows.png` (mũi tên cam, h5 đỏ, a3 xanh), `09-xiangqi.png` (ô b10 Pháo ăn được tô đỏ; lần đầu đỏ 55% phủ lên ô xanh đậm ra màu nâu, đã tăng lên 72% và chụp lại). → `docs/roadmap/16-tinh-nang-co-ban.md`, `docs/architecture.md`

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 16 (17/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (180 s): 479 test Rust (FSF bắt buộc chạy; 17 test mới: 12 host, 2 bot hòa, 3 core), 133 test vitest, 52 file type đồng bộ |
| `npm run host:smoke` | pass; giao thức 13, `hold_bots` + `PlayBots`, `GetPosition`, `Hint`, `Takeback` về ply 2, bot từ chối hòa, đề nghị lần hai trong cùng lượt bị từ chối |
| `npm run e2e` | pass: `smoke.mjs` 46 ảnh (đã xem `37`–`42`: premove, gợi ý mũi tên tím, mũi tên và vòng tròn, xem lại thế đầu, hộp thoại hết ván, cài đặt màu bàn nâu), `online.mjs` 7 ảnh (thêm `online-03b-draw-offer.png`: khách từ chối hòa, rồi hòa thỏa thuận qua relay); chạy lại sau khi sửa lỗi rê chuột làm ô xám, vẫn pass |

## Cách hiểu của Claude (đổi được)

- **Roadmap 16, cách hiểu của Claude** (đổi được; bảng đầy đủ ở `docs/roadmap/16-tinh-nang-co-ban.md`): bot nhận hòa khi nó kém từ 150 trở lên theo những quân nó thấy, chỉ còn vua, hoặc ván không sương quá 80 ply mà chênh không quá 50; mức 6 không bao giờ nhận; mỗi lượt đề nghị một lần. Đi lại chỉ với bot, không giới hạn, rút được cả đầu hàng; gợi ý không giới hạn, chỉ biết những gì người chơi thấy. Premove xếp hàng nhiều nước như chess.com (17/12/2026), chỉ ván hai người. Âm thanh tự tổng hợp, bật mặc định, chưa có thanh âm lượng. Chuột phải như chess.com (17/12/2026): bấm ô tô đỏ, kéo mũi tên cam; Shift xanh lá, Alt xanh dương, Ctrl đổi đỏ ↔ cam. Ô có quân ăn được tô đỏ khi chọn quân. PGN viết theo những gì người chép biết (nước bị che là "?"). Phần "chưa làm" của roadmap 16 (đi lại online, phân tích, hòa nhiều người, nhập PGN/FEN) đã làm ở roadmap 17.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 16 bằng tay**: âm thanh không kiểm được bằng e2e (chỉ kiểm không lỗi); nên nghe thử tiếng đi quân, ăn quân, chiếu, hết ván, sắp hết giờ.
