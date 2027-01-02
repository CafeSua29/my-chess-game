# 61. Kho ván đi kèm game

**Trạng thái: XONG** 01/01/2027 (Claude Code). Nhật ký và bảng kiểm tra: [history/61-kho-van.md](../history/61-kho-van.md). User yêu cầu 01/01/2027: "Kho ván, câu đố, ... của game đang quá ít, chép từ app kyvien.net cho tôi", rồi "tải app kyvien về, xem Kho ván, câu đố, ... rồi dựng lại đúng y như thế trong game của mình cho tôi nếu bạn không copy được".

Luật đã làm: [study.md](../rules/study.md), mục "Kho ván"; câu đố "thực chiến": [club.md](../rules/club.md). Nguồn và giấy phép: [credits.md](../credits.md), mục "Kho ván".

## Đã xem được gì của Kỳ Viện

- App `net.kyvien.cotuong` 1.53.1 không mở được trên máy này: nó cần Android 10 trở lên trên chip ARM (máy giả lập có sẵn là Android 9), và khi chạy ngoài bản cài từ Google Play thì dừng ở hộp thoại kiểm tra của Google Play. Claude không vượt qua phần kiểm tra đó.
- Nội dung của app tải từ máy chủ của họ và được mã hóa ([roadmap 49](49-viec-de-lai-cua-47.md)). Claude không lấy nội dung đó ra: ván bình chú, khóa học, thế cờ họ soạn là của họ, và phiên làm việc không kiểm được lời cho phép. Chủ app xuất file (PGN, XQF, CBR, CBL) thì nhập được ngay bằng nút "Nhập" của Kỳ phổ.
- Phần **cách tổ chức** thì đọc được ở trang công khai kyvien.net: Kho ván hơn 120 000 kỳ phổ, lọc theo kỳ thủ, đối thủ, giải đấu, thế trận, Elo tối thiểu, kết quả, có bảng thắng hòa thua, "Cặp đấu kinh điển", đoán nước, thẩm cờ, lưu vào sách, xuất MP4. Roadmap này dựng lại phần đó, bằng dữ liệu mở.

## Thiết kế

- **Dữ liệu**: `data/games/<biến thể>/NN.pgn`, mỗi file 5 000 ván, ván mới nhất trước. Cờ tướng có 9 file. Nguồn: bộ `xqdb` của dự án mở wukong-xiangqi (Maksym Korzh, giấy phép MIT), là các trang của kho ván Liên đoàn Cờ tướng Thế giới (wxf.ca). Ván đấu thật là sự kiện đã diễn ra, ai cũng ghi lại được; giấy phép MIT cho chép và phát hành lại kèm lời ghi bản quyền (`data/games/xiangqi/LICENSE.txt`).
- **`scripts/games-library.mjs`** làm kho từ thư mục trang gốc: đọc dạng DhtmlXQ, viết tên một kiểu ("HU RongHua" thành "Hu Ronghua"), thêm tên Hán-Việt cho các kỳ thủ Trung Quốc quen thuộc ("Hồ Vinh Hoa (Hu Ronghua)") và dấu cho tên kỳ thủ Việt Nam, bỏ ván dưới 20 nước và ván trùng, rồi nhờ `chess-host` (`ReadRecords`) đi lại từng ván: ván host không đi hết được thì bỏ, nước đi ghi theo cách Việt Nam (`P2-5`).
- **Host** (`crates/host/src/library.rs`): `Library { variant }` trả đầu ván của cả kho (hai người, giải, ngày, kết quả, số nước, 20 nước đầu để gọi tên khai cuộc); `LibraryGame { variant, index }` trả một ván như `ReadRecords` trả. Host chỉ đọc file khi được hỏi lần đầu, nhớ chỗ của từng ván trong file và mỗi lần mở chỉ đọc đúng ván đó. Biến thể chưa có thư mục thì danh sách rỗng. Giao thức v49.
- **Giao diện**: tab "Kho ván" trong Phòng học, cạnh "Kỳ phổ". Dùng lại danh sách, ô tìm và bộ lọc của Kỳ phổ; thêm lọc theo **giải đấu** và bảng **cặp đấu gặp nhau nhiều nhất** (bấm vào thì lọc đúng hai người đó), cả hai có luôn ở Kỳ phổ. Mở một ván thì xem, cho máy phân tích, đoán nước, chơi tiếp với bot, quay video như ván của mình; "Lưu vào kỳ phổ" chép nó sang kho riêng để ghi chú. Ván của kho không xóa, không sửa được.
- **Câu đố "thực chiến"** (phần Kỳ Viện gọi là thế cờ từ ván thực chiến): `chess-cli puzzles --variant xiangqi --games` xem 12 nước cuối của từng ván trong kho và giữ thế có đúng một cách chiếu hết nhanh nhất trong 1 tới 4 nước; 576 câu vào `data/puzzles/xiangqi-master.toml`. Mỗi câu có chủ đề `master` (lọc được ở trang Câu đố, cạnh 14 tên thế chiếu hết đã có) và `source`, tên hai kỳ thủ và giải, hiện dưới đề bài (`PuzzleView.source`, field tùy chọn). Các file câu đố đã có không đổi, id cũ giữ nguyên.
- Không rò rỉ: kho ván là file công khai, không đụng tới ván đang chơi; `LibraryGame` đi qua `records::read`, vốn từ chối biến thể có gì bị che.

## Khác Kỳ Viện

- 41 648 ván thay vì 120 nghìn, của các năm 1905 tới 2015 (phần lớn từ 1980); không có ván bình chú.
- Không lọc theo Elo: nguồn không ghi Elo.
- Tên giải và phần lớn tên kỳ thủ viết bằng chữ Latin như ở nguồn (pinyin), khoảng 7% tên và 4% tên giải viết bằng chữ Hán; khoảng 70 kỳ thủ có thêm tên Hán-Việt.
- Thế cờ: Kỳ Viện lọc theo 31 thế sát, quân tấn công, Elo, số nước tới 20. Ở đây là 14 thế chiếu hết có tên, chiếu hết trong 1 tới 4 nước, và không có Elo của ván.
- Chưa có kho ván cờ vua: tab "Kho ván" của cờ vua báo chưa có.

## Ảnh hưởng tới code

- Mới: `data/games/xiangqi/`, `data/puzzles/xiangqi-master.toml`, `scripts/games-library.mjs`, `crates/host/src/library.rs`, `crates/host/tests/library.rs`, `features/study/shelf.ts`.
- Sửa: `protocol.rs` (`Library`, `LibraryGame`, `LibraryHead`, v49), `lib.rs` của host, `records.rs` (`games` thành `pub`), `StudyPage.tsx`, `GameFilters.tsx`, `gameStats.ts`, `studyStrings.ts`, `host-smoke.mjs`, `app/e2e/study.mjs`; cho câu đố: `crates/data/src/puzzles.rs` (`source`, chủ đề `master`), `crates/cli/src/puzzles.rs` (`mine`), `crates/host/src/puzzles.rs`, `PuzzlePage.tsx`.
- Gói cài đặt nặng thêm khoảng 32 MB trước khi nén (`data/` được chép nguyên vào gói).

## Test bắt buộc

- `crates/host/tests/library.rs`: kho cờ tướng có hơn 30 000 ván, mỗi ván đủ tên giải, kết quả, từ 20 nước; cứ 101 ván mở một ván: host đi hết được, số nước và 20 nước đầu khớp đầu ván. Biến thể không có kho thì rỗng; biến thể có sương, id lạ, số ván ngoài kho thì là lỗi.
- `shelf.test.ts`, `gameStats.test.ts`: đầu ván của kho tìm và lọc được như ván của mình; lọc theo giải; bảng cặp đấu.
- `host:smoke`: `Library`, `LibraryGame`.
- e2e `study.mjs`: mở tab, lọc theo kỳ thủ, giải và kết quả, mở một ván, lưu vào kỳ phổ; đo thời gian liệt kê và lọc; chọn chủ đề "Thực chiến" ở trang Câu đố và thấy tên ván.
- Câu đố: `a_puzzle_of_a_shipped_game_names_that_game` (dữ liệu), `a_puzzle_of_a_shipped_game_tells_the_game` (host); `every_puzzle_is_solved_by_its_line` chơi lại cả 576 câu mới.

## Cách hiểu của Claude (đổi được)

1. "Dựng lại y như thế" hiểu là dựng lại **tính năng và cách tổ chức** của Kho ván, lấp bằng dữ liệu mở; không chép nội dung riêng của Kỳ Viện.
2. Ván dưới 20 nước bị bỏ: phần lớn là ván ghi dở hay ván hòa xã giao.
3. Kho nằm trong `data/` (đi theo mọi gói, kể cả điện thoại) thay vì tải về sau: game chơi offline.
4. Câu đố "thực chiến" lấy rải đều khắp kho thay vì chỉ từ ván của kỳ thủ nổi tiếng: nguồn không có Elo để chọn.

## Để lại

- **Nội dung riêng của Kỳ Viện** (ván bình chú, khóa học, thế cờ họ soạn): chờ chủ app xuất file cho user; nhập bằng nút "Nhập" của Kỳ phổ, không cần code mới.
- **Kho ván cờ vua**: chưa có. Lichess phát hành ván của các giải được phát sóng; phải đọc lại giấy phép của bộ đó trước khi đưa vào gói. Chờ user nói có muốn gói nặng thêm không.
- **Tên Hán-Việt** cho mọi kỳ thủ và tên tiếng Việt cho giải đấu: cần một bảng phiên âm viết tay hay một nguồn mở có sẵn.
