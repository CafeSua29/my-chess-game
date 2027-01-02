# Roadmap 41 — nhật ký

Các việc còn lại: bàn tròn thật cho 2, 3, 4 người; cờ tròn thời xưa (`circular`, `byzantine`); bot `fsf` chơi trong sương; công cụ đo Elo của bot với người; hướng Obscuro đã thử, không dùng

Đặc tả và việc để lại: [docs/roadmap/41-viec-con-lai-5.md](../roadmap/41-viec-con-lai-5.md).

## Nhật ký

- **Roadmap 41 — các việc còn lại, đợt 5** (24/12/2026, user yêu cầu "làm nốt các việc để lại của roadmap 40 đi", không cần chốt), giao thức v35, file lưu `version` 11, PGN `Edition` 40:
  - Bàn tròn thật: hình học `Geometry::Round`, bốn bàn `round-18`, `round-22`, `round-18-3`, `round-20-4` cho 2, 3, 4 người, ghép được với các cách chơi. Biến thể mới `circular`, `byzantine` (cờ tròn thời xưa) với hai quân Tốt vòng.
  - Trang Thống kê đo được Elo của từng mức bot theo thang FIDE, chess.com hay lichess, khi người chơi ghi điểm của mình.
  - Bot `fsf` chơi được 6 biến thể trong sương (`fog`, `fantasy-fog`, `xiangqi-fog`, `crazyhouse-fog`, `hill-fog`, `race-fog`): `alphabeta` đoán bàn, engine chấm thêm từng bàn đoán. Cùng thời gian nghĩ, thắng `alphabeta` 58,0% (`fog`, 500 ván), 58,5% (`fantasy-fog`), 57,0% (`xiangqi-fog`), 73,3% (`hill-fog`), 81,7% (`race-fog`); `crazyhouse-fog` 55,0% ± 6,9, chưa kết luận được.
  - Hướng Obscuro đã làm thử: yếu hơn (43,0% trên `fog`, 200 ván), không dùng.
  - Trang Hướng dẫn vẽ bàn lục giác, Tam Quốc, bàn tròn đúng hình (trước đây thành lưới chữ nhật); danh sách bản đồ cuộn riêng.
  - → `docs/roadmap/41-viec-con-lai-5.md`

## Quyết định

- **Roadmap 41, cách làm** (24/12/2026): bàn tròn là một `Geometry` mới, không phải lưới có lỗ: mọi bước đi hỏi `Variant::step`, nên quân nào chỉ cần kề, thẳng, chéo thì chơi được ngay. Fairy-Stockfish trong sương là người chấm của `alphabeta` (`trait Judge`), chỉ nhận bàn đoán; điểm hai bên mỗi bên một nửa vì chỉ tin engine thì yếu hơn. Một thay đổi của bot chỉ được giữ khi thắng bot cũ **ở cùng thời gian nghĩ**: so ở cùng số nút là không công bằng với cách làm nào tốn thêm thời gian ngoài số nút. Hướng Obscuro không qua được phép thử đó nên không có trong code.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 41 (24/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 879 giây (máy đang chạy nhiều việc khác): 1 019 test Rust, 93 test sinh type, không test nào bị bỏ qua, 291 test vitest |
| `npm run host:smoke` | qua (giao thức 35, 82 biến thể, `fsf` chơi 23 biến thể và mở được ván `fog`) |
| e2e | qua `smoke.mjs`, `boards.mjs`, `club.mjs`, `online.mjs`: 108 bước. Ảnh đã xem: `20-fsf`, `boards/30`, `33`, `club/18a` |
| Bot mới đấu `alphabeta`, cùng 600 ms mỗi nước | `fog` 58,0% (500 ván), `fantasy-fog` 58,5% (200), `xiangqi-fog` 57,0% (200), `crazyhouse-fog` 55,0% (200, chưa kết luận được), `hill-fog` 73,3% (120), `race-fog` 81,7% (120) |
| Bot `fsf` trong game đấu `alphabeta` trên `fog` | mức 4: +95 −65 (59,4% ± 7,6); mức 1: +27 −33 (ngang nhau trong sai số); mức 2, 3, 5 chưa đo |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,6 MB (chưa mở thử bản đóng gói) |

## Cách hiểu của Claude (đổi được)

- **Roadmap 41, cách hiểu của Claude** (đổi được; `docs/roadmap/41-viec-con-lai-5.md`):
  - Trên bàn tròn, "tiến" là đi vào tâm, qua tâm rồi đi ra tới mép đối diện; Tốt phong cấp ở mép đó.
  - Bàn tròn bốn người mỗi bên chỉ có 12 quân, trong đó 4 Tốt, vì mỗi người chỉ có 5 trong 20 múi.
  - Bot `fsf` trong sương không tự chơi mà chấm các bàn `alphabeta` đoán; Elo ghi trên thẻ ở đó là của `alphabeta`.
  - ~~Hai luật của cờ Byzantine chưa có: thắng khi đối thủ chỉ còn Vua; hai Tốt cùng bên chặn nhau thì bị bỏ khỏi bàn.~~ Xong ở roadmap 43.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chỉ user làm được, từ roadmap 41**: ghi điểm FIDE, chess.com hay lichess của mình ở trang Thống kê rồi chơi các ván tính hạng với bot (khoảng 30 ván mỗi mức thì số đo mới dùng được); thử một phòng online giữa hai mạng khác nhau (ví dụ wifi và 4G).
- **Chơi thử roadmap 41 bằng tay**: một ván trên `Bàn tròn 18 múi · 2 người` và một ván trên `Bàn tròn · 4 người`; `circular` hoặc `byzantine`; `fog` với bot `fsf`.
