# Roadmap 13 — nhật ký

Thư viện quân, hướng dẫn bản đồ

Đặc tả và việc để lại: [docs/roadmap/13-thu-vien-va-huong-dan.md](../roadmap/13-thu-vien-va-huong-dan.md).

## Nhật ký

- **Roadmap 13 — thư viện quân, hướng dẫn** (16/12/2026, user yêu cầu): nút "Thư viện quân" (lưới 226 quân có tìm kiếm, lọc họ; trang quân có hình, sơ đồ nước đi do movegen tính, cách đi bằng chữ, kỹ năng, biến thể có quân), hình quân kiểu Staunton tự vẽ theo `icon` (cờ tướng, janggi, shogi giữ hình gốc), nút "Hướng dẫn" (luật chung, 18 loại ô có mẹo, từng bản đồ với bàn thu nhỏ và nút "Chơi bản đồ này"); giao thức v11 (`ListPieces`, `PieceSheet`, `ListTiles`, `PreviewVariant`). → `docs/roadmap/13-thu-vien-va-huong-dan.md`

## Cách hiểu của Claude (đổi được)

- **Roadmap 13, cách hiểu của Claude** (đổi được; `docs/roadmap/13-thu-vien-va-huong-dan.md`): "model như cờ vua" là hình quân kiểu Staunton tự vẽ bằng SVG, không lấy hình từ game gốc nào (kể cả game roguelike); cờ tướng, janggi, shogi giữ hình truyền thống.
- **Hình quân**: từ roadmap 13 mọi quân ngoài cờ tướng, janggi, shogi có hình kiểu Staunton tự vẽ (`app/src/renderer/src/PieceArt.tsx`, biểu tượng chọn bằng field `icon`); muốn phong cách khác thì user chọn.
