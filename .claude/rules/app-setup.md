---
paths:
  - "app/src/renderer/src/features/setup/**"
  - "app/src/renderer/src/features/library/**"
---

# Quy tắc khi sửa màn chọn ván và chuẩn bị ván

- **Thẻ chọn luật, loại cờ không có ô đánh dấu nhìn thấy** (roadmap 28, user yêu cầu): `<input class="sr-only">` nằm trong `<label>`. Playwright không bấm hay `check()` được nó: bấm vào nhãn, đọc `isChecked()` ở input.
- **Ô màu của người chơi là hình tròn** (user yêu cầu 22/12/2026; ô vuông trông như ô đánh dấu): mọi chỗ dùng chung `.color-chip` trong `styles.css`. Chỗ cần cỡ khác thì chỉ đặt `width` và `height` bằng nhau, đừng đặt lại `border-radius` hay `flex` (thiếu `flex: none` thì tên dài ép nó thành bầu dục).
- **Xếp quân trước ván** (roadmap 26, janggi): ván mới chưa đi được quân ngay: phải bấm một nút `.lineup[data-lineup="…"]` trước (người cầm Trắng chọn sau bot). Trong lúc đó `view.arranging` bật, không có gợi ý, premove, phân tích. Điểm trên thanh người chơi của janggi là quân **còn lại**, cộng 1,5 cho Đen (`pointsBadge`).
- **Cách chơi trên bàn Tam Quốc** (roadmap 33): thẻ cách chơi nào hiện ở loại cờ "Cờ Tam Quốc" là `kingdomsRule(id, modes)` (Sương mù, hay cách chơi có bàn `kingdoms` trong `ModeInfo.boards`). Chỉ Sương mù thì vẫn là biến thể viết tay `three-kingdoms-fog`; có cách chơi khác thì `setupRequest` gửi `{ variant: '', mode: 'classic+…', board: 'kingdoms' }` và id ván là `classic_<cách chơi>-kingdoms`.
- **Bàn chưa có ván** (xếp thế cờ, chuẩn bị): tên bên lấy bằng `sideName(info, color)`, không bằng `colorName` (nó theo ván đang mở).
- **Số ghế nhớ trong cài đặt** (`personSeats`, `seatBots`): form mở lại giữ lựa chọn lần trước, e2e phải tự đặt lại. e2e chờ ván mới thì đợi `.setup.wizard` biến mất, không đợi bàn cùng biến thể (bàn của ván cũ còn trên màn hình). Ván ba người trở lên có thêm `details.advanced.seat-bots` đứng trước mục nâng cao: mở ô seed bằng `details.advanced:not(.seat-bots) summary`.
- **Cách chơi đụng nhau** (roadmap 34): lựa chọn đi qua `comboId`/`fittingRules`, hai hàm này **bỏ** cách chơi đụng với cái đứng trước; e2e muốn đổi cách chơi thì bỏ đánh dấu cái cũ trước rồi mới bật cái mới. Số hàng quân không phải năm thẻ mà một thẻ `.ranks-card` với `[data-ranks="N"]`.
- **Lượng địa hình** (roadmap 36, `mapAmounts.ts`, `RuleTiles.tsx`): các nút nằm trong `.rule-amounts` **dưới** thẻ, không ở trong thẻ: thẻ là `<label>`, bấm bên trong là bật tắt cách chơi. Thẻ đang chọn thì danh sách ô (`[data-rule-tile]`) nằm ở `[data-rule-amounts="<id>"]`, không ở `[data-rule="<id>"]`. Lựa chọn nhớ trong `Prepare.map` cho mọi cách chơi; chỉ gửi `usableMap(...)`. e2e chỉnh lượng xong thì bấm `[data-amounts-reset]`, không thì ván sau còn giữ.
- **Thêm cách chơi, biến thể, loại ô hay mục menu** thì có các chỗ đếm số lượng phải sửa theo (`.tile-card` cũng ở `smoke.mjs`, số thẻ `.menu-card` của trang chủ và của từng nhóm ở `smoke.mjs` và `navigation.test.ts`; danh sách chế độ ở `scripts/host-smoke.mjs`): hai chỗ đếm thẻ `[data-rule]`, `.rule-card` trong `smoke.mjs` (cả danh sách `RULES`), `crates/brain/tests/brains.rs` và `crates/data/tests/catalog.rs`. `npm run check` không chạy `smoke.mjs`, nên chỉ e2e mới báo hai chỗ đầu.
- **Id của ván cờ tướng** (roadmap 47): `xiangqi`, nhưng ván mở từ một thế cờ là `classic-xiangqi` và `info.pieces` chỉ có các loại quân đứng trên bàn. Cờ vua cũng vậy (`classic-square-8`). Hỏi `studiedAs(info.id)` (trả `'xiangqi'`, `'standard'` hay `null`), đừng so chuỗi.
- **Chấp nước** (`tempo*1`…`tempo*3` trong ô Chấp) không phải bỏ quân: code đọc lời chấp thành danh sách ô thì hỏi `tempo.ts` trước. Ván bắt đầu từ thế sau các nước được chấp.
