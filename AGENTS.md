# AGENTS.md — Fog Chess

Game cờ vua chạy offline, đấu với bot, có **sương mù**, **mai phục** và **quân tùy biến** khai báo bằng TOML. Lõi luật và bot viết bằng **Rust**; giao diện là **Electron + React + TypeScript**. Electron chạy Rust như một process riêng (`chess-host`) và trao đổi JSON lines qua stdin/stdout. Sau này có chơi online.

File này là hướng dẫn chung cho mọi agent viết code (Claude Code, Codex, Cursor, Gemini CLI, Antigravity…); `CLAUDE.md` chỉ nhập nó bằng dòng `@AGENTS.md`, Gemini CLI đọc nó qua `.gemini/settings.json`. Nó cố ý ngắn vì phiên nào cũng nạp nó. Mọi tài liệu có trong mục lục `docs/index.md`: **chỉ đọc file liên quan tới việc đang làm.**

## Bắt đầu phiên

1. Đọc `docs/progress.md`: trạng thái hiện tại và mục "Đang chờ user".
2. Làm roadmap nào thì đọc file của nó trong `docs/roadmap/`.
3. Tra `docs/index.md` để tìm đúng file luật; sắp viết code thì đọc `docs/core-map.md` (việc đó làm ở đâu, các điểm duy nhất phải đi qua).

## Skill

Mỗi skill là một quy trình ở `.claude/skills/<tên>/SKILL.md`. Claude Code gọi bằng `/<tên>`; agent không có lệnh đó thì đọc file ấy rồi làm theo từng bước.

| Khi | Gọi |
|---|---|
| Sắp báo xong một việc | `/finish` |
| Thêm, sửa quân, ô, biến thể, cách chơi, bàn, câu đố, bài học | `/add-content` |
| Đổi type của giao thức, đổi thứ làm ván lưu cũ ra khác | `/change-protocol` |
| Sửa bot, đo sức bot | `/measure-bot` |
| Mở, làm tiếp, kết thúc một roadmap | `/roadmap` |

## Mục tiêu sản phẩm

1. Chơi offline với bot, cài nhanh và nhẹ: Windows một file cài đặt `.exe` (chọn được thư mục cài, không cần admin), Linux một file `.AppImage`, macOS một file `.zip` hay `.dmg`, Android một file `.apk`, iOS (chỉ build được trên Mac).
2. Sương mù: mỗi bên chỉ thấy những ô quân mình đi tới được.
3. Quân và biến thể là dữ liệu (Dragon, Mage…); sau này thêm kỹ năng/phép.
4. Mai phục (giấu quân bằng một hành động tốn nước đi) và bản đồ (vật cản, địa hình tĩnh và động, portal, bàn từ 8x8 tới 16x16, bàn lục giác, bàn tròn…), cùng 412 quân (cờ tướng, shogi, makruk, cờ cổ, fairy chess, quân lấy cảm hứng từ game cờ roguelike, quân riêng).
5. Bot mạnh dần: greedy → alpha-beta → bot chơi trong sương.
6. Online sau này: authority + `PlayerView` có từ bản offline, lên online chỉ thay lớp truyền tải.

## Quy tắc làm việc (agent thường chạy khi không có người)

- **Tự làm tiếp** khi quyết định nằm trong tài liệu hoặc có cách mặc định hợp lý. Ghi quyết định nhỏ vào `docs/progress.md`, mục "Quyết định".
- **Được tự cài phần mềm hệ thống** (user cho phép 14/12/2026): thiếu công cụ build thì cài bằng trình cài chính thức (`winget`, `rustup-init`, `apt`…) rồi dùng luôn, không cần hỏi; ghi vào progress đã cài gì, bằng lệnh nào. Chỉ dừng khi lệnh cài cần quyền admin mà phiên không có: khi đó ghi lệnh chính xác cho user.
- **DỪNG và báo user** (ghi lý do vào progress, mục "Đang chờ user") khi:
  - gặp mục ghi **CẦN CHỐT VỚI USER**;
  - việc cần xóa hoặc ghi file **ngoài thư mục project** (ngoại lệ: cài công cụ như trên, và cache do công cụ tự quản lý: `~/.cargo`, `~/.rustup`, cache của npm, Electron, electron-builder, Playwright);
  - một lỗi đã thử sửa 3 cách khác nhau vẫn không qua.
- **Git**: không commit, không push; user tự làm.
- Không tắt test, không đổi ngưỡng cho dễ pass, không `#[ignore]` hay `.skip`.
- Code và comment tiếng Anh. Tài liệu trong `docs/` và chuỗi giao diện tiếng Việt.
- **Code tối thiểu mà đúng**: không viết phỏng đoán, không phòng thủ thừa, không thêm tính năng ngoài yêu cầu, dùng lại code có sẵn trước khi viết mới. Đọc `.claude/rules/clean-code.md` trước khi viết code.
- **Không dùng lệnh không tự kết thúc để kiểm tra**: `npm run dev`, mở app đã đóng gói, `chess-cli play`. Kiểm bằng test, `host:smoke`, `e2e`; lệnh có nguy cơ treo thì đặt timeout.
- **Mọi việc của dự án (build, test, e2e, đo bot) chạy ở mức ưu tiên Normal** (user chốt 01/01/2027), kể cả khi chạy nền hay máy đang bận: không hạ xuống `BelowNormal`, `Idle`, không dùng `start /low`, `nice`. Cần chừa CPU thì bớt số luồng.
- Cài gói npm **luôn kèm phiên bản**; TypeScript giữ ở `~5.9.3`. Lockfile và `rust-toolchain.toml` là file của repo.
- **Nhiều phiên agent có thể cùng làm trong repo**: thấy file đổi mà không phải mình đổi thì đừng hoàn tác, hỏi phiên kia trước khi ghi (Claude Code: `ListAgents`, `SendMessage`); không hỏi được thì hỏi user.
- **Hook của `.claude/hooks/` chỉ chạy trong Claude Code.** Agent khác tự giữ hai việc nó làm: không sửa tay `app/src/shared/protocol/` (sinh từ Rust bằng `npm run gen:types`), và định dạng code vừa sửa (`npm run format`, `cargo fmt --all`).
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
crates/quest  chess-quest  hành trình PvE thuần
crates/brain  chess-brain  trait Brain, bot random, greedy, alphabeta, arena
crates/{fsf,pikafish,stockfish}   ba engine GPL-3, mỗi engine một process UCI riêng
crates/host   chess-host   Host (authority), protocol.rs, vòng lặp stdio
crates/embed  chess-embed  host dưới dạng thư viện C, cho app iOS
crates/cli    chess-cli    công cụ: list | show | play | selfplay | perft | elo | tiers…
data/         *.toml: quân, tộc hệ, ô, biến thể, chế độ, bàn, câu đố, bài học, khai cuộc, tàn cuộc, hành trình
app/          Electron: src/main, src/preload, src/shared (protocol/ SINH TỰ ĐỘNG), src/renderer
              src/mobile, android/, ios/: bản điện thoại, dùng chung giao diện (docs/app-mobile.md)
              renderer/src: app/ (khung) → features/<tên>/ → shared/{board,lib,i18n}/
scripts/      *.mjs gọi từ package.json gốc
docs/         tài liệu, mục lục ở docs/index.md
.claude/      rules/ (quy tắc theo vùng code), skills/, hooks/, settings.json
.cursor/      rules/ SINH TỰ ĐỘNG từ .claude/rules; .gemini/ là cấu hình của Gemini CLI
```

## Lệnh (chạy ở thư mục gốc)

| Việc | Lệnh |
|---|---|
| **Cổng "xong"** | `npm run check` |
| Định dạng, lint TypeScript (kiểm / sửa) | `npm run lint` / `npm run format` |
| Kiểm tài liệu | `npm run docs:check` |
| Kiểm tra môi trường | `npm run doctor` |
| Cài phụ thuộc app | `npm run setup` |
| Sinh type TS từ Rust | `npm run gen:types` |
| Sinh `.cursor/rules/` sau khi thêm rule hay đổi `paths` | `npm run gen:rules` |
| Smoke test host / giao diện | `npm run host:smoke` / `npm run e2e` |
| Test bản Android trên thiết bị đang nối | `npm run e2e:android` |
| Đóng gói (theo OS đang chạy; thêm `--` rồi `--win --linux --mac --android --ios` để chọn) | `npm run dist` |
| Test Rust | `cargo test --workspace` |
| Bot đấu bot | `cargo run --release -p chess-cli -- selfplay --a greedy --b random --games 200` |
| Perft | `cargo run --release -p chess-cli -- perft --variant open --depth 4` |

Terminal mở trước khi cài rustup chưa có `cargo` trong `PATH`; các lệnh `npm run …` tự xử lý.

## Quy tắc theo vùng code

Quy tắc và bẫy theo vùng code nằm ở `.claude/rules/`. Claude Code **tự nạp** rule khi đụng tới file khớp `paths` của nó; Cursor được nhắc đọc rule qua `.cursor/rules/` (sinh từ `paths`, không sửa tay); agent khác **đọc các rule của vùng sắp sửa trước khi sửa**. Sắp sửa một vùng mà chưa thấy rule của nó thì tự đọc.

| Vùng | Rule |
|---|---|
| Mọi code | `clean-code.md` |
| `crates/`, `data/` | `rust.md`, `design-principles.md`; nước đi `rust-moves.md`, luật ván `rust-games.md`, ghép ván `rust-compose.md` |
| Bot, engine | `bots.md`, `engines.md` |
| Host, view, type dùng chung | `protocol.md` |
| `app/` | `app.md`, `react.md`; bàn cờ `app-board.md`, chuẩn bị ván `app-setup.md`, online và xếp hạng `app-online.md`, phòng học `app-study.md`, e2e `e2e.md` |
| `scripts/` | `scripts.md` |
| Tài liệu | `docs.md` |

## Giữ tài liệu gọn

- Không thêm đặc tả, bẫy hay nhật ký vào file này, và không viết gì thêm vào `CLAUDE.md`. Bẫy mới → file rule của vùng code đó. Đặc tả → `docs/`, có dòng trong `docs/index.md`. Quy trình nhiều bước → skill. Ý tưởng mới → `docs/roadmap/README.md`, mục "Ý tưởng chưa xếp lịch".
- `docs/progress.md` chỉ giữ việc đang làm. Xong một roadmap thì chuyển nhật ký của nó sang `docs/history/<roadmap>.md`, để lại một dòng tóm tắt.
