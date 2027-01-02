# Roadmap 26 — nhật ký

Luật thi đấu: đuổi mãi theo luật châu Á, chiếu mãi và đuổi mãi trong sương và khi có ba người, luật đổi Lion trong sương (`chu-shogi-fog`), janggi chọn cách xếp quân và tính điểm

Đặc tả và việc để lại: [docs/roadmap/26-luat-thi-dau.md](../roadmap/26-luat-thi-dau.md).

## Nhật ký

- **Roadmap 26 — luật thi đấu** (22/12/2026, user yêu cầu "làm nốt các việc trong mục còn thiếu đi", không cần chốt), giao thức v22:
  - **Đuổi mãi** theo chương 4 luật Liên đoàn Cờ tướng châu Á: đuổi một quân bằng một hay nhiều quân đều thua; test đi lại 97 hình trong sách, đúng cả 97.
  - **Janggi**: mỗi bên chọn một trong bốn cách xếp Mã, Tượng (`[[lineups]]`, hành động `*arrange`); ván đáng lẽ hòa thì tính điểm quân còn lại, bên đi sau cộng 1,5 (`[points] counts = "kept"`).
  - **Trong sương và ba người**: `xiangqi-fog`, `three-kingdoms`, `three-kingdoms-fog` có chiếu mãi, đuổi mãi; biến thể mới `chu-shogi-fog`. Mỗi người chỉ bị xét theo những gì mình thấy, nên không lộ gì.
  - Bot chọn cách xếp quân, biết thắng điểm, tránh thua vì lặp; cách nghĩ dự phòng trong sương (`sight.rs`) nhanh hơn 7–14 lần ở `dungeon-fog` mà không đổi nước nào; giao diện có bảng chọn cách xếp và điểm trên thanh người chơi.
  - → `docs/roadmap/26-luat-thi-dau.md`

## Quyết định

- **Roadmap 26, cách làm** (22/12/2026): luật có thể làm lộ chuyện ngoài tầm mắt được xét trên **bàn người bị xét thấy** (`view::seen_board`); luật không xét được như thế (hòa vì lặp thế, bikjang) vẫn bị từ chối ở ván có gì bị che; điểm quân còn lại thì từ roadmap 33 được tính, chỉ hiện khi hết ván. Xếp quân là hành động ngoài lịch sử nước, `ply` 0; code cần vào ván ngay dùng `GameState::lined_up`. `GameState.points` và điểm thưởng của Tổng lực không đổi: điểm quân còn lại tính từ bàn cờ khi cần.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 26 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 800 giây (chương trình khác chiếm gần hết CPU): 689 test Rust (và 70 test sinh type), không test nào bị bỏ qua, 71 file sinh tự động khớp, `tsc` sạch, 202 test vitest |
| `npm run host:smoke` | qua trong 22 giây khi các tiến trình của bài test được tăng độ ưu tiên (giao thức 22, 71 biến thể); bước mới: xếp quân, điểm và bỏ lượt ở `janggi`. Chạy ở mức ưu tiên thường thì quá hạn 30 giây: `AnalyzeGame` mất 44 giây trong khi chỉ dùng khoảng 11 giây CPU. Tốc độ tìm nước bằng bản 21/12 (cùng một ván: 31,1 so với 31,4 giây CPU), nên không phải do code chậm đi; hạn 30 giây giữ nguyên |
| `npm run e2e` | qua cả `smoke.mjs` và `online.mjs` (67 bước, 95 ảnh) trong 261 giây, các tiến trình của bài test được tăng nhẹ độ ưu tiên; ở mức thường `smoke.mjs` quá hạn 240 giây vì máy bận; đã xem hai ảnh 60 |
| Bot | số ở `docs/rules/bots-measured.md`, mục "Luật thi đấu"; sau khi sửa `sight.rs`, 268 ván trên 10 biến thể sương giống hệt trước |

## Cách hiểu của Claude (đổi được)

- **Roadmap 26, cách hiểu của Claude** (đổi được; `docs/roadmap/26-luat-thi-dau.md`):
  - Đuổi mãi theo luật Liên đoàn Cờ tướng châu Á; vòng lặp bị xử ở lần thứ ba, không cảnh cáo trước.
  - `janggi`: ván đáng lẽ hòa thì tính điểm; hai bên đồng ý hòa thì vẫn hòa. Không có luật "chênh 30 điểm thì xử thắng" và không có đuổi mãi.
  - Trong sương mỗi người bị xét theo những gì mình thấy; thế cờ lặp lại không làm ván hòa.
  - Ăn Lion ở xa mà trong sương có quân canh thì được phép, và mất Lion.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 26 bằng tay**: `janggi` (chọn cách xếp, bỏ lượt, điểm), `xiangqi-fog`, `chu-shogi-fog`.
