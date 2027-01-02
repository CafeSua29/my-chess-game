---
paths:
  - "app/src/renderer/src/features/{study,club,settings}/**"
  - "app/src/renderer/src/shared/lib/progress*"
  - "app/src/main/pikafish*"
---

# Quy tắc khi sửa phòng học, câu đố, thống kê, cài engine

- **Ván không tính hạng** (`App.tsx`): việc làm ván không còn là ván thường (nhập ván, nạp ván lưu, chấp giờ, trận của hành trình) thêm `info` vào `unrated`; việc giúp người chơi trong ván (gợi ý, đi lại, bật nhận xét từng nước) gọi `countHelp(info)` (roadmap 65: số lần vào `GameRecord.helps`, quyết định hai hay một vương miện). Hỏi "ván này còn tính hạng không" bằng `offTheBooks(info)`, đừng hỏi riêng `unrated`.
- **Loại của một lượt đã chấm** (roadmap 65): đọc qua `turnKind(turn)` (dấu `mark` của host thắng `verdict`), đừng đọc thẳng `turn.verdict` khi tô màu hay đếm. Loại mới thì thêm vào `REVIEW_KINDS`, `verdictMark`, `VERDICT_NAMES` (hai ngôn ngữ) và màu ở `styles.css`, `club.css`.
- **Câu đố của ngày** (roadmap 65): tim và kết quả nằm ở `Progress.puzzles.daily.days[ngày]`, chỉ đổi qua `loseHeart`, `addDaily` (cả hai bỏ qua ngày đã xong). Câu tính hạng sai vào `missed` qua `addPuzzle`; giải lại qua `addRetry`, không đụng hạng.
- **`GameRecord.human`** (roadmap 41) chỉ ghi ở ván tính hạng với bot. Đừng đổi số của ván cũ khi người chơi sửa điểm: đó là điểm lúc họ chơi.
- **Hàng của `.history`** là lưới 3 cột (kết quả, chữ, phần cuối): nút mới cho vào ô cuối (`.past-side`), không thành ô thứ tư, nếu không hàng vỡ làm hai dòng. `text-overflow: ellipsis` chỉ có tác dụng trên khối thường, không trên phần tử `display: flex` (tên bot trong `.player-row`).
- **Âm lượng** (roadmap 29): mọi tiếng phải đi qua `output(ctx)` của `sound.ts` (một `GainNode` chung); nối thẳng vào `ctx.destination` thì bỏ qua thanh âm lượng.
- **Phòng học** (roadmap 47): thế cờ của nó không phải ván đang chơi; hỏi host bằng `Study*`, không dùng `snap`. Kho sách, kỳ phổ ở IndexedDB (`store.ts`): đọc danh sách bằng `listDocs` (đầu ván), chỉ nạp nội dung khi mở.
- **Kho ván đi kèm game** (roadmap 61, 66, `shelf.ts`, `docs/rules/study.md`): hơn 41 nghìn đầu ván cờ tướng hay gần 47 nghìn đầu ván cờ vua nằm trong bộ nhớ của trang, và mỗi lần gõ vào ô tìm hay ô lọc là đi qua cả danh sách. Việc gì tính trên mọi ván (tên khai cuộc, tên bỏ dấu, bảng thống kê) phải tính một lần rồi nhớ (`useMemo`, `plainName` có bảng nhớ), và danh sách chỉ vẽ `ROWS` dòng đầu. Danh sách của host xin một lần cho mỗi loại cờ (`shippedGames`). Ván của kho có id `shelf:<số>` và **không nằm trong IndexedDB**: code mới nhận id của một ván phải hỏi `shelfIndex` trước khi gọi `loadDoc`, `dropDocs`. Kho là dữ liệu có giấy phép: dòng ghi nguồn dưới danh sách (`strings.shelfSources`, mỗi loại cờ một dòng) không được bỏ (`docs/credits.md`). Ô lọc chỉ có nghĩa ở kho có số liệu đó (Elo: chỉ cờ vua) thì hỏi dữ liệu (`rated` trong `GameFilters`), đừng rẽ nhánh theo loại cờ.
- **Pikafish và Stockfish nằm trong bản đóng gói** (từ 27/12/2026, user yêu cầu; `resources/engines/…`, `EngineStatus.bundled`): thẻ ghi "Có sẵn trong app", không có nút tải hay gỡ. Mạng của Pikafish cấm dùng thương mại: game mà bán hay thu phí thì phải bỏ nó khỏi gói (`docs/rules/pikafish.md`). Engine trong gói mà host không mời bot (bản Linux cần glibc mới) thì thẻ phải nói vậy: `engineStanding`, `SettingsPanel` nhận `bots`. App **không tự tải** engine: bản không có sẵn chỉ tải khi người chơi bấm nút dưới giấy phép. e2e không bấm nút đó.
