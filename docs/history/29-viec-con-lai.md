# Roadmap 29 — nhật ký

Các việc còn lại: cờ ăn hết để thắng (`antichess`, cách chơi `giveaway`), Fairy-Stockfish cho `janggi`, `antichess`, `extinction`, bot đấu bot nhiều người, nhập ván của chương trình khác, âm lượng, chạm giữ quân, bỏ khe 1 pixel ở bàn 9×10

Đặc tả và việc để lại: [docs/roadmap/29-viec-con-lai.md](../roadmap/29-viec-con-lai.md).

## Nhật ký

- **Roadmap 29 — các việc còn lại** (22/12/2026, user yêu cầu "làm nốt các việc còn lại/chưa làm đi", không cần chốt), giao thức v25:
  - **Cờ ăn hết để thắng**: luật `lose_all`, biến thể `antichess` (perft trùng số công bố, tập nước trùng Fairy-Stockfish), cách chơi `giveaway` ghép với mọi loại cờ; bot hiểu luật (`alphabeta` thắng `greedy` 40/40).
  - **Fairy-Stockfish** chơi `janggi` bằng janggi có sẵn của nó (bỏ lượt, hai Tướng đối mặt, tính điểm), `antichess`, `extinction`: 17 biến thể.
  - **Bot đấu bot ba người trở lên** (`selfplay`); `alphabeta` trong sương với ba người: hai cách tìm kiếm thử đều thắng ít hơn cách cũ, giữ cách cũ.
  - **Nhập ván của chương trình khác**: tên biến thể của họ, FEN chữ lạ và kiểu Shredder, nước viết bằng ô, WXF của cờ tướng.
  - **Giao diện**: thanh âm lượng, bỏ khe 1 pixel ở bàn 9×10, chạm giữ quân để xem thẻ quân.
  - → `docs/roadmap/29-viec-con-lai.md`

## Quyết định

- **Roadmap 29, cách làm** (22/12/2026): `lose_all` là một `WinCondition` mới chứ không phải `capture_all` + cờ: mọi chỗ hỏi "ván kết thúc thế nào" phải xét nó (`Variant::has_no_royal()` gom hai luật không có quân royal). Fairy-Stockfish chơi `janggi` bằng biến thể có sẵn chỉ khi biến thể của mình trùng hẳn (`FsfVariant.builtin`), còn lại vẫn từ chối kèm lý do. `alphabeta` trong sương với hơn hai người giữ cách chấm như `greedy` vì hai cách tìm kiếm đo được đều yếu hơn.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 29 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 349 giây: 765 test Rust (và 85 test sinh type), không test nào bị bỏ qua, 86 file sinh tự động khớp, `tsc` sạch, 252 test vitest. Fairy-Stockfish bắt buộc (`FOG_CHESS_FSF_REQUIRED=1`): so tập nước 6 240 thế trong 28 biến thể, khớp hết |
| `npm run host:smoke` | qua ở mức ưu tiên thường (giao thức 25, 72 biến thể, `ListModes` 27 phần, `fsf` 17 biến thể có `janggi`, `antichess`, `extinction`); bước mới: `giveaway` xung đột với `fog`, `drops` |
| `npm run e2e` | qua cả `smoke.mjs`, `club.mjs` và `online.mjs` (83 bước) ở mức ưu tiên thường; bước mới: không có khe giữa các hàng ô ở `xiangqi`, chạm giữ Xe mở thẻ quân, 21 thẻ cách chơi. Đã xem ảnh `09-xiangqi.png` (bàn liền, không vạch tối) và `42-settings.png` (thanh âm lượng) |
| Bot | `antichess`: `alphabeta` đấu `greedy` 40/40, `greedy` đấu `random` 95%; `three-kingdoms-fog` ba người, 300 ván: cách cũ 83 ván thắng, hai cách tìm kiếm 64 và 75 (giữ cách cũ). Số đầy đủ ở `docs/rules/bots.md` |

## Cách hiểu của Claude (đổi được)

- **Roadmap 29, cách hiểu của Claude** (đổi được; `docs/roadmap/29-viec-con-lai.md`):
  - `antichess`: Tốt chỉ phong thành Hậu, Xe, Tượng, Mã (lichess cho phong cả Vua); hết nước là thắng.
  - ~~Nhập ván Chess960: nhập thành từ ô khác ô thường thì báo lỗi.~~ Xong ở roadmap 32.
  - ~~`alphabeta` trong sương với ba người trở lên vẫn chơi như `greedy`.~~ Roadmap 32: tính thêm quân bị ăn lại.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 29 bằng tay**: `antichess` với bot, "Ăn hết để thắng" ghép với "Quân tùy biến", `janggi` với bot Fairy-Stockfish (bỏ lượt khi hơn điểm), dán một ván cờ tướng WXF vào "Nhập PGN/FEN", kéo thanh âm lượng, chạm giữ quân trên màn hình cảm ứng.
