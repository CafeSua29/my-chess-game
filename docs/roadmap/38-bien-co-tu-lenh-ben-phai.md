# Roadmap 38 — Biển của Cờ Tư Lệnh ở bên phải

User yêu cầu 23/12/2026: "trong luật cờ quân sự, chuyển biển sang phải cho tôi". Không cần chốt.

## Việc đã làm

| Việc | Kết quả |
|---|---|
| Bàn | Cả bàn lật trái–phải (cột a thành cột k) ở `commander-chess`, `commander-fog`, `commander-total`, `commander-total-fog`; bàn `commander` theo `commander-chess`. Biển ở cột j, k, bờ biển cột i và g6, h6, g7, h7, ngầm ở cột d và f, Tư lệnh ở cột e |
| Ván cũ | File lưu `version` 9, PGN `Edition "38"`. File và PGN cũ hơn mở với biển bên trái như lúc chơi (`Choices.legacy_sea`, [game.md](../rules/game.md)) |
| Giao thức | Không đổi (v32) |

## Cách hiểu của Claude

- **"Bên phải" là nhìn từ phía Trắng.** Hai bên ngồi đối diện, bàn của Đen quay 180°, nên Đen thấy biển bên trái. Trước đây thì ngược lại.
- **Lật cả bàn, cả quân**, không chỉ hai cột biển: tàu phải đứng ở biển, và khoảng cách từ biển tới từng quân giữ nguyên. Cách chơi vì thế không đổi, chỉ đổi bên.
- **Bàn cũ không có file riêng.** Nó được tính bằng cách lật bàn hiện nay (`crates/core/src/flip.rs`), để bốn biến thể không thành tám. Đã so với file cũ: bốn biến thể và 456 ván ghép (19 cách ghép, 12 seed, bản đồ mới và cũ) ra giống hệt.
- **PGN không có `Edition`** (chép từ một ván lưu đã nạp) thử bàn mới trước; chỉ khi nước không đi được mới thử bàn cũ.

## Lỗi cũ tìm ra khi chạy test

Máy bay chở quân đậu trên ô đá, ném bom rồi bị bắn rơi: quân nó chở không đứng được trên đá nên mất theo, nhưng sự kiện của nước đi không ghi quân đó. Bàn cờ vẫn đúng. Nay quân đó nằm trong `MoveEvent.destroyed`.
