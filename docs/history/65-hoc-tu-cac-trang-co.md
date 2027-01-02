# Roadmap 65 — nhật ký

Những gì chess.com, lichess, xiangqi.com có mà game chưa có.

Đặc tả, phần khác thiết kế ban đầu và việc để lại: [docs/roadmap/65-hoc-tu-cac-trang-co.md](../roadmap/65-hoc-tu-cac-trang-co.md). Luật đã làm: [docs/rules/club.md](../rules/club.md), [docs/rules/match.md](../rules/match.md#phân-tích-sau-ván-bàn-phân-tích). Giao thức: [docs/protocol-messages.md](../protocol-messages.md), v52.

## Nhật ký

- **Roadmap 65** (01–02/01/2027, user yêu cầu 01/01/2027: "tham khảo các web game cờ nổi như chess.com, www.xiangqi.com, ... xem có cơ chế/tính năng/ux/ui/... nào mà game mình chưa có/nên có/phù hợp/... thì làm thêm/sửa/... cho tôi", và dặn đợi các phiên chạy trước xong rồi mới làm). Phiên Claude Code "Game cờ so với chess.com". Tra cứu ngày 01/01/2027, ghi vào repo từ 02/01/2027 sau khi roadmap 64 xong; roadmap 66 (kho ván cờ vua) ghi song song, hai phiên báo nhau trước mỗi lần build hay chạy e2e.
  - **Tra cứu**: trang trợ giúp và bài thông báo của chess.com, mã nguồn mở của lichess, lishogi, pychess, trang trợ giúp của xiangqi.com, trang giới thiệu của Thiên Thiên Tượng Kỳ, 81Dojo, Shogi Wars, Piyo Shogi, đối chiếu từng mục với code. Chỉ lấy cơ chế. Game đã có phần lớn; 19 mục còn thiếu chia năm nhóm (xem lại ván, chơi với bot, câu đố, bàn cờ và cài đặt, thống kê và người mới). Đã làm 18, để lại 1.
  - **Rust** (`crates/host`): `analysis.rs` thêm `chance`, `Analyst::runner_up` (nước tốt thứ nhì: engine xin hai dòng, tìm kiếm của mình chấm lại các nước khác), `Analyst::find_move`, `mark_of_best`, `lets_go`, `sacrifices`, `material`, `phase`; `game.rs`: `Match::analyze` ghi `mark` và `phase`; `protocol.rs`: `TurnMark`, `Phase`, `TurnAnalysis.mark`, `.phase`, request `OpenPuzzle { id }`; `puzzles.rs`: `open`. Giao thức v51 → v52 vì `phase` là field bắt buộc.
  - **Giao diện**: xem lại ván (`review.ts`, `GameReview.tsx`: chín loại nước, độ chính xác theo giai đoạn, nút nước đáng xem); máy giúp thêm "Nhận xét từng nước" (`MoveFeedback.tsx`); form Ván mới có nút "Chọn mức vừa sức" và vương miện trên thẻ mức; trang Câu đố bốn tab (`DailyCalendar.tsx`, `PuzzleReport.tsx`, kiểu Rush "Chuỗi"); trang Thống kê (bộ lọc, kết quả theo bên cầm và khai cuộc, bảng "Chinh phục bot"); bàn cờ và cài đặt (tốc độ quân trượt, tắt tô nước vừa đi, con lăn chuột, chế độ tập trung, bảng phím tắt, dải "Chiếu!" và hoa giấy, bot nói); thẻ "Mới chơi lần đầu?" ở trang chủ. Chuỗi mới ở `shared/i18n/extraStrings.ts`, hai ngôn ngữ.
  - **Đổi giữa chừng**:
    - Enum dấu của lượt lúc đầu tên `Mark`: trùng với kiểu `Mark` (màu mũi tên) của `logic.ts` sau khi sinh type. Đổi thành `TurnMark`.
    - File `puzzleReport.ts` nằm cạnh `PuzzleReport.tsx`: Windows coi là một tên. Đổi thành `themeScores.ts`.
    - Nhận xét từng nước và gợi ý lúc đầu đưa ván vào `unrated` như cũ; vương miện cần biết "nhờ máy mấy lần", nên `App` nay đếm (`countHelp`) và hỏi `offTheBooks`.
    - Bot nói lúc đầu định đọc quân vừa bị ăn; danh sách nước không nói quân bị ăn là gì, nên chỉ nói ở nước ăn mở đầu một loạt đổi quân.
  - **Lỗi có sẵn, sửa luôn**: câu hỏi xác nhận "Đầu hàng" tự tắt sau 3 giây bằng một `setTimeout` không bao giờ bị hủy. Đầu hàng một ván rồi bấm "Đầu hàng" ở ván kế trong vòng 3 giây thì đồng hồ của lần trước tắt câu hỏi của lần này (e2e `club.mjs` hỏng ở đúng chỗ đó sau khi thêm bước mới làm lệch thời gian). `resign` nay hủy đồng hồ cũ; `club.mjs` có bước tái hiện dùng `page.clock` (đỏ trước khi sửa).
  - **Hai test chập chờn có sẵn, lộ ra khi chạy cổng cuối** (02/01/2027), sửa luôn: (1) `friends.test.ts` và `challenge.test.ts` tìm chuỗi `"An` trong dữ liệu qua broker để chứng minh không lộ tên; một khóa hay đoạn mã hóa base64 ngẫu nhiên bắt đầu bằng hai chữ đó (1 trong 4096 mỗi chuỗi) thì test đỏ. Nay cả hai dùng `World.overheard` (`testing-world.ts`), so cả chuỗi, kể cả chuỗi lồng trong chuỗi; đã thử rằng nó vẫn bắt được tên lộ thật. (2) `play.mjs`, bước mở lại ván dở, kiểm ô d8 trống ở ván bot chấp Hậu không đặt seed: 1 trong 12 lần Vua của bot bước tới d8. Nay đếm Hậu trên bàn. Hai bẫy ghi ở `.claude/rules/app-online.md`, `.claude/rules/e2e.md`.
  - → `docs/rules/club.md`, `docs/rules/match.md`, `docs/protocol-messages.md`, `docs/protocol-types-variant.md`, `docs/protocol-history.md`, `docs/app-renderer.md`, `docs/dev/testing.md`, `docs/dev/testing-host.md`, `docs/dev/testing-ui.md`, `.claude/rules/app-study.md`, `.claude/rules/e2e.md`

## Quyết định

Của riêng roadmap này (cách hiểu của Claude, user chưa duyệt):

- **Dấu của lượt do host tính, không do giao diện**: nó cần nước tốt thứ nhì và bàn thật, và phải đi qua cùng cửa `analysis_open` với mọi phân tích. Giao diện chỉ gộp `mark` và `verdict` bằng `turnKind`.
- **Dấu chỉ có ở ván hai người, lượt một nước**: với ba đối thủ, "nước duy nhất giữ được thế" và "bỏ lỡ sau nước sai của đối thủ" không còn nghĩa rõ.
- **Nước hay nhất thường viết `★`**, để `!` dành cho nước duy nhất như ở sách cờ. Đây là đổi chữ hiển thị duy nhất của phần đã có.
- **Giai đoạn tính bằng quân trên bàn**, không tính quân trong tay (cờ thả quân): tàn cuộc của shogi vì vậy hiếm khi được gọi là tàn cuộc. Chấp nhận: độ chính xác theo giai đoạn chỉ là cách chia tổng kết.
- **Vương miện theo `bot:mức`, không theo loại cờ**: bảng "Chinh phục bot" vì thế nhỏ. Thắng Pikafish ở cờ tướng và thắng `alphabeta` ở cờ vua là hai dòng khác nhau sẵn rồi.
- **Nhận xét từng nước tính là nhờ máy**: nó nói nước tốt hơn và cho đi lại, tức là một gợi ý sau khi đi. Ván bật nó không tính hạng, được tối đa hai vương miện.
- **Tim của câu ngày tính theo ngày, chung cho cờ vua và cờ tướng**: giải một trong hai là xong ngày đó.
- **Giải lại câu sai không tính hạng**, chỉ xóa câu khỏi danh sách khi giải đúng không gợi ý.
- **Thẻ lần đầu không phải hộp thoại**: người mở game để chơi ngay không bị chặn; nó tự mất khi đã chơi xong một ván.
- **Bot nói chỉ ở ván một người đấu một bot**: phòng online đã có lời nhắn của người thật ở đúng chỗ đó; trận Phiêu lưu và ván chỉ có bot thì không.
