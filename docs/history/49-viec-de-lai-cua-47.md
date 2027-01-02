# Roadmap 49 — nhật ký

Việc để lại của roadmap 47 và những gì app Kỳ Viện thật có: phòng học cờ vua, video có tiếng, 5 bài học cờ tướng, ôn theo lịch, "Vì sao sai", file XQF/CBR/CBL, thống kê kỳ phổ, tên thế chiếu hết, chấp nước, máy giúp, "Đường dài", cờ mù ba mức, nhạc nền

Đặc tả và việc để lại: [docs/roadmap/49-viec-de-lai-cua-47.md](../roadmap/49-viec-de-lai-cua-47.md).

## Nhật ký

- **Roadmap 49 — việc để lại của roadmap 47, và những gì app Kỳ Viện thật có** (26/12/2026, user yêu cầu "sao lại ko có quân cờ custom nào, tôi thấy có quân cờ tên là "vệ" là quân cờ custom mà ? đừng chỉ đọc guide/docs/quảng cáo, nếu bạn ko chắc bạn có thể tải trực tiếp game về để đọc. làm nốt các việc để lại của roadmap 47 đi", không cần chốt), giao thức v42, file lưu và PGN không đổi:
  - Quân "Vệ": đã đọc app Android 1.53 và bản web, không có quân nào tên đó, cũng không có quân nào ngoài bảy loại của cờ tướng. Đang hỏi user thấy nó ở đâu.
  - Bốn việc để lại: phòng học cho cờ vua (121 khai cuộc), video có tiếng, 5 bài học cờ tướng nữa, bên đi trước của cờ tướng gọi là "Đỏ" ở mọi màn.
  - Học: ôn sách theo lịch, "Vì sao sai", đọc file XQF, CBR, CBL, lọc và thống kê kỳ phổ, câu đố theo tên thế chiếu hết, sách từ một thế cờ, "Đường dài" ở tàn cuộc, danh hiệu theo điểm.
  - Chơi: chấp 1 tới 3 nước đi trước, máy gợi ý mọi nước hay đi thay, cờ mù ba mức, cỡ quân, độ đậm chữ, màu mũi tên, nhạc nền.
  - → `docs/roadmap/49-viec-de-lai-cua-47.md`, luật ở `docs/rules/study.md`, `docs/rules/club.md`, `docs/rules/prepare.md`

## Quyết định

- **Roadmap 49, cách làm** (26/12/2026): chỉ một việc cần giao thức mới ("Vì sao sai"), phần còn lại nằm ở giao diện và dữ liệu. Tên khai cuộc cờ vua chuyển từ code của app (`openings.ts`, đã xóa) sang `data/openings/standard.toml`. Nhạc và tiếng của video do máy tự tạo, không kèm file âm thanh nào. Tên thế chiếu hết tính từ thế cuối của lời giải và ghi sẵn vào file câu đố (`chess-cli retag`). Chấp nước là một thế cờ xếp sẵn, nên host không có luật mới. File XQF, CBR, CBL được đọc trong cửa sổ rồi đi cùng đường với PGN; test dựng file bằng code, không kèm file của ai.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 49 (26/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 867 giây: 1 210 test Rust, 114 test sinh type, không test nào bị bỏ qua, 514 test vitest |
| `npm run host:smoke` | qua (giao thức 42) |
| e2e | qua cả tám file (thêm `learn.mjs`), chạy hai file một lúc, sau lần sửa cuối. Đã xem các ảnh mới |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 108,2 MB, có dữ liệu khai cuộc và bài học mới, không có Pikafish (chưa mở thử bản đóng gói) |
| File XQF, CBR, CBL | 25 file mẫu của nhiều phần mềm (154 ván, không nằm trong repo): đọc được cả 25. App báo lý do ở năm chỗ do chính file: hai trang ghi chú có bàn trống, hai nước sai luật, một ván quá 20 000 nước |

## Cách hiểu của Claude (đổi được)

- **Roadmap 49, cách hiểu của Claude** (đổi được; `docs/roadmap/49-viec-de-lai-cua-47.md`):
  - Chấp nước: chỉ đi trên nửa bàn của mình, không ăn quân, không chiếu. Ván có máy giúp hay chấp nước không tính hạng.
  - Lịch ôn 1, 3, 7, 16, 35, 90 ngày; "Đường dài" bắt đầu với 10 sức, đạt +1, không đạt −4, xem gợi ý −1.
  - Bài tàn cuộc có gợi ý hay đi lại không đổi hạng nữa (trước đây có đổi).

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 49 bằng tay**: nghe hai bản nhạc nền và tiếng của một video xuất ra; nhập vài file XQF, CBL của chính mình; đọc lại tên 121 khai cuộc cờ vua và 14 thế chiếu hết.
