# Roadmap 66 — nhật ký

Kho ván cờ vua đi kèm game; tên tiếng Việt cho kỳ thủ và giải đấu của kho ván cờ tướng.

Đặc tả: [docs/roadmap/66-kho-van-co-vua-ten-tieng-viet.md](../roadmap/66-kho-van-co-vua-ten-tieng-viet.md). Luật: [docs/rules/study.md](../rules/study.md), mục "Kho ván". Nguồn và giấy phép: [docs/credits.md](../credits.md).

## Nhật ký

- **Roadmap 66** (02/01/2027, user trả lời ba câu hỏi để lại của roadmap 61: "1 để lại; 2 làm luôn, không lo về giấy phép vì game chỉ dùng offline; 3 làm luôn"). Giao thức không tăng phiên bản (hai field tùy chọn); file lưu và PGN `Edition` không đổi.
  - **Kho ván cờ vua**: `data/games/standard/01.pgn` tới `10.pgn`, 46 959 ván của các năm 2019–2026 (2021–2025 mỗi năm 7 400 tới 8 000 ván), Trắng thắng 14 399, Đen thắng 9 936, hòa 22 259, không ghi kết quả 365; 1 092 kỳ thủ, 1 534 giải; Elo của hai bên từ 2500 tới 2996. Làm từ 84 file tháng của bộ ván phát sóng của Lichess (CC0), 1 374 825 bản ghi: 47 220 ván qua được bộ lọc, 261 ván host không đi hết được. Kỳ thủ có nhiều ván nhất: Caruana 1 291, Carlsen 1 099, Aronian 1 050.
  - **Script**: `games-library.mjs` nhận `--variant`, `--elo`; phần đọc nguồn tách ra `lib/games-xiangqi.mjs`, `lib/games-chess.mjs`. Ván sai ở tối đa hai nước Vua vào giữa bàn ở cuối bản ghi được giữ mà không có hai nước đó (cứu 301 ván).
  - **Host, giao diện**: `LibraryHead.white_elo`, `black_elo`; `StudyHead.elo`; ô "Elo tối thiểu"; dòng ghi nguồn theo từng loại cờ.
  - **Tên tiếng Việt**: `scripts/lib/xiangqi-names.json` có 1 895 tên kỳ thủ và 221 tên giải. Làm lại kho cờ tướng: vẫn 41 648 ván, cùng thứ tự (so từng ván với bản cũ); 57 761 trong 82 524 lượt tên (70%) có tên tiếng Việt, 1 852 trong 4 051 tên khác nhau; 40 069 ván (96%) có tên giải tiếng Việt; không còn tên giải nào viết bằng chữ Hán, còn 325 lượt tên kỳ thủ bằng chữ Hán (chữ không có trong bảng âm).
  - **Câu đố "Thực chiến"**: 570 trong 576 dòng `source` đổi sang tên mới bằng cách tra ván theo dòng cũ; không đào lại nên id, thế cờ, lời giải, điểm giữ nguyên.
  - → `docs/rules/study.md`, `docs/credits.md`, `docs/architecture.md`, `docs/protocol-messages.md`, `docs/protocol-types-variant.md`, `docs/dev/testing.md`, `docs/dev/testing-host.md`, `docs/dev/testing-ui.md`, `.claude/rules/app-study.md`, `README.md`

## Quyết định

- **Nguồn cờ vua là bộ ván phát sóng của Lichess (CC0)** (Claude chọn). User nói không cần lo giấy phép vì game chỉ chạy offline; bộ này tự do hoàn toàn nên game phát hành kiểu gì cũng dùng được, và là bộ mở duy nhất tìm được có Elo, tên giải, ngày của các ván đỉnh cao gần đây.
- **Ngưỡng Elo 2500 cho cả hai kỳ thủ**: 47 nghìn ván, 35 MB, ngang kho cờ tướng. Ngưỡng 2550 cho 33 nghìn ván.
- **Điểm từ 3000 bị coi là không phải Elo**: chưa kỳ thủ nào có Elo FIDE tới 3000; 418 ván mang số như vậy là ván trên chess.com (điểm của tài khoản) hay bản ghi sai. Bỏ ván thay vì giữ với số sai, vì ô lọc Elo dựa vào số đó.
- **Gộp các cách viết tên bằng từ của tên và số FIDE**: "Carlsen, Magnus", "Magnus Carlsen", "Carlsen Magnus (NOR)" có cùng tập từ; tài khoản online mang số FIDE của chủ nó thì thành tên thật, không có số thì ván bị bỏ. Tên chỉ một từ là tên tài khoản.
- **Tên Hán-Việt phải đi qua chữ Hán, và chỉ ghép khi pinyin khớp hoàn toàn**: một tên pinyin ứng với nhiều chữ, đoán chữ thì ra tên sai mà trông như đúng. Tên Latin ứng với hai người khác âm Hán-Việt thì để nguyên. Nguồn ít tin (tên chỉ thấy trong chính kho, chuỗi chữ trong văn bản) không được đặt tên cho ai.
- **Họ và chữ có âm riêng khi làm tên sửa tay**: 曾 Tăng, 武 Vũ, 任 Nhậm, 戴 Đái, 单 Đơn, 于 Vu, 仇 Cừu, 褚 Chử, 冷 Lãnh, 樊 Phàn, 卢 Lư, 华 Hoa, 解 Giải, 查 Tra, 区 Âu, 朴 Phác, 宁 Ninh, 肖 Tiêu, 廖 Liêu; 兴 hưng, 长 trường, 少 thiếu, 柏 bách, 征 chinh, 为 vi. Dấu thanh viết kiểu cũ ("Thụy", "Hòa") cho khớp chữ của giao diện.
- **Ván vẫn xếp theo tên giải của nguồn**: nhờ vậy thêm tên vào bảng không đổi thứ tự ván, và id `shelf:<số>` cùng `source` của câu đố không lệch.
- **Không tăng `PROTOCOL_VERSION`**: hai field mới là tùy chọn, giao diện cũ bỏ qua được; roadmap 65 đang tăng số đó cho việc của nó.

## Cách hiểu của Claude (đổi được)

1. "Làm luôn" kho cờ vua hiểu là kho cỡ kho cờ tướng, ván của kỳ thủ hàng đầu, không phải mọi ván tìm được.
2. Tên kỳ thủ cờ vua giữ kiểu quốc tế, không phiên âm.
3. Tên giải cờ tướng chỉ viết tiếng Việt, không kèm tên nguồn.
4. Kỳ thủ chưa tra được chữ Hán giữ tên như nguồn, không phiên âm theo phỏng đoán.

## Chơi thử bằng tay và việc chỉ user làm được

- Phòng học → Cờ vua → Kho ván: gõ "carlsen", mở "Lọc và thống kê", điền Elo tối thiểu 2750, mở một ván.
- Phòng học → Cờ tướng → Kho ván: gõ "hồ vinh hoa" hay "ho vinh hoa", lọc giải "đồng đội toàn quốc".
- Thấy tên Hán-Việt nào sai thì báo (hay sửa thẳng `scripts/lib/xiangqi-names.json` rồi chạy lại `node scripts/games-library.mjs --in <thư mục trang ván>`).

## Kiểm tra khi xong

| Lệnh | Kết quả (02/01/2027, Windows 10) |
|---|---|
| `npm run check` | qua, 8 bước trong 1 011 giây (vitest 54 file, 632 test); cây mã lúc đó có cả thay đổi đang làm của roadmap 65 |
| `npm run host:smoke` | qua, có bước `Library` của cờ vua (mọi ván có Elo từ 2500 của cả hai bên) |
| `npm run e2e -- study mobile` | qua cả hai; `study`: liệt kê 41 648 ván cờ tướng trong 2,9 giây, 1 443 ván của Hồ Vinh Hoa, lọc giải "dong doi toan quoc"; liệt kê 46 959 ván cờ vua, 1 099 ván của Carlsen, 221 ván khi Elo tối thiểu 2780, mở một ván; câu đố "Thực chiến" hiện tên giải tiếng Việt. Đã xem ảnh `07b-shelf.png`, `07c-shelf-chess.png` |
| `cargo test -p chess-host --test library` | 3 test qua trên hai kho thật |
| `node scripts/games-library.mjs --in … --variant standard` | 84 file, 1 374 825 bản ghi, 47 220 ván qua bộ lọc, 46 959 ván vào kho, 261 ván host không đi hết được |
| `node scripts/games-library.mjs --in …` (cờ tướng) | 41 648 ván, 95 ván host không đi hết được, như roadmap 61; so nước đi từng ván với kho cũ: giống hệt, cùng thứ tự |

Test cũ phải đổi: `the_shipped_games_are_listed_and_can_be_played_through` của `crates/host/tests/library.rs` tách phần kiểm chung thành một hàm dùng cho cả hai kho; khẳng định về kho cờ tướng giữ nguyên (từ 20 nước), thêm hai khẳng định (không có Elo, có tên Hán-Việt). Bước Kho ván của `app/e2e/study.mjs` lọc giải bằng "dong doi toan quoc" thay cho "china team", vì tên giải nay viết tiếng Việt.

Chưa kiểm được: gói cài đặt chưa làm lại với hai kho (`npm run dist` không chạy ở lượt này; gói nặng thêm khoảng 35 MB trước khi nén so với bản có kho cờ tướng); bản Android chưa thử với `data.zip` mới; `npm run e2e` đầy đủ không chạy, chỉ `study` và `mobile`. Tên Hán-Việt chưa có người biết tiếng Trung rà lại: các tên trong bảng viết tay và 250 tên nhiều ván nhất Claude đã đọc qua, phần còn lại dựa vào việc pinyin khớp hoàn toàn.
