# Phòng học

Roadmap 47 (cờ tướng) và 49 (cờ vua, ôn theo lịch, lọc kỳ phổ, file của phần mềm khác). Trang "Phòng học" (`StudyPage.tsx`) chọn **Cờ tướng** hay **Cờ vua** ở đầu trang (setting `studyVariant`) và có bốn thẻ cho mỗi loại. Mọi thứ chạy ở máy người chơi; không có gì gửi đi đâu.

| Thẻ | Có gì |
|---|---|
| Khai cuộc | 25 khai cuộc cờ tướng (xem ở cả hai cánh), 121 khai cuộc cờ vua; tìm theo tên hay nước đi; luyện, hoặc chơi tiếp với bot từ đó |
| Sách của tôi | Sách khai cuộc tự viết: cây biến, ghi chú, dấu nước, máy gợi ý 5 nước, đồ thị điểm; ôn theo lịch; mở từ một thế cờ bất kỳ; nhập và xuất PGN, JSON |
| Tinh luyện | Máy bày một thế khai cuộc, người chơi tìm nước tốt nhất, được chấm 0 tới 100 |
| Kỳ phổ | Kho ván của người chơi: nhập file nhiều ván, tìm, lọc, thống kê, xem, đoán nước, xuất video |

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

## Không có, và vì sao

- **Kho 120 000 ván của Kỳ Viện**: là dữ liệu của họ. Người chơi nhập file PGN mình có.
- **Khóa học video**: là nội dung của họ trên YouTube.
- **Bảng xếp hạng tàn cuộc hằng tháng**: cần server. Thay vào đó mỗi người có hạng tàn cuộc và số bài đạt trong tháng ở máy mình.
