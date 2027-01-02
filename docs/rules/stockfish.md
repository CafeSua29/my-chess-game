# Stockfish (bot `stockfish`)

Thêm ngày 27/12/2026 theo yêu cầu của user. [Stockfish](https://stockfishchess.org) là engine cờ vua mạnh nhất hiện nay; bản dùng là **Stockfish 19** chính thức (tag `sf_19`, phát hành 05/09/2026). Trong game nó là **một bot riêng**, đứng cạnh `fsf` (Fairy-Stockfish, engine của các biến thể), và là máy chấm cho cờ vua: phân tích ván, phòng học.

Khác `fsf` ở chỗ nào: Fairy-Stockfish là một nhánh của Stockfish cũ, chơi được hàng chục biến thể nhưng ở cờ vua thường yếu hơn Stockfish chính thức nhiều (số đo ở [bots.md](bots-measured.md#stockfish-đấu-các-bot-khác)). Stockfish chính thức chỉ biết cờ vua và Chess960.

## Giấy phép, và việc kèm theo app

- Chương trình và mạng nơ-ron nằm trong nó: **GPL-3**. Không có điều khoản phi thương mại như mạng của Pikafish, nên **được phép** kèm theo app.
- **Từ 27/12/2026 bản đóng gói có sẵn Stockfish** (user yêu cầu "kèm sẵn Stockfish và Pikafish trong gói"; bản đầu để người chơi tự tải vì dung lượng). Thư mục `resources/engines/stockfish/` của gói có chương trình (103 MB, mạng nằm bên trong), `Copying.txt`, `AUTHORS` và `SOURCE.txt` (tác giả, giấy phép, địa chỉ mã nguồn của đúng phiên bản): đủ điều kiện GPL-3 khi phát hành lại, nên giữ nguyên các file đó. Thẻ Stockfish ở trang Cài đặt ghi "Có sẵn trong app".

Bản app không có sẵn engine (chạy từ repo chưa `setup:stockfish`) thì người chơi bấm "Đồng ý và tải về" trên thẻ Stockfish ở trang Cài đặt, hoặc ở bước Đối thủ khi chơi cờ vua. App tải thẳng từ trang phát hành của tác giả (GitHub của `official-stockfish`), đúng một phiên bản, và chỉ dùng khi SHA-256 khớp.

Phiên bản, địa chỉ, dung lượng, SHA-256 và lời ghi nguồn nằm ở **một chỗ**: `app/src/shared/stockfish.json` (app và script cùng đọc), mỗi hệ điều hành một gói (`builds`, khóa `win32-x64`, `linux-x64`, `darwin-x64`, `darwin-arm64`, `android-arm64`; macOS dùng chung một gói cho hai loại chip). Gói được chọn là bản **`universal`** của hệ đó: một file chạy trên mọi CPU cùng loại và tự chọn đường nhanh nhất lúc chạy, nên app không phải hỏi CPU. Máy không có gói nào khớp (ví dụ Linux ARM) thì thẻ không hiện và bot không có. Đổi phiên bản thì sửa file đó rồi chạy lại `npm run setup:stockfish` và test của crate.

**Muốn bỏ khỏi bản đóng gói** (gói nhẹ đi khoảng 75–80 MB, người chơi tự tải khi cần): xóa mục `engines/stockfish` trong `app/electron-builder.yml`, dòng `stageStockfish` trong `scripts/dist.mjs`, các dòng của nó trong `scripts/lib/appimage.mjs` (`must`) và `app/e2e/packaged.mjs`.

## Cài và tìm

| Ai | Làm gì |
|---|---|
| Người chơi | Thẻ Stockfish (`StockfishCard` trong `PikafishCard.tsx`) → `engine:command` với `engine: 'stockfish'` → bộ cài dùng chung `app/src/main/pikafish.ts` (`EngineInstaller`): tải (hủy được), kiểm SHA-256, gọi `chess-host --install-stockfish <file> --into <thư mục>` để giải nén, đặt vào `<userData>/engines/stockfish/` |
| Bản đóng gói | `scripts/dist.mjs` → `stageStockfish(target, …)`: gói của **hệ điều hành đích** tải một lần vào `target/downloads/` (kiểm SHA-256 mỗi lần dùng), `chess-host --install-stockfish <file> --into <dir> --for <win32|linux|darwin|android>` giải nén, rồi electron-builder chép vào `resources/engines/stockfish/` |
| Người phát triển | `npm run setup:stockfish` (thêm `-- --archive <file .zip hoặc .tar.gz>` nếu đã tải sẵn) → `engines/stockfish/`, đã gitignore |

- `chess_stockfish::install` tự đọc `.zip` (Windows) và `.tar.gz` (Linux): bộ đọc zip viết tay trong `crates/stockfish/src/install.rs` (nén bằng `flate2`, kiểm CRC-32), không gọi chương trình ngoài. Nó chỉ lấy đúng ba file theo tên: chương trình của hệ điều hành đang chạy, `Copying.txt`, `AUTHORS`. Tên khác trong gói bị bỏ qua, nên gói hỏng không ghi được ra ngoài thư mục. Nó chạy thử engine rồi mới đổi tên file vào chỗ; chương trình được lưu dưới tên `stockfish.exe` / `stockfish`.
- Host tìm ở các đường dẫn `--stockfish <file>` (nhận nhiều lần; app truyền vào: bản kèm trong gói trước, rồi bản người chơi tự tải). Không có tham số nào thì tìm ở `FOG_CHESS_STOCKFISH`, rồi `engines/stockfish/` của repo. Như Pikafish, nó **tìm lại mỗi lần được hỏi** cho tới khi thấy (`crates/host/src/engines.rs`, `Installed`), nên cài xong là dùng được, không phải mở lại app.
- `chess_stockfish::install_for(archive, into, System)` lấy chương trình của hệ điều hành khác mà không chạy thử; `install` là bản cho máy đang chạy, có chạy thử. `System` có `Windows`, `Linux`, `MacOs` (một file chạy trên cả hai loại chip) và `Android`; iOS không chạy được engine nào.
- **Bản Linux cần glibc 2.35 trở lên** (Ubuntu 22.04; đọc từ file ELF của bản phát hành, 27/12/2026). Trên máy cũ hơn chương trình không khởi động: host bỏ bot `stockfish` khỏi danh sách (cờ vua vẫn có `fsf`, `alphabeta`), và thẻ ở Cài đặt ghi "có sẵn trong app, nhưng không chạy được trên máy này" (`engineStanding` trả `idle`).
- `FOG_CHESS_STOCKFISH_DIR` đổi thư mục cài của app (e2e dùng).

## Chơi được gì

Chỉ **cờ vua không sương**, đúng luật, trên bàn 8x8: `chess_stockfish::plays` hỏi `chess_fsf::is_chess`. Hàm đó dịch biến thể sang `variants.ini` của Fairy-Stockfish rồi so với các dòng của cờ vua (hằng `CHESS_RULES` trong `crates/fsf/src/config.rs`), cùng cách với `is_xiangqi` của Pikafish. Khác một dòng nào là từ chối: sương, mai phục, bản đồ, quân lạ, cách thắng khác, lặp thế hay 50 nước khác, bàn khác 8x8.

Được chấp nhận:

- `standard` trong danh sách biến thể;
- cờ vua ghép từ menu (`classic` trên `square-8`, id `classic-square-8`);
- **Chess960** (`classic+shuffle` trên `square-8`): nhập thành kiểu Chess960 (`UCI_Chess960`, quyền nhập thành viết bằng chữ cột của Xe);
- ván chấp quân và ván mở từ một thế cờ. Thế thiếu vài loại quân thì các dòng của loại đó được bỏ khỏi cả hai phía trước khi so.

`BrainInfo.variants` của bot liệt kê `standard`, `classic-square-8`, `classic_shuffle-square-8`; giao diện chỉ mời bot ở các ván đó. Host kiểm lại trên biến thể thật khi mở ván.

Hai điều `is_chess` không so mà xét **theo từng thế** khi viết FEN (`Placement` trong `crates/stockfish/src/notation.rs`), vì chúng phụ thuộc chỗ quân đứng:

- **Quyền nhập thành** lấy từ `view.unmoved`. Thế có quyền nhập thành mà cờ vua không biết (Vua không ở hàng cuối, Xe không cùng hàng) thì bị từ chối.
- **Tốt đi hai ô**: core cho Tốt chưa đi đi hai ô; cờ vua cho Tốt ở hàng 2 (hàng 7). Hai điều chỉ trùng khi mọi Tốt chưa đi đứng ở hàng xuất phát, nên thế nào khác đi thì bị từ chối.

Stockfish **tự thoát** khi nhận FEN nó không hiểu (không có Vua, Tốt ở hàng cuối…). `Placement::check` từ chối các thế đó trước. Engine vẫn chết giữa chừng thì được mở lại một lần; hỏng nữa thì `alphabeta` chơi nốt ván (`StockfishBrain::fell_back`).

Bot theo ván từng nước (`Session::follow`), nên engine biết thế nào đã lặp và đếm đúng 50 nước.

## Độ khó

Stockfish có sẵn tùy chọn giảm sức `UCI_LimitStrength` + `UCI_Elo` (1320 tới 3190). Ba mức thấp dùng nó; hai mức cao chơi hết sức.

| Mức | `UCI_Elo` | Nghĩ mỗi nước | Elo đo được (thang của game) | Ghi trên thẻ |
|---|---|---|---|---|
| 1 | 1320 (thấp nhất engine cho phép) | 100 ms | 1475 ± 89 | ≈ 1500 |
| 2 | 1700 | 200 ms | 1960 ± 86 | ≈ 1950 |
| 3 | 2200 | 300 ms | 2290 ± 89 | ≈ 2300 |
| 4 | không giới hạn | 0,5 giây | thắng `fsf` mức 4 95,8% | > 2850 |
| 5 | không giới hạn | 1,5 giây | | > 2850 |

Mức 1 của `stockfish` vì thế đã mạnh hơn người mới chơi nhiều (gần bằng `alphabeta` mức 3); người mới nên chọn `alphabeta` mức 1–2. Thẻ mức lấy số từ `LEVEL_ELO.stockfish` (`app/src/renderer/src/shared/lib/logic.ts`). Cách đo ở [bots.md](bots.md#elo-của-các-mức) và [bots.md](bots-measured.md#stockfish-đấu-các-bot-khác).

Mức 6 "Bất công" ở cờ vua không sương dùng `stockfish` mức 5 khi đã cài (trước `fsf`).

## Máy chấm

`chess-host` chọn máy chấm cho mỗi thế theo thứ tự: Pikafish (cờ tướng, khi có), Stockfish (cờ vua, khi có), Fairy-Stockfish (biến thể nó chơi được), rồi tìm kiếm của `alphabeta`. Response nói ai đã chấm (`by: "stockfish"`), giao diện ghi "Máy chấm: Stockfish.". Phân tích ván tốn 150 000 nút mỗi thế, phòng học 700 000 nút; trước mỗi lần chấm, bộ nhớ của engine được xóa (`Engine::forget`), nên cùng thế ra cùng điểm.

## Test

`crates/stockfish/tests/engine.rs` và `crates/host/tests/stockfish.rs` cần engine; thiếu thì in lời báo và qua, trừ khi `FOG_CHESS_STOCKFISH_REQUIRED` được đặt (`npm run check` đặt nó khi đã cài bằng `npm run setup:stockfish`). Test quan trọng nhất: `the_engine_and_the_core_agree_on_legal_moves` so tập nước của engine (`go perft 1`) với core trên 1 200 thế của cờ vua và Chess960. Danh sách ở [testing.md](../dev/testing-brain.md#stockfish-cratesstockfishtests).
