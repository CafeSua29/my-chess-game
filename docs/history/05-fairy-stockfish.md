# Lịch sử roadmap 05: Fairy-Stockfish

Xong 15/12/2026. Đặc tả gốc và việc để lại: [roadmap/05-fairy-stockfish.md](../roadmap/05-fairy-stockfish.md). Cách bot `fsf` chạy, bảng dịch và lý do từ chối: [rules/fsf.md](../rules/fsf.md).

## Đã làm

- **Crate mới `chess-fsf`** (`crates/fsf`):
  - `betza.rs`: bản chép bộ đọc Betza của FSF 14 (`from_betza`) và bộ viết (`to_betza`) có kiểm đọc lại.
  - `config.rs`: `fsf_variant` dịch một biến thể thành mục `[fc-<id>]` của `variants.ini`, hoặc trả mọi lý do không dịch được (tiếng Việt). Nhận ra tốt cờ vua, tốt cờ tướng, Tướng không đối mặt, vùng giới hạn nước đi, phong cấp kiểu tốt và kiểu shogi, nhập thành, luật bắt vua (extinction).
  - `notation.rs`: FEN dựng từ `PlayerView` (quyền nhập thành từ `unmoved`, ô bắt qua đường, đếm 50 nước), nước đi sang UCI và ngược lại.
  - `engine.rs`: process UCI (bắt tay `uci`, nạp `VariantPath`, `go perft 1`, `go movetime`/`go nodes`, đóng bằng `quit` rồi kill).
  - `brain.rs`: `FsfBrain` (cài `trait Brain`), `Session` (kiểm perft 1 ở thế ban đầu), lỗi giữa ván thì `alphabeta` chơi nốt.
- **Host**: `--fsf <file>`, `Host::with_fsf`; thử engine một lần khi cần; `ListBrains` thêm `fsf` với `BrainInfo.variants` (field tùy chọn mới, giao thức vẫn v7); `NewGame` từ chối biến thể `fsf` không chơi được, ván cũ giữ nguyên.
- **CLI**: lệnh `fsf [--variant <id>]` (bảng có/không kèm lý do, hoặc in ini); `selfplay` nhận `fsf` (`--movetime`, `--fsf-nodes`); `list` ghi đường dẫn engine; `play` với `--bot fsf`.
- **App**: main tìm binary (đóng gói: `resources/engines/fairy-stockfish/`; dev: `FOG_CHESS_FSF` hoặc `engines/` của repo) và truyền `--fsf`; danh sách bot làm mờ `fsf` ở biến thể nó không chơi, hiện dòng cảnh báo và khóa nút "Ván mới" (`brainSupports`); bản đóng gói chứa binary, `Copying.txt`, `SOURCE.txt`.
- **Script**: `scripts/lib/fsf.mjs` tải bản chính thức, kiểm SHA-256, ghi giấy phép và link mã nguồn. `setup`, `check`, `e2e`, `dist` gọi nó; `doctor` báo ✓/⚠; `host:smoke` thử `fsf` khi có binary; `check` chạy test Rust với `FOG_CHESS_FSF_REQUIRED=1`.
- **Test**: `crates/fsf/tests/config.rs` (12 test, không cần binary), `crates/fsf/tests/engine.rs` (5 test, so tập nước với core trên khoảng 3 480 thế), 3 test host, 1 test vitest, một bước e2e (ảnh 15).

## Quyết định

- **Binary chính thức, không build từ mã nguồn**: tải bản release `fairy_sf_14` và kiểm SHA-256 ghim trong script, nên máy nào cũng chạy đúng cùng một binary, không cần thêm công cụ build C++. Dùng bản *largeboard* (tới 12×10) vì `capablanca` (10×8), `xiangqi` (9×10), `courier` (12×8) cần bàn lớn hơn 8×8.
- **Giữ process riêng, không link** (GPL-3, đặc tả yêu cầu). Bản đóng gói kèm `Copying.txt` và `SOURCE.txt` (link mã nguồn đúng tag) cạnh binary.
- **Luôn sinh `variants.ini` từ TOML**, kể cả với cờ vua, cờ tướng, shogi: không dùng biến thể có sẵn của FSF. Luật vì thế đến từ dữ liệu như mọi nơi khác, và mỗi ván so perft 1 ở thế ban đầu để bắt chỗ dịch lệch (FSF im lặng bỏ qua tên biến thể lạ). Quân dùng kiểu có sẵn của FSF khi cách đi khớp hoàn toàn (FSF có giá trị quân đã chỉnh cho chúng), không thì `customPiece`.
- **Từ chối thay vì dịch gần đúng**: quân, luật hay tổ hợp mà FSF sinh nước khác core đều bị từ chối kèm lý do (quy tắc "không có dữ liệu im lặng"). `to_betza` đọc lại chuỗi bằng bản chép bộ đọc của FSF và từ chối khi không ra đúng tập bước.
- **Luật bắt vua** dịch thành `extinctionValue = loss` với quân royal là quân thường, tắt luật 50 nước và lặp thế của FSF (core không có hai luật đó ở `capture_royal`).
- **Tốt của FSF chỉ dùng khi cần** (đi 2 ô, nhiều lựa chọn phong cấp, hay phong cấp bắt buộc), vì lỗi tốt phong cấp tùy chọn đi ra ngoài bàn dưới 10 hàng. Bia của makruk vì thế là quân tùy biến phong cấp kiểu shogi.
- **File ini tạm**: ghi vào thư mục tạm của hệ điều hành (thư mục làm việc của engine) với tên ASCII, nạp rồi xóa ngay. Đường dẫn project hay thư mục người dùng có thể có chữ có dấu, mà FSF mở file bằng chuỗi hẹp.
- **Lỗi giữa ván thì `alphabeta` chơi nốt**: ván không bao giờ dừng vì engine ngoài (quy tắc "lỗi không làm crash"). Lỗi ghi ra stderr.
- **Thử engine một lần, khi cần** (`ListBrains` hoặc `NewGame` đầu tiên), không lúc host khởi động: `Hello` không phải đợi engine. Kết quả (danh sách biến thể hoặc lỗi) được nhớ đến khi host thoát.
- **`BrainInfo.variants` là field tùy chọn**, nên giao diện cũ vẫn đọc được: không tăng `PROTOCOL_VERSION`.
- **Giao diện làm mờ `fsf`** ở biến thể nó không chơi (không ẩn hẳn), để người chơi biết bot này có và vì sao không chọn được.
- **`check` tải binary và bắt test chạy thật** (`FOG_CHESS_FSF_REQUIRED=1`): đặc tả cho phép skip khi không có binary, nhưng nếu skip lặng lẽ thì test so tập nước có thể không bao giờ chạy. Mất mạng thì `check` vẫn qua, kèm cảnh báo. `dist` thì dừng khi thiếu FSF, để bản đóng gói luôn đủ.
- **Biến thể phủ quân** trong test (`coverage_variants`): 9 biến thể thử, mỗi biến thể 12 quân biểu diễn được, để tập nước của 121 quân đều được so với FSF chứ không chỉ quân của 8 biến thể trong catalog. Vua là `shah` (không nhập thành), vì lệnh `check` của FSF crash khi số Xe nhập thành khác 2.
- **Thời gian nghĩ 500 ms** (`PLAYER_TIME`, như `alphabeta`).

## Lỗi gặp khi làm

- `R4F` (mẫu thử Betza) hỏng vì khoảng cách 4 bị mang sang F; đổi thành `FR4`. Từ đó `to_betza` xếp nhóm có giới hạn sau nhóm không giới hạn.
- Dòng `promotionPieceTypes =` rỗng: chỉ ghi khi có quân.
- Quân dịch chuyển không có vector nên lọt qua kiểm tra, rồi lệch tập nước trên biến thể phủ quân: `bent` và `teleport` giờ bị từ chối trước vòng lặp vector.
- Lệnh `check` của FSF crash trên một biến thể phủ quân: dò ra `check_standard_castling` đọc Xe thứ hai không tồn tại. Nạp qua UCI thì không sao; biến thể thử đổi vua thành `shah`.
- Makruk lệch ở `3m2P1/8/4k3/p2pN2P/8/1r5R/2K1m3/1N6 w - - 1 72`: FSF sinh `g8g9`, `g8g9m` (tốt ở hàng cuối đi ra ngoài bàn 8 hàng). Xem quyết định "Tốt của FSF chỉ dùng khi cần".

## Số đo

- Tập nước FSF và core: test mặc định so khoảng 3 480 thế (300 mỗi biến thể catalog, 120 mỗi biến thể phủ quân). Chạy thử 1 000 / 400 thế: **11 600 thế trên 17 biến thể, khớp hết** (2,5 giây).
- 121 / 157 quân biểu diễn được; 8 / 21 biến thể.
- `fsf` đấu `alphabeta` (200 ms/nước, 20 ván mỗi biến thể): **không thua ván nào**, 149 thắng 11 hòa trong 160 ván. 100% ở `standard`, `open`, `capablanca`, `xiangqi`; 97,5% `courier`, `shogi-lite`; 92,5% `shatranj`; 85% `makruk`. Bảng đủ: [rules/bots-measured.md](../rules/bots-measured.md), mục "Kết quả đo".
- Bản đóng gói: 106,4 MB (trước roadmap 05: 105,8 MB); binary FSF 1,9 MB.

## Cách hiểu của Claude

User có thể đổi các điểm sau.

- `fsf` nghĩ 500 ms mỗi nước, ở sức mạnh tối đa. Nếu muốn bot dễ hơn thì FSF có `Skill Level` và `UCI_LimitStrength`/`UCI_Elo`; chưa làm.
- `fsf` đứng cuối danh sách, `alphabeta` vẫn là bot mặc định.
- Khi engine lỗi giữa ván, giao diện không báo gì: `alphabeta` chơi nốt, lỗi chỉ ghi ra stderr.
- Bản đóng gói luôn chứa FSF (thêm khoảng 2 MB).

## Chuyển từ `docs/progress.md` (27/12/2026)

### Cách hiểu của Claude (đổi được)

- **Roadmap 05, cách hiểu của Claude** (đổi được, chi tiết ở `docs/history/05-fairy-stockfish.md`, mục cuối):
  - `fsf` ở mức 4 (mặc định) nghĩ 500 ms mỗi nước ở sức mạnh tối đa; mức thấp hơn dùng `Skill Level` (roadmap 06).
  - `fsf` đứng cuối danh sách, `alphabeta` vẫn là bot mặc định; `fsf` bị làm mờ (không ẩn) ở biến thể nó không chơi.
  - Engine lỗi giữa ván thì `alphabeta` chơi nốt, giao diện không báo.
  - Chưa dùng FSF bên trong các lần đoán của bot trong sương (lý do ở `docs/rules/fsf.md`, mục "Chưa làm").

### Chơi thử bằng tay và việc chỉ user làm được

- **Phát hành bản đóng gói có Fairy-Stockfish** (roadmap 05): `app/dist/FogChess-0.1.0-setup.exe` (bản cài đặt từ 27/12/2026) chứa binary Fairy-Stockfish (GPL-3) cùng `Copying.txt` và `SOURCE.txt` (link mã nguồn đúng phiên bản). Đưa file này cho người khác là phân phối lại phần mềm GPL: giữ nguyên hai file đó. Claude không phải luật sư; nếu định phát hành công khai hay bán thì user nên tự xem lại điều khoản GPL-3. Không muốn kèm FSF thì bỏ mục `engines/fairy-stockfish` trong `app/electron-builder.yml` và bước `ensureFsf` trong `scripts/dist.mjs`; app vẫn chạy, chỉ thiếu bot `fsf`.
