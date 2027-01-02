# Roadmap 25 — nhật ký

Cờ Tư Lệnh, phần để lại: hai trong ba quân của một nhóm rời đi bằng một nước; cách chơi "Tổng lực" tính điểm (`[points]`, biến thể `commander-total`, `commander-total-fog`)

Đặc tả và việc để lại: [docs/roadmap/25-tong-luc.md](../roadmap/25-tong-luc.md).

## Nhật ký

- **Roadmap 25 — Cờ Tư Lệnh: hai quân cùng rời nhóm, Tổng lực** (21/12/2026, user yêu cầu "thêm tất cả những j trong mục chưa có", không cần chốt), giao thức v20:
  - Hai trong ba quân của một nhóm đi bằng một nước (`c4g4@air_force+tank`), phần còn lại đi cùng nhau hay từng quân.
  - Luật `[points]` và hai biến thể `commander-total`, `commander-total-fog`: chỉ thắng khi bắt Tư lệnh; hết 90 lượt mỗi bên thì nhiều điểm hơn thắng.
  - Trong sương mỗi bên chỉ thấy phần điểm mình biết. Giao diện có huy hiệu điểm và số lượt còn lại.
  - → `docs/roadmap/25-tong-luc.md`

## Quyết định

- **Roadmap 25, cách làm** (21/12/2026): Tổng lực là hai biến thể mới, `commander-chess` và `commander-fog` không đổi. Giới hạn bằng số lượt (`max_plies = 180`) thay cho 30 phút của tác giả, để ván không phụ thuộc đồng hồ. Bảng điểm là dữ liệu và phải kể đủ mọi quân. Hai quân cùng đi là một nước có `unit` ghép, không phải hai nước, nên lượt đổ quân, ván lưu và PGN không cần cơ chế mới. Điểm trong sương: ẩn máy bay do súng của mình bắn rơi, vì hiện ra là lộ có máy bay vừa bay qua ngoài tầm nhìn.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 25, trên repo đã gộp với phần A–D của roadmap 24 (21/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 539 giây: 617 test Rust (và 64 test sinh type), type sinh tự động khớp, `tsc` sạch, 185 test vitest |
| `npm run host:smoke` | qua (giao thức 20, 66 biến thể) |
| `npm run e2e` | qua cả `smoke.mjs` và `online.mjs`; đã xem ảnh 56, 60, 61, 62 |
| Bot | `chess-cli selfplay` bản release; số ở `docs/rules/bots-measured.md`, mục "Cờ Tư Lệnh" |

## Cách hiểu của Claude (đổi được)

- **Roadmap 25, cách hiểu của Claude** (đổi được; `docs/roadmap/25-tong-luc.md`):
  - Tổng lực tính điểm sau 90 lượt mỗi bên, thay cho 30 phút của tác giả: sửa `max_plies` trong `data/variants/commander-total*.toml`.
  - Sở chỉ huy 0 điểm (bảng của tác giả không nêu), anh hùng bằng quân gốc, bằng điểm thì hòa.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 25 bằng tay**: `commander-total` (nhóm ba quân: chọn hai quân cùng đi), `commander-total-fog`.
