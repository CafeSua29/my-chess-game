---
paths:
  - "crates/core/**"
  - "data/**"
  - "docs/rules/**"
  - "docs/roadmap/**"
---

# Nguyên tắc thiết kế và thêm nội dung

- **Giống bản gốc nhất có thể.** Cờ có thật (cờ tướng, shogi, janggi, makruk, cờ cổ, biến thể cờ vua) theo đúng luật đang chơi: cách đi, phong cấp, điều kiện thắng và hòa, thế ban đầu. Chỉ lệch khi luật gốc đụng luật đã chốt của game (sương, mai phục); khi đó chọn cách gần gốc nhất và ghi chỗ lệch, lý do vào `docs/rules/`.
- **Không ép cơ chế của gốc vào khung có sẵn.** Gốc có kiểu nước hay kỹ năng mà core chưa có thì làm kiểu đó, không thay bằng cái gần giống. Đặt tên theo khái niệm chung, để quân sau dùng lại được.
- **Quân lấy từ game khác**: chỉ lấy cách đi và luật, dưới tên truyền thống hoặc tên riêng. Không dùng tài nguyên, tên nhân vật hay chữ của game đó.
- **Thiếu thì làm trước, không để "chờ".** Việc đang làm cần một cơ chế, field hay script chưa có thì làm cái đó trước (kèm test, tài liệu) rồi quay lại. Chỉ dừng khi nó đổi luật đã chốt hoặc quá lớn: ghi vào roadmap và mục "Đang chờ user".
- **Không tìm thấy luật thì tìm ở nguồn khác** trước khi kết luận: trang luật của liên đoàn, Wikipedia nhiều thứ tiếng, chessvariants.com, mã nguồn của engine (Fairy-Stockfish `variants.ini`). Ghi nguồn đã dùng.
- **Sương và mai phục tính ngay từ đầu**: mỗi luật mới phải trả lời "mỗi bên biết gì về nó" trước khi viết code (`docs/rules/fog.md`, `ambush.md`).
- **Hai cách chơi đụng nhau** thì khai báo xung đột (`ModeDef::clash`) kèm lý do cho người chơi, không để ván ghép ra kết quả lạ.
