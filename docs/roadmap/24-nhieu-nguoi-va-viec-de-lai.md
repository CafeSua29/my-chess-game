# Roadmap 24 — Trộn loại cờ, chọn số người và bot, các việc để lại

User yêu cầu (21/12/2026), không cần chốt:

> làm nốt các việc trong mục chưa làm đi, ngoài ra, hiện tại khi chọn loại cờ để chơi chỉ chọn đc 1 loại (radio), nếu muốn chơi mix nhiều loại thì ko đc, đổi sang kiểu chọn đc nhiều (checkbox) cho tôi, thêm cả phần chọn số lượng player/bot khi tạo trận nữa

"Mục chưa làm" là: chiếu mãi, đuổi mãi, luật đổi Lion, chi tiết Pháo và cung của janggi; cổng dời chỗ, ô bẫy, địa hình đổi khi có quân bước vào; nhiều khách trong một phòng, đồng hồ và mai phục cho ván hơn hai người, máy chủ TURN; đo Elo các mức.

## Thiết kế

| Phần | Việc |
|---|---|
| A | Loại cờ chọn nhiều được: chuỗi `classic+eastern+fog`, hàng sau chia từng ô cho các loại cờ; loại cờ mới `eastern`; bàn `cross-14-3` (3 người), `hex-13-5` (5 người) để có đủ 2–6 người |
| B | Chọn số bên, số người ở máy này, bot riêng từng ghế; nhiều người một máy thay nhau (màn che khi ván có gì bị che) |
| C | Đồng hồ cho mọi số người: hết giờ là bị loại |
| D | Phòng online nhiều khách, bắt đầu sớm, cho khách ra khỏi phòng, đấu lại và xin đi lại với mọi số người |
| E | Mai phục với hơn hai người: "ai biết quân nào" tính theo từng người |
| F | Chiếu mãi, đuổi mãi: lặp thế đủ số lần thì bên chiếu (đuổi) suốt vòng lặp thua |
| G | Lion: đi hai bước trong một lượt, ăn tại chỗ, nhảy; luật đổi Lion; biến thể `chu-shogi` |
| H | Janggi: Pháo không nhảy qua và không ăn Pháo, đường chéo trong cung, bỏ lượt; biến thể `janggi` |
| I | Cổng dời chỗ theo lịch, ô bẫy dùng một lần, ô đổi khi quân bước vào hay rời đi |
| J | Máy chủ TURN do người chơi tự khai trong Cài đặt |
| K | Đo Elo các mức bằng Fairy-Stockfish giới hạn sức |

## Test bắt buộc

Mỗi luật có test hành vi và ca bị từ chối. Mọi thứ đụng tới view có test không rò rỉ (ván sương nhiều người ở một máy, phòng bốn người, mai phục hơn hai người). e2e: trộn loại cờ, hai người một máy có và không có sương, phòng ba máy.

## Đã làm

Xong 21/12/2026, giao thức v19 (A–D) rồi v21 (E–K; v20 là roadmap 25 làm xen giữa).

- **A, B, C, D**: như thiết kế. Loại cờ là ô đánh dấu; `cross-14-3`, `hex-13-5`; bước "Người chơi" có số bên, số người ở máy này, bot và mức riêng từng ghế; đồng hồ và phòng online cho mọi số người. Luật ở [game.md](../rules/players.md#nhiều-người-ở-một-máy-phòng-nhiều-khách).
- **E**: mai phục cho 3 tới 6 người: mỗi người dò bằng quân của mình ([ambush.md](../rules/ambush.md)).
- **F**: `repetition = n` và bảng `[perpetual]` (`chase`, `free`, `prized`). Chiếu mãi thua ở `xiangqi`, `janggi`, `shogi`, `shogi-lite`, `minishogi`; đuổi mãi thua ở `xiangqi`; shogi đếm 4 lần. Lý do thắng `perpetual_check`, `perpetual_chase`. Bot `fsf` tự tránh nước lặp sẽ thua, vì nó chỉ thấy thế hiện tại.
- **G**: rule `again = "any" | "line"`, bảng `[trade]`, bảng `[promotions]` (`on_entry`, mỗi quân phong một lần); quân `lion`, `soaring_eagle`, `horned_falcon`, `crown_prince`; biến thể `chu-shogi` (12x12, 46 quân mỗi bên).
- **H**: rule `shuns`, vùng `palace_lines`, `pass`, `bikjang`; năm quân `palace_*`; biến thể `janggi`. Perft trùng với `janggi` có sẵn của Fairy-Stockfish 14.
- **I**: loại ô `trap`, `thin_ice`, `cracked_ice`, `soft_ground`, `sapling` nhờ `fatal`, `trodden_to`, `crumbles_to`; bảng `[portal_cycle]`; biến thể `glacier-10`, `ruins-fog`; cách chơi `traps`, `wander` ([map.md](../rules/map.md)).
- **J**: ô nhập TURN trong Cài đặt, nút "Thử máy chủ"; ván đi thẳng, qua TURN, rồi mới tới relay ([protocol.md](../protocol-online.md#turn-của-người-chơi)). e2e có máy chủ TURN giả.
- **K**: lệnh `chess-cli elo` và số đo ở [bots.md](../rules/bots.md#elo-của-các-mức).

## Khác với thiết kế

Bốn mục đầu dưới đây là tình trạng lúc xong roadmap 24; [roadmap 26](26-luat-thi-dau.md) đã làm nốt mục 1, 2 và phần lặp thế, đổi quân, phong cấp trong sương của mục 4.

- Đuổi mãi chỉ cài phần lõi của luật châu Á: một quân đuổi một quân. Trường hợp đặc biệt của luật thi đấu (hai quân cùng đuổi, vừa chiếu vừa đuổi xen kẽ) thì hòa.
- `janggi` không tính điểm khi hòa và không cho chọn cách xếp Mã, Tượng: thế đầu là một trong bốn cách xếp truyền thống.
- `chu-shogi`: Tốt vào vùng mà không phong thì không có cơ hội thứ hai ở hàng cuối (luật gốc cho Tốt cơ hội đó).
- Lặp thế, luật đổi quân, phong cấp khi vào vùng, bikjang chỉ cho ván hai người, không sương, không mai phục: ở ván có gì bị che, những luật đó sẽ nói cho người chơi biết chuyện ngoài tầm mắt.
- Game không kèm máy chủ TURN nào: không có TURN công cộng miễn phí nào đủ ổn định, và tài khoản đặt trong app thì ai cũng lấy ra được.

## Để lại

- Cách xếp quân đầu ván và tính điểm của janggi; luật thi đấu đầy đủ về đuổi mãi; chiếu mãi, đuổi mãi và đổi Lion trong sương: làm xong ở [roadmap 26](26-luat-thi-dau.md).
- ~~Fairy-Stockfish chơi `janggi` bằng biến thể có sẵn của nó~~: đã làm ở roadmap 29.
- `alphabeta` trong sương với hơn hai người vẫn chấm nước như `greedy` (từ roadmap 15; roadmap 29 đo hai cách tìm kiếm, đều yếu hơn). Từ [roadmap 35](35-luc-giac-tam-quoc-va-phong.md) nó đoán quân của từng đối thủ và mạnh hơn hẳn `greedy`.
