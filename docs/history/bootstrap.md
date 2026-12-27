# Lịch sử: bootstrap (14/12/2026)

Nhật ký và các quyết định của giai đoạn bootstrap (phase 12.0 → 12.7). File này chỉ để tra cứu: không cần đọc mỗi phiên. Trạng thái hiện tại nằm ở `docs/progress.md`.

Các chỗ ghi "CLAUDE.md mục N" dùng **số mục cũ** của CLAUDE.md lúc bootstrap. Sau đó CLAUDE.md đã được tách: mục 2 và 5 (quy tắc làm việc, quy tắc bất biến) vẫn ở CLAUDE.md; mục 3 → `docs/dev/environment.md`; mục 11 và 13 → `docs/dev/testing.md`; mục 14 (bẫy đã biết) → `.claude/rules/*.md`; mục 4, 8, 10 → `docs/architecture.md`; mục 15 → `docs/roadmap/`.

## Nhật ký

### Phase 12.0 — Môi trường (14/12/2026) — XONG

- `git init`: tạo repo mới (chưa có commit nào, user tự commit).
- Tạo `.gitignore`, `.gitattributes`, `package.json` gốc, `rustfmt.toml`, `rust-toolchain.toml` (ghim `1.100.1`), `scripts/doctor.mjs`, `scripts/lib/proc.mjs`.
- `npm run doctor` → exit 0, không có ✗:
  - Node v24.22.0, npm 11.19.1, git 2.53.0
  - rustc 1.100.1, cargo 1.100.1, toolchain `1.100.1-x86_64-pc-windows-msvc` (theo `rust-toolchain.toml`)
  - `cargo build` crate rỗng trong `target/.doctor/`: biên dịch và link được
  - MSVC C++ tools: `D:\Microsoft Visual Studio\2022\Community`
  - Thư mục project ghi được
  - ⚠ `cargo` chưa có trong `PATH` của terminal đang mở (rustup vừa cài); script tự dùng `%USERPROFILE%\.cargo\bin`.

### Phase 12.1 — `chess-core` + data (14/12/2026) — XONG

- Workspace Cargo (`resolver = "3"`, edition 2024, `members = ["crates/*"]`), crate `crates/core`, 8 file quân và 3 file biến thể trong `data/`.
- `cargo test -p chess-core` → 53 test pass, 0 fail (notation 7, data 16, movegen 11, game 10, fog 9).
  - Perft trên `open`: d1 = 20, d2 = 400, d3 = 8902, d4 = 197742 (đúng con số ở CLAUDE.md 13.1).
  - Số nước ban đầu: `fog` 20, `open` 20, `fantasy-fog` 22. Dragon ở d4 bàn trống: 35 nước; Mage: 21.
  - Sương lúc bắt đầu `fog`: mỗi bên 32 ô `Fog`, 0 quân địch nhìn thấy.
- `cargo fmt --all --check` → pass. `cargo clippy --workspace --all-targets -- -D warnings` → pass.

### Phase 12.2 — `chess-data`, `chess-brain`, `chess-host`, `chess-cli` (14/12/2026) — XONG

- `cargo test --workspace` → 84 test pass, 0 fail (core 53, data 7, brain 10, host 14).
- `cargo fmt --all --check` → pass. `cargo clippy --workspace --all-targets -- -D warnings` → pass.
- `npm run host:smoke` → pass: Hello (protocol 1), ListVariants, ListBrains, GetView trước NewGame (Error), NewGame (64 ô, 32 ô sương, 20 nước, 0 quân địch), MakeMove e2e4 (ply 2, không lộ nước bot), nước sai (Error), dòng rác (Error id 0), GetView, đóng stdin → host thoát code 0.
- Selfplay 200 ván (`chess-cli selfplay --a greedy --b random --games 200`, release, seed 1):
  - `fog`: +198 −2 =0, tỉ lệ điểm **99.0%**, trung bình 22.9 ply (ngưỡng ≥ 95%).
  - `fantasy-fog`: +200 −0 =0, 100.0%, trung bình 14.1 ply.
  - `open`: +198 −2 =0, 99.0%, trung bình 22.9 ply. Trùng với `fog` vì greedy chỉ chấm điểm ô đích của nước đi, mà các ô đó luôn nhìn thấy được, nên sương không đổi quyết định của nó.
- `chess-cli perft --variant open --depth 4` → 20, 400, 8902, 197742 (0.03 s ở release).
- `chess-cli list`, `show fantasy-fog` chạy đúng. `play` thử bằng stdin nối ống (tự thoát khi hết input): chỉ in view của người chơi, hết ván thì lộ bàn.

### Phase 12.3 — Type TS và khung app (14/12/2026) — XONG

- `npm run gen:types` → 17 type trong `app/src/shared/protocol/` cộng `index.ts`. Field `Option` ra đúng dạng `field?: T` (không có `| null`).
- `npm run setup` → cài xong phụ thuộc của app, tạo `app/package-lock.json`. Phiên bản: electron 45.7.0, electron-vite 6.0.0, vite 8.4.3, @vitejs/plugin-react 6.3.1, react và react-dom 19.3.1, typescript 5.9.3, vitest 5.1.2, @types/node 24.19.5 (chỉ một bản trong cây), @types/react 19.3.3, @types/react-dom 19.3.0.
- `npm run check` → pass cả 7 bước: fmt, clippy, cargo test, type đồng bộ (18 file), tsc main/preload, tsc renderer, vitest (17 test).
- `npm --prefix app run build` → có `out/main/index.js`, `out/preload/index.js`, `out/renderer/` (index.html + assets). `out/preload/index.js` là CJS: dòng đầu là `let electron = require("electron");`.

### Phase 12.4 — UI chơi được (14/12/2026) — XONG

- `npm run check` → pass 7 bước (84 test Rust, 17 test vitest).
- `npm run e2e` → pass trên Windows, không cần `--no-sandbox`: app nối được host, ván `fantasy-fog` có 64 ô, 32 ô sương, 3 token quân custom, góc trên trái là a8; chọn e2 hiện 2 chấm đích; đi e2-e4 thì hai ô được tô và bot đã đáp; không có `.error`, không có lỗi console.
- Đã xem ảnh `app/e2e/out/01-new-game.png` và `03-after-move.png`: bàn hiện đúng, sương phủ 4 hàng trên, Mage và Dragon hiện token chữ M/D, ô e2 và e4 được tô vàng sau nước đi, sương mở thêm theo đường chéo của Tượng và Dragon (a6, b5, e5, h5).
- `npm run dev` **chưa được chạy thử** (lệnh không tự kết thúc, CLAUDE.md mục 2). Phần chỉ có ở dev là nạp trang từ dev server và nới CSP cho React fast refresh; lần đầu mở dev mà cửa sổ trắng thì xem Console của DevTools.

### Phase 12.5 — Đóng gói cho Windows (14/12/2026) — XONG

- `npm run dist` → exit 0. Không gặp lỗi symlink của `winCodeSign`, nên **không** phải đặt `toolsets` hay bật Developer Mode.
- Kết quả trong `app/dist/`:
  - `FogChess-0.1.0-portable.exe`: **105.6 MB**.
  - `win-unpacked/`: 358.9 MB, có `resources/bin/chess-host.exe` (0.74 MB), `resources/data/pieces/` (8 file), `resources/data/variants/` (3 file), `resources/app.asar` (0.6 MB).
- `app.asar` chỉ chứa `out/main`, `out/preload`, `out/renderer` và `package.json`: không có `node_modules`, không có bản copy host của dev.
- `node scripts/host-smoke.mjs --bin app/dist/win-unpacked/resources/bin/chess-host.exe --data app/dist/win-unpacked/resources/data` → pass cả 10 bước.
- **Chưa mở file `.exe` đã đóng gói** (cửa sổ không tự đóng, CLAUDE.md mục 2). Phần chưa được máy kiểm là đoạn main process tìm `resources/bin` và `resources/data` khi `app.isPackaged`; binary và data ở đúng hai chỗ đó đã được smoke test ở trên.
- Bản Linux (`.AppImage`) chưa build: phải chạy `npm run dist` trên máy Linux.

### Phase 12.6 — Tài liệu (14/12/2026) — XONG

- Viết `README.md`, `docs/architecture.md`, `docs/protocol.md`, `docs/rules/game.md`, `docs/rules/pieces.md`, `docs/rules/fog.md`, `docs/roadmap/README.md` và `docs/roadmap/01…07-*.md` (mỗi file chép nguyên một mục của CLAUDE.md mục 15).
- Ví dụ dòng rác trong `docs/protocol.md` lấy từ output thật của host.

### Phase 12.7 — Thu gọn CLAUDE.md (14/12/2026) — XONG

- CLAUDE.md từ 443 dòng còn 253 dòng: mục 0 đổi thành "Bootstrap đã xong…"; mục 6–10, 12, 15 mỗi mục còn một dòng trỏ sang `docs/`; mục 1–5, 11, 13, 14 giữ nguyên (mục 4 chỉ thêm tên các script mới vào sơ đồ repo).
- Vòng kiểm tra cuối, sau khi cài lại bằng `npm ci` từ lockfile:
  - `npm run doctor` → exit 0 (1 cảnh báo về `PATH`, xem phase 12.0).
  - `npm run check` → pass 7 bước (84 test Rust, 17 test vitest).
  - `npm run host:smoke` → pass.
  - `npm run e2e` → pass; không còn process `chess-host` hay `electron` nào sót lại.

### Tổng kết bootstrap

Những gì chạy được:

- Lõi luật `capture_royal` với quân khai báo bằng TOML, sương mù, phong cấp, hòa theo giới hạn nước và hết nước, đầu hàng.
- 8 quân (6 quân chuẩn, Dragon, Mage) và 3 biến thể (`fog`, `fantasy-fog`, `open`).
- Bot `random` và `greedy`, chỉ nhận `PlayerView`.
- `chess-host` nói chuyện bằng JSON lines; `chess-cli` có `list`, `show`, `play`, `selfplay`, `perft`.
- App Electron chơi được với bot: chọn biến thể, màu, bot, seed; bàn cờ có sương, tô nước vừa đi, chọn phong cấp, đầu hàng.
- Bản đóng gói Windows: `app/dist/FogChess-0.1.0-portable.exe`, 105.6 MB.

Lệnh để chạy (ở thư mục gốc): `npm run dev` (chơi thử khi phát triển), `npm run check` (cổng kiểm tra), `npm run dist` (đóng gói). Bảng đầy đủ ở `README.md`.

Số đo:

| Việc | Kết quả |
|---|---|
| Perft `open` d1..d4 | 20, 400, 8902, 197742 |
| Số nước mở đầu | `fog` 20, `open` 20, `fantasy-fog` 22 |
| Selfplay greedy vs random, 200 ván, `fog` | +198 −2 =0, 99.0%, trung bình 22.9 ply |
| Selfplay greedy vs random, 200 ván, `fantasy-fog` | +200 −0 =0, 100.0%, trung bình 14.1 ply |
| Test | 84 test Rust, 17 test vitest, smoke host 10 bước, smoke UI |

## Quyết định

- **Tự cài phần mềm hệ thống**: user cho phép ngày 14/12/2026; CLAUDE.md mục 2, 3.3, 3.4 và 12.0 đã sửa theo.
- **Đã cài rustup** bằng `winget install --id Rustlang.Rustup -e` (rustup 1.29.3, không cần admin). Toolchain stable lúc cài là Rust 1.100.1. Máy đã có sẵn Node, Git và Visual Studio 2022 Community (có VC tools) nên không cài gì thêm.
- **Rust 1.100.1** mới hơn bản đã kiểm chứng ở CLAUDE.md 3.2 (1.97) nhưng cùng major và là stable hiện tại, nên ghim bản này.
- **Node 24.22** trên máy build (yêu cầu tối thiểu 22.12). `@types/node` vẫn theo Node bên trong Electron (mục 3.2), không theo Node của máy.
- **`scripts/lib/proc.mjs`**: gom phần chạy lệnh dùng chung cho mọi script (npm qua shell trên Windows, lệnh khác spawn trực tiếp, timeout). Nó tự thêm `~/.cargo/bin` vào `PATH` của process con khi `cargo` chưa có trong `PATH`, để script chạy được ngay trong terminal mở trước khi cài rustup.
- **`package.json` gốc chỉ khai báo script đã có file**: hiện mới có `doctor`. Các script còn lại ở CLAUDE.md mục 11 được thêm ở phase tạo ra chúng, để không có lệnh nào trỏ tới file chưa tồn tại.
- **Feature `ts` của `chess-core` khai báo ngay từ 12.1** (dependency `ts-rs` optional), vì các type đã mang `#[cfg_attr(feature = "ts", …)]`; không khai báo thì rustc cảnh báo `unexpected_cfgs`. Việc sinh type vẫn làm ở 12.3.
- **`VariantDef.win` là chuỗi**, `Variant::build` mới đổi sang enum `WinCondition`. Nhờ vậy `win = "checkmate"` báo lỗi rõ "not implemented yet (roadmap 01)" thay vì lỗi parse chung chung (quy tắc 5.6).
- **Id biến thể cho phép thêm dấu `-`** (`fantasy-fog`); id quân vẫn chỉ `[a-z0-9_]`.
- **Hàng setup từ chối số ô trống bằng 0** (ví dụ `"0"`), vì nó không phủ ô nào và gần như chắc chắn là gõ nhầm.
- **`GameState::new` kiểm tra hết nước ngay từ đầu**: bên Trắng không có nước nào thì ván hòa `no_moves` luôn.
- **Thêm vào API core** so với gợi ý ở mục 8: `movegen::destinations_from` (ô đích không nhân theo lựa chọn phong cấp, dùng cho tầm nhìn), `movegen::has_any_move`, `perft`, `Rng::index`, `Symmetry::expand`.
- **`MoveEvent` không derive `Serialize`** để không thể vô tình gửi nó qua giao thức (quy tắc 5.1).
- **Host vẫn sống khi không nạp được data** (`Host::without_data`): `Hello` vẫn trả lời, các request cần data trả `Error` kèm lý do, để UI hiện được nguyên nhân thay vì chỉ thấy process chết.
- **Bot trả nước sai hoặc không trả nước** thì host đi nước hợp lệ đầu tiên thay nó; nếu vẫn không được thì bot đầu hàng. Ván không bao giờ treo vì bot.
- **`NewGame` lỗi (biến thể hoặc bot lạ) thì giữ nguyên ván đang chơi.**
- **Thứ tự biến thể = thứ tự tên file** (`fantasy-fog`, `fog`, `open`).
- **Mô tả bot viết tiếng Việt ngay trong `chess-brain::AVAILABLE`** vì nó là chuỗi hiện trên UI (giống `description` của biến thể trong TOML). Thông báo lỗi của host và output của `chess-cli` là tiếng Anh.
- **`chess-brain::arena`** (`play_game`, `play_match`): trọng tài cho bot đấu bot, dùng chung cho `selfplay` và test "greedy thắng random ≥ 95%". Trọng tài giữ `GameState`, mỗi bot chỉ nhận view của mình.
- **`chess-host` đọc stdin theo byte** (`read_until`) rồi đổi sang UTF-8 kiểu lossy: dòng không phải UTF-8 được trả `Error` thay vì làm host thoát.
- **`chess-cli play` thoát khi stdin đóng (EOF)**, nên thử được bằng input nối ống mà không treo.
- **Test của `chess-data` ghi file tạm vào `target/tmp/`** (`CARGO_TARGET_TMPDIR`), không ghi ra ngoài project.
- **Script thêm ngoài danh sách ở CLAUDE.md mục 4**: `setup.mjs`, `dev.mjs`, `e2e.mjs`, `dist.mjs`. Lý do: npm scripts không được nối lệnh bằng `&&` (mục 3.5), nên mỗi lệnh nhiều bước là một file Node.
- **`check.mjs` chạy `tsc` và `vitest` bằng `node <file js của công cụ>`**, không qua `npm`/`npx`, để không cần shell và đường dẫn có khoảng trắng không bị cắt.
- **File config của vitest là `vitest.config.mts`**: để đuôi `.ts` thì Vite 8 cảnh báo "ESM syntax in a file loaded as CommonJS" vì `app/package.json` không có `"type": "module"`.
- **main trả lỗi dưới dạng `Response::Error`** thay vì để `ipcMain.handle` ném exception, nên renderer chỉ có một đường xử lý lỗi. Kênh IPC vẫn chỉ có `host:request`.
- **CSP**: bản build dùng `script-src 'self'`. Riêng dev server được thêm `'unsafe-inline'` bằng một plugin Vite chỉ chạy ở chế độ serve, vì React fast refresh chèn script inline.
- **Chặn mở cửa sổ mới và điều hướng** ra khỏi trang của app (`setWindowOpenHandler`, `will-navigate`).
- **Ô nhập seed** (tùy chọn) ở panel: để trống thì UI sinh seed ngẫu nhiên; nhập lại seed đang hiển thị thì bot chơi lại y như ván đó.
- **Chọn phong cấp** bằng một thanh nút ngay dưới bàn cờ (popup đẹp hơn để ở roadmap 06).
- **Chuỗi UI gom ở `app/src/renderer/src/strings.ts`.**
- **Renderer build không minify** (mặc định của electron-vite): file JS 586 kB, không đáng kể so với Electron, đổi lại stack trace đọc được.
- **Smoke test UI kiểm thêm**: số ô sương (32), số token quân custom (3), góc bàn (a8), 2 chấm đích của tốt e2, và lỗi console.
- **Cấu hình đóng gói ở `app/electron-builder.yml`** (`appId: com.fogchess.app`, `productName: Fog Chess`). `files` loại `out/.host/**`, và `dist.mjs` xóa `app/out/.host` cùng `app/dist` trước khi đóng gói.
- **Chưa có icon riêng**: gói dùng icon mặc định của Electron (phong cách hình ảnh thuộc roadmap 06).
- **`npm audit` báo 12 lỗ hổng (11 moderate, 1 high) ở `tar`, `glob`, `minimatch`**: đều là gói phụ thuộc của `electron-builder`, tức công cụ build, không nằm trong bản đóng gói. Đã chạy `npm audit fix` (không `--force`) nhưng không gỡ được cái nào. Chưa chạy `npm audit fix --force` vì nó đổi major của công cụ.
- **`scripts/lib/electron.mjs`**: `setup`, `dev` và `e2e` tự tải binary Electron khi thiếu. npm 11 trên máy này không chạy bước tải của gói `electron` lúc cài.
- **Tài liệu chia theo file**: đặc tả dữ liệu quân → `docs/rules/pieces.md`; biến thể, luật và bot → `docs/rules/game.md`; sương → `docs/rules/fog.md`; API core, app Electron và script → `docs/architecture.md`; giao thức → `docs/protocol.md`. Các file này mô tả code **như đã viết**, không chỉ chép đặc tả.
