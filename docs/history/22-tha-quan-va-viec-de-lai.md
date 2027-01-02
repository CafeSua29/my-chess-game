# Roadmap 22 — nhật ký

Thả quân (`[drops]`: `crazyhouse`, `crazyhouse-fog`, `shogi`, `minishogi`), cờ đam không Vua (`draughts-10`, `checkers`), Benedict, đếm nước của makruk, bot hiểu đích và tay quân, Fairy-Stockfish cho 5 biến thể nữa

Đặc tả và việc để lại: [docs/roadmap/22-tha-quan-va-viec-de-lai.md](../roadmap/22-tha-quan-va-viec-de-lai.md).

## Nhật ký

- **Roadmap 22 — thả quân và các việc để lại** (20–21/12/2026, user yêu cầu "làm nốt các việc chưa làm đi", không cần chốt), giao thức v17:
  - Thả quân (`[drops]`): quân bị ăn vào tay bên ăn và thả lại được; tay đối thủ bị giấu khi có gì bị che, thả trong sương chỉ vào ô đang thấy. Biến thể `crazyhouse`, `crazyhouse-fog`, `shogi` (đủ luật thả), `minishogi`; cách chơi `drops`.
  - Cờ đam không Vua (`win = "capture_all"`, `max_capture`): `draughts-10`, `checkers`, 4 quân họ `draughts`; số nước khớp số công bố. Benedict (`benedict`, cũng là cách chơi). Đếm nước của makruk (`[counting]`, lý do hòa `counting`). Circe theo luật gốc (quân tái sinh coi như chưa đi).
  - Bot: hiểu đích, quân trong tay, bắt buộc ăn, ăn phụ, Benedict; trong sương tự tính tay địch. Bot mới thắng bản cũ 71,2% ở `ultima`, 66,2% ở `checkers-10` (40 ván mỗi biến thể); `race-fog` chưa hơn.
  - FSF: thêm `crazyhouse`, `shogi`, `minishogi`, `hill`, `three-check` (14 biến thể), đếm nước của makruk; so tập nước 5 640 thế, khớp hết.
  - Giao diện: khung tay quân trên thanh người chơi (bấm hoặc kéo), số đếm nước, chữ cho các luật, mục "Thả quân" trong Hướng dẫn.
  - → `docs/roadmap/22-tha-quan-va-viec-de-lai.md`

## Quyết định

- **Roadmap 22, cách làm** (20/12/2026): nước thả là hành động, nên mọi code đã bỏ hành động ra khỏi nước đi trên bàn vẫn đúng. Thế cờ dựng bằng `GameState::from_setup`. Vua chỉ được thưởng tới gần đích khi quân địch đã vơi (`GOAL_ARMY`): thưởng đủ từ đầu thì bot thua nhiều hơn (đo ở `docs/rules/bots.md`).

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 22 (21/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass, 7 bước trong 647,0 s (máy bận việc khác): fmt, clippy, 553 test Rust (FSF bắt buộc chạy; mới: 22 trong `drops.rs`, 15 trong `classics.rs`, 8 trong `new_rules.rs`), 61 file type sinh khớp, tsc hai phía, 157 test vitest. 553 không tính 60 test sinh type ở bước 4; số 556 của roadmap 21 có lẽ đã tính cả chúng |
| `npm run host:smoke` | pass khi chạy một mình; giao thức 17, 62 biến thể, 322 quân, `ListModes` 22 phần, thả `N@e4`, sương không gửi tay đối thủ, `fsf` 14 biến thể. Chạy cùng lúc việc nặng khác thì có lần quá giới hạn 30 giây ở bước cuối (không đổi giới hạn) |
| `npm run e2e` | pass: `smoke.mjs` 64 ảnh (mới `50-hand-held.png` tới `54-draughts.png`), `online.mjs` 8 ảnh. Đã xem ảnh 25, 28b, 50–54; sửa hình quân đam quá nhỏ và câu chữ chú giải mâu thuẫn rồi chạy lại |

## Cách hiểu của Claude (đổi được)

- **Roadmap 22, cách hiểu của Claude** (đổi được; `docs/roadmap/22-tha-quan-va-viec-de-lai.md`, luật đầy đủ ở `docs/rules/game.md`):
  - Thả quân trong sương: chỉ vào ô đang thấy; không biết tay đối thủ. Thả trúng quân mai phục thì quân ở lại trong tay, quân kia lộ ra, mất lượt.
  - Crazyhouse: Tốt thả ở hàng 2 vẫn đi được hai ô; Xe thả ở góc không nhập thành được.
  - Benedict: chỉ quân vừa đi làm đổi phe, quân đổi phe không kéo theo quân khác; làm Vua đổi phe là thắng.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 22 bằng tay**: `crazyhouse` (bấm hoặc kéo quân trong tay), `shogi`, `draughts-10`, `benedict`, cách chơi "Thả quân" ghép với Sương mù.
