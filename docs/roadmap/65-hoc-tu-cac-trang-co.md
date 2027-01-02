# 65. Những gì chess.com, lichess, xiangqi.com có mà game chưa có

**Trạng thái: XONG** 02/01/2027, trừ mục 16 (xem "Để lại"). Claude Code, phiên "Game cờ so với chess.com"; tra cứu 01/01/2027, ghi vào repo từ 02/01/2027 sau khi roadmap 64 xong. Nhật ký: [history/65-hoc-tu-cac-trang-co.md](../history/65-hoc-tu-cac-trang-co.md). User yêu cầu 01/01/2027: "tham khảo các web game cờ nổi như chess.com, www.xiangqi.com, ... xem có cơ chế/tính năng/ux/ui/... nào mà game mình chưa có/nên có/phù hợp/... thì làm thêm/sửa/... cho tôi".

Luật đã làm: [club.md](../rules/club.md), [bots.md](../rules/bots.md). Nối tiếp [roadmap 16](16-tinh-nang-co-ban.md), [28](28-chuan-bi-van-va-cau-lac-bo.md), [45](45-nhung-gi-con-thieu.md), [49](49-viec-de-lai-cua-47.md). [Roadmap 64](64-tro-giup-trong-suong.md) làm song song phần lấy từ game cờ roguelike và game có sương; hai phiên đã chia việc: roadmap này **không** làm trợ giúp trong sương (bóng mờ, ô bị đe dọa, cảnh báo hở Vua).

## Đã so với gì

Ngày 01/01/2027 Claude đọc trang trợ giúp và bài thông báo của chess.com, mã nguồn mở của lichess (lila), lishogi, pychess, trang trợ giúp và ghi chú phát hành của xiangqi.com, trang giới thiệu của Thiên Thiên Tượng Kỳ, 81Dojo, Shogi Wars, Piyo Shogi; rồi đối chiếu từng mục với code. Chỉ lấy **cơ chế**; không lấy tên riêng, hình, chữ hay nội dung của trang nào.

Game đã có phần lớn: premove xếp hàng, mũi tên, xác nhận nước đi, 10 màu bàn, 5 bộ quân, câu đố tính hạng, câu của ngày, Rush, luyện tọa độ, bài học, tàn cuộc, phòng học ôn theo lịch, đoán nước, độ chính xác và đồ thị lợi thế, học từ nước sai, nhân vật của bot, thành tích, xếp hạng online. Phần dưới là thứ còn thiếu mà roadmap này làm.

## Thiết kế (như đã làm)

### A. Xem lại ván

1. **Dấu của lượt** (chess.com: Brilliant, Great, Miss). `TurnAnalysis.mark` do host tính, ngưỡng theo cơ hội thắng ([match.md](../rules/match.md#phân-tích-sau-ván-bàn-phân-tích)):
   - **Xuất sắc** (`brilliant`, `!!`): nước hay nhất, thí quân (mất từ 200 điểm sau khi trừ quân ăn được và quân ăn lại được), sau nước đó còn từ 45% và nước tốt thứ nhì chưa tới 90%.
   - **Nước duy nhất** (`great`, `!`): nước hay nhất mà nước tốt thứ nhì kém cơ hội trước lượt từ 15 điểm phần trăm; không tính nước ăn lại quân vừa đi tới, không tính thế chỉ có một nước.
   - **Bỏ lỡ** (`miss`, `×`): đối thủ vừa đi sai (`?` hay `??`), mình đáp bằng nước mất từ 10 điểm phần trăm nhưng không đứng kém hơn trước khi họ sai.
   - Chỉ ván hai người, lượt đúng một nước. Nước hay nhất thường nay viết `★` (trước là `!`).
2. **Nước đáng xem**: hai nút trong khung phân tích nhảy tới nước có dấu hay nước sai liền trước, liền sau.
3. **Độ chính xác theo giai đoạn**: host ghi `phase` cho mỗi lượt (tàn cuộc khi quân không phải Vua còn từ 40% lúc đầu trở xuống; không thì 10 vòng đầu là khai cuộc).

### B. Chơi với bot

4. **Nhận xét từng nước** (chess.com "Move Feedback"): lựa chọn thứ tư của "Máy giúp". Sau mỗi lượt của mình, giao diện hỏi `AnalyzeGame` đúng lượt đó, hiện loại nước, nước tốt hơn và nút Đi lại khi là `?`, `??`. Chỉ có ở ván phân tích được; bật lên tính là một lần nhờ máy.
5. **Mức "Vừa sức"**: nút chọn mức có Elo đo được gần hạng của người chơi ở loại cờ đó nhất.
6. **Vương miện**: 3 khi thắng ván tính hạng, 2 khi nhờ máy không quá 3 lần, 1 cho mọi ván thắng khác; trên thẻ mức và ở bảng "Chinh phục bot" của trang Thống kê.
7. **Bot nói**: lời cạnh tên bot khi ván bắt đầu, khi chiếu hay bị chiếu, ở nước ăn quân mở đầu một loạt đổi quân, khi hết ván. Hai ngôn ngữ, tắt được, chỉ dựa vào danh sách nước người chơi được biết.

### C. Câu đố

8. **Chuỗi** (lichess "Streak"): kiểu thứ tư của Rush: không đồng hồ, sai một lần là hết, bỏ qua được một câu; câu khó dần.
9. **Câu của ngày có tim và lịch**: 5 tim, mỗi nước sai hay lần xem gợi ý mất một tim; lịch tháng ghi ngày đã giải và ngày thua. Cờ vua và cờ tướng mỗi loại một câu.
10. **Báo cáo theo chủ đề và giải lại câu sai** (lichess "Puzzle Dashboard"): tỉ lệ giải đúng theo chủ đề, nút luyện chủ đề yếu nhất; 50 câu sai gần nhất, mở lại bằng request mới `OpenPuzzle { id }`, không tính hạng.

### D. Bàn cờ và cài đặt

11. **Tốc độ quân trượt**: nhanh (120 ms), vừa (180 ms), chậm (400 ms), bên cạnh nút bật tắt hiệu ứng có sẵn.
12. **Tô nước vừa đi và ô Vua bị chiếu**: bật tắt được.
13. **Con lăn chuột trên bàn để lùi và tiến trong ván** (lichess), tắt được.
14. **Chế độ tập trung** (phím `Z`): chỉ còn bàn cờ, hai thanh người chơi và đồng hồ.
15. **Bảng phím tắt** (phím `?`, cũng nằm trong Cài đặt).
17. **Dải "Chiếu!"** giữa bàn và hoa giấy khi thắng (xiangqi.com, Thiên Thiên Tượng Kỳ), tắt được.

### E. Thống kê và người mới

18. **Lọc ván đã chơi** theo loại cờ, kết quả, bên cầm, đối thủ; kết quả theo bên cầm và theo khai cuộc; chuỗi thắng dài nhất, ván thắng trước đối thủ mạnh nhất, số ngày chơi liên tiếp.
19. **Thẻ "Mới chơi lần đầu?"** ở trang chủ: chọn trình độ, game đặt mức bot và đưa tới Bài học hay form Ván mới. Không chặn gì.

## Khác thiết kế ban đầu

- Ngưỡng của nước duy nhất là 15 điểm phần trăm (bản thiết kế ghi 12): Claude chọn mức chặt hơn để dấu `!` hiếm. Chưa đo trên nhiều ván; đổi thì sửa hằng `ONLY_MOVE` trong `analysis.rs`.
- Xuất sắc xét nước tốt thứ nhì chưa tới 90%, không xét "trước nước đó chưa thắng chắc": thí quân khi đã thắng bằng cách khác thì không có gì đáng nói, còn thí quân là đường thắng duy nhất thì có, dù điểm trước đó đã cao.
- Câu đố theo id là request riêng `OpenPuzzle`, không phải field `id` của `GetPuzzle`: `GetPuzzle` đã có sáu tham số lọc, thêm `id` thì phải định nghĩa nó thắng tham số nào.
- Tốc độ hiệu ứng là một lựa chọn bên cạnh nút bật tắt cũ, không thay nó: cài đặt đã lưu của người chơi giữ nguyên nghĩa, không cần chuyển đổi.
- Lời của bot chung cho mọi bot và mọi mức, chưa theo bậc của nhân vật; "ăn quân lớn" thành "nước ăn mở đầu một loạt đổi quân", vì danh sách nước không nói quân bị ăn là quân gì.

## Để lại

- **16. Quân cờ phương Đông bằng hình** (xiangqi.com, lishogi, pychess). Chưa làm: 71 quân vẽ bằng chữ (cờ tướng 9, janggi 8, shogi 46, cờ nửa bàn 8) chưa quân nào có `icon`, nên việc này là chọn hay vẽ 71 hình, mỗi hình phải có nguồn và giấy phép trong `docs/credits.md`. Chờ user chọn bộ hình (bộ mở của game-icons.net như roadmap 58, hay hình tự vẽ).
- **Lời của bot theo nhân vật**: mỗi bậc nhân vật một giọng. Chờ nội dung: mỗi nhân vật cần 8 loại lời bằng hai ngôn ngữ.

## Không rò rỉ

- Dấu, giai đoạn và nhận xét từng nước đi qua `Match::analyze`, vốn chỉ chạy khi `analysis_open`: không có ở ván còn che gì (`the_analysis_never_opens_on_a_game_that_still_hides_something`). `PlayerView`, `Snapshot` không đổi.
- Lời của bot chỉ đọc `Snapshot.moves` và `view.outcome` của người chơi: nước bị sương che không có ký hiệu thì bot im (`botTalk.test.ts`).
- `OpenPuzzle` chạy cạnh ván như `GetPuzzle`, khách online không gửi được.
- Chế độ tập trung, con lăn chuột, lọc thống kê, dải "Chiếu!" chỉ đổi cách vẽ thứ view đã cho.

## Ảnh hưởng tới code

- Host: `analysis.rs` (`mark_of_best`, `lets_go`, `sacrifices`, `material`, `phase`, `Analyst::runner_up`, `chance`), `game.rs` (`Match::analyze`, `mark`), `protocol.rs` (`TurnAnalysis.mark`, `.phase`, `TurnMark`, `Phase`, `OpenPuzzle`), `puzzles.rs` (`open`), `lib.rs`. Giao thức v51 → v52.
- Giao diện: `features/match/{review.ts, GameReview.tsx, MoveList.tsx, HelperField.tsx, MoveFeedback.tsx, Fanfare.tsx, botTalk.ts, useBotTalk.ts, wheel.ts}`, `features/club/{PuzzlePage.tsx, DailyCalendar.tsx, PuzzleReport.tsx, themeScores.ts, daily.ts, StatsPage.tsx, stats.ts}`, `features/window/Shortcuts.tsx`, `features/setup/SetupForm.tsx`, `shared/lib/{progress.ts, settings.ts, logic.ts}`, `shared/board/{Board.tsx, boardOptions.ts}`, `features/settings/SettingsPanel.tsx`, `app/{App.tsx, MainMenu.tsx}` (phần nối), `shared/i18n/extraStrings.ts`.

## Test

- Host: `tests/review.rs` (xuất sắc, nước duy nhất, nước bắt buộc không có dấu, bỏ lỡ, ván bốn người không có dấu, giai đoạn), test trong `analysis.rs` (thí quân, bỏ lỡ, giai đoạn), `tests/puzzles.rs` (`OpenPuzzle`: đúng câu, id lạ là lỗi và câu đang giải giữ nguyên, khách không gọi được), `host:smoke`.
- vitest: `review.test.ts`, `logic.test.ts`, `progress.test.ts`, `themeScores.test.ts`, `daily.test.ts`, `stats.test.ts`, `wheel.test.ts`, `botTalk.test.ts`, `settings.test.ts`.
- e2e: `learn.mjs`, `club.mjs`, `play.mjs` ([testing-ui.md](../dev/testing-ui.md)).
