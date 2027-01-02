# Roadmap 45 — nhật ký

Những gì một game cờ cần mà game chưa có: `racing-kings`, `horde`, `duck`; ván dở tự lưu; byoyomi, trễ, chấp giờ, tạm dừng; chấp quân; xem máy đấu máy; gõ và đọc nước đi; học từ nước sai; 20 bài học; năm bộ quân; chép ảnh bàn cờ

Đặc tả và việc để lại: [docs/roadmap/45-nhung-gi-con-thieu.md](../roadmap/45-nhung-gi-con-thieu.md).

## Nhật ký

- **Roadmap 45 — những gì một game cờ cần mà game chưa có** (25/12/2026, user yêu cầu "xem 1 game cờ cần thêm các cơ chế/tính năng j mà game chưa có thì bổ sung", không cần chốt), giao thức v38, file lưu `version` 13, PGN `Edition` 43:
  - Ba biến thể: Đua Vua (`racing-kings`), Bầy Tốt (`horde`), Cờ vịt (`duck`, cũng là cách chơi ghép được).
  - Ván dở tự lưu và mở lại từ menu; byoyomi, trễ, chấp giờ, tạm dừng; chấp quân; xem hai bot đấu nhau.
  - Gõ nước đi, đọc nước đi, xác nhận trước khi đi; ván tự chạy khi xem lại; học từ nước sai; 20 bài học; năm kiểu quân; chép ảnh bàn cờ.
  - → `docs/roadmap/45-nhung-gi-con-thieu.md`

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 45 (25/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 553 giây (máy đang chạy việc khác): 1 106 test Rust, 99 test sinh type, không test nào bị bỏ qua, 410 test vitest |
| `npm run host:smoke` | qua (giao thức 38, 87 biến thể, 20 bài học) |
| e2e | qua cả sáu file: `smoke.mjs`, `club.mjs`, `boards.mjs`, `play.mjs` (mới, 9 bước), `online.mjs`, `ladder.mjs`. Ảnh đã xem |
| Chấp quân | hỏi host thật về 3 977 mức mà giao diện mời ở 87 biến thể và các ván ghép: nhận hết |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,8 MB (chưa mở thử bản đóng gói) |

Lỗi tìm ra trong lúc kiểm, đã sửa:

- Minishogi mời chấp con Tốt duy nhất, nhưng khi đó Vua bị Xe ăn ngay: không mời Tốt nữa.
- Khách của ván xếp hạng chỉ so thời gian chính và giây cộng thêm, nên không thấy chủ phòng thêm trễ, byoyomi hay chấp giờ: nay đồng hồ phải đúng y như đã hẹn.
- Thẻ quân nói một quân "đang đứng trên" con vịt sau khi quân đó đã đi và vịt tới chỗ của nó.
- `ladder.mjs` đòi hộp thách đấu biến mất **cùng lúc** với bàn; app chỉ biết ván bắt đầu vài mili giây sau (lúc ký và ghi xong), nên bước này nay chờ tối đa 5 giây.

## Cách hiểu của Claude (đổi được)

- **Roadmap 45, cách hiểu của Claude** (đổi được; `docs/roadmap/45-nhung-gi-con-thieu.md`):
  - Cờ vịt không đi cùng sương, rừng, mai phục: chỗ đặt được vịt sẽ lộ quân bị che.
  - Ván chấp quân hay chấp giờ không tính hạng.
  - Tạm dừng thì che bàn, và chỉ có ở ván trên máy này.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 45 bằng tay**: nghe thử giọng đọc nước đi (e2e không nghe được; phụ thuộc giọng cài trong máy), đọc lại lời 20 bài học, thử một ván Cờ vịt.
