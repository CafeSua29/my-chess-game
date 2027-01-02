# Pikafish (bot `pikafish`)

Roadmap 47. [Pikafish](https://www.pikafish.com) là engine cờ tướng mạnh nhất hiện nay. Trong game nó là **một bot riêng**, đứng cạnh `fsf` (Fairy-Stockfish), và là máy chấm cho cờ tướng: phân tích ván, câu đố, tàn cuộc, phòng học.

## Giấy phép, và việc kèm theo app

- Chương trình: **GPL-3**.
- Mạng nơ-ron `pikafish.nnue`: **không dùng cho mục đích thương mại** nếu chưa được phép (`NNUE-License.md` trong bản phát hành).

**Từ 27/12/2026 bản đóng gói có sẵn Pikafish** (user yêu cầu "kèm sẵn Stockfish và Pikafish trong gói"; trước đó người chơi phải tự tải). Thư mục `resources/engines/pikafish/` của gói có chương trình, mạng, `Copying.txt`, `NNUE-License.md`, `AUTHORS` và `SOURCE.txt` (tác giả, giấy phép, địa chỉ mã nguồn của đúng phiên bản). Thẻ Pikafish ở trang Cài đặt ghi "Có sẵn trong app" cùng hai điều khoản.

**Điều thứ hai vẫn ràng buộc**: Fog Chess phát miễn phí thì được kèm mạng này. Nếu sau này **bán game, thu phí, hay kiếm tiền từ nó** thì phải bỏ Pikafish khỏi gói (xóa mục `engines/pikafish` trong `app/electron-builder.yml` và dòng `stagePikafish` trong `scripts/dist.mjs`) hoặc xin phép nhóm Pikafish trước. Đường tự tải vẫn còn nguyên cho trường hợp đó.

Bản app không có sẵn engine (chạy từ repo chưa `setup:pikafish`, hay gói đã bỏ nó) thì như trước: người chơi đọc hai điều khoản rồi bấm "Đồng ý và tải về" ở trang Cài đặt hoặc ở bước Đối thủ khi chơi cờ tướng. App tải thẳng từ trang phát hành của tác giả, đúng một phiên bản, và chỉ dùng khi SHA-256 khớp.

Phiên bản, địa chỉ, dung lượng, SHA-256 và lời ghi nguồn nằm ở **một chỗ**: `app/src/shared/pikafish.json` (app và script cùng đọc). Đổi phiên bản thì sửa file đó rồi chạy lại `npm run setup:pikafish` và test của crate.

## Cài và tìm

| Ai | Làm gì |
|---|---|
| Người chơi | Thẻ Pikafish (`PikafishCard.tsx`) → `engine:command` → `app/src/main/pikafish.ts` (`EngineInstaller`, dùng chung với [Stockfish](stockfish.md)): tải (hủy được), kiểm SHA-256, gọi `chess-host --install-pikafish <file> --into <thư mục>` để giải nén, đặt vào `<userData>/engines/pikafish/` |
| Bản đóng gói | `scripts/dist.mjs` → `stagePikafish(target, …)`: gói `.7z` tải một lần vào `target/downloads/` (kiểm SHA-256 mỗi lần dùng), `chess-host --install-pikafish <file> --into <dir> --for <win32|linux|darwin|android>` lấy chương trình **của hệ điều hành đích** (một gói `.7z` chứa chương trình của mọi hệ điều hành), rồi electron-builder chép vào `resources/engines/pikafish/` |
| Người phát triển | `npm run setup:pikafish` (thêm `-- --archive <file .7z>` nếu đã tải sẵn) → `engines/pikafish/`, đã gitignore |

- `chess_pikafish::install` chỉ lấy đúng năm file theo tên: chương trình của hệ điều hành đang chạy, mạng, hai giấy phép, `AUTHORS`. Tên khác trong gói bị bỏ qua, nên gói hỏng không ghi được ra ngoài thư mục. Nó chạy thử engine rồi mới đổi tên file vào chỗ.
- Host tìm ở các đường dẫn `--pikafish <file>` (nhận nhiều lần; app truyền vào: bản kèm trong gói trước, rồi bản người chơi tự tải). Không có tham số nào thì tìm ở `FOG_CHESS_PIKAFISH`, rồi `engines/pikafish/` của repo. Nó **tìm lại mỗi lần được hỏi** cho tới khi thấy (`crates/host/src/engines.rs`), nên cài xong là dùng được, không phải mở lại app. Engine không chạy được thì host nhớ là hỏng tới khi file đổi.
- `chess_pikafish::install_for(archive, into, System)` lấy chương trình của hệ điều hành khác mà không chạy thử (không chạy được ở đây); `install` là bản cho máy đang chạy, có chạy thử.
- Bản kèm trong gói (`EngineStatus.bundled`) không gỡ được và không tải lại; người chơi đã tự tải bản cũ thì bản của gói vẫn được dùng trước.
- **Bản Linux cần glibc 2.38 trở lên** (Ubuntu 24.04, Debian 13, Fedora 39; đọc từ file ELF của bản phát hành, 27/12/2026). Trên máy cũ hơn chương trình không khởi động: host bỏ bot `pikafish` khỏi danh sách (cờ tướng vẫn có `fsf`), và thẻ ở Cài đặt ghi "có sẵn trong app, nhưng không chạy được trên máy này" (`engineStanding` trong `shared/engine.ts` trả `idle` khi gói có engine mà host không mời bot).
- `FOG_CHESS_PIKAFISH_DIR` đổi thư mục cài của app (e2e dùng).

## Chơi được gì

Chỉ **cờ tướng không sương**, đúng luật: `chess_pikafish::plays` hỏi `chess_fsf::is_xiangqi`, hàm đó dịch biến thể sang `variants.ini` của Fairy-Stockfish rồi so với các dòng của cờ tướng (hằng `XIANGQI_RULES` trong `crates/fsf/src/config.rs`; cũng là điều kiện để bot `fsf` dùng cờ tướng có sẵn của nó, [fsf.md](fsf-variants.md#cờ-tướng-bản-1401-xq)). Ván ghép từ menu, ván chấp quân, ván mở từ một thế cờ đều được. Thế cờ thiếu vài loại quân thì các dòng của loại đó được bỏ khỏi cả hai phía trước khi so. Khác một dòng nào còn lại là từ chối.

Pikafish **tự thoát** khi nhận một thế không ván cờ nào dẫn tới (hai Tướng một bên, Tượng qua sông, sáu Tốt…). `Placement::check` từ chối các thế đó trước. Engine vẫn chết giữa chừng thì được mở lại một lần; hỏng nữa thì `alphabeta` chơi nốt ván.

Bot theo ván từng nước (`Session::follow`), nên engine biết thế nào đã lặp.

## Độ khó

Pikafish không có tùy chọn giảm sức. Mức thấp vì thế xét nhiều nước trong một lần tìm rất ngắn, cộng cho mỗi nước một số ngẫu nhiên rồi chọn nước cao nhất, và thỉnh thoảng đi bừa. Nước thắng hẳn thì không bao giờ bị bỏ vì may rủi.

| Mức | Tìm | Xét | Ngẫu nhiên tới | Đi bừa |
|---|---|---|---|---|
| 1 | 200 nút | 40 nước | 500 | 25% |
| 2 | 600 nút | 20 nước | 250 | 8% |
| 3 | 3 000 nút | 8 nước | 90 | 0 |
| 4 | 0,5 giây | 1 | 0 | 0 |
| 5 | 1,5 giây | 1 | 0 | 0 |

Số đo ở [bots.md](bots-measured.md#pikafish-đấu-các-bot-khác-roadmap-47).

## Máy chấm

`chess-host` chọn máy chấm cho mỗi thế theo thứ tự: Pikafish (cờ tướng, khi có), [Stockfish](stockfish.md) (cờ vua, khi có), Fairy-Stockfish (biến thể nó chơi được), rồi tìm kiếm của `alphabeta`. Response nói ai đã chấm (`by`), giao diện ghi "Máy chấm: Pikafish.". Trước mỗi lần chấm một thế, bộ nhớ của engine được xóa, nên cùng thế ra cùng điểm.

## Test

`crates/pikafish/tests/engine.rs` cần engine; thiếu thì in lời báo và qua, trừ khi `FOG_CHESS_PIKAFISH_REQUIRED` được đặt (`npm run check` đặt nó khi đã cài). Danh sách ở [testing.md](../dev/testing-brain.md#pikafish-cratespikafishtests-roadmap-47).
