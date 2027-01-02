# Phòng học

Roadmap 47 (cờ tướng) và 49 (cờ vua, ôn theo lịch, lọc kỳ phổ, file của phần mềm khác). Trang "Phòng học" (`StudyPage.tsx`) chọn **Cờ tướng** hay **Cờ vua** ở đầu trang (setting `studyVariant`) và có năm thẻ cho mỗi loại. Mọi thứ chạy ở máy người chơi; không có gì gửi đi đâu.

| Thẻ | Có gì |
|---|---|
| Khai cuộc | 25 khai cuộc cờ tướng (xem ở cả hai cánh), 121 khai cuộc cờ vua; tìm theo tên hay nước đi; luyện, hoặc chơi tiếp với bot từ đó |
| Sách của tôi | Sách khai cuộc tự viết: cây biến, ghi chú, dấu nước, máy gợi ý 5 nước, đồ thị điểm; ôn theo lịch; mở từ một thế cờ bất kỳ; nhập và xuất PGN, JSON |
| Tinh luyện | Máy bày một thế khai cuộc, người chơi tìm nước tốt nhất, được chấm 0 tới 100 |
| Kỳ phổ | Kho ván của người chơi: nhập file nhiều ván, tìm, lọc, thống kê, xem, đoán nước, xuất video |
| Kho ván | Ván đấu thật đi kèm game (cờ tướng: 41 nghìn ván, cờ vua: 47 nghìn ván): tìm, lọc theo kỳ thủ, giải đấu, năm, Elo (cờ vua), khai cuộc, kết quả, cặp đấu; xem, đoán nước, lưu vào kỳ phổ |

## Host: thế cờ không thuộc ván nào

`crates/host/src/study.rs`. Mỗi request mang đủ thế cờ (`StudyAt`: biến thể, FEN nếu có, các nước), host không giữ gì, nên không đụng vào ván đang chơi.

- Chỉ nhận biến thể hai người, không có gì bị che (`has_secrets`), không rải bản đồ. Biến thể khác → `Error`.
- `StudyLines` trả tối đa 5 nước tốt nhất kèm biến tiếp theo (8 nước). `StudyTry` so một nước với nước tốt nhất; nước không phải tốt nhất thì kèm cách đáp trả (`TriedMove.reply`, v42).
- **Điểm của một nước** (0 tới 100): 100 cho đúng nước tốt nhất, còn lại tính theo phần trăm cơ hội thắng bị mất (cùng đường cong như phần xem lại ván). Từ 80 là tốt, 60 thiếu chính xác, 35 sai lầm, dưới nữa là sai lầm nặng.
- Khách của phòng online bị từ chối: đây là việc của máy mỗi người.

## Khai cuộc: `data/openings/<biến thể>.toml`

```toml
variant = "xiangqi"

[[openings]]
id = "central-cannon"
name = "Đương Đầu Pháo"
name_en = "Central Cannon"
about = "…"                 # nó nhắm tới gì, một câu
about_en = "…"
moves = "h3e3"              # dòng ngắn nhất cho thấy khai cuộc đó
```

Viết tay. Host tự làm bản của cánh kia (`mirrored`). Test chơi thử từng dòng, kiểm nó được nhận ra đúng tên của mình, và không dòng nào thua ngay theo Pikafish.

Tên khai cuộc cũng hiện khi đang chơi và khi xem lại ván (`namedOpening` trong `study.ts`). So theo **nước của từng bên**, không theo thứ tự chung, nên đi đảo nước vẫn nhận ra.

Cờ vua chỉ có một dòng (`mirrored` rỗng): hai cánh của nó khác nhau. Test cờ vua kiểm mỗi khai cuộc được nhận ra bằng đúng tên của mình.

Ván cờ vua mở từ menu có id `classic-square-8`, ván cờ tướng mở từ một thế cờ là `classic-xiangqi`: hỏi `studiedAs(id)`, đừng so chuỗi.

## Ôn theo lịch

Roadmap 49. Mỗi nước đi của bên mình trong sách là một câu hỏi. Luyện hay ôn đều ghi kết quả vào nước đó (`StudyNode.learn = { step, due }`, nằm trong file JSON của sách).

- Đúng thì lần sau xa hơn: 1, 3, 7, 16, 35, 90 ngày. Sai thì hỏi lại ngay trong ngày và lịch về đầu. Đúng ba lần trở lên là "đã thuộc".
- Trả lời đúng trước hạn không kéo dài lịch: ôn mười lần trong một ngày không phải là nhớ được mười ngày.
- "Ôn hôm nay" gom mọi câu tới hạn của mọi sách; từng sách cũng có nút riêng. Câu sai quay lại ở cuối lượt.
- Ngày tính theo đồng hồ của máy (`dayNumber`).

**Vì sao sai** (`WhyWrong.tsx`): nút hiện sau một nước sai, gửi `StudyTry` hoặc `PuzzleTry` rồi viết một câu: đối phương đáp gì, thế cờ còn bao nhiêu điểm, mất quân hay bị chiếu hết.

## Sách từ một thế cờ

`StudyPosition.tsx`: xếp tay bằng `PositionEditor` hoặc dán FEN; host kiểm bằng `Study`. Vua và Xe đứng đúng ô ban đầu thì còn nhập thành được (`fenOfPosition`). Sách đó mở như mọi sách: máy gợi ý, viết biến, chơi tiếp với bot.

## Ghi nước kiểu Việt Nam

`crates/host/src/wxf.rs`. `MoveRecord.traditional`, `WrittenMove.traditional` là nước viết như kỳ thủ Việt Nam viết: `P2-5`, `M8.7`, `X1/2`, `Tg5.1`; hai quân cùng cột thì ghi `t` (trước), `s` (sau), `g` (giữa) thay cho số cột: `Xt.1`. Cột đếm từ bên phải của người đi. Chỉ có ở cờ tướng không che gì: cờ úp thì không, vì cách ghi này không nói được quân vừa lật ra là gì. Nước không gọi tên được rõ ràng thì để trống và giao diện dùng ký hiệu thường.

`VariantInfo.counted_files` (host đặt ở `notation::info`) báo ván mà mọi nước đều viết được như vậy: bàn 9×10, quân nào cũng có chữ WXF (cờ tướng, janggi), không che gì. Ở ván đó, khi cách ghi này đang bật, hai mép bàn ghi số cột thay cho a–i và số hàng: mép dưới là số của bên ngồi dưới, mép trên của bên kia, mỗi bên đếm từ tay phải mình (`edgeLabels`; bàn soi gương hay xoay thì số đi theo cột). Ván cờ tướng có sương, cờ úp, hay có quân lạ giữ a–i vì danh sách nước của chúng viết theo ô.

Đọc vào thì nhận cả bốn kiểu: tên ô (`h3e3`), WXF (`C2.5`), Việt Nam (`P2-5`), chữ Hán (`炮二平五`, giản thể hay phồn thể). Tắt cách ghi này ở Cài đặt (`traditional`).

## Kỳ phổ

`ReadRecords` (`crates/host/src/records.rs`) đọc PGN nhiều ván với biến phụ, ghi chú, dấu nước và `$n`. Ván sai ở một nước thì được giữ tới nước trước đó, kèm lý do. Biến phụ sai thì bỏ biến đó, cũng kèm lý do; giao diện nói số ván có vấn đề và lý do đầu tiên. File UTF-8 hay GB 18030 đều đọc được.

Lưu trong IndexedDB của cửa sổ (`store.ts`, kho `fog-chess`): đầu ván và nội dung để riêng, nên tìm trong kho lớn không phải đọc mọi ván. File nhập tối đa 40 MB, gửi cho host từng đợt 100 ván. Một ván giữ tối đa 20 000 nước kể cả biến phụ. Thế lặp ba lần, 50 nước không ăn quân, chiếu mãi hay đuổi mãi **không** kết thúc ván đang xem hay một dòng trong sách (`study::step_on`): ván thật vẫn đi tiếp qua đó. Chiếu hết thì vẫn là hết.

- **File của phần mềm cờ tướng khác** (roadmap 49, `boardFiles.ts`): XQStudio `.xqf` (cả bản có mã hóa của họ), CCBridge `.cbr` và kho `.cbl`. Đọc thành PGN ngay trong cửa sổ rồi đi cùng đường với PGN: tên, ngày, kết quả, ghi chú, biến phụ, thế bắt đầu. File hỏng thì nói tên file, các file khác vẫn được nhập.
- **Lọc và thống kê** (`GameFilters.tsx`, `gameStats.ts`): theo kỳ thủ, bên cầm, đối thủ, kết quả, năm, khai cuộc; bảng thắng, hòa, thua của người đó khi cầm mỗi bên và ở từng khai cuộc. Đầu ván giữ sẵn tên hai người và id khai cuộc (`StudyHead`), nên lọc không phải mở ván. Ván nhập từ bản cũ được bổ sung khi mở trang.
- Người cầm Đỏ có thể nằm ở thẻ `[White]` hoặc `[Red]` (`tagOf`).

- **Đoán nước** (`StudyGuess.tsx`): cầm một bên của ván, đoán từng nước. Đúng nước của ván được 100, khác thì máy chấm.
- **Video** (`VideoButton.tsx`, `mp4.ts`): main chụp đúng khung bàn cho từng nước, cửa sổ nén bằng WebCodecs (H.264, không có thì VP9) rồi ghi thành MP4. Mỗi nước một giây, thế cuối ba giây. **Tiếng** (roadmap 49, `filmSound.ts`): tiếng của từng nước, vẽ sẵn bằng `OfflineAudioContext` rồi nén AAC, không có thì Opus; máy không nén được cả hai thì video không tiếng. Âm lượng trong Cài đặt không ảnh hưởng video.
- **Lưu vào kỳ phổ** từ ván đang chơi: nút ở cột phải, ở cờ tướng và cờ vua không che gì.

## Kho ván

Tab "Kho ván" (roadmap 61, 66) là các ván đấu thật đi kèm game, khác với Kỳ phổ là kho của riêng người chơi. Cờ tướng có 41 648 ván của các giải từ 1905 tới 2015 (phần lớn từ 1980); cờ vua có 46 959 ván của các năm 2019–2026 giữa những kỳ thủ có Elo từ 2500. Loại cờ khác chưa có kho.

- **Dữ liệu**: `data/games/<biến thể>/NN.pgn`, mỗi file 5 000 ván, mới nhất trước; thẻ `Event`, `Date`, `Result`, `PlyCount`; cờ tướng thêm `Red`, `Black`, `RedTeam`, `BlackTeam`, nước đi viết kiểu Việt Nam; cờ vua thêm `Round`, `White`, `Black`, `WhiteElo`, `BlackElo`. Nguồn và giấy phép: [credits.md](../credits.md#kho-ván). Thêm kho cho một loại cờ khác = thêm thư mục mang id biến thể của phòng học; host không cần sửa.
- **Làm lại kho**: `node scripts/games-library.mjs --in <thư mục nguồn> [--variant xiangqi|standard] [--elo 2500]` (cần `chess-host` bản release). Script bỏ ván dưới 20 nước, ván trùng và ván host không đi hết được; phần đọc nguồn của từng loại cờ ở `scripts/lib/games-<loại cờ>.mjs`.
- **Tên trong kho cờ tướng** (roadmap 66): kỳ thủ Trung Quốc viết tên Hán-Việt kèm tên nguồn trong ngoặc ("Hồ Vinh Hoa (Hu Ronghua)"), kỳ thủ Việt Nam có dấu, giải đấu viết tiếng Việt kèm năm ("Giải đồng đội toàn quốc Trung Quốc 1984"). Bảng tra là `scripts/lib/xiangqi-names.json` (`players`, `events`); tên không có trong bảng giữ như nguồn (30% lượt tên kỳ thủ, 4% số ván về tên giải). Thêm tên = thêm dòng vào bảng rồi chạy lại script; thứ tự ván không đổi vì ván xếp theo tên giải của nguồn. Ô tìm không phân biệt dấu nên gõ "ho vinh hoa" hay "hu ronghua" đều ra.
- **Kho cờ vua** (roadmap 66): nguồn là các file PGN theo tháng của Lichess (ván của giải được phát sóng), đọc thẳng file `.pgn.zst`. Chỉ lấy ván mà cả hai kỳ thủ có Elo từ `--elo` tới dưới 3000, bỏ ván của engine, ván bullet, ván của tài khoản không có tên; mỗi kỳ thủ viết một kiểu ("Carlsen, Magnus"). Hai nước Vua vào giữa bàn ở cuối bản ghi (bàn điện tử báo kết quả) bị cắt.
- **Host** (`library.rs`): `Library` trả đầu ván của cả kho, `LibraryGame` trả một ván. File chỉ được đọc khi có người hỏi; host nhớ chỗ của từng ván nên mở một ván không đọc lại cả kho.
- **Giao diện** (`shelf.ts`, `StudyPage.tsx`): đầu ván của kho thành `StudyHead` có id `shelf:<số>` và đi qua đúng danh sách, ô tìm, bộ lọc, bảng thống kê của Kỳ phổ. Danh sách của host chỉ xin một lần cho mỗi loại cờ. Mở ván thì xem, phân tích, đoán nước, chơi tiếp, quay video như ván của mình; nó chỉ vào IndexedDB khi bấm "Lưu vào kỳ phổ". Ván của kho không xóa được.
- **Lọc theo giải đấu và cặp đấu** (có ở cả Kỳ phổ): ô "Giải đấu" tìm theo từng từ trong tên giải; bảng "Cặp đấu" liệt kê mười cặp gặp nhau nhiều nhất trong các ván đang lọc, bấm vào thì lọc đúng hai người đó.
- **Lọc theo Elo**: ô "Elo tối thiểu" chỉ hiện ở kho có Elo (cờ vua) và so với Elo **thấp hơn** của hai kỳ thủ (`StudyHead.elo`); ván không ghi Elo bị loại khi ô có số. Nguồn cờ tướng không ghi Elo.

## Không có, và vì sao

- **Ván bình chú, thế cờ và kho 120 000 ván của Kỳ Viện**: là dữ liệu của họ. Kho ván đi kèm game lấy từ nguồn mở (mục "Kho ván"); file họ xuất ra thì nhập được vào Kỳ phổ.
- **Khóa học video**: là nội dung của họ trên YouTube.
- **Bảng xếp hạng tàn cuộc hằng tháng**: cần server. Thay vào đó mỗi người có hạng tàn cuộc và số bài đạt trong tháng ở máy mình.
