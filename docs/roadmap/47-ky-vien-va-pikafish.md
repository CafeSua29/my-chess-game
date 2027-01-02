# Roadmap 47 — Những gì Kỳ Viện có mà game chưa có, và bot Pikafish

User yêu cầu 25/12/2026: "thêm toàn bộ các quân cờ custom và tính năng/cơ chế mà game mình chưa có từ game này cho tôi (kyvien.net) (thêm bot pikafish là 1 option riêng, đừng bỏ bot stockfish cũ)". Không cần chốt. Giao thức v40, file lưu `version` 14 và PGN `Edition` 43 không đổi.

## Kỳ Viện có gì

[Kỳ Viện](https://kyvien.net) là app học cờ tướng, không phải game có biến thể. **Nó không có quân cờ custom nào** (kết luận này lúc đầu chỉ dựa trên trang web của họ; roadmap 49 đã đọc chính app và xác nhận: [49](49-viec-de-lai-cua-47.md)): mục "Tùy chỉnh quân cờ" của nó là đổi hình quân, mà game đã có từ roadmap 45 (năm bộ quân). Vì vậy roadmap này không thêm quân; số quân vẫn là 412.

| Kỳ Viện | Trong game này |
|---|---|
| Đấu Pikafish nhiều mức, chấp tiên, chấp quân | Bot `pikafish`, 5 mức và mức "Bất công"; chấp quân đã có ([pikafish.md](../rules/pikafish.md)) |
| Sách khai cuộc riêng: biến, ghi chú, 5 nước của máy, đồ thị | "Sách của tôi" ([study.md](../rules/study.md)) |
| Luyện khai cuộc, báo ngay khi rời sách | Nút "Luyện" ở sách và khai cuộc |
| Khai cuộc có tên, tập với máy | 25 khai cuộc, chơi tiếp với bot từ đó, cầm Đỏ hay Đen |
| Khai Cuộc Tinh Luyện | Thẻ "Tinh luyện", chấm 0 tới 100 |
| Tàn cuộc theo chủ đề, đòi thắng hay hòa, hạng | 108 thế, 12 chủ đề, hạng tàn cuộc, số bài đạt trong tháng ([club.md](../rules/club.md#luyện-tập)) |
| Trung cuộc theo chủ đề | 118 câu "giành ưu thế" ([club.md](../rules/club.md)) |
| Kỳ phổ, đoán nước | Kho kỳ phổ, nhập PGN và JSON, đoán nước |
| Xuất video MP4, PGN, JSON, FEN | Có đủ |
| Ghi nước P2-5 | Mặc định ở cờ tướng, tắt được |
| Lật bàn dọc, đảo trái phải | Xoay bàn đã có; thêm "Đảo bàn trái phải" |

## Không chép, và vì sao

- **Kho 120 000 ván, khóa học video**: là dữ liệu và nội dung của họ. Game cho người chơi nhập file PGN của mình, kể cả file nhiều ván và file chữ Hán.
- **Bảng xếp hạng tàn cuộc chung hằng tháng**: cần server. Có hạng và số bài đạt trong tháng ở máy người chơi.
- Khai cuộc, tàn cuộc, câu đố ở đây **tự làm**: khai cuộc viết tay theo tên gọi phổ biến, tàn cuộc và câu đố do `chess-cli finds` sinh ra với Pikafish. Không lấy gì từ Kỳ Viện.

## Quyết định

- **Pikafish không nằm trong bản đóng gói.** Mạng của nó cấm dùng thương mại, còn bản đóng gói có thể tới tay bất kỳ ai. Người chơi đọc hai giấy phép rồi tự bấm tải (54 MB); app kiểm SHA-256. Quyết định cũ ngày 22/12/2026 ("Pikafish không được kèm") vẫn đúng ở phần không kèm, nay thêm đường tự cài.
- **Có Pikafish thì nó chấm cờ tướng** thay Fairy-Stockfish (phân tích, phòng học) và là đối thủ của các thế tàn cuộc, vì nó mạnh hơn rõ ([số đo](../rules/bots-measured.md#pikafish-đấu-các-bot-khác-roadmap-47)). Bot `fsf` vẫn chọn được như cũ. Chưa cài thì mọi trang vẫn chạy, do `fsf` hoặc `alphabeta` chấm.
- **Phòng học chỉ dành cho cờ tướng.** Giao thức nhận mọi biến thể hai người không che gì, nên mở rộng sang cờ vua là việc của giao diện và dữ liệu khai cuộc.
- **Giữ hòa 30 nước là đạt**: luật hòa thật (60 nước không ăn) quá dài cho một bài tập.

## Lỗi tìm ra trong lúc làm, đã sửa

- Pikafish từ chối mọi ván mở từ một thế cờ, vì biến thể của ván đó chỉ có các loại quân đang đứng trên bàn.
- Pikafish tự thoát khi nhận một thế không ván nào dẫn tới; nay bị từ chối trước khi gửi.
- Cách ghi `P2-5` hiện cả ở cờ tướng úp và làm mất chữ nói quân nào vừa lật; nay cờ úp luôn dùng ký hiệu thường.
- Trang Câu đố gọi bên quân đỏ của cờ tướng là "Trắng"; nay là "Đỏ". Các màn khác của ván cờ tướng vẫn gọi "Trắng" như trước.

## Để lại

Cả bốn việc đã làm ở [roadmap 49](49-viec-de-lai-cua-47.md).

- Phòng học cho cờ vua: cần file khai cuộc ở `data/openings` và chỗ chọn loại cờ ở `StudyPage`.
- Video không có tiếng.
- Thêm bài học cờ tướng cho người mới (hiện có 2).
- Gọi bên đi trước của cờ tướng là "Đỏ" ở mọi màn của ván, không chỉ ở phòng học và câu đố.
