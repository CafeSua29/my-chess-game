# Roadmap 48 — nhật ký

Các việc để lại của roadmap 46: đồng đội nhờ nhau ở `bughouse`, bot biết nghe và biết tìm đòn chung, câu đố cho `bughouse` và `banqi`, Fairy-Stockfish chơi `bughouse`

Đặc tả và việc để lại: [docs/roadmap/48-viec-de-lai-cua-46.md](../roadmap/48-viec-de-lai-cua-46.md).

## Nhật ký

- **Roadmap 48 — các việc để lại của roadmap 46** (26/12/2026, user yêu cầu "làm nốt các việc để lại của roadmap 46 đi", không cần chốt), giao thức v41, file lưu và PGN không đổi:
  - Ở `bughouse`, đồng đội nhờ nhau được: cần quân nào, đừng để mất quân nào. Đối thủ không thấy. Bot nghe theo và tự nói nó cần gì.
  - Bot `alphabeta` tìm được đòn thắng cần nước của cả hai đồng đội: 59,2% ± 4,8 trước bản cũ (400 ván).
  - Câu đố cho `bughouse` (38, người chơi đi cho cả hai đồng đội) và `banqi` (36). Trang Câu đố lọc theo chủ đề ở mọi trò có chủ đề.
  - Bot `fsf` chơi `bughouse`, thắng `alphabeta` 198–2. Nó không chơi được `banqi`: không có quân úp và luật ăn theo bậc.
  - FEN cho hai bàn, nên chép và nhập được thế cờ của `bughouse`.
  - → `docs/roadmap/48-viec-de-lai-cua-46.md`

## Quyết định

- **Roadmap 48, cách làm** (26/12/2026): lời nhờ là dữ liệu riêng của host, chỉ gửi cho đồng đội (`Snapshot.calls`), không nằm trong `PlayerView`, và không ghi vào file lưu. Bot nghe qua `Brain::hear`. Tìm đòn chung chạy ở thread riêng vì bớt giờ nghĩ làm bot yếu đi (đo: 27% điểm). Fairy-Stockfish chỉ xem bàn của người tới lượt, theo luật crazyhouse mà quân ăn được không về tay mình; lời nhờ được xét ngoài engine.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 48 (26/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 137 giây: 1 205 test Rust, 114 test sinh type, không test nào bị bỏ qua, 482 test vitest |
| `npm run host:smoke` | qua trong 12 giây (giao thức 41, `fsf` 26 biến thể) |
| e2e | qua cả bảy file trong 5 phút 16 giây, một lần chạy. Đã xem ba ảnh mới: bảng nhờ đồng đội, câu đố hai bàn, câu cờ nửa bàn |
| Bot ở `bughouse` | `alphabeta` mới thắng bản cũ 59,2% ± 4,8 (400 ván); `fsf` thắng `alphabeta` mới 198–2 (200 ván); 100 ms một nước |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 108,1 MB, có hai file câu đố mới (chưa mở thử bản đóng gói) |

Tìm ra trong lúc làm, đã sửa:

- Biến thể `bughouse` có sẵn của Fairy-Stockfish tính cả những quân không có trong tay, nên đánh giá sai. Nay dùng bản khai riêng.
- Bộ giải chiếu hết cho ván hai đội có một lỗi, tìm ra nhờ test so nó với cách thử hết mọi nước.

## Cách hiểu của Claude (đổi được)

- **Roadmap 48, cách hiểu của Claude** (đổi được; `docs/roadmap/48-viec-de-lai-cua-46.md`):
  - Lời nhờ chỉ là lời nhờ: bot bỏ qua khi làm theo mất quá nhiều (hơn khoảng hai Tốt cho quân cần ăn, ba Tốt cho quân phải giữ).
  - Câu đố hai bàn cho người chơi đi cả hai ghế của đội, vì một mình một ghế thì không ép được đồng đội.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 48 bằng tay**: một ván "Hai bàn, hai đội" với bot, bấm vài lời nhờ dưới bàn cờ; một phòng online có đồng đội là người thật; vài câu đố hai bàn ở trang Câu đố.
