# Roadmap 54 — nhật ký

Cấu trúc repo cho việc code cùng agent: tài liệu, rule, skill, hook, thư mục giao diện, lint. Đặc tả và cách hiểu của Claude: [docs/roadmap/54-cau-truc-repo-cho-agent.md](../roadmap/54-cau-truc-repo-cho-agent.md).

## Nhật ký

- **Roadmap 54** (30–31/12/2026, user yêu cầu, không cần chốt). Làm sau khi các phiên của roadmap 50–53 xong. Giao thức v44, file lưu `version` 15 không đổi; không sửa code Rust ngoài file test.
  - **Tài liệu** tách nguyên văn bằng script (so từng dòng, không dòng nào mất), sửa 126 liên kết và 60 chỗ nhắc "mục X". Nội dung không viết lại.
  - **Giao diện**: 157 file dời chỗ hoặc sửa import. Code không đổi, trừ các chỗ ESLint tìm ra.
  - **Prettier chạy một lần** trên toàn bộ TypeScript và script, nên lần commit này có nhiều dòng chỉ đổi cách xuống hàng.

## File nào đi đâu

| Trước | Nay |
|---|---|
| `docs/rules/game.md` | giữ luật chung; phần còn lại ở `rules-special.md`, `variants.md`, `variants-list.md`, `modes.md`, `players.md`, `commander.md`, `match.md` |
| `docs/rules/bots.md` | thêm `bots-fog.md`, `bots-search.md`, `bots-measured.md` |
| `docs/rules/pieces.md` | thêm `abilities.md`, `pieces-list.md`, `pieces-sources.md` |
| `docs/rules/map.md`, `fog.md`, `fsf.md` | thêm `map-boards.md`, `fog-leaks.md`, `fsf-variants.md` |
| `docs/protocol.md` | thêm `protocol-messages.md`, `protocol-types.md`, `protocol-types-variant.md`, `protocol-online.md`, `protocol-history.md` |
| `docs/architecture.md` | giữ tổng quan; API ở `core-api.md`, `crates.md`; app ở `app.md`, `app-renderer.md` |
| `docs/dev/testing.md` | thêm `testing-core.md`, `testing-games.md`, `testing-data.md`, `testing-brain.md`, `testing-host.md` |
| `.claude/rules/rust.md` | thêm `rust-moves.md`, `rust-games.md`, `rust-compose.md`, `bots.md`, `engines.md` |
| `.claude/rules/app.md` | thêm `app-board.md`, `app-setup.md`, `app-online.md`, `app-study.md`, `e2e.md` |
| `renderer/src/{App,MainMenu,Boundary}.tsx` | `app/` |
| `renderer/src/logic.ts`, `settings.ts`, `clocks.ts`, `sound.ts`, `transport.ts`, `synergy.ts`, `prepare.ts`… | `shared/lib/` |
| `renderer/src/Board.tsx`, `PieceIcon.tsx`, `pieces.ts`, `art.ts`, `QuestIcon.tsx`, `SynergyPanel.tsx`… | `shared/board/` |
| `renderer/src/strings.ts`, `*Strings.ts` | `shared/i18n/` |
| các trang và bảng khác | `features/{setup,match,online,ladder,club,study,quest,library,window,settings}/` |

## Lỗi tìm ra khi làm

- `StudyTrain.tsx`: hẹn giờ trả lời của bên kia có thể đọc `doc` cũ khi sách vừa đổi (ESLint `react-hooks/exhaustive-deps`); nay đọc bản mới nhất.
- `crates/host/tests/puzzles.rs` đọc `drills.ts` theo từng dòng: Prettier ngắt một lời gọi thành nhiều dòng thì test vẫn qua mà kiểm sai màu của thế Philidor. Nay đọc theo từng lời gọi `drill(…)`.
- Hook chặn lệnh không tự kết thúc lúc đầu bắt nhầm lệnh chỉ nhắc tới tên đó trong dấu nháy; nay chỉ xét lệnh thật sự chạy.

## Kiểm tra khi xong

| Lệnh | Kết quả (31/12/2026, Windows 10) |
|---|---|
| `npm run check` | qua cả 7 bước trong 587 giây: 1 447 test Rust (bằng số trước khi sửa), không test nào bị bỏ qua; 556 test vitest (43 file) |
| `npm run host:smoke` | qua (giao thức 44) |
| `npm run e2e` | qua cả 10 file, 180 bước; đã xem ảnh của menu Esc, trận Phiêu lưu, chuẩn bị ván, thư viện quân, xếp hạng |
| Hook | `guard.mjs`: 14 trường hợp đúng; `format-edited.mjs`: định dạng đúng file `.mjs`, `.rs`, bỏ qua đầu vào hỏng |
| Lint mới | thử import ngược chiều (ESLint) và đọc file, mở thread trong `chess-core` (clippy): đều bị chặn |

- **Test cũ phải sửa**: `crates/host/tests/puzzles.rs` (đường dẫn và cách đọc `drills.ts`); `facedown.rs`, `hexagons.rs`, `races.rs` của `chess-core` khai là được dùng thread hay đọc file. Không đổi điều kiện kiểm nào.
- **Chưa chạy**: Linux; đóng gói (`app/dist/` vẫn là bản ngày 30/12/2026).
