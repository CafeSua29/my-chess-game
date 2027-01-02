# Roadmap 15 — nhật ký

Nhiều người chơi (3, 4, 6), bàn chữ thập và lục giác

Đặc tả và việc để lại: [docs/roadmap/15-nhieu-nguoi-choi.md](../roadmap/15-nhieu-nguoi-choi.md).

## Nhật ký

- **Roadmap 15 — nhiều người chơi, bàn nhiều hình** (17/12/2026, user yêu cầu, không cần chốt): `Color` 6 màu, hướng của từng người là một frame (`crates/core/src/players.rs`; hai người không đổi gì: perft, test, ván lưu cũ giữ nguyên), ô `void` cho góc chữ thập và ngoài hình lục giác, bàn lục giác lưu bằng tọa độ trục, setup và vùng chỉ viết cho Trắng; luật hơn hai người: chỉ bắt vua, mất vua hay hết nước thì bị loại, người cuối cùng thắng, phân xử khi không còn người thật (`adjudicated`); 6 quân `hex_*`, 5 bàn mới (`hex-11`, `hex-11-3`, `hex-13-6`, `cross-12`, `cross-14`), mọi chế độ ghép được trên đó trừ mai phục hơn hai người và quân tùy biến trên lục giác; bot `alphabeta` tìm kiếm paranoid, trong sương hơn hai người thì chơi như `greedy`; host N ghế (người + bot), phòng online một khách cộng bot; giao diện xoay bàn, vẽ ô lục giác, hàng thanh đối thủ, danh sách nước theo vòng, chọn màu theo số người; giao thức v12. → `docs/roadmap/15-nhieu-nguoi-choi.md`

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 15 (17/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (323 s): 462 test Rust (FSF bắt buộc chạy), 115 test vitest, type giao thức đồng bộ |
| `npm run host:smoke` | pass; giao thức 12, thư viện (232 quân, 19 ô), `ListModes` 7 chế độ 10 bàn, 4 người trên `cross-12` cầm Đỏ (ply 2), 6 người trong sương trên `hex-13-6` (169 ô lưới, không thấy quân người khác), đồng hồ với 4 người bị từ chối |
| `npm run e2e` | pass: `smoke.mjs` 40 ảnh (đã xem `33`–`36`: bàn mờ theo chế độ, chữ thập 4 người xoay cho Đỏ, lục giác Gliński, lục giác 6 người trong sương), `online.mjs` 6 ảnh |
| Tìm cách xếp quân (chương trình tạm, không nằm trong repo) | bán kính 5 cho 6 người: không có cách xếp bộ quân nhỏ nào mà các bên không chạm nhau lúc đầu → bàn 6 người lên bán kính 6 (`hex-13-6`); 3 người bán kính 5 và 6 người bán kính 6 đều có cách xếp, đã dùng cho `hex-11-3` và `hex-13-6`; được giữ bằng test `on_every_board_of_more_players_nobody_starts_within_reach_of_another` |

## Cách hiểu của Claude (đổi được)

- **Roadmap 15, cách hiểu của Claude** (đổi được; bảng "Đã làm" và "Để lại" ở `docs/roadmap/15-nhieu-nguoi-choi.md`): phòng nhiều khách, đồng hồ cho hơn hai người đã làm ở roadmap 24; quân tùy biến không chơi trên bàn lục giác; bàn lục giác dùng bộ quân kiểu Gliński (tốt không bắt qua đường), bàn 3 và 6 người dùng bộ quân nhỏ (vua, xe, mã, tượng, 5 tốt); bàn chữ thập dùng hàng sau cờ vua; ván không còn người thật nào thì được phân xử theo vật chất; chưa có bàn kim cương, bát giác, vành khuyên.
