# 66. Kho ván cờ vua; tên tiếng Việt trong kho ván cờ tướng

**Trạng thái: XONG** 02/01/2027 (Claude Code). Nhật ký và bảng kiểm tra: [history/66-kho-van-co-vua-ten-tieng-viet.md](../history/66-kho-van-co-vua-ten-tieng-viet.md).

User yêu cầu 02/01/2027, trả lời ba câu hỏi để lại của [roadmap 61](61-kho-van.md): nội dung riêng của Kỳ Viện "để lại"; kho ván cờ vua "làm luôn, không lo về giấy phép vì game chỉ dùng offline"; tên tiếng Việt cho kỳ thủ và giải đấu "làm luôn".

Luật đã làm: [study.md](../rules/study.md), mục "Kho ván". Nguồn và giấy phép: [credits.md](../credits.md), mục "Kho ván".

## Thiết kế

### Kho ván cờ vua

- **Nguồn**: bộ ván của các giải được phát sóng trên lichess.org (`database.lichess.org`, mục Broadcasts), 84 file theo tháng từ 01/2020 tới 12/2026, 1 374 825 bản ghi. Lichess phát hành bộ này vào phạm vi công cộng (CC0), nên dùng được cả khi game không chỉ chạy offline.
- **Chọn ván**: cả hai kỳ thủ có Elo từ 2500 tới dưới 3000 (điểm từ 3000 là điểm của tài khoản chơi online, không phải Elo của FIDE), cờ vua chuẩn từ thế đầu, từ 20 nước. Bỏ: ván của engine (TCEC, CCC), ván bullet (mỗi bên 2 phút trở xuống), ván mà một bên chỉ có tên tài khoản, ván trùng.
- **Viết lại**: mỗi kỳ thủ một cách viết. Nguồn viết một người theo nhiều kiểu ("Carlsen, Magnus", "Magnus Carlsen", "GM Carlsen Magnus (NOR)"): các cách viết có cùng các từ, hay cùng số FIDE, là một người, và tên được chọn là kiểu "Họ, Tên" gặp nhiều nhất. Tên giải lấy `BroadcastName` (không có thì `Event`), bỏ phần "- Round 3". Ngày lấy từ `Date` hay `UTCDate`, thiếu thì lấy tháng của file. Bỏ ghi chú, giờ, biến phụ.
- **Hai nước Vua ở cuối**: bàn cờ điện tử của giải báo kết quả bằng cách đặt hai Vua vào giữa bàn, và vài bản ghi giữ chúng như nước đi (`Ke4`, `Kd5`). Ván chỉ sai ở tối đa hai nước như vậy ở cuối thì được giữ, không có hai nước đó.
- **Dữ liệu**: `data/games/standard/01.pgn` tới `10.pgn`, thẻ `Event`, `Date`, `Round`, `White`, `Black`, `WhiteElo`, `BlackElo`, `Result`, `PlyCount`; `LICENSE.txt` ghi nguồn và những gì đã sửa.
- **Script**: `scripts/games-library.mjs --variant standard --in <thư mục file .pgn.zst>`; phần đọc của từng loại cờ nằm ở `scripts/lib/games-chess.mjs` và `scripts/lib/games-xiangqi.mjs`. Node 24 tự giải nén `.zst`.
- **Host**: `LibraryHead` có thêm `white_elo`, `black_elo` (tùy chọn, chỉ có khi ván ghi). Field tùy chọn nên không tăng `PROTOCOL_VERSION`.
- **Giao diện**: tab "Kho ván" của cờ vua có dữ liệu; ô lọc "Elo tối thiểu" hiện khi kho có Elo (so với Elo thấp hơn của hai người); dòng ghi nguồn theo từng loại cờ (`strings.shelfSources`).

### Tên tiếng Việt trong kho ván cờ tướng

- **Bảng tên** `scripts/lib/xiangqi-names.json`: `players` (tên như nguồn viết → tên kho viết) và `events` (tên giải không kèm năm → tên tiếng Việt). `games-xiangqi.mjs` tra bảng khi làm kho; tên không có trong bảng giữ nguyên như nguồn.
- **Kỳ thủ**: tên Hán-Việt kèm tên nguồn trong ngoặc, "Hồ Vinh Hoa (Hu Ronghua)"; kỳ thủ Việt Nam viết có dấu, không ngoặc. Nguồn viết tên bằng pinyin, mà một cách đọc pinyin ứng với nhiều chữ Hán, nên không phiên thẳng được: phải biết tên viết bằng chữ Hán trước. Cách làm:
  1. Gom tên kỳ thủ viết bằng chữ Hán từ các danh sách công khai: bảng đẳng cấp phân của Hiệp hội Cờ tướng Trung Quốc các năm 2011–2023, tên file của các bộ kỳ phổ mở, Wikipedia tiếng Trung, và chính 1 467 tên chữ Hán có trong kho.
  2. Đổi từng tên chữ Hán ra pinyin (bảng Unihan) và ghép với tên Latin của kho khi hai bên **khớp hoàn toàn**; một tên Latin ứng với hai tên chữ Hán khác âm Hán-Việt thì bỏ, không đoán.
  3. Đổi chữ Hán ra âm Hán-Việt bằng bảng mở `hanviet-pinyin-wordlist` (MIT), sửa tay các họ và chữ có âm riêng khi làm tên (曾 Tăng, 武 Vũ, 任 Nhậm, 肖 Tiêu…).
  4. Một bảng viết tay cho các kỳ thủ quen thuộc và kỳ thủ Việt Nam (khoảng 100 người), thắng mọi bước trên.
- **Giải đấu**: bảng viết tay, 221 trong 324 tên giải (96% số ván). Giải có tên riêng bằng chữ Hán đã biết thì viết âm Hán-Việt ("Cúp Ngũ Dương", "Cúp Dương Quan Lân"); giải chỉ có tên pinyin mà không chắc chữ thì giữ phần tên riêng ("Cúp Jiapao").
- **Câu đố "Thực chiến"**: dòng `source` của 576 câu trong `data/puzzles/xiangqi-master.toml` viết lại theo tên mới. Không đào lại: id, thế cờ, lời giải, điểm giữ nguyên.
- Thứ tự ván trong kho không đổi (id `shelf:<số>` của một ván vẫn là ván đó).

## Kết quả

- Cờ vua: 46 959 ván của các năm 2019–2026, khoảng 35 MB.
- Cờ tướng: 41 648 ván như trước, cùng thứ tự. 70% số lượt tên kỳ thủ (1 852 trong 4 051 tên khác nhau) có tên tiếng Việt; 96% số ván có tên giải tiếng Việt. Phần còn lại phần lớn là kỳ thủ Hồng Kông, Đài Loan, Đông Nam Á và phương Tây, viết theo tiếng Quảng Đông hay tên riêng, không có trong các danh sách đã gom: giữ như nguồn.

## Ảnh hưởng tới code

- Mới: `data/games/standard/`, `scripts/lib/games-chess.mjs`, `scripts/lib/games-xiangqi.mjs`, `scripts/lib/xiangqi-names.json`.
- Sửa: `scripts/games-library.mjs` (`--variant`, `--elo`), `protocol.rs` và `library.rs` (`white_elo`, `black_elo`), `shelf.ts`, `gameStats.ts`, `GameFilters.tsx`, `StudyPage.tsx`, `studyStrings.ts`, `shared/lib/study.ts` (`StudyHead.elo`), `host-smoke.mjs`, `app/e2e/study.mjs`; dữ liệu `data/games/xiangqi/*.pgn`, `data/puzzles/xiangqi-master.toml` (chỉ `source`).
- Gói cài đặt nặng thêm khoảng 35 MB trước khi nén.

## Test bắt buộc

- `crates/host/tests/library.rs`: kho cờ vua có hơn 30 000 ván, mỗi ván có tên hai người và Elo từ 2500 tới dưới 3000 của cả hai; cứ 101 ván mở một ván, host đi hết được. Kho cờ tướng không có Elo và có tên "Hồ Vinh Hoa (Hu Ronghua)".
- `src/library.rs`: đầu ván đọc `WhiteElo`, `BlackElo`; ván không ghi thì không có.
- `shelf.test.ts`: lọc theo Elo tối thiểu; ván không có Elo bị loại khi ô đó có số.
- `host:smoke`: `Library` của cờ vua. e2e `study.mjs`: kho cờ tướng tìm theo tên giải tiếng Việt; kho cờ vua lọc theo kỳ thủ và Elo, mở một ván.

## Cách hiểu của Claude (đổi được)

1. Ngưỡng Elo 2500 (khoảng 47 nghìn ván, cỡ kho cờ tướng). Ngưỡng 2550 cho 33 nghìn ván; đổi bằng `--elo`.
2. Nguồn cờ vua là Lichess (CC0) thay vì một bộ ván không rõ giấy phép: user nói không lo giấy phép, nhưng có sẵn nguồn tự do nên không cần dùng tới lời đó.
3. Tên kỳ thủ cờ vua giữ như quốc tế viết ("Carlsen, Magnus"), không phiên âm.
4. Tên giải cờ tướng chỉ còn tiếng Việt (không kèm tên nguồn trong ngoặc): tên nguồn là bản dịch máy sang tiếng Anh, không giúp tra cứu.

## Để lại

- **Tên Hán-Việt cho 30% lượt tên còn lại**: chờ một danh sách tên chữ Hán của kỳ thủ Hồng Kông, Đài Loan, hải ngoại (các bảng đã gom không có họ). Thêm vào `scripts/lib/xiangqi-names.json` rồi chạy lại script là xong.
- **Nội dung riêng của Kỳ Viện**: user chốt 02/01/2027 là để lại.
- **Kho ván cờ vua trước 2019**: Lichess chỉ phát sóng từ 2020; ván cổ điển cần nguồn khác có giấy phép rõ.
