# Roadmap 48 — Các việc để lại của roadmap 46

User yêu cầu 26/12/2026: "làm nốt các việc để lại của roadmap 46 đi". Không cần chốt. Giao thức v41; file lưu `version` 14 và PGN `Edition` 43 không đổi.

## Việc đã làm

| Việc | Kết quả |
|---|---|
| Đồng đội nhờ nhau ở `bughouse` | Bảng dưới bàn cờ: "cần quân này", "đừng để mất quân này". Chỉ đồng đội thấy, trong phòng online cũng vậy. Bot nghe theo, và bot đồng đội tự nói khi một quân chắc chắn làm nó thắng hay thua ([game.md](../rules/game.md#luật), [bots.md](../rules/bots-fog.md#phối-hợp-ở-bughouse-roadmap-48)) |
| Bot phối hợp | `alphabeta` tìm đòn thắng cần nước của cả hai đồng đội, ở thread riêng nên không mất giờ nghĩ: 59,2% ± 4,8 trước bản cũ |
| Câu đố `bughouse` | 38 câu; người chơi đi cho cả hai đồng đội ([club.md](../rules/club.md)) |
| Câu đố `banqi` | 36 câu tàn cuộc, đã lật hết quân |
| Fairy-Stockfish chơi `bughouse` | Bot `fsf` ngồi được mọi ghế ([fsf.md](../rules/fsf-variants.md#bughouse-roadmap-48)): thắng `alphabeta` 198–2 |

Kèm theo, vì ba việc trên cần tới:

- **FEN cho hai bàn** (`bàn[tay]|bàn[tay] …`), nên ván bughouse chép và nhập được thế cờ. `banqi` đã lật hết quân cũng vậy.
- Bộ giải chiếu hết (`MateSolver`) giải được ván hai đội, có test so với cách thử hết mọi nước.
- Trang Câu đố lọc theo chủ đề được ở mọi trò có chủ đề, trước đây chỉ ở cờ tướng.

## Không làm được, và vì sao

- **Fairy-Stockfish chơi `banqi`**: nó không có quân mà không ai biết là quân gì, cũng không có luật quân nào ăn được quân nào theo bậc. Chọn nó thì app báo lý do; `alphabeta` vẫn chơi.
- **Đoán ý đồng đội là người**: bot chỉ nghe những gì được bấm, không suy từ nước đi.

## Đã thử, không dùng

Số đo ở [bots.md](../rules/bots-fog.md#phối-hợp-ở-bughouse-roadmap-48).

- Cho bot dành một phần giờ nghĩ xem bàn kia, hay tìm đòn chung: yếu đi, vì ở bughouse 100 ms chỉ đủ nghĩ khoảng 2 nước.
- Tránh đòn chung của đối thủ: không hơn rõ.
- Biến thể `bughouse` có sẵn của Fairy-Stockfish: nó tính cả quân không có trong tay, nên yếu hơn cách đang dùng (88,5% so với 99,0% trước `alphabeta`).

## Để lại

Không còn gì từ roadmap 46.
