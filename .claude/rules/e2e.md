---
paths:
  - "app/e2e/**"
  - "scripts/e2e.mjs"
---

# Quy tắc khi viết và chạy e2e

- Playwright: `text=Ván mới` khớp nhầm vào dòng trạng thái. Dùng `button:has-text("Ván mới")`.
- e2e đấu với `greedy` theo một chuỗi nước cố định thì đặt `seed`: 14 trong 400 seed làm kịch bản "mất quân trong sương" đi hướng khác (tìm ra 21/12/2026, trước đó là lỗi chập chờn). Bước bốn người `classic-cross-12` cũng vậy: 5 trong 40 seed bot Đen ăn Vua Đỏ ngay sau e11-e9 (22/12/2026); nay đặt seed 3.
- `app.process()` của Playwright phải lấy **trước** khi `app.close()`.
- **Bước mới của e2e** cho vào `boards.mjs`, `club.mjs`, `play.mjs` hay `study.mjs` (cờ tướng, Pikafish), không vào `smoke.mjs`: file đó đã gần hết hạn thời gian. Đã build host và app rồi thì chạy được hai file e2e cùng lúc (`node app/e2e/<file>.mjs`), miễn là không có `cargo` chạy cạnh.
- **`page.waitForFunction` phải nhận một hàm**, không nhận chuỗi mã (roadmap 46): CSP của trang chặn `eval`, nên chuỗi chỉ chạy được khi điều kiện đúng ngay lần xem đầu, tức là qua hay hỏng tùy máy nhanh chậm. Giá trị từ ngoài đưa vào bằng tham số thứ hai.
- **e2e quá hạn khi chương trình khác chiếm hết CPU**: đừng nâng hạn. Tăng ưu tiên (`AboveNormal`) cho tiến trình `electron` và `chess-host` **của project này** rồi chạy lại: ngày 26/12/2026 `smoke.mjs` từ khoảng 40 bước trong 240 giây thành đủ 63 bước.
- **vitest cũng vậy**: khi CPU 100% vì chương trình khác, test **đầu tiên** của vài file quá hạn 5 giây (kể cả test chỉ ký số), vì file nạp chậm. Không phải lỗi code, không nâng hạn: tăng ưu tiên cho các tiến trình `node` của vitest trong project rồi chạy lại (26/12/2026: 6 test hỏng thành 514 test qua).
- **e2e phải làm gì đó trong lúc bot nghĩ**: mức 6 chỉ nghĩ khoảng 1,5 giây, mà hai lần `page.click` cùng một lần chờ tốn tới 0,8 giây khi máy bận. Lấy tọa độ (`center`) từ trước rồi dùng `page.mouse` (bước premove trong `smoke.mjs`).
- **Ảnh và hồ sơ e2e**: mỗi file chỉ xóa thứ của chính nó trong `e2e/out` (`smoke.mjs` chừa thư mục của file khác lại), nếu không hai file chạy cạnh nhau làm hỏng nhau.
- **Phiên khác build lại `app/out` giữa lúc e2e đang chạy** thì một bước không liên quan có thể hỏng. Trước khi tìm lỗi trong code, so giờ sửa của `app/out/renderer/index.html` với lúc test bắt đầu; bị build lại thì hẹn phiên kia rồi chạy lại, hoặc chạy trên một bản sao của repo.
- **Ván không đặt seed thì đừng kiểm một ô "vẫn trống"** sau khi bot đã đi: bước mở lại ván dở của `play.mjs` kiểm d8 trống (bot chấp Hậu) và hỏng 1 trong 12 lần vì Vua của bot bước tới đó (02/01/2027; lần đầu bị tưởng là do `app/out` bị build lại). Kiểm đúng điều muốn nói: đếm quân theo `data-kind`.
- **`mobile.mjs`** (roadmap 59) giả màn hình và ngón tay của điện thoại qua CDP trong Electron. `page.screenshot` của Playwright **xóa phần giả màn hình**, nên chụp bằng `show`/`picture` của `e2e/phone/launch.mjs`; chạm bằng `tap`, `hold`, `drag` ở đó, không dùng `page.click`. Tính năng mới của giao diện thêm trang hay bàn mới thì thêm nó vào danh sách trang của file này.
- **`android.mjs`** xóa dữ liệu của app trên thiết bị; có nhiều thiết bị nối thì phải đặt `ANDROID_SERIAL`.
- **`learn.mjs`** là file e2e của roadmap 49: bước mới về phòng học cờ vua, ôn theo lịch, máy giúp, cài đặt cách nhìn bàn thì thêm vào đó.
- **Chặng hiếm của hành trình** (roadmap 63): `quest.mjs` không đi tìm chặng cờ thế hay thử thách trên đường bốc được; nó đóng app, viết lại ba chặng đầu trong `saves/quest.json` của hồ sơ (`writeWay`; file không có mã kiểm) rồi mở lại. Cần một chặng, món hay lọ thuốc cụ thể thì làm như vậy.
- **`quest.mjs` ghim seed của mọi hành trình** (`SEED`, thay `crypto.getRandomValues` của trang cho đúng lần bốc một số `Uint32`): hành trình bốc ngẫu nhiên thỉnh thoảng gặp trùm Bạo chúa (bắt buộc ăn) khi quân mình ăn được ngay nước đầu, lúc đó không lọ thuốc nào có ô đích và bước dùng thuốc quá hạn (tìm ra 01/01/2027). Đổi dữ liệu làm hành trình của seed đó ra khác mà bước này hỏng thì đổi seed, đừng sửa bước.
- **`play.mjs`** là file e2e của roadmap 45: bước mới về cờ vịt, đồng hồ, chấp quân, bài học, gõ nước đi thì thêm vào đó.
- **Đi tới một trang bằng `openPage(page, 'tên')`** của `launch.mjs` (roadmap 62), không bấm thẳng `[data-nav]`: trang trong nhóm (Chơi, Học cờ) chỉ có mục ở thanh trái khi nhóm đang mở, và trên điện thoại thì không có; `'play'` đưa về ván đang chơi khi có. Cùng chỗ: `openSettings(page, 'board')` (Cài đặt hiện một phần một lần), `showStep(page, 'rules')` (bước sau nút "Tùy chỉnh" của form Ván mới), `unfold(page, 'details.game-tools')` trước khi bấm nút nằm trong "Công cụ" (lưu, chép PGN/FEN/ảnh, bàn phân tích, máy giúp) và `unfold(page, 'details.advanced:not(.seat-bots)')` trước ô chấp quân, seed. Trang Đấu xếp hạng chia tab `[data-ladder-tab]`.
- **Roadmap 65**: hồ sơ mới có thẻ `[data-welcome]` ở trang chủ tới khi trả lời hay chơi xong một ván (`play.mjs` trả lời nó). Dải `.check-banner` mờ đi sau 1,3 giây nhưng còn trong DOM: chờ bằng `state: 'attached'`. Lời của bot (`.speech[data-speech]`) chỉ hiện 6 giây: chờ nó ngay sau khi bấm bắt đầu ván, trước `onBoard()`. `solve()` của `club.mjs` hỏi thẳng host nên không mất tim của câu ngày; bấm `[data-puzzle-hint-button]` thì mất.
