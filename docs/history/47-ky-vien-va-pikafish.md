# Roadmap 47 — nhật ký

Những gì app học cờ tướng Kỳ Viện có mà game chưa có: bot `pikafish` (người chơi tự tải), phòng học cờ tướng (khai cuộc, sách riêng, tinh luyện, kỳ phổ, đoán nước, xuất video), 108 thế tàn cuộc theo chủ đề, 118 câu trung cuộc, ghi nước kiểu Việt Nam, đảo bàn trái phải

Đặc tả và việc để lại: [docs/roadmap/47-ky-vien-va-pikafish.md](../roadmap/47-ky-vien-va-pikafish.md).

## Nhật ký

- **Roadmap 47 — những gì Kỳ Viện có mà game chưa có, và bot Pikafish** (25–26/12/2026, user yêu cầu "thêm toàn bộ các quân cờ custom và tính năng/cơ chế mà game mình chưa có từ game này… (kyvien.net) (thêm bot pikafish là 1 option riêng, đừng bỏ bot stockfish cũ)", không cần chốt), giao thức v40, file lưu và PGN không đổi:
  - Kỳ Viện là app học cờ tướng, **không có quân cờ custom** (chỉ đổi hình quân), nên roadmap này không thêm quân. Roadmap 49 đã đọc chính app và xác nhận.
  - Bot thứ năm `pikafish`, chỉ cờ tướng, 5 mức; `fsf` giữ nguyên. Lúc đó không nằm trong bản đóng gói: người chơi tự bấm tải (54 MB) sau khi đọc giấy phép (từ 27/12/2026 có sẵn trong gói). Có nó thì nó chấm cờ tướng.
  - Trang "Phòng học": 25 khai cuộc có tên, sách khai cuộc của tôi, luyện khai cuộc, thẻ "Tinh luyện", kho kỳ phổ (PGN, JSON, chữ Hán), đoán nước.
  - 108 thế tàn cuộc theo 12 chủ đề có hạng; 118 câu đố "giành ưu thế" ở cờ tướng.
  - Nước cờ tướng ghi kiểu `P2-5` (tắt được), đảo bàn trái phải, xuất video MP4 của mọi ván.
  - → `docs/roadmap/47-ky-vien-va-pikafish.md`, luật ở `docs/rules/study.md`, `docs/rules/pikafish.md`

## Quyết định

- **Roadmap 47, cách làm** (26/12/2026): `pikafish` là bot riêng trong crate riêng, dùng lại phần nói UCI của `chess-fsf`; nó tự so luật của biến thể với cờ tướng nên biến thể nào khác một chút cũng bị từ chối. File phát hành ghi ở một chỗ (`app/src/shared/pikafish.json`: địa chỉ, dung lượng, SHA-256), app và script cùng đọc; giải nén ở `chess-host` bằng crate `sevenz-rust2` 0.30, chỉ lấy đúng các file đã biết tên. Phòng học hỏi host từng thế cờ (`Study*`), không mở ván, nên không đụng ván đang chơi. Sách và kỳ phổ nằm ở IndexedDB của máy người chơi. Khai cuộc viết tay; tàn cuộc và câu giành ưu thế do `chess-cli finds` sinh, không lấy dữ liệu của Kỳ Viện. Máy này đã cài Pikafish bằng `npm run setup:pikafish` vào `engines/pikafish/` (gitignore).
- **Pikafish không được kèm** (22/12/2026, bổ sung 26/12/2026; **user đổi 27/12/2026: kèm trong gói**, xem "Stockfish và Pikafish kèm trong gói" ở trên): file mạng chỉ cho dùng phi thương mại, nên bản đóng gói đã không chứa nó, và từ roadmap 47 người chơi tự bấm tải trong app sau khi đọc giấy phép. Điều kiện phi thương mại vẫn còn nguyên. `docs/rules/pikafish.md`.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 47 (26/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 032 giây: 1 300 test Rust gồm test sinh type (Pikafish và Fairy-Stockfish đều chạy thật), không test nào bị bỏ qua, 479 test vitest |
| `npm run host:smoke` | qua trong 10 giây (giao thức 40; thêm bước `pikafish`: chỉ nhận cờ tướng, từ chối `standard`) |
| e2e | qua cả bảy file: `smoke.mjs` (63 bước), `club.mjs`, `boards.mjs`, `play.mjs`, `study.mjs` (mới), `online.mjs`, `ladder.mjs`. Ảnh của `study.mjs` đã xem |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 108,1 MB, không có file nào của Pikafish (chưa mở thử bản đóng gói) |

Tìm ra trong lúc kiểm, đã sửa:

- Pikafish từ chối ván mở từ một thế cờ, nên tàn cuộc theo chủ đề không chơi được với nó.
- Cờ tướng úp: danh sách nước ghi `P2-5` thì mất chữ nói quân nào vừa lật. Nay cờ úp luôn dùng ký hiệu thường.
- Lớp CSS `mark` trùng tên làm một nút phủ cả cửa sổ; trang Câu đố tràn ngang sau khi thêm hai ô chọn.
- `shipped_puzzles_have_one_solution` tìm chiếu hết ở cả câu giành ưu thế. Nay nó chỉ xét câu chiếu hết; câu giành ưu thế có test riêng, chấm lại bằng Pikafish (`only_one_move_wins_what_a_puzzle_is_about`).
- `smoke.mjs` xóa ảnh và hồ sơ của `study.mjs` khi dọn thư mục; nay chừa lại, hai file chạy cạnh nhau được.

## Cách hiểu của Claude (đổi được)

- **Roadmap 47, cách hiểu của Claude** (đổi được; `docs/roadmap/47-ky-vien-va-pikafish.md`):
  - Pikafish nay có sẵn trong bản đóng gói (27/12/2026); mạng của nó cấm dùng thương mại, xem mục đầu danh sách này.
  - Không chép kho 120 000 ván, khóa học video của Kỳ Viện; bảng xếp hạng tàn cuộc chung hằng tháng thì cần server.
  - Giữ hòa được 30 nước là đạt.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 47 bằng tay**: một ván cờ tướng với Pikafish; xuất một video rồi mở bằng trình xem của máy; đọc lại tên 25 khai cuộc và 12 chủ đề tàn cuộc.
