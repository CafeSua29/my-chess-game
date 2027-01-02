# Roadmap 44 — nhật ký

Cờ úp cho mọi loại cờ: cách chơi `facedown`, biến thể `xiangqi-facedown`, `standard-facedown`; bot chia quân úp nhiều lần rồi lấy trung bình

Đặc tả và việc để lại: [docs/roadmap/44-co-up.md](../roadmap/44-co-up.md).

## Nhật ký

- **Roadmap 44 — cờ úp cho mọi loại cờ** (25/12/2026, user yêu cầu "game hiện tại chưa có luật cờ úp (cho tất cả các loại cờ…), làm luôn cho tôi", không cần chốt), giao thức v37, file lưu `version` 12, PGN `Edition` 43:
  - Quân của mỗi bên (trừ Vua, Tướng) xáo rồi đặt úp, đi như quân vốn đứng ở ô đó, đi xong nước đầu thì lật. Cách chơi `facedown` ghép với mọi loại cờ, mọi bàn, mọi cách chơi khác; hai biến thể `xiangqi-facedown`, `standard-facedown`; thẻ "Cờ úp" ở màn hình chọn ván.
  - Không ai biết quân úp là gì, kể cả chủ của nó; chỉ người ăn biết mình đã ăn gì. Phòng online xáo lại mỗi ván và không gửi số xáo.
  - Bot `alphabeta` chia những quân còn lại xuống dưới các quân úp nhiều lần rồi lấy trung bình (`docs/rules/bots-fog.md`, mục "Cờ úp").
  - → `docs/roadmap/44-co-up.md`, luật ở `docs/rules/facedown.md`

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 44 (25/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 662 giây (máy đang chạy việc khác): 1 070 test Rust, 95 test sinh type, không test nào bị bỏ qua, 383 test vitest |
| `npm run host:smoke` | qua (giao thức 37, 84 biến thể). Một lần quá hạn 30 giây khi chạy cạnh phép đo bot; chạy lại ba lần đều qua |
| e2e | qua `smoke.mjs` (70 bước, 238 giây, vẫn **sát hạn 240**), `club.mjs` (18), `boards.mjs`, `online.mjs` (28), `ladder.mjs` (19). Bước mới: ván úp ở cờ tướng, cờ vua và shogi trong sương. Ảnh đã xem: `boards/36` tới `42`, `28b`, `50` |
| Bot | `alphabeta` thắng `greedy` 40/40 ở cả cờ vua úp và cờ tướng úp, 36/40 ở cờ vua úp trong sương; số lần chia đổi từ 16 xuống 8 theo số đo (`docs/rules/bots-fog.md`, mục "Cờ úp") |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,7 MB (chưa mở thử bản đóng gói) |

Lỗi cũ tìm ra khi xem ảnh, đã sửa: con số trên quân trong tay (`.hand-count`) nằm dưới hình quân, nên ở shogi bị che mất.

## Cách hiểu của Claude (đổi được)

- **Roadmap 44, cách hiểu của Claude** (đổi được; `docs/roadmap/44-co-up.md`):
  - Sĩ, Tượng đã lật đi được khắp bàn; Tướng vẫn ở trong cung.
  - Ăn một quân úp thì chỉ người ăn biết đó là quân gì, bên mất quân không được báo.
  - Quân vừa lật mà làm hở Vua của mình thì Vua bị ăn là thua, kể cả ở ván chiếu hết.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 44 bằng tay**: thẻ "Cờ úp", một ván cờ tướng úp và một ván cờ vua úp; cách chơi "Cờ úp" với bàn janggi hay shogi; một phòng online cờ úp.
