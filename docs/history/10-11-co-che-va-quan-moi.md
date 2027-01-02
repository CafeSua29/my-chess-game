# Roadmap 10, 11 — nhật ký

Cơ chế mới: rừng, tháp canh, thánh địa, bùn, dòng chảy, kho báu, cần gạt và cửa, cổng một chiều, đích (vua đồi, đua), atomic

Đặc tả và việc để lại: [docs/roadmap/10-co-che-moi.md](../roadmap/10-co-che-moi.md).

45 quân mới (ăn kiểu cờ đam `jump`, để lại ô `leaves_tile`)

Đặc tả và việc để lại: [docs/roadmap/11-quan-moi.md](../roadmap/11-quan-moi.md).

## Nhật ký

- **Roadmap 10 — cơ chế mới, roadmap 11 — quân mới** (16/12/2026, user yêu cầu "thật nhiều cơ chế/lối chơi" và "thật nhiều quân cờ mới"): 13 loại ô mới (rừng che quân, tháp canh, thánh địa, bùn, 4 dòng chảy, kho báu, đền thiêng, cần gạt, cửa đóng/mở), cổng một chiều, luật thắng bằng đích (`[goal]`: vua đồi, đua), `atomic`; kiểu nước `jump` (ăn kiểu cờ đam), kỹ năng `leaves_tile`; 45 quân mới họ `original` (tổng 226); 14 biến thể mới (tổng 37): `atomic`, `hill`, `hill-fog`, `race-fog`, `flag-fog`, `builders-fog`, `checkers-10`, `forest-fog`, `sanctum-10`, `marsh-fog`, `necropolis-fog`, `beasts-10`, `labyrinth-12`, `legends-12`; giao thức v10; giao diện vẽ các ô mới, mũi tên dòng chảy, đích, cổng một chiều; FSF từ chối đích, atomic, `jump` kèm lý do (vẫn 8 biến thể, 136 / 226 quân). `alphabeta` thắng `greedy` 67–100% trên từng biến thể mới (6 ván mỗi biến thể, 8 000 nút/nước; số ít, chỉ để chắc bot chơi được). Test mới `crates/core/tests/mechanics.rs` (32). → `docs/roadmap/10-co-che-moi.md`, `docs/roadmap/11-quan-moi.md`

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 10 + 11 (16/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (185 s): 353 test Rust (FSF bắt buộc chạy), 88 test vitest, 40 file type đồng bộ |
| `npm run host:smoke` | pass; giao thức 10, 37 biến thể, cổng một chiều và cần gạt (`labyrinth-12`), đích (`hill`), `atomic` |
| `npm run e2e` | pass: `smoke.mjs` 24 ảnh (thêm `14c-labyrinth.png`, `14d-marsh.png`, đã xem: tường, cửa, cần gạt, kho báu, đầu ra cổng một chiều nét đứt, mũi tên dòng chảy, sông, bùn dưới sương), `online.mjs` 6 ảnh |

## Cách hiểu của Claude (đổi được)

- **Roadmap 10 và 11, cách hiểu của Claude** (đổi được; bảng đầy đủ ở `docs/roadmap/10-co-che-moi.md` và `11-quan-moi.md`): dòng chảy chỉ trôi quân của bên vừa đi; rừng không che vua, và quân trong rừng bị đụng phải vẫn bị che nếu không ai dò ra; kho báu, cửa và ô do quân để lại là thay đổi bản đồ công khai, kể cả trong sương; `atomic` giết cả tốt (khác lichess); đích xét bên vừa đi trước, và ở `checkmate` xét trước chiếu hết; `checkers-10` có Vua (bắt buộc ăn và ăn liên tiếp đã thêm ở roadmap 12); `bowman` không phong cấp; `totem`, `scarecrow` chưa có trong biến thể nào.
