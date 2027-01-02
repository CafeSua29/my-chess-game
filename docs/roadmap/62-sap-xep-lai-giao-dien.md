# 62. Sắp xếp lại giao diện

**Trạng thái: XONG** 02/01/2027 (Claude Code). Nhật ký và bảng kiểm tra: [history/62-sap-xep-lai-giao-dien.md](../history/62-sap-xep-lai-giao-dien.md).

User yêu cầu 01/01/2027: "Ui của game giờ đang quá lộn xộn, ko logic (ví dụ như menu lúc vừa vào game có quá nhiều nút, nút nào cùng chức năng thì có thể nest vào trong 1 nút to cho gọn, ...), sắp xếp, tham khảo các game khác xem họ làm thế nào r sửa cho tôi", rồi thêm: "ngoài ra rà lại toàn bộ ui/ux luôn xem cái nào xấu/chưa hợp lý/... thì sửa luôn" và "UI cờ tướng có thể tham khảo www.xiangqi.com".

Cách làm đã xong: [app-renderer.md](../app-renderer.md), mục "Điều hướng", "Nút trong ván", "Cài đặt".

## Vì sao giao diện cũ lộn xộn

- Trang chủ có 14 thẻ ngang hàng, thanh trái có 14 mục: việc chính (chơi một ván) đứng lẫn với Thống kê, Hướng dẫn, Nhập PGN/FEN. Trên điện thoại thanh này phải cuộn ngang mới thấy hết.
- Cạnh bàn cờ có tới 13 nút cùng cỡ: Đầu hàng đứng cạnh Chép FEN, Đội hình ban đầu.
- Cài đặt là một trang cuộn dài gần 40 mục.
- Form Ván mới hiện 7 bước cho cả người chỉ muốn chơi cờ vua với máy.
- Thư viện quân có một hàng hơn 20 chip họ quân trước khi thấy quân nào.
- Trang Đấu xếp hạng xếp chồng tìm trận, bạn bè, mùa giải, bảng xếp hạng, ván cũ thành ba màn hình cuộn.

## Tham khảo

- **chess.com**: thanh bên chỉ có vài nút cấp cao (Play, Puzzles, Learn, Watch, More), mỗi nút mở một trang đích với các lựa chọn con; mục ít dùng gom vào "More".
- **lichess (điện thoại)**: thanh đáy năm tab, mọi thứ khác ở trong từng tab.
- **xiangqi.com**: trang chủ chỉ mời hai việc chính ("Play Computer", "Play Online"), rồi tới "Solve Puzzles", "Start Learning"; cạnh bàn là một vùng tab (nước đi, trò chuyện), nút hòa và đầu hàng luôn sẵn. Bàn mặc định là bàn gỗ truyền thống: sông để trơn chỉ có chữ, điểm xuất phát của Pháo và Tốt có dấu bốn góc. Trang ứng dụng của họ (play.xiangqi.com) là một khối JavaScript, công cụ đọc trang không thấy gì bên trong, nên phần này dựa trên trang chủ, trang trợ giúp và ghi chú phát hành.
- **Menu của game nói chung**: hành động chính nổi nhất, "Tiếp tục" đứng đầu khi có ván dở, mục phụ gom vào một mục, ở đâu cũng có đường về menu.

## Thiết kế

- **Nhóm trang** (`app/navigation.ts`): **Chơi** gồm Chơi với máy, Chơi với bạn, Đấu xếp hạng, Ván đã lưu; **Học cờ** gồm Bài học, Câu đố, Luyện tập, Phòng học, Thư viện quân, Hướng dẫn. Phiêu lưu, Thống kê, Cài đặt đứng riêng.
- **Trang chủ**: thẻ Tiếp tục (khi có ván) và ba thẻ lớn Chơi, Phiêu lưu, Học cờ; thẻ của nhóm ghi các trang bên trong. Bấm thẻ của nhóm mở trang của nhóm, mỗi trang một thẻ kèm một dòng mô tả.
- **Thanh trái**: Trang chủ, Chơi, Phiêu lưu, Học cờ, Thống kê, Cài đặt (đứng cuối). Nhóm đang mở hiện các trang của nó ngay bên dưới, nên chuyển giữa các trang cùng nhóm chỉ cần một lần bấm. Có ván hay phòng thì thêm mục "Ván cờ"/"Phòng chơi" ngay dưới Trang chủ. Trên điện thoại thanh này là thanh đáy sáu hay bảy nút, không cuộn.
- **Đổi tên cho rõ**: "Chơi online" thành "Chơi với bạn", "Xếp hạng" thành "Đấu xếp hạng", "Học chơi" thành "Bài học". Nhập PGN/FEN thành một nút của trang Ván đã lưu.
- **Nút trong ván**: hàng chính chỉ còn việc của lượt đang chơi; phân tích, máy giúp, lưu, chép, đội hình ban đầu, seed vào mục gập "Công cụ" (nhớ gập hay mở). Hộp thoại hết ván bỏ nút Chép PGN, nút chính chiếm cả hàng khi số nút lẻ.
- **Cài đặt**: sáu phần, mỗi lần hiện một phần: Màn hình, Bàn cờ, Khi chơi, Âm thanh, Engine và mạng, Phím tắt.
- **Ván mới**: ba bước Trò chơi, Người chơi, Đối thủ; các bước về quân, luật, bàn hiện sau nút "Tùy chỉnh". Chấp giờ, chấp quân, seed chung một mục gập.
- **Thư viện quân**: họ quân và tộc hệ là hai ô chọn cạnh ô tìm.
- **Bàn cờ tướng** (theo bàn gỗ truyền thống của xiangqi.com): sông là gỗ trơn với chữ 楚河 漢界 đậm hơn, không còn dải màu nước; điểm xuất phát của Pháo và Tốt có dấu bốn góc (`pointLines`, nét `line-mark`, chỉ trên bàn 9×10 có sông); ô ăn được và ô tô màu tròn theo điểm thay vì vuông.
- **Đấu xếp hạng**: bốn tab Tìm trận, Bạn bè, Bảng xếp hạng, Ván đã tính điểm; tab Bạn bè ghi số lời chào đang chờ.

## Ảnh hưởng tới code

- Mới: `app/navigation.ts` (+ test), `app/Rail.tsx`. Viết lại: `app/MainMenu.tsx`.
- Sửa: `app/App.tsx` (điều hướng, khối nút trong ván), `features/settings/SettingsPanel.tsx`, `features/setup/SetupForm.tsx`, `features/library/Library.tsx`, `features/match/SavesPanel.tsx`, `features/ladder/LadderPage.tsx`, `shared/lib/settings.ts` (`gameTools`), các file chữ của `shared/i18n/` (`navNames`, `navHints` thay mọi `nav*`, `menu*` cũ), CSS (`styles.css`, `phone.css`, `window.css`, `ladder.css`, `synergy.css`).
- e2e: `launch.mjs` có `openPage`, `openSettings`, `showStep`, `unfold`; mọi file e2e đi tới trang qua chúng.
- Không đổi Rust, giao thức, file lưu, dữ liệu.

## Test bắt buộc

- `navigation.test.ts`: trang nào cũng tới được đúng một đường, thanh trái không quá 7 nút, mọi nút có tên, mô tả, hình.
- `strings.test.ts` (đã có): không tên chuỗi nào trùng giữa hai từ điển.
- `npm run e2e` đủ 11 file; xem ảnh trang chủ, trang nhóm, ván, cài đặt, thư viện, xếp hạng, và bản điện thoại (`mobile.mjs` bắt chỗ tràn).

## Cách hiểu của Claude (đổi được)

- User chỉ nêu ví dụ menu; Claude chọn luôn tên và thành phần của hai nhóm. Thống kê đứng riêng vì nó nói về cả chơi lẫn học.
- Cài đặt mỗi lần mở đều về phần Màn hình; "Công cụ" thì nhớ gập hay mở, vì người hay phân tích muốn nó luôn mở.
- Màu, phông, cỡ chữ giữ nguyên: việc này sắp xếp lại, không vẽ lại.

## Để lại

- **Thẻ khai cuộc ở Phòng học** có năm nút mỗi thẻ (Xem, Luyện, hai nút chơi với bot, Cánh phải): nên gom hai nút chơi thành một. Chưa làm vì lúc đó một phiên khác đang sửa `features/study` (roadmap 61).
- **Trang Phiêu lưu** chưa rà: phiên của roadmap 63 đang mở rộng nó.
- **Số cột 1–9 trên bàn cờ tướng** khi nước đi viết kiểu Việt Nam (P2-5): **đã làm** 02/01/2027 sau roadmap 66 (user chốt cùng ngày). Host báo bằng `VariantInfo.counted_files`, field tùy chọn nên giao thức giữ v52; xem [nhật ký](../history/62-sap-xep-lai-giao-dien.md).
- **Giao diện sáng/tối**: vẫn ở bảng ý tưởng của [README](README.md).
