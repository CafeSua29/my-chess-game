# Roadmap 37 — Quân của cờ khác trên bàn Cờ Tư Lệnh, `[scatter]` cho mọi bàn

User yêu cầu 22/12/2026: "ok tiếp tục đi", sau khi [roadmap 33](33-ban-do-va-ban-cua-co-khac.md) để lại một danh sách việc. Roadmap này làm hai mục của danh sách đó; các mục khác thuộc roadmap 35. Không cần chốt.

## Việc đã làm

| Việc | Kết quả | Luật |
|---|---|---|
| 1. Quân của cờ khác đánh cạnh quân Cờ Tư Lệnh | Khoảng 130 quân chỉ nhảy và trượt vào được bàn `commander`: loại cờ `custom`, `arcane`, `eastern`, trộn, `uneven`, bộ quân theo điểm, cấm quân, thế cờ. Biến thể ghi chúng trong `enlisted` | [game.md](../rules/commander.md#quân-của-cờ-khác-trên-bàn-cờ-tư-lệnh), [prepare.md](../rules/prepare.md#bàn-cờ-tư-lệnh) |
| 2. `[scatter]` cho mọi bàn | Mọi số người, bàn chữ thập, lục giác, Tam Quốc, cùng `[[events]]` và `[portal_cycle]`. Biến thể `scattered-cross`, `scattered-hex`, `scattered-quake` | [map.md](../rules/map-boards.md#rải-địa-hình-theo-seed-scatter) |
| Giao thức, file lưu | Không đổi: không có type mới trên đường host ↔ giao diện, ván cũ ra đúng thế cũ | |

## Cách hiểu của Claude

- **Binh chủng của quân khách** suy từ những gì file quân đã có, để không phải sửa 130 file: tag `flying` là máy bay, `swimming` xuống biển được, còn lại là quân bộ; giá tới 350 (Mã, Tượng, Tốt vàng…) thì nhẹ như bộ binh và lên được xe, máy bay, tàu. Con số 350 đặt giữa Mã, Tượng (300–320) và Xe (500).
- **Bắn thay vì đi**: trong Cờ Tư Lệnh mọi quân bộ bắn được thứ ở nơi mình không đứng được. Quân khách theo cùng luật; không có nó, một Mã đứng ở bờ không làm gì được tàu.
- **Chỉ thế chỗ Bộ binh, Dân quân, Xe tăng, Pháo binh.** Hải quân, Không quân và phòng không là thứ làm nên cờ này, và mất hết tàu hay máy bay là thua, nên chúng ở lại.
- **Không ăn được gì ngay nước đầu.** Quân trượt xa trên bàn trống của Cờ Tư Lệnh ăn được quân địch ngay nước một: ở bản đầu, 5–8 trong 60 ván của mỗi cách ghép cho Trắng ăn ngay một quân từ 200 điểm trở lên, có ván là một tàu 800 điểm. Quân nào làm được thế bị loại khỏi lần bốc đó: thử 1 800 ván (6 cách ghép × 300 seed) không còn ván nào như vậy.
- **`legion` bị từ chối** thay vì ra một ván không có quân nào của nó: quân nào của họ này cũng có kỹ năng mà luật hiệp đồng không biết.
- **Phần bàn của mỗi người** khi rải địa hình là các ô gần Vua của họ nhất, như ván ghép trên bàn chữ thập và lục giác. Ô cách đều hai Vua thuộc về cả hai.
- **Ô của sự kiện và cổng** để trống thay vì cho phép đè: biến thể viết lịch thì lịch phải chạy đúng như viết.

## Lỗi cũ tìm ra khi xem ảnh e2e

Trên bàn lục giác, ô địa hình nằm ở ô "màu giữa" không có màu nền của nó, chỉ có họa tiết: luật `.board.hex .square.mid` mạnh hơn `.square.tile-…`. Nay `.square.mid` đứng cạnh `.square.dark`, trước mọi loại ô.

## Để lại

- ~~Quân khách có kỹ năng, quân nhảy qua ngòi (Pháo cờ tướng), quân phong cấp~~: xong ở [roadmap 40](40-viec-con-lai-4.md).
- ~~`[scatter]` chưa rải cổng, và sự kiện chưa bốc theo seed~~: xong ở [roadmap 40](40-viec-con-lai-4.md).
