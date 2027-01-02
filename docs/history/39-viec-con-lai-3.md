# Roadmap 39 — nhật ký

Các việc còn lại: thế cờ xếp tay trên mọi bàn, bộ quân và cấm quân trên bàn lục giác; người xem phòng online; sông, dòng chảy, sự kiện địa hình trên bàn Tam Quốc (biến thể `red-cliffs`); gợi ý nêu ba nước; bot nhớ quân mai phục tại chỗ

Đặc tả và việc để lại: [docs/roadmap/39-viec-con-lai-3.md](../roadmap/39-viec-con-lai-3.md).

## Nhật ký

- **Roadmap 39 — các việc còn lại, đợt 3** (24/12/2026, user yêu cầu "làm nốt các việc còn thiếu/còn lại/chưa làm đi", không cần chốt), giao thức v33, file lưu `version` 10, PGN `Edition` 39:
  - Thế cờ xếp tay trên mọi bàn và mọi số người; bộ quân riêng và cấm quân trên bàn lục giác.
  - Người xem phòng online (tối đa 8), không thấy gì hơn người chơi khi ván còn che, trừ khi một người chơi cho xem.
  - Bàn Tam Quốc: cách chơi Sông, dòng chảy, sự kiện địa hình; biến thể mới `red-cliffs` (Trận Xích Bích).
  - Gợi ý nêu tới ba nước kèm khả năng thắng. Bot `alphabeta` nhớ quân biến mất trước mắt nó: thắng bản cũ 65% khi hai bên hay giấu quân (không sương), 59% trong sương, thời gian như cũ.
  - Đo Elo `alphabeta` mức 2 và 4 ở bốn loại cờ khác: cờ tướng 886 và 1700 (ngang cờ vua), shogi 792 và 1507, crazyhouse 814 và 1494; số của makruk (1295 và 2645) không so được, xem `docs/rules/bots.md`.
  - Lỗi cũ sửa luôn: bộ quân bốc theo seed có lúc ăn được Vua ngay nước đầu; ô địa hình trên bàn Tam Quốc không có màu.
  - → `docs/roadmap/39-viec-con-lai-3.md`

## Quyết định

- **Roadmap 39, cách làm** (24/12/2026): view của người xem viết riêng từng field (`watched_view`), không lấy view của ai rồi bớt đi, để field mới không tự lọt ra. Hướng nước trên bàn Tam Quốc đi qua `Variant::step`, nên mọi luật có hướng về sau cũng dùng được. Luật bốc quân mới nằm sau `Choices.legacy_starts`, như các lần đổi trước. Bước e2e mới nằm ở `boards.mjs` vì `smoke.mjs` gần hết hạn giờ; không nới hạn nào.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 39 (24/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1552 giây (máy đang bận, đo Elo chạy cạnh): 1057 test Rust, không test nào bị bỏ qua, 274 test vitest |
| `npm run host:smoke` | qua (giao thức 33, file lưu phiên bản 10) |
| e2e | qua `smoke.mjs`, `boards.mjs`, `club.mjs`, `online.mjs`: 100 bước. Ảnh đã xem: `boards/03`, `06`, `07`, `08`, `online-09a`, `online-09b` |
| So sức bot | `alphabeta` mới với bản cũ và Elo ở loại cờ khác: `docs/rules/bots.md` |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,6 MB (chưa mở thử bản đóng gói) |

## Cách hiểu của Claude (đổi được)

- **Roadmap 39, cách hiểu của Claude** (đổi được; `docs/roadmap/39-viec-con-lai-3.md`):
  - Người xem ván có sương hay mai phục chỉ thấy bản đồ và tới lượt ai, tới khi ván hết hoặc một người chơi bật cho xem; họ nhắn tin thì người chơi không thấy cho tới hết ván. Mục đích: không ai mách nước được.
  - Sông trên bàn Tam Quốc chảy theo chiều nhìn của chủ mỗi nửa bàn, nằm ngay sau lưng Tốt; ở ngã ba giữa bàn thì quân không trôi.
  - Giữa ván trong sương không mở bàn phân tích; thay vào đó gợi ý nêu nhiều nước.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 39 bằng tay**: xếp thế cờ trên bàn lục giác và cho ba người; `red-cliffs` tới khi bờ sông ngập (30 lượt đi); mở phòng `fog` rồi vào xem bằng máy thứ ba.
