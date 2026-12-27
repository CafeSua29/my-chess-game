# Roadmap 19 — Cờ Tam Quốc (cờ tướng 3 người)

User yêu cầu (17/12/2026), không cần chốt:

> ngoài ra có 1 video về cờ tam quốc khá hay này, đưa nó luôn vào game cho tôi (https://www.youtube.com/watch?v=BWczsAEBLrQ)

## Nguồn luật

Claude không xem được video (YouTube chỉ trả tiêu đề, không có phụ đề): **"Cách Chơi Cờ Tam Quốc (Cờ Tướng 3 Người) · Luật Ngã Ba Tam Giới, Chiếu Dây Chuyền & Thu Phục Quân"**, kênh khanhkhanhlele. Luật lấy từ:

- Wikipedia tiếng Việt "Cờ Tam Quốc", Wikipedia tiếng Anh "Game of the Three Kingdoms" (Sanguo Qi), các trang hướng dẫn tiếng Việt (cellphones.com.vn, thuthuatchoi.com). Các nguồn không thống nhất ở nhiều chi tiết; chỗ nào Claude chọn thì ghi ở "Cách hiểu của Claude".

Phần chung của các nguồn: ba nước **Thục** (đỏ, đi trước), **Ngụy** (xanh dương), **Ngô** (xanh lá), đi ngược chiều kim đồng hồ; bàn **135 giao điểm** ghép từ ba nửa bàn cờ tướng 9×5, mỗi nửa có cung riêng, ba nhánh sông ngăn ba cặp nước; quân như cờ tướng, mỗi nước thêm 2 quân mới (Hỏa của Thục, Kỳ của Ngụy, Phong của Ngô) đi "thẳng 2 rồi chéo 1 ra ngoài"; Xe, Pháo đi dọc tới điểm tam giác giữa bàn thì được rẽ sang đường dọc của một trong hai nước kia; hạ tướng một nước thì **thu phục** quân còn lại của nước đó.

## Thiết kế

- **Hình học "ba nước"** (`Geometry::Kingdoms`): bàn lưu như lưới 9×15, nửa của mỗi nước là 5 hàng, nước nào cũng đứng thẳng trong phần của mình. Trong một nửa, bước đi như lưới thường. Bước qua hàng sông (hàng 5 của nửa mình): nửa trái (cột a–d) sang nước bên trái, nửa phải (cột f–i) sang nước bên phải, quay 180°; cột giữa e qua sông thì **rẽ đôi** sang cả hai nước (Ngã ba). Nước chéo qua sông theo phía nó cắt sông. Mọi kiểu nước (bước, trượt, nhảy có chặn, pháo) đi theo từng bước ô qua các đường nối này.
- Quân của cờ tướng dùng lại (`xiangqi_*`), thêm quân `kingdom_banner` (Hỏa/Kỳ/Phong theo màu); tướng hiện chữ Thục/Ngụy/Ngô theo màu.
- **Thu phục quân** (`annex = true` của biến thể): người ăn tướng (hoặc làm một nước khiến tướng bị ăn) nhận mọi quân còn lại của nước đó.
- Biến thể `three-kingdoms` và `three-kingdoms-fog`; loại cờ "Cờ Tam Quốc" trong bước chọn ván (roadmap 18).

## Tiến độ

**XONG** 18/12/2026 (giao thức v14).

### Đã làm

- `Geometry::Kingdoms` (`crates/core/src/players.rs`: `kingdom_half`, `kingdom_step`, `unit_steps`), `Variant::step`/`abroad`/`orient_at`; movegen đi từng bước qua đường nối cho `leap` (cả cản chân), `slide`, `hop`; kiểu nước khác, bản đồ, `checkmate`, `atomic` bị từ chối kèm lý do.
- Quân `kingdom_general` (Chúa công, không có luật đối mặt) và `kingdom_banner` (Cờ hiệu, nhảy (1, 3) cản chân); dùng lại Sĩ, Tượng, Mã, Xe, Pháo, Tốt của cờ tướng.
- `annex = true`: bắt Chúa công thì nhận mọi quân còn lại của nước đó (`GameState::settle`).
- Biến thể `three-kingdoms` và `three-kingdoms-fog` (39 nước đầu). Bot: một bot mỗi ghế, `alphabeta` paranoid.
- Giao diện: bàn ba nửa quanh tâm, giao điểm tròn, đường kẻ, cung, sông (`kingdomsLayout`); chữ 蜀 魏 吳 cho Chúa công, 火 旗 風 cho Cờ hiệu; tên Thục, Ngụy, Ngô và màu đỏ, xanh dương, xanh lá thay tên màu.
- FSF từ chối bàn này; FSF không cản chân được nhảy (1, 3) nên quân Cờ hiệu cũng bị từ chối (trước đó bị dịch im lặng thành quân không có nước, test `cover-5` bắt được).

### Cách hiểu của Claude

Claude không xem được video, nên các chỗ sau là lựa chọn của Claude (cần user xem lại, mục "Đang chờ user" của progress):

1. **Vị trí xuất phát**: xếp như nửa bàn cờ tướng, Pháo b3, h3; **Cờ hiệu ở c3, g3** (các nguồn không nói rõ chỗ).
2. **Tốt đứng ngay trên bờ sông** (hàng 5 của mỗi nửa, không phải hàng 4 như cờ tướng): vì ba bờ sông nối thẳng vào nhau, tốt chạm tốt nước bên cạnh từ nước đầu, và tốt cột giữa (e5) ăn được cả hai nước kia ("ngã ba tam giới"). Muốn xếp như cờ tướng (tốt hàng 4) thì chỉ cần đổi hàng `setup` trong `data/variants/three-kingdoms*.toml`.
3. **Ngã ba**: chỉ cột giữa (e) qua sông rẽ được hai đường; cột trái sang nước bên trái, cột phải sang nước bên phải; bước chéo sang phía nó cắt đường giữa.
4. **Không có luật hai Tướng đối mặt** (ba người thì không ai chỉ đối mặt một người).
5. **"Chiếu dây chuyền"**: hiểu là một nước có thể đe dọa Chúa công của cả hai nước (ví dụ quân đi qua ngã ba); game không bắt buộc tránh chiếu (luật thắng là bắt Chúa công), nên không có luật riêng.
6. **Thu phục**: quân thu được đổi màu ngay, đứng nguyên chỗ, đi theo hướng của chủ mới ở nửa bàn nó đứng; người ăn được tính là người đi nước bắt Chúa công.
7. Hết 600 ply thì hòa; còn một nước có Chúa công thì nước đó thắng.

### Để lại

- ~~Bàn Tam Quốc cho các chế độ ghép (sương thì có; địa hình, vật thể, mai phục chưa: đường nối của bàn chưa có luật đặt ô).~~ Xong ở roadmap 33, 35; sông, dòng chảy, sự kiện địa hình ở [roadmap 39](39-viec-con-lai-3.md).
- Kiểu nước khác `leap`/`slide`/`hop` và kỹ năng trên bàn này.
