# Roadmap 27 — nhật ký

Cờ Tư Lệnh, các việc để lại: trận Tổng lực hai lượt đi – về cộng điểm, bot giữ con tàu và máy bay cuối cùng và chơi tốt hơn trong sương, bàn xem trước vẽ quân được chở

Đặc tả và việc để lại: [docs/roadmap/27-co-tu-lenh-viec-de-lai.md](../roadmap/27-co-tu-lenh-viec-de-lai.md).

## Nhật ký

- **Roadmap 27 — Cờ Tư Lệnh, các việc để lại** (22/12/2026, user yêu cầu "làm nốt các việc trong mục còn thiếu/Còn lại đi", không cần chốt), giao thức v23:
  - **Trận hai lượt đi – về** cho Tổng lực: đổi màu ở lượt về, cộng điểm hai lượt; đấu bot, hai người một máy, phòng online; ván lưu (`version` 3) nhớ trận.
  - **Bot**: thắng `greedy` 88,8% ở `commander-fog` (80 ván, 500 ms/nước; bot cũ đo cùng điều kiện: 57,5%), 100% ở `commander-chess`; nghĩ 100 ms/nước thì chưa mạnh hơn trước.
  - **Bàn xem trước** ở Hướng dẫn vẽ quân được chở (`Preview.carried`).
  - → `docs/roadmap/27-co-tu-lenh-viec-de-lai.md`

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 27 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 739 giây (chương trình khác chiếm gần hết CPU): 700 test Rust (và 71 test sinh type), không test nào bị bỏ qua, 72 file sinh tự động khớp, `tsc` sạch, 206 test vitest |
| `npm run host:smoke` | qua (giao thức 23, 71 biến thể); bước mới: trận hai lượt ở `commander-total`, đổi màu, 200 điểm khi bỏ ván. Tăng độ ưu tiên cho tiến trình của bài test, hạn 30 giây giữ nguyên |
| `npm run e2e` | qua cả `smoke.mjs` và `online.mjs` (75 bước) trong 222 giây; đã xem ảnh 63-match-setup, 64-match-half, 65-match-over |
| `npm run dist` | `app/dist/FogChess-0.1.0-portable.exe`, 107,1 MB, 22/12/2026 03:03 (bản trước từ 15/12); `host:smoke` chạy với `chess-host.exe` và `data` trong gói cũng qua. Chưa mở cửa sổ app đã đóng gói |
| Bot | `commander-fog` đấu `greedy`, 500 ms: 71–9 (bản cũ 46–34); 100 ms: 87–73 (bản cũ 94–66); số đầy đủ ở `docs/rules/bots-measured.md`, mục "Cờ Tư Lệnh (roadmap 27)" |

## Cách hiểu của Claude (đổi được)

- **Roadmap 27, cách hiểu của Claude** (đổi được; `docs/roadmap/27-co-tu-lenh-viec-de-lai.md`):
  - Đầu hàng, hết giờ hay rời phòng thì đối thủ được 200 điểm, bằng bắt Tư lệnh.
  - Hai lượt bằng điểm thì cả trận hòa, không có ván phân định.
  - Trong phòng, khách bỏ ghế và người khác vào thì trận bắt đầu lại từ lượt đi.
  - ~~Bot không biết điểm của lượt đi, nên lượt về nó vẫn chơi như một ván lẻ.~~ Xong ở roadmap 30.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 27 bằng tay**: `commander-total` có đánh dấu "Trận hai lượt đi – về", đấu bot và trong phòng online; `commander-fog` với bot mức 4, 5.
