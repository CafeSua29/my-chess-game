# Roadmap 38 — nhật ký

Biển của Cờ Tư Lệnh chuyển sang bên phải

Đặc tả và việc để lại: [docs/roadmap/38-bien-co-tu-lenh-ben-phai.md](../roadmap/38-bien-co-tu-lenh-ben-phai.md).

## Nhật ký

- **Roadmap 38 — biển của Cờ Tư Lệnh ở bên phải** (23/12/2026, user yêu cầu "chuyển biển sang phải cho tôi", không cần chốt), giao thức vẫn v32, file lưu `version` 9, PGN `Edition` 38:
  - Bốn biến thể `commander-*` và bàn `commander` lật trái–phải cả bàn lẫn quân: biển ở cột j, k (bên phải Trắng), ngầm ở cột d, f. Cách chơi không đổi.
  - Ván lưu và PGN cũ mở với biển bên trái như lúc chơi (`Choices.legacy_sea`, `chess_core::flipped`, `Catalog::for_choices`).
  - Lỗi cũ tìm ra khi chạy test, đã sửa: máy bay chở quân ném bom từ ô đá rồi bị bắn rơi thì quân nó chở mất mà sự kiện không ghi.
  - → `docs/roadmap/38-bien-co-tu-lenh-ben-phai.md`

## Quyết định

- **Roadmap 38, cách làm** (23/12/2026): bàn cũ không có file riêng mà tính bằng cách lật file hiện nay, và cả catalog được thay một lần (`for_choices`) nên bộ quân, thế cờ, ghép ván đều hỏi cùng một bàn. PGN không có `Edition` thử bàn mới trước. Test ngẫu nhiên nào cần gặp một tình huống hiếm thì tăng số ván, không hạ điều kiện.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 38 (23/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 472 giây: 1027 test Rust, gồm các test sinh type (không test nào bị bỏ qua), 273 test vitest |
| `npm run host:smoke` | qua (giao thức 32) |
| `npm run e2e` | qua `smoke.mjs`, `club.mjs`, `online.mjs`: 96 bước. Ảnh đã xem: `55` (Trắng, biển bên phải), `65` (Đen, biển bên trái), `67b` (quân của cờ khác) |
| So với bàn cũ | bốn biến thể và 456 ván ghép với `legacy_sea` ra giống hệt dữ liệu trước khi lật |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,5 MB (chưa mở thử bản đóng gói) |

## Cách hiểu của Claude (đổi được)

- **Roadmap 38, cách hiểu của Claude** (đổi được; `docs/roadmap/38-bien-co-tu-lenh-ben-phai.md`): "bên phải" là nhìn từ phía Trắng. Đen ngồi đối diện nên thấy biển bên trái (trước đây ngược lại). Muốn cả hai bên đều thấy biển bên phải thì phải vẽ bàn của Đen lật gương thay vì xoay.
