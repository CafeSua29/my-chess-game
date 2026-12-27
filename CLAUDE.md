# CLAUDE.md — Fog Chess

Game cờ vua chạy offline, đấu với bot, có **sương mù**, **mai phục** và **quân tùy biến** khai báo bằng TOML. Lõi luật và bot viết bằng **Rust**; giao diện là **Electron + React + TypeScript**. Electron chạy Rust như một process riêng (`chess-host`) và trao đổi JSON lines qua stdin/stdout. Sau này có chơi online.

File này cố ý ngắn vì phiên nào cũng nạp nó. Chi tiết nằm ở các file trong bảng "Đọc khi cần": **chỉ đọc file liên quan tới việc đang làm.**

## Bắt đầu phiên

1. Đọc `docs/progress.md`: trạng thái hiện tại và mục "Đang chờ user".
2. Làm roadmap nào thì đọc file của nó trong `docs/roadmap/`.

## Mục tiêu sản phẩm

1. Chơi offline với bot, cài nhanh và nhẹ: Windows một file cài đặt `.exe` (chọn được thư mục cài, không cần admin), Linux một file `.AppImage`.
2. Sương mù: mỗi bên chỉ thấy những ô quân mình đi tới được.
3. Quân và biến thể là dữ liệu (Dragon, Mage…); sau này thêm kỹ năng/phép.
4. Mai phục (giấu quân bằng một hành động tốn nước đi) và bản đồ (vật cản, địa hình tĩnh và động, portal, bàn từ 8x8 tới 16x16, bàn lục giác, bàn tròn…), cùng 412 quân (cờ tướng, shogi, makruk, cờ cổ, fairy chess, quân lấy cảm hứng từ game cờ roguelike, quân riêng).
5. Bot mạnh dần: greedy → alpha-beta → bot chơi trong sương.
6. Online sau này: authority + `PlayerView` có từ bản offline, lên online chỉ thay lớp truyền tải.

## Quy tắc làm việc (Claude thường chạy khi không có người)

- **Tự làm tiếp** khi quyết định nằm trong tài liệu hoặc có cách mặc định hợp lý. Ghi quyết định nhỏ vào `docs/progress.md`, mục "Quyết định".
- **Được tự cài phần mềm hệ thống** (user cho phép 14/12/2026): thiếu công cụ build thì cài bằng trình cài chính thức (`winget`, `rustup-init`, `apt`…) rồi dùng luôn, không cần hỏi; ghi vào progress đã cài gì, bằng lệnh nào. Chỉ dừng khi lệnh cài cần quyền admin mà phiên không có: khi đó ghi lệnh chính xác cho user.
- **DỪNG và báo user** (ghi lý do vào progress, mục "Đang chờ user") khi:
  - gặp mục ghi **CẦN CHỐT VỚI USER**;
  - việc cần xóa hoặc ghi file **ngoài thư mục project** (ngoại lệ: cài công cụ như trên, và cache do công cụ tự quản lý: `~/.cargo`, `~/.rustup`, cache của npm, Electron, electron-builder, Playwright);
  - một lỗi đã thử sửa 3 cách khác nhau vẫn không qua.
- **Git**: không commit, không push; user tự làm.
- Không tắt test, không đổi ngưỡng cho dễ pass, không `#[ignore]` hay `.skip`.
- Code và comment tiếng Anh. Tài liệu trong `docs/` và chuỗi giao diện tiếng Việt.
- **Không dùng lệnh không tự kết thúc để kiểm tra**: `npm run dev`, mở app đã đóng gói, `chess-cli play`. Kiểm bằng test, `host:smoke`, `e2e`; lệnh có nguy cơ treo thì đặt timeout.
- Cài gói npm **luôn kèm phiên bản**; TypeScript giữ ở `~5.9.3`. Lockfile và `rust-toolchain.toml` là file của repo.
- **Một việc chỉ xong khi `npm run check` pass** và `docs/progress.md` đã cập nhật. Sửa hành vi nào thì sửa luôn tài liệu của nó trong `docs/`.

## Quy tắc bất biến

1. **Sương và quân mai phục không được rò rỉ.** Chỉ host giữ `GameState`. Mọi thứ gửi ra giao diện, cho bot hay lên mạng phải là `PlayerView` tạo bởi `chess_core::view_for`; nước hợp lệ của mỗi bên tính trên bàn bên đó tin. Mỗi thay đổi liên quan tới view phải có test chứng minh không rò rỉ.
2. **`chess-core` thuần**: không I/O, thread, đồng hồ, random toàn cục. Cùng seed thì cùng kết quả.
3. **Luật nằm trong Rust, giao diện chỉ hiển thị** `view.cells` và lọc `view.legal_moves`. Host luôn validate lại.
4. **Bot chỉ nhận `PlayerView`**; `trait Brain` không bao giờ nhận `GameState`.
5. **Quân, biến thể, bản đồ là dữ liệu**: thêm = thêm TOML + test. Chỉ sửa movegen khi cần một *kiểu* di chuyển mới. `#[serde(deny_unknown_fields)]`.
6. **Không có dữ liệu "im lặng"**: tính năng chưa cài thì báo lỗi rõ ràng.
7. **Giao thức là hợp đồng**: sửa type trên đường host ↔ giao diện thì chạy `npm run gen:types`; không tương thích thì tăng `PROTOCOL_VERSION` và sửa `docs/protocol.md`.
8. **Lỗi không làm crash**: trả `Response::Error`, host không panic.
9. **Số nguyên trong giao thức tối đa `u32`/`i32`.**

## Bản đồ repo

```
crates/core   chess-core   luật thuần: quân, biến thể, movegen, ván, view
crates/data   chess-data   đọc data/ thành Catalog đã validate
crates/brain  chess-brain  trait Brain, bot random, greedy, alphabeta, arena
crates/fsf    chess-fsf    bot fsf: Fairy-Stockfish (GPL-3) chạy process riêng qua UCI
crates/pikafish chess-pikafish bot pikafish: Pikafish (GPL-3, mạng phi thương mại), chỉ cờ tướng; kèm trong gói
crates/stockfish chess-stockfish bot stockfish: Stockfish chính thức (GPL-3), chỉ cờ vua; kèm trong gói
crates/host   chess-host   Host (authority), protocol.rs, vòng lặp stdio
crates/cli    chess-cli    list | show | play | selfplay | perft | fsf | elo | puzzles | finds | retag | appraise
data/         pieces/, tiles/, variants/, modes/, boards/, puzzles/, lessons/, openings/, endgames/ (*.toml)
engines/      Fairy-Stockfish, Pikafish, Stockfish do script tải về (gitignore)
app/          Electron: src/main, src/preload, src/renderer, src/shared/protocol (SINH TỰ ĐỘNG)
scripts/      *.mjs gọi từ package.json gốc
docs/         tài liệu (bảng dưới)
```

## Lệnh (chạy ở thư mục gốc)

| Việc | Lệnh |
|---|---|
| **Cổng "xong"** | `npm run check` |
| Kiểm tra môi trường | `npm run doctor` |
| Cài phụ thuộc app | `npm run setup` |
| Sinh type TS từ Rust | `npm run gen:types` |
| Smoke test host / giao diện | `npm run host:smoke` / `npm run e2e` |
| Đóng gói (theo OS đang chạy) | `npm run dist` |
| Test Rust | `cargo test --workspace` |
| Bot đấu bot | `cargo run --release -p chess-cli -- selfplay --a greedy --b random --games 200` |
| Perft | `cargo run --release -p chess-cli -- perft --variant open --depth 4` |

Terminal mở trước khi cài rustup chưa có `cargo` trong `PATH`; các lệnh `npm run …` tự xử lý.

## Đọc khi cần

| Khi | Đọc |
|---|---|
| Bắt đầu phiên | `docs/progress.md` |
| Chọn hoặc làm việc tiếp theo | `docs/roadmap/README.md`, rồi file `NN-*.md` tương ứng |
| Sửa luật, biến thể | `docs/rules/game.md` |
| Sửa bot, đo sức bot | `docs/rules/bots.md` |
| Đụng tới bot `fsf`, Fairy-Stockfish | `docs/rules/fsf.md` |
| Đụng tới bot `pikafish`, việc cài nó trong app | `docs/rules/pikafish.md` |
| Đụng tới bot `stockfish` (cờ vua), việc cài nó trong app | `docs/rules/stockfish.md` |
| Thêm hoặc sửa quân | `docs/rules/pieces.md` |
| Đụng tới tầm nhìn, view | `docs/rules/fog.md` |
| Đụng tới mai phục, hành động, va chạm với quân ẩn | `docs/rules/ambush.md` |
| Đụng tới cờ úp (`facedown`), quân thật của quân úp | `docs/rules/facedown.md` |
| Đụng tới ô địa hình, portal, vùng, địa hình động | `docs/rules/map.md` |
| Đụng tới bộ quân theo điểm, cấm quân, thế cờ, bàn của cờ khác | `docs/rules/prepare.md` |
| Đụng tới câu đố, luyện tập, hạng, xem lại ván, nhắn tin | `docs/rules/club.md` |
| Đụng tới phòng học, khai cuộc, kỳ phổ, cách ghi nước cờ tướng | `docs/rules/study.md` |
| Đụng tới tài khoản, xếp hạng, ghép trận online | `docs/rules/ladder.md` |
| Sửa giao thức host ↔ giao diện | `docs/protocol.md` |
| Cần API core, cấu trúc app, bảng script | `docs/architecture.md` |
| Thêm test, sửa `check.mjs`, cần con số perft | `docs/dev/testing.md` |
| Lỗi build, cài công cụ, nâng phiên bản, đóng gói | `docs/dev/environment.md` |
| Tra lý do một quyết định cũ | `docs/history/bootstrap.md` |

Quy tắc và bẫy theo vùng code nằm ở `.claude/rules/` và **tự nạp** khi đụng tới file khớp đường dẫn: `rust.md` (`crates/`, `data/`), `protocol.md` (host, view, type dùng chung), `app.md` (`app/`), `scripts.md` (`scripts/`, `package.json`). Nếu sắp sửa một vùng mà chưa thấy rule của nó thì tự đọc.

## Giữ tài liệu gọn

- Không thêm đặc tả, bẫy hay nhật ký vào file này. Bẫy mới → file rule của vùng code đó. Đặc tả → `docs/`. Ý tưởng mới → `docs/roadmap/README.md`, mục "Ý tưởng chưa xếp lịch".
- `docs/progress.md` chỉ giữ việc đang làm. Xong một roadmap thì chuyển nhật ký của nó sang `docs/history/<roadmap>.md`, để lại một dòng tóm tắt.
