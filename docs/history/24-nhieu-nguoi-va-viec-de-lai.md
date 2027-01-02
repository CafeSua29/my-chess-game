# Roadmap 24 — nhật ký

Trộn nhiều loại cờ, chọn số người và bot, nhiều người một máy, phòng nhiều khách, đồng hồ và mai phục cho mọi số người; chiếu mãi và đuổi mãi, chu shogi (Lion), janggi, ô bẫy, băng, cổng dời chỗ, TURN, đo Elo

Đặc tả và việc để lại: [docs/roadmap/24-nhieu-nguoi-va-viec-de-lai.md](../roadmap/24-nhieu-nguoi-va-viec-de-lai.md).

## Nhật ký

- **Roadmap 24 — trộn loại cờ, nhiều người trong một ván** (21/12/2026, user yêu cầu, không cần chốt), giao thức v19 (A–D) và v21 (E–K):
  - **A**: chọn nhiều loại cờ cùng lúc (ô đánh dấu thay nút tròn; `classic+eastern+fog`), hàng sau chia từng ô cho các loại (`deal_armies`); loại cờ mới `eastern` (quân cờ tướng, janggi, shogi); bàn `cross-14-3` (3 người), `hex-13-5` (5 người).
  - **B**: bước "Người chơi" khi tạo ván: số bên 2–6, số người ở máy này, còn lại là bot, bot và mức riêng từng ghế. Nhiều người một máy: ván không che gì thì bàn tự chuyển sang người tới lượt; ván có gì bị che thì có màn che, host chỉ cho người tới lượt ngồi vào (`TakeSeat`).
  - **C**: đồng hồ cho mọi số người (hết giờ là bị loại). **D**: phòng online tới 5 khách, bắt đầu sớm, cho khách ra, đấu lại và xin đi lại với mọi số người.
  - File lưu `version` 2 (nhiều người, bot từng ghế, chỗ rời ván giữa chừng); bản 1 vẫn nạp được.
  - **E**: mai phục cho 3–6 người. **F**: chiếu mãi và đuổi mãi thì thua (`[perpetual]`). **G**: Lion đi hai bước, luật đổi Lion, biến thể `chu-shogi`. **H**: Pháo, cung và bỏ lượt của janggi, biến thể `janggi`.
  - **I**: ô bẫy, băng mỏng, đất mềm, mầm cây; cổng dời chỗ theo lịch; biến thể `glacier-10`, `ruins-fog`; cách chơi `traps`, `wander`. **J**: máy chủ TURN tự khai trong Cài đặt.
  - **K**: lệnh `chess-cli elo`; đo 10 mức bằng Fairy-Stockfish giới hạn sức, thẻ mức độ khó ghi số đo theo từng bot (`alphabeta` 750–1900, `fsf` 1200 tới trên 2850). Số đầy đủ ở `docs/rules/bots.md`.
  - → `docs/roadmap/24-nhieu-nguoi-va-viec-de-lai.md`

## Quyết định

- **Roadmap 24, cách làm** (21/12/2026): Lion đi hai bước là lượt nhiều nước có sẵn (`Pending`, `Continuation.again`). Cổng dời chỗ công khai và chỉ phụ thuộc ply, như lịch địa hình. Bot `fsf` chỉ thấy thế hiện tại nên không biết lặp thế: ở biến thể có `[perpetual]`, `stale_moves` không cho engine chọn lại nước nó đã đi ở đúng thế này khi sắp đủ số lần lặp.
- **Giới hạn giờ của e2e tăng vì thêm bước** (21/12/2026): `online.mjs` 270 → 330 → 420 giây, lớp bọc ngoài trong `scripts/e2e.mjs` 300 → 360 → 450 giây (thêm phòng ba máy và bước TURN; roadmap 31 thêm một phòng cấm quân và mang bộ quân, 22/12/2026). Không bỏ hay nới bước kiểm nào.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 24 (21/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 322 giây: 662 test Rust (và 68 test sinh type), không test nào bị bỏ qua, 69 file sinh tự động khớp, `tsc` sạch, 199 test vitest |
| `npm run host:smoke` | qua (giao thức 21, 70 biến thể, 352 quân, 26 loại ô, `ListModes` 25 phần và 12 bàn, `fsf` 14 biến thể); bước mới: bỏ lượt ở `janggi`, Lion ở `chu-shogi`, bẫy và cổng dời chỗ |
| `npm run e2e` | qua cả `smoke.mjs` và `online.mjs` (74 bước, 94 ảnh); đã xem ảnh 20, 28, 28c, 30, 60 (hai ảnh), 61-chu-shogi, 62-curtain, 62-traps-legend, 64, online 05a, 07. Sửa ô chọn bot riêng bị cắt chữ rồi chạy lại |
| Elo và bot | `chess-cli elo` 10 mức (720 ván), `selfplay` 40 ván `janggi` và 40 ván `chu-shogi`, đều thắng `greedy` 100%; số ở `docs/rules/bots.md` |
| Đếm quân FSF dịch được (test tạm, đã xóa) | 154 / 352 |

## Cách hiểu của Claude (đổi được)

- **Roadmap 24, cách hiểu của Claude** (đổi được; `docs/roadmap/24-nhieu-nguoi-va-viec-de-lai.md`):
  - Game không kèm máy chủ TURN; muốn dùng thì khai trong Cài đặt.
  - Elo trên thẻ mức theo thang của Fairy-Stockfish, chưa đo với người.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 24 bằng tay**: trộn hai loại cờ, ván 4 người với 2 người ở máy này (có sương thì có màn che), `janggi` (nút bỏ lượt), `chu-shogi` (Lion đi hai bước), cách chơi "Đất hiểm" và "Cổng dời chỗ", phòng online ba máy, máy chủ TURN thật (e2e chỉ dùng máy chủ giả).
