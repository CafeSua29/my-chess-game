# Kiến trúc

## Tổng quan

```
┌──────────── Electron ────────────┐   stdin/stdout JSON lines   ┌──────── chess-host (Rust) ────────┐
│ renderer (React)                 │                             │ Host (authority)                  │
│   chỉ thấy Snapshot ──IPC──► main ── spawn ─────────────────────►│   Match: GameState = sự thật      │
│   window.chess.request(req)      │   HostClient: id → Promise  │   Brain(bot) ← view_for(bot)      │
│                                  │   dòng có peer ⇄ cửa sổ net │   trả về Snapshot(view_for(màu))  │
│ cửa sổ net ẩn (WebRTC, MQTT) ◄───┘                             │   Room: chủ phòng và khách        │
└──────────┬───────────────────────┘                             └───────────────────────────────────┘
           │ WebRTC DataChannel (tín hiệu qua MQTT công khai, mã hóa bằng mã phòng)
           ▼
   app của khách (không chạy ván, chỉ gửi request và nhận Snapshot của màu mình)
```

Trên Android và iOS không có Electron: trang web của Capacitor tự làm phần của main, host là process con (Android) hay một luồng trong app (iOS). Xem [app-mobile.md](app-mobile.md).

Vì sao thiết kế như vậy:

- **Process riêng thay cho WASM hay napi**: bot chạy native và đa luồng, không phải build addon cho từng phiên bản Electron, debug bằng cách pipe JSON, server sau này dùng lại `Host`. Đổi lại, phải build `chess-host` trên đúng hệ điều hành đích.
- **Board kiểu mailbox** (`Vec<Option<Piece>>`, bàn tới 16x16): ưu tiên rõ ràng và đúng. Engine nhanh (bitboard) làm riêng ở roadmap 02 và phải so khớp perft với core.
- **Type TypeScript sinh từ Rust bằng ts-rs** để hai phía không bao giờ lệch nhau.
- **Authority + PlayerView có ngay từ bản offline**: lên online (roadmap 07) chỉ thêm lớp truyền tải. Không có server: chess-host của máy tạo phòng là authority, khách nối thẳng vào bằng WebRTC. Chi tiết: [protocol-online.md](protocol-online.md), mục "Chơi online".

## Các crate

| Crate | Thư mục | Vai trò | Phụ thuộc |
|---|---|---|---|
| `chess-core` | `crates/core` | Luật thuần: quân, ô địa hình, biến thể, movegen, địa hình động, trạng thái ván, view. Không I/O | `serde`, `toml`, `ts-rs` (tùy chọn) |
| `chess-data` | `crates/data` | Đọc `data/` thành `Catalog` đã validate | `chess-core`, `chess-quest` |
| `chess-quest` | `crates/quest` | Hành trình PvE (roadmap 51): `Run` (đường đi, đội quân, di vật, thuốc, trang bị, cửa hàng, trại, sự kiện), `battle::compose` dựng ván của một trận. Thuần như core: không I/O, mọi số ngẫu nhiên từ seed của lượt chơi | `chess-core`, `serde`, `toml`, `ts-rs` (tùy chọn) |
| `chess-brain` | `crates/brain` | `trait Brain`, bot `random`, `greedy`, `alphabeta` (dựng thế từ view, tìm kiếm, lượng giá), trọng tài `arena` | `chess-core` |
| `chess-fsf` | `crates/fsf` | Bot `fsf` (roadmap 05): dịch biến thể sang `variants.ini` của Fairy-Stockfish, view sang FEN, chạy engine như process UCI riêng | core, brain |
| `chess-pikafish` | `crates/pikafish` | Bot `pikafish` (roadmap 47): nhận ra đúng luật cờ tướng, chạy Pikafish như process UCI riêng, giải nén bản phát hành | core, brain, fsf (lớp `Engine`), `sevenz-rust2` |
| `chess-stockfish` | `crates/stockfish` | Bot `stockfish` (27/12/2026): nhận ra đúng luật cờ vua và Chess960, chạy Stockfish chính thức như process UCI riêng, giải nén bản phát hành (`.zip`, `.tar.gz`) | core, brain, fsf (lớp `Engine`), `flate2` |
| `chess-host` | `crates/host` | `Host` (authority: ván đấu bot hoặc phòng online), giao thức, danh sách nước, đồng hồ, lưu ván, vòng lặp stdio | core, data, quest, brain, fsf, pikafish, stockfish, `serde_json` |
| `chess-embed` | `crates/embed` | `chess-host` dưới dạng thư viện C cho app iOS (roadmap 59): mở vòng lặp stdio của host trên một luồng, gửi và nhận từng dòng | `chess-host` |
| `chess-cli` | `crates/cli` | `list`, `show`, `play`, `selfplay`, `perft`, `fsf`, `elo`, `puzzles`, `finds`, `retag`, `appraise`, `tiers` | các crate trên, `clap` |

`chess-core` không đọc file, không in ra stdout, không dùng thread, đồng hồ hay random toàn cục. Dữ liệu vào dạng `&str`, ngẫu nhiên dùng `Rng` với seed truyền vào. Cùng seed thì cùng kết quả.

## Cây thư mục

```
crates/            các crate ở bảng trên; module nào làm gì: core-map.md
data/              pieces/ traits/ tiles/ variants/ modes/ boards/ puzzles/ lessons/ openings/ endgames/ quest/ (*.toml), games/<biến thể>/ (*.pgn, kho ván)
engines/           ba engine do script tải về (gitignore)
app/src/main/      process chính của Electron: host, online, xếp hạng, engine, cửa sổ
app/src/preload/   cầu nối window.chess, window.net
app/src/mobile/    phần của main cho Android và iOS, chạy ngay trong trang (app-mobile.md)
app/android/, app/ios/   hai project gốc: plugin `FogChess`, cấu hình Capacitor
app/src/shared/    dùng ở mọi process: kênh IPC, type; protocol/ SINH TỰ ĐỘNG
app/src/renderer/net/   cửa sổ mạng ẩn (WebRTC, MQTT)
app/src/renderer/src/   giao diện: app/ → features/<tên>/ → shared/ (chỉ import theo chiều mũi tên)
app/e2e/           test trên app thật
app/art/           hình SVG gốc của quân cờ (chess/, heads/); npm run gen:art đọc từ đây
scripts/           lệnh npm của repo, lib/ là phần dùng chung
docs/              tài liệu, mục lục ở index.md
AGENTS.md          hướng dẫn chung cho mọi agent viết code; CLAUDE.md chỉ nhập nó (@AGENTS.md)
.github/workflows/ apple.yml: build và thử bản macOS, iOS trên máy Mac của GitHub, bấm tay mới chạy
.claude/           quy tắc, quy trình cho agent và cấu hình của Claude Code
.cursor/rules/     SINH TỰ ĐỘNG từ .claude/rules: Cursor gắn vào file đang sửa một dòng trỏ tới rule của nó
.gemini/           settings.json bảo Gemini CLI đọc AGENTS.md (mặc định nó chỉ đọc GEMINI.md)
.vscode/           định dạng khi lưu, clippy, ESLint trong VS Code
```

`.claude/` có bốn phần. `rules/` và `skills/` là Markdown thường, agent nào cũng đọc được; phần tự động chỉ có ở Claude Code, agent khác làm tay theo `AGENTS.md`:

- `rules/`: quy tắc và bẫy; Claude Code **tự nạp** khi đọc hay sửa file khớp `paths` của nó, agent khác đọc theo bảng ở `AGENTS.md`. Cursor có `.cursor/rules/<tên>.mdc` cho mỗi rule: cùng các đường dẫn (viết thành `globs`, đã bung `{a,b}`) và một dòng bảo đọc rule đó; `npm run gen:rules` sinh lại, `docs:check` báo khi lệch.
- `skills/`: quy trình nhiều bước, Claude Code gọi bằng `/tên`: `finish`, `add-content`, `change-protocol`, `measure-bot`, `roadmap`.
- `hooks/` (chỉ Claude Code): `guard.mjs` chặn sửa tay type sinh tự động và chặn chạy lệnh không tự kết thúc; `format-edited.mjs` định dạng file vừa sửa.
- `settings.json`: các lệnh kiểm tra chạy không cần hỏi, và khai báo hook. Cài đặt riêng của từng máy ở `settings.local.json` (gitignore).

## Script

Mọi script là Node (`.mjs`), chạy được trên cả Windows và Linux. Chỉ `npm`/`npx` đi qua shell; `cargo`, `node` và binary của project được spawn trực tiếp với tham số dạng mảng.

| File | Lệnh npm | Việc |
|---|---|---|
| `scripts/doctor.mjs` | `doctor` | Kiểm tra môi trường, in bảng ✓/✗ |
| `scripts/setup.mjs` | `setup` | `npm ci` (có lockfile) hoặc `npm install` cho `app/` |
| `scripts/check.mjs` | `check` | Cổng "xong": tài liệu, định dạng, lint, clippy, test, type đồng bộ, hình quân đồng bộ, tsc, vitest ([dev/testing.md](dev/testing.md)) |
| `scripts/lint.mjs` | `lint`, `format` | Prettier và ESLint cho `app/`, `scripts/`, hook; `format` ghi lại những gì sửa được |
| `scripts/check-docs.mjs` | `docs:check` | Liên kết, neo, mục lục, kích thước của tài liệu; `CLAUDE.md` chỉ nhập `AGENTS.md`; `.cursor/rules/` khớp `.claude/rules/` |
| `scripts/gen-rules.mjs` | `gen:rules` | Xóa và sinh lại `.cursor/rules/` từ `.claude/rules/` |
| `scripts/gen-types.mjs` | `gen:types` | Xóa và sinh lại `app/src/shared/protocol/` |
| `scripts/gen-piece-art.mjs` | `gen:art` | Sinh `app/src/renderer/src/shared/board/glyphs.ts` từ các hình SVG trong `app/art/` (phép tính đường nét ở `scripts/lib/svg-path.mjs`) |
| `scripts/games-library.mjs` | — | Làm kho ván đi kèm game (`data/games/<biến thể>/NN.pgn`): cờ tướng từ một thư mục trang ván dạng DhtmlXQ (`lib/games-xiangqi.mjs`, tên tiếng Việt ở `lib/xiangqi-names.json`), cờ vua từ các file PGN của Lichess (`--variant standard`, `lib/games-chess.mjs`); nhờ `chess-host` bản release đi lại từng ván ([rules/study.md](rules/study.md#kho-ván)) |
| `scripts/build-engine.mjs` | `build:engine` | `cargo build -p chess-host` (`--release` nếu truyền) |
| `scripts/host-smoke.mjs` | `host:smoke` | Nói chuyện với host thật qua stdin/stdout |
| `scripts/dev.mjs` | `dev` | Build host debug rồi `electron-vite dev` (không tự kết thúc) |
| `scripts/e2e.mjs` | `e2e` | Build host và app rồi chạy `app/e2e/smoke.mjs`, `club.mjs`, `boards.mjs`, `play.mjs`, `study.mjs`, `learn.mjs`, `online.mjs`, `ladder.mjs`, `quest.mjs`, `window.mjs`, `mobile.mjs` (mỗi file tối đa 360 giây); `npm run e2e -- club` chỉ chạy file được nêu |
| `scripts/e2e-android.mjs` | `e2e:android` | Build APK debug rồi chạy `app/e2e/android.mjs` trên điện thoại hay máy ảo đang nối |
| `scripts/e2e-ios.mjs` | `e2e:ios` | Chỉ trên Mac: build cho simulator, mở app, chụp ảnh |
| `scripts/dist.mjs` | `dist` | Build release, lấy Stockfish và Pikafish của hệ điều hành đích (`stageStockfish`, `stagePikafish`; gói tải một lần vào `target/downloads/`), đóng gói cho hệ điều hành đang chạy rồi mở thử gói bằng `app/e2e/packaged.mjs`; `-- --linux` trên Windows làm bản AppImage và `.deb` bằng build chéo, `-- --win --linux` làm cả ba (`docs/dev/environment.md`, mục "Đóng gói"); `--mac`, `--android`, `--ios`: [dev/packaging.md](dev/packaging.md) |
| `scripts/lib/cross.mjs` | — | Build chéo từ Windows: tải Zig, cargo-zigbuild, squashfs-tools-ng, rcodesign vào `target/tools/`, biên dịch `chess-host` cho Linux và macOS |
| `scripts/lib/mac.mjs`, `zip.mjs` | — | Ghép và ký ad-hoc `Fog Chess.app` trên Windows, nén zip có quyền file và liên kết của Unix, đọc lại để kiểm |
| `scripts/lib/phone.mjs`, `android.mjs`, `apk.mjs`, `ios.mjs` | — | Bản điện thoại: dựng trang và `capacitor sync`; tìm Android SDK, NDK; build và kiểm APK; thư viện host và `xcodebuild` cho iOS |
| `scripts/lib/fsf-build.mjs` | — | Biên dịch Fairy-Stockfish cho macOS, Android (không có bản chính thức), đúng commit của bản đang dùng |
| `scripts/lib/appimage.mjs` | — | Ghép file AppImage trên Windows từ thư mục `linux-unpacked` (đặt quyền file, viết squashfs, đọc lại để kiểm) |
| `scripts/lib/deb.mjs` | — | Ghép gói `.deb` từ `linux-unpacked`, trên cả hai hệ điều hành (roadmap 50); đọc lại để kiểm |
| `scripts/lib/linux.mjs` | — | Phần chung của hai gói Linux: quyền file, biểu tượng, mục trong menu |
| `scripts/lib/download.mjs` | — | Tải file kèm kiểm SHA-256, giải nén zip (dùng bởi `fsf.mjs`, `cross.mjs`) |
| `scripts/lib/proc.mjs` | — | Hàm chạy lệnh dùng chung (`run`, `runTogether`, `toolEnv`, `repoRoot`) |
| `scripts/lib/electron.mjs` | — | Tải binary Electron khi thiếu (dùng bởi `setup`, `dev`, `e2e`) |
| `scripts/setup-pikafish.mjs` | `setup:pikafish` | Tải Pikafish cho repo (để phát triển; `-- --archive <file>` dùng gói đã tải); `scripts/lib/pikafish.mjs` là phần dùng chung |
| `scripts/setup-stockfish.mjs` | `setup:stockfish` | Tải Stockfish 19 cho repo (để phát triển; `-- --archive <file>` dùng gói đã tải); `scripts/lib/stockfish.mjs` là phần dùng chung |
| `scripts/lib/fsf.mjs` | — | Tải Fairy-Stockfish 14.0.1 XQ (kiểm SHA-256) cùng giấy phép vào `engines/fairy-stockfish/` (dùng bởi `setup`, `check`, `e2e`, `dist`, `doctor`, `host:smoke`) |
