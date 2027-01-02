# Roadmap 62 — nhật ký

Sắp xếp lại giao diện.

Đặc tả: [docs/roadmap/62-sap-xep-lai-giao-dien.md](../roadmap/62-sap-xep-lai-giao-dien.md). Cách làm: [docs/app-renderer.md](../app-renderer.md), mục "Điều hướng".

## Nhật ký

- **Roadmap 62** (01/01/2027, user yêu cầu cùng ngày: menu quá nhiều nút, gom nút cùng việc vào một nút lớn, tham khảo game khác; rồi "rà lại toàn bộ ui/ux", "UI cờ tướng có thể tham khảo www.xiangqi.com"). Làm trên một bản sao của repo vì lúc đó phiên của roadmap 61 đang ghi vào repo; ghép vào sau khi phiên đó xong.
  - **Điều hướng**: `app/navigation.ts` (nhóm `games`, `learn`; `RAIL`; `navHint`; `NAV_ICONS`), `app/Rail.tsx`, `app/MainMenu.tsx` viết lại (`MainMenu`, `GroupPage`). Trang chủ từ 14 thẻ còn 3 (thêm thẻ Tiếp tục khi có ván); thanh trái từ 14 mục còn 6, nhóm đang mở hiện trang con, có ván thì thêm mục "Ván cờ". `App.tsx`: `openNav`, `showBoard`, `openImport` thay `pickMenu`; bỏ việc cuộn thanh trái.
  - **Chữ**: `strings.navNames`, `strings.navHints` thay mọi `nav*`, `menu*`, `menu*Hint` rải ở sáu file chữ. Đổi tên: Chơi online → Chơi với bạn, Xếp hạng → Đấu xếp hạng, Học chơi → Bài học. "hơn 300 quân" → "hơn 400 quân". Bỏ dòng tagline dưới logo và nhãn "Ngôn ngữ", nút toàn màn hình ở thanh trái chỉ còn hình.
  - **Nút trong ván**: mục gập `details.game-tools` ("Công cụ"), `settings.gameTools`; hàng `.game-actions` xếp nhiều nhất ba nút một hàng, bốn nút thành hai hàng hai. Hộp thoại hết ván bỏ Chép PGN.
  - **Cài đặt**: sáu phần (`SECTIONS`, `[data-settings-section]`), phần Âm thanh mới gom âm thanh, nhạc, đọc nước đi.
  - **Ván mới**: `MAIN_STEPS`, nút `[data-setup-customize]`; chấp giờ, chấp quân vào `details.advanced`.
  - **Thư viện quân**: `select[data-family-filter]` thay hàng chip họ quân.
  - **Đấu xếp hạng**: tab `[data-ladder-tab]` (`play`, `friends`, `board`, `games`).
  - **Ván đã lưu**: nút `.import-game` (Nhập PGN/FEN).
  - **Bàn cờ tướng**: sông gỗ trơn, dấu bốn góc ở điểm Pháo và Tốt (`pointLines`, `line-mark`), ô ăn được tròn theo điểm.
  - **e2e**: `launch.mjs` có `openPage`, `openSettings`, `showStep`, `unfold`; 13 file e2e đổi theo. `smoke.mjs` đếm 3 thẻ trang chủ, 4 và 6 thẻ của hai nhóm; `mobile.mjs` đi qua 16 trang (thêm hai trang nhóm).
  - → `docs/app-renderer.md`, `docs/rules/ladder.md`, `.claude/rules/app.md`, `app-setup.md`, `e2e.md`
- **Số cột 1–9 trên bàn cờ tướng** (02/01/2027, việc để lại của roadmap này; user chốt cùng ngày: "có, làm số cột 1–9", sau khi roadmap 63–66 xong). `VariantInfo.counted_files` (field tùy chọn, giao thức giữ v52): host đặt ở `notation::info`, nơi duy nhất host lấy `VariantInfo` để gửi đi; bật khi bàn 9×10, quân nào cũng có chữ WXF và ván không che gì (`wxf::names_all`). Giao diện: `edgeLabels` thêm số cột của hai bên (`near`, `far`), `Board` vẽ `.coord.count`, CSS theo `data-traditional` của `.app` đổi giữa số và a–i. Test: `the_files_are_counted_where_every_move_is_written_by_them` (host), một test của `edgeLabels`, hai phép kiểm trong bước soi gương của `study.mjs`.
  - → `docs/rules/study.md`, `docs/protocol-types-variant.md`, `docs/protocol-history.md`, `docs/app-renderer.md`, `docs/core-map.md`, `.claude/rules/app-board.md`

## Quyết định

- **Hai nhóm Chơi và Học cờ, ba mục đứng riêng** (Claude chọn): Phiêu lưu là một cách chơi khác hẳn và có trang chọn chế độ của riêng nó; Thống kê nói về cả chơi lẫn học; Cài đặt ở cuối thanh như mọi app.
- **Nhóm mở ra ngay trong thanh trái** thay vì chỉ có trang của nhóm: đang ở Câu đố muốn sang Luyện tập chỉ cần một lần bấm. Điện thoại không có chỗ, nên ở đó đi qua trang của nhóm.
- **Mục "Ván cờ" riêng** thay cho việc "Chơi với máy" vừa là form ván mới vừa là ván đang chơi: trước đây đang ở trang khác không biết bấm đâu để về bàn.
- **"Công cụ" nhớ gập hay mở, Cài đặt thì luôn mở ở phần Màn hình**: công cụ là thói quen của từng người, còn cài đặt mỗi lần vào tìm một mục khác.
- **Làm trên bản sao rồi ghép bằng `git merge` ba đường** (gốc là ảnh chụp repo lúc bắt đầu): user dặn đợi phiên chạy trước xong mới ghi, mà phiên đó còn lâu.
- **Không đánh số cột 1–9 trên bàn cờ tướng**: cần host nói ván nào viết nước kiểu Việt Nam, tức là đổi giao thức trong lúc hai phiên khác cũng đang đổi.
- **Số cột: host nói, không phải giao diện đoán** (Claude chọn): host quyết định nước nào viết kiểu Việt Nam theo id quân, giao diện không được rẽ nhánh theo id. Core không biết cách viết nước, nên field nằm trong `VariantInfo` của core nhưng do host đặt; thêm field tùy chọn thì không tăng phiên bản giao thức.
- **Số chỉ thay a–i khi mọi nước của ván viết được theo cột**: ván có sương, cờ úp hay có quân không có chữ WXF vẫn ghi a–i, vì danh sách nước của chúng còn viết theo ô. Cả hai bên dùng chữ số thường (không dùng 一…九 cho Đỏ), như cách ghi `P2-5`.

## Kiểm tra

Sau khi ghép vào repo (02/01/2027):

- `npm run check` trên repo: qua đủ 8 bước (vitest 48 file, 597 test).
- `npm run e2e` trên repo: `smoke` (64 bước), `club`, `boards` qua; tới `play` thì một phiên khác build lại `app/out` giữa lúc test đang chạy và bước "ván dở mở lại" hỏng. Chạy lại `play` và bảy file còn lại (`study` 17 bước, `learn` 8, `online` 22, `ladder` 13, `quest` 17, `window` 8, `mobile` 8) trên bản sao của đúng trạng thái đã ghép, cùng host v49: qua hết.
- Chưa chạy: `npm run e2e:android` (cần thiết bị), `npm run dist`.
- Sau việc số cột (02/01/2027, khi roadmap 63–66 đã xong): `npm run check` qua 8 bước (vitest 54 file, 633 test), `npm run host:smoke` qua, `npm run e2e` qua đủ 11 file trong một lượt trên repo; đã xem ảnh bàn cờ tướng ở ván thường, Phòng học và bàn soi gương.
- Test cũ bị sửa: 13 file e2e đổi cách đi tới trang và mở mục gập, không bỏ bước nào; `smoke.mjs` đếm thẻ theo trang chủ mới (3 thay cho 14); `boards.test.ts` thêm phép đếm dấu bốn góc.
