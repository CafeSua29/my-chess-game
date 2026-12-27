# Roadmap 49 — Việc để lại của roadmap 47, và những gì app Kỳ Viện thật có

User yêu cầu 26/12/2026: "sao lại ko có quân cờ custom nào, tôi thấy có quân cờ tên là "vệ" là quân cờ custom mà ? đừng chỉ đọc guide/docs/quảng cáo, nếu bạn ko chắc bạn có thể tải trực tiếp game về để đọc. làm nốt các việc để lại của roadmap 47 đi". Không cần chốt. Giao thức v42; file lưu và PGN không đổi.

## Quân "Vệ": đã đọc app thật, không tìm thấy

Roadmap 47 kết luận "Kỳ Viện không có quân custom" mà chỉ đọc trang web của họ. Lần này đã tải và đọc chính app:

- **App Android** `net.kyvien.cotuong` 1.53 (bản mới nhất, từ APKPure): đọc mọi chuỗi trong app, danh sách loại quân trong mã, và hình quân.
- **Bản web** `kyvien.net/play/`: đọc mã và xem đủ 123 bộ hình quân.

Cả hai chỉ có bảy loại quân của cờ tướng (Tướng, Sĩ, Tượng, Mã, Xe, Pháo, Tốt). Không có chuỗi nào tên "Vệ", không có luật cho quân thứ tám, không có chỗ khai báo quân. Bộ hình quân nào cũng vẽ quân Sĩ là 仕, 士. Tìm trên web cũng không thấy biến thể cờ tướng hay app nào có quân "Vệ" (衛).

Trong game của mình thì có hai quân tên gần giống: "Vệ binh lục giác" (`hex_guard`) và "Cận vệ lục giác" (`hex_squire`).

**CẦN USER CHO BIẾT**: thấy quân "Vệ" ở đâu (ảnh chụp, tên màn hình, hay tên game khác). Không tự đặt luật cho một quân chưa thấy.

## Việc để lại của roadmap 47: đã làm cả bốn

| Việc | Đã làm |
|---|---|
| Phòng học cho cờ vua | Chọn Cờ tướng hay Cờ vua ở đầu trang; 121 khai cuộc cờ vua (`data/openings/standard.toml`), tìm theo tên hoặc nước đi |
| Video không có tiếng | Tiếng của từng nước, nén AAC (máy không nén được thì Opus) |
| Thêm bài học cờ tướng | 7 bài (trước có 2): luật bắt, cách ghi nước, khai cuộc, Tốt, Sĩ Tượng, thế chiếu hết của Mã, thế chiếu hết |
| Gọi bên đi trước của cờ tướng là "Đỏ" | Ở mọi màn: chọn bên, trạng thái, danh sách nước, luật, phòng online, thống kê |

## Thêm từ app thật

| Có gì | Ở đâu |
|---|---|
| Ôn sách theo lịch: trả lời đúng thì lần sau xa hơn, sai thì quay lại ngay | "Ôn hôm nay" trong Sách của tôi ([study.md](../rules/study.md#ôn-theo-lịch)) |
| "Vì sao sai": máy cho xem đối phương đáp thế nào | Câu đố, luyện sách, ôn sách, tinh luyện |
| Đọc file `.xqf`, `.cbr`, `.cbl`, nhiều file một lần | Nhập ở Sách và Kỳ phổ |
| Lọc kỳ phổ theo kỳ thủ, bên cầm, đối thủ, kết quả, năm, khai cuộc; thống kê điểm | "Lọc và thống kê" ở Kỳ phổ |
| Câu đố theo thế chiếu hết (Mã Hậu Pháo, Trùng Pháo, Muộn Cung…) | 14 chủ đề ([club.md](../rules/club.md#thế-chiếu-hết-của-cờ-tướng)) |
| Mở sách từ một thế cờ bất kỳ | "Từ một thế cờ": xếp tay hoặc dán FEN |
| Chấp tiên | "Chấp N nước đi trước" ở cờ tướng và cờ vua ([prepare.md](../rules/prepare.md#chấp-nước)) |
| Gợi ý mọi nước, máy đi thay | "Máy giúp" dưới các nút của ván |
| Danh hiệu theo điểm; giải tàn cuộc liên tiếp có sức | Trang Câu đố và Luyện tập |
| Cờ mù ba mức, cỡ quân, độ đậm chữ, màu mũi tên, nhạc nền | Cài đặt |

## Không chép, và vì sao

- Kho ván, câu đố, khóa học video: dữ liệu và nội dung của họ. File dữ liệu của họ được mã hóa; không mở.
- Bảng xếp hạng chung, đồng bộ đám mây: cần server.
- Quảng cáo, năng lượng, VIP, gói quà: không phải tính năng cho người chơi.
- Chụp ảnh bàn cờ để nhận ra thế: cần một mô hình nhận dạng ảnh. Có dán FEN và xếp tay.
- Khai cuộc trực tuyến của chessdb.cn: cần Internet và gửi thế cờ ra ngoài.
- Chỉnh số luồng, bộ nhớ của máy: mức độ khó đã lo việc đó.

## Lỗi tìm ra trong lúc làm, đã sửa

- PGN cờ tướng ghi `[Red "…"]`: tên người cầm Đỏ không được đọc.
- Thế tàn cuộc thắng nhờ gợi ý vẫn được cộng điểm hạng; nay bài có gợi ý hay đi lại không đổi hạng.
- Kỳ phổ của ván thật bị cắt ở chỗ một thế lặp ba lần, vì host coi là hết ván. Nay ván đang xem đi tiếp tới cuối.
- Chuỗi giao diện trùng tên giữa hai từ điển thì cái sau đè cái trước mà không báo; nay có test (`strings.test.ts`).
