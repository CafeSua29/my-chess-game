# Roadmap 61 — nhật ký

Kho ván đi kèm game và câu đố "thực chiến".

Đặc tả: [docs/roadmap/61-kho-van.md](../roadmap/61-kho-van.md). Luật: [docs/rules/study.md](../rules/study.md), mục "Kho ván"; [docs/rules/club.md](../rules/club.md). Nguồn và giấy phép: [docs/credits.md](../credits.md).

## Nhật ký

- **Roadmap 61** (01/01/2027, user yêu cầu: "Kho ván, câu đố, ... của game đang quá ít, chép từ app kyvien.net cho tôi", rồi "tải app kyvien về, xem Kho ván, câu đố, ... rồi dựng lại đúng y như thế trong game của mình cho tôi nếu bạn không copy được"). Giao thức v49; file lưu và PGN `Edition` không đổi.
  - **Xem app Kỳ Viện**: tải được gói 1.53.1, nhưng không mở được. Máy giả lập có sẵn (LDPlayer) là Android 9, app cần Android 10 trên chip ARM; trên máy ảo của Android SDK app dừng ở hộp thoại kiểm tra của Google Play. Không vượt qua phần kiểm tra đó, không lấy dữ liệu của app ra. Máy ảo tạo thêm đã xóa. Cách tổ chức Kho ván và Kho Thế Cờ đọc ở trang công khai kyvien.net.
  - **Kho ván**: `data/games/xiangqi/01.pgn` tới `09.pgn`, 41 648 ván của các năm 1905 tới 2015 (24 425 ván của thập niên 2000, 7 489 của thập niên 1990), Đỏ thắng 15 957, Đen thắng 11 528, hòa 13 762, không ghi kết quả 401. Làm bằng `scripts/games-library.mjs` từ 43 878 trang của bộ `xqdb` (wukong-xiangqi, MIT): 1 610 trang không có ván, 525 ván dưới 20 nước hay trùng, 95 ván host không đi hết được.
  - **Host**: `library.rs`, request `Library`, `LibraryGame`, response `Library`, type `LibraryHead`.
  - **Giao diện**: tab "Kho ván" trong Phòng học; lọc theo giải đấu và bảng cặp đấu (có cả ở Kỳ phổ); nút "Lưu vào kỳ phổ" cho ván của kho.
  - **Câu đố "thực chiến"**: `chess-cli puzzles --games`, `data/puzzles/xiangqi-master.toml` (576 câu: 150 chiếu hết trong 1 nước, 150 trong 2, 150 trong 3, 126 trong 4), chủ đề `master`, `Puzzle.source`, `PuzzleView.source`. Tổng số câu đố từ 2073 lên 2649. Các file câu đố đã có không đổi.
  - → `docs/rules/study.md`, `docs/rules/club.md`, `docs/credits.md`, `docs/protocol-messages.md`, `docs/protocol-types.md`, `docs/protocol-types-variant.md`, `docs/protocol-history.md`, `docs/architecture.md`, `docs/core-map.md`, `docs/dev/testing.md`, `docs/dev/testing-host.md`, `docs/dev/testing-data.md`, `.claude/rules/app-study.md`, `.claude/rules/bots.md`, `README.md`

## Quyết định

- **Không lấy nội dung của Kỳ Viện; kho ván và câu đố lấy từ nguồn mở** (Claude chọn; user nói đã xin phép chủ app). Dữ liệu của app được mã hóa và phần lớn là nội dung trả phí; lời cho phép thì phiên làm việc không kiểm được, và vượt qua phần kiểm tra bản quyền của app là việc Claude không làm. Ván đấu thật là sự kiện công khai, có sẵn ở nguồn mở với giấy phép cho phát hành lại, nên dựng lại được tính năng mà không cần dữ liệu của họ. Chủ app xuất file cho user thì nhập vào Kỳ phổ được ngay.
- **Nguồn là `xqdb` của wukong-xiangqi (MIT)**: bộ mở lớn nhất tìm được có đủ tên kỳ thủ, giải, năm, kết quả. Giấy phép buộc giữ lời ghi bản quyền: `data/games/xiangqi/LICENSE.txt` và dòng nguồn dưới danh sách.
- **Kho là file PGN trong `data/`, host đọc khi được hỏi**: giao diện, bot và điện thoại không phải biết định dạng; `chess-data` không nạp nó lúc khởi động nên app không mở chậm đi. Host nhớ chỗ từng ván (byte) thay vì giữ cả kho trong bộ nhớ.
- **Đầu ván mang 20 nước đầu** để giao diện gọi tên khai cuộc bằng `namedOpening` có sẵn: khai cuộc có tên dài nhất là 15 nước.
- **Ván của kho không vào IndexedDB** cho tới khi người chơi lưu: 41 nghìn bản ghi làm trang mở chậm và là bản sao của thứ đã có trên đĩa.
- **Câu đố thực chiến là file riêng với id `xiangqi-game-…`**: các file cũ không đổi, nên câu đã giải của người chơi và các phiên agent khác đang đọc `data/puzzles` không bị ảnh hưởng.
- **Chọn câu rải đều theo hash của thế cờ**: lần đầu lấy theo thứ tự ván thì 117 trong 576 câu đến từ một giải năm 2011.

## Cách hiểu của Claude (đổi được)

1. "Dựng lại đúng y như thế" hiểu là dựng lại tính năng và cách tổ chức (kho ván có lọc, thống kê, cặp đấu; thế cờ từ ván thật), không phải chép từng ván, từng bài của họ.
2. Bỏ ván dưới 20 nước.
3. Tên kỳ thủ giữ như ở nguồn, chỉ thêm tên Hán-Việt cho khoảng 70 người và dấu cho kỳ thủ Việt Nam mà Claude chắc chắn.

## Chơi thử bằng tay và việc chỉ user làm được

- Mở Phòng học → Kho ván: tìm "ho vinh hoa", mở "Lọc và thống kê", bấm một cặp đấu, mở một ván, bấm "Đoán nước".
- Mở Câu đố → Cờ tướng → chủ đề "Thực chiến".
- Muốn có nội dung của Kỳ Viện: nhờ chủ app xuất file PGN, XQF, CBR hay CBL rồi nhập ở Kỳ phổ.
- Phát hành game thì giữ `data/games/xiangqi/LICENSE.txt` và dòng ghi nguồn dưới danh sách Kho ván.

## Kiểm tra khi xong

| Lệnh | Kết quả (01/01/2027, Windows 10) |
|---|---|
| `npm run check` | qua, 8 bước trong 978 giây (vitest 47 file, 591 test) |
| `npm run host:smoke` | qua, có bước `Library`, `LibraryGame` |
| `npm run e2e -- study club mobile` | qua cả ba; `study`: liệt kê 41 648 ván trong 2,4 giây (4,2 giây khi máy đang bận), lọc ra 1 415 ván của Hồ Vinh Hoa trong 0,16 giây, mở một ván và lưu vào kỳ phổ; câu đố "Thực chiến" hiện tên ván. Đã xem ảnh `07b-shelf.png`, `09b-master.png` |
| `cargo test -p chess-host --test library` | 2 test qua trên kho thật |
| `node scripts/games-library.mjs --in …` | 43 878 trang, 41 743 ván từ 20 nước và không trùng, 41 648 ván vào kho, 95 ván host không đi hết được |
| `chess-cli puzzles --variant xiangqi --games --count 600 --moves 4` | 150, 150, 150, 126 câu theo số nước, từ cả 41 648 ván (1 019 giây, 8 luồng) |

Test cũ phải đổi: hàm `catalog_with` của `crates/host/tests/corps.rs` chép `data/` sang thư mục tạm và coi mọi thứ dưới mỗi thư mục con là file; nay nó bỏ qua thư mục (kho ván nằm sâu hơn một cấp, và không phải thứ catalog đọc). Các khẳng định của test giữ nguyên.

Chưa kiểm được: app Kỳ Viện thật (không mở được); gói cài đặt chưa làm lại với kho ván (`npm run dist` không chạy ở lượt này); bản Android chưa thử với `data.zip` nặng thêm 32 MB.
