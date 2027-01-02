# Roadmap 28 — nhật ký

Chuẩn bị ván: bộ quân theo điểm, cấm quân, xếp thế cờ, hai bên khác quân; cổng ngẫu nhiên; mọi loại cờ một lần bấm với bàn riêng; lý do không đi được; câu đố, luyện tập, thống kê, xem lại ván, nhắn tin

Đặc tả và việc để lại: [docs/roadmap/28-chuan-bi-van-va-cau-lac-bo.md](../roadmap/28-chuan-bi-van-va-cau-lac-bo.md).

## Nhật ký

- **Roadmap 28 — chuẩn bị ván, mọi loại cờ, những gì quanh ván cờ** (22/12/2026, user yêu cầu 10 việc sau khi chơi thử, không cần chốt), giao thức v24:
  - **Bộ quân theo điểm**, **cấm quân** lần lượt với bot, **xếp thế cờ** rồi chơi tiếp, cách chơi **hai bên khác quân** (`uneven`); cổng ở chỗ ngẫu nhiên; thẻ chọn luật không còn ô đánh dấu.
  - **Lỗi Wolf** user báo: luật đúng cho cả hai bên, quân đứng cạnh (canh hay làm tê liệt) gây ra mà bàn cờ không nói. Nay bấm vào thì có câu giải thích (`Explain`) và quân gây ra được tô đỏ.
  - **Mọi loại cờ một lần bấm**: 9 bàn của cờ khác (cờ tướng, janggi, 3 loại shogi, makruk, shatranj, courier, Capablanca) ghép được các cách chơi hợp với cờ đó; bàn đường kẻ cho cờ tướng, bàn gỗ cho shogi. Bot cờ tướng mạnh nhất là Fairy-Stockfish; Pikafish không kèm vì giấy phép của file mạng.
  - **Như chess.com**: 339 câu đố (tính hạng, câu của ngày, Rush), luyện tập, xem lại ván có độ chính xác, hạng, thống kê, thành tích, nhân vật của bot, tên khai cuộc, nhắn tin trong phòng, đồng hồ tự đặt, 10 màu bàn, cờ mù.
  - Giá của 13 quân sửa theo số đo (`cost`, `chess-cli appraise`).
  - → `docs/roadmap/28-chuan-bi-van-va-cau-lac-bo.md`, `docs/rules/prepare.md`, `docs/rules/club.md`

## Quyết định

- **Roadmap 28, cách làm** (22/12/2026): những gì chọn trước ván thành `Choices` (đúng quân, đã bốc xong) rồi mới ghép; ván lưu và PGN giữ `Choices`, nên đổi giá quân không hỏng ván cũ. Không chọn gì thì ván ghép ra như trước, trừ cổng; ván lưu cũ dùng `legacy_portals`. Bộ quân lúc đầu là công khai kể cả trong sương. Cân bằng thì sửa `cost`, không sửa `value`. Bot cấm quân không biết bộ quân của người chơi.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 28 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1071 giây (chương trình khác chiếm phần lớn CPU): 751 test Rust (và 85 test sinh type), không test nào bị bỏ qua, 86 file sinh tự động khớp, `tsc` sạch, 251 test vitest |
| `npm run host:smoke` | qua (giao thức 24, 71 biến thể, 26 phần chế độ, 21 bàn); bước mới: 197 quân để chọn, cấm Hậu và Banshee, Wolf được Guardian canh, 6 bộ câu đố. Lần đầu quá hạn 30 giây ở `AnalyzeGame` vì máy bận; chạy lại với tiến trình của bài test được tăng độ ưu tiên thì qua, hạn giữ nguyên. Chạy với `chess-host.exe` và `data` trong gói cũng qua |
| `npm run e2e` | qua cả `smoke.mjs`, `club.mjs` (mới: 10 bước, 18 ảnh) và `online.mjs` (17 bước, có nhắn tin) trong khoảng 8 phút, tiến trình của bài test được tăng độ ưu tiên; đã xem ảnh club 01–18, `online-03c-chat.png`, `42-settings.png` |
| `npm run dist` | `app/dist/FogChess-0.1.0-portable.exe`, 107,3 MB, 22/12/2026 05:33 (giao thức 24). Chưa mở cửa sổ app đã đóng gói |
| Ván cũ | 5 233 biến thể ghép (chế độ × bàn × seed) với `legacy_portals` giống hệt trước từng byte; ván lưu `version` 3 nạp ra đúng bản đồ cũ |
| Giá quân | `chess-cli appraise`, 42 quân, 24 ván mỗi quân; bảng ở `docs/rules/pieces.md` |

## Cách hiểu của Claude (đổi được)

- **Roadmap 28, cách hiểu của Claude** (đổi được; `docs/roadmap/28-chuan-bi-van-va-cau-lac-bo.md`):
  - Mức điểm 70, 100, 130, 170% của bộ quân thường; quân mạnh bị giới hạn số con và không đứng ở hàng Tốt.
  - Cả hai bên biết bộ quân lúc đầu của nhau, kể cả ván có sương.
  - ~~Trong phòng online, bộ quân của chủ phòng là bộ của mọi người, và chưa có lượt cấm.~~ Xong ở roadmap 31.
  - Ván tự chọn quân, cấm quân hay thế cờ không tính hạng.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 28 bằng tay**: xếp một bộ quân 130% rồi cấm 2 quân mỗi bên, xếp một thế cờ tướng, cờ tướng với bot Fairy-Stockfish mức 5, "Quân tùy biến" + "Hai bên khác quân", Rush 3 phút, nhắn tin trong phòng với hai máy thật.
