# Roadmap 15 — Nhiều người chơi, bàn nhiều hình dạng

User yêu cầu (16/12/2026), không cần chốt:

> làm thêm nhiều chế độ chơi như 3 player, 4 player, ..., không bó buộc ở 2 player (player ở đây có thể vừa là bot thêm vào vừa là người chơi join room online thật).
> làm thêm nhiều loại bàn cờ chứ không chỉ bàn hình chữ nhật 8x8, 10x10, ... có thể làm bàn hình lục giác cho 6 người chơi và nhiều loại khác cho game đa dạng.

## Thiết kế

- **`Color` có 6 giá trị**: `White`, `Black`, `Red`, `Blue`, `Green`, `Yellow`. Biến thể khai báo danh sách người chơi theo thứ tự lượt (`players`); mặc định là Trắng, Đen như cũ, nên mọi biến thể và test cũ không đổi.
- **Hướng của mỗi người chơi** (`Frame`): một ma trận 2x2 số nguyên đổi vector của quân (viết theo hướng của Trắng) sang hướng của người đó, và phép đổi ô sang "tọa độ riêng" của người đó (để xét hàng cuối khi phong cấp, vùng, nhập thành). Đen của bàn 2 người là phép lật dọc như cũ; bàn nhiều người dùng phép xoay (90° trên bàn vuông, 60° trên bàn lục giác).
- **Hình dạng bàn**: ô ngoài bàn là loại ô đặc biệt `void` (không vào, không qua, không thấy, không vẽ). Bàn chữ thập 4 người (14x14 bỏ 4 góc 3x3), bàn kim cương, bàn bát giác, bàn vành khuyên.
- **Bàn lục giác**: lưu bằng tọa độ trục (axial) trong lưới vuông (2R+1)x(2R+1), ô ngoài hình lục giác là `void`. Biến thể có `geometry = "hex"`: khoảng cách và ô kề tính theo lục giác (6 hướng), quân lục giác có bộ quân riêng (`data/pieces/hex_*.toml`, kiểu Gliński), đối xứng `hex6`, `hex12`. Bàn lục giác 3 người và 6 người.
- **Luật nhiều người**: chỉ `capture_royal`. Người mất hết quân royal hoặc hết nước thì bị loại, quân của người đó rời bàn; người cuối cùng còn lại thắng. Lượt đi vòng theo `players`, bỏ qua người đã bị loại. Sương: mỗi người thấy ô quân mình tới được. Mai phục, ô hiệu ứng, kỹ năng dùng chung, quân của người khác đều là địch.
- **Bot nhiều người**: tìm kiếm "paranoid" (mọi đối thủ hợp sức chống mình) trên `GameState` dựng từ view (bàn nhìn thấy); `random`, `greedy` dùng được ngay.
- **Host**: `Match` có N ghế (`Seat::Local | Bot | Remote`), đồng hồ N bên, `Snapshot.players` (danh sách) thay cho `white`/`black`. Phòng online có N ghế: chủ phòng chọn ghế nào là người, ghế nào là bot; khách vào lần lượt các ghế trống.
- **Giao diện**: bàn xoay để người chơi luôn ở dưới; bàn lục giác vẽ bằng SVG; thanh người chơi cho mọi bên; màu quân cho 6 bên.
- FSF, FEN, chiếu hết: chỉ bàn 2 người hình chữ nhật; biến thể khác bị từ chối kèm lý do.

## Kế hoạch cài (17/12/2026)

Mọi thay đổi phải **không đổi gì** với biến thể 2 người hiện có (perft, test, ván lưu): Đen 2 người vẫn là phép lật dọc.

1. **Core**
   - `Color` thêm `Red`, `Blue`, `Green`, `Yellow`; `index()` 0..5. `Board.borrowed` theo 6 màu.
   - `VariantDef.players` (mặc định `["White", "Black"]`) và `geometry = "square" | "hex"`. `Variant::frame(color)`: ma trận nguyên 2x2 `m` và tịnh tiến `t`, ô bàn = `m·ô riêng + t`, vector quân = `m·vector`. Trắng: đơn vị. Đen 2 người trên bàn vuông: lật dọc. Bàn vuông 4 người (cạnh bằng nhau): xoay 90° quanh tâm theo chiều kim đồng hồ (người thứ hai ngồi cạnh trái). Bàn lục giác: xoay `k · 360°/N` quanh tâm (N = 2, 3, 6), tọa độ trục trong lưới (2R+1)x(2R+1), ô lục giác đầu bằng (cột đứng).
   - Movegen: mọi chỗ nhân `dr` với `forward()` đổi thành `variant.orient(color, vector)`; nhập thành theo trục cột của người đó; phong cấp "hàng cuối" = ô phía trước nằm ngoài bàn hoặc là ô `void`; bắt tốt qua đường theo hướng tiến của quân.
   - Setup nhiều người (N > 2 hoặc lục giác): hàng setup chỉ có quân Trắng (chữ hoa); quân người khác là ảnh của quân Trắng qua frame. Vùng (`zones`) cũng vậy.
   - Ô `void` (`data/tiles/void.toml`: không vào, không qua): ô ngoài bàn. Bàn lục giác tự đặt `void` ngoài hình lục giác. Giao diện không vẽ ô `void`.
   - Luật nhiều người: chỉ `capture_royal` (chiếu hết với N > 2 bị từ chối). Lượt theo `players`, bỏ người đã bị loại. Sau mỗi nước, người mất hết quân royal bị loại (quân rời bàn); người tới lượt không còn nước đi cũng bị loại; còn một người thì người đó thắng. Đầu hàng, hết giờ: người đó bị loại. `PlayerView.eliminated` công khai. Hết `max_plies`: hòa.
   - FEN và Fairy-Stockfish từ chối biến thể nhiều người hoặc lục giác, kèm lý do.
2. **Dữ liệu**: bàn chữ thập 4 người (14x14 bỏ góc 3x3), bàn lục giác 3 người và 6 người, bộ quân lục giác (`hex_*`: Xe 6 hướng, Tượng 6 chéo, Mã 12 bước, Hậu, Vua, Tốt kiểu Gliński). `BoardDef` thêm `shape`, `players`; `compose` đặt bản đồ theo quỹ đạo của các frame (2 người: đúng như cũ), cổng nhiều người là cổng một chiều nối vòng.
3. **Bot**: lượng giá "của mình trừ trung bình của các đối thủ"; tìm kiếm paranoid (mọi đối thủ hợp sức: đổi dấu khi chuyển giữa mình và đối thủ); `Position::from_view` theo `players`. Trong sương với N > 2, `alphabeta` chơi như `greedy` (bot đoán sương chỉ biết một đối thủ).
4. **Host**: `Match` N ghế, đồng hồ N bên, `Snapshot.players` thay cho `white`/`black`; `NewGame` trên biến thể nhiều người: người chơi cầm màu đã chọn, các ghế còn lại là bot. Phòng online N ghế: chủ phòng chọn số ghế bot, khách vào các ghế người còn trống.
5. **Giao diện**: bàn xoay theo frame để người chơi luôn ở dưới; bàn lục giác vẽ bằng SVG; thanh người chơi cho mọi bên (người bị loại mờ đi); màu quân cho 6 bên; danh sách nước theo vòng; chọn màu theo danh sách người chơi.

## Đã làm (17/12/2026)

Theo kế hoạch trên, với những chỗ khác sau (cách Claude chọn, đổi được):

- **Bàn**: 5 bàn mới trong `data/boards/`: `hex-11` (lục giác 91 ô, 2 người, bộ quân kiểu Gliński), `hex-11-3` (3 người), `hex-13-6` (lục giác 127 ô, 6 người), `cross-12` (chữ thập, góc 3x3, 6 quân mỗi bên), `cross-14` (góc 3x3, hàng sau đủ 8 quân), cả hai 4 người. Lúc đầu không ai thấy quân của người khác (có test); bán kính 5 không đủ chỗ cho 6 người. Mọi chế độ chơi chơi được trên chúng, trừ mai phục với hơn hai người và quân tùy biến trên bàn lục giác (`ModeDef::supports`). Bàn kim cương, bát giác, vành khuyên chưa làm.
- **Quân lục giác**: 6 quân họ `hex` viết vector đầy đủ (chưa có đối xứng `hex6`, `hex12`); tốt không bắt qua đường. Giao diện vẽ chúng bằng hình quân cờ vua.
- **Luật**: như kế hoạch; thêm **phân xử** (`adjudicated`): host kết thúc ván khi không còn người thật trong ván, người nhiều vật chất nhất thắng. Field công khai tên là `PlayerView.out` (không phải `eliminated`).
- **Bot**: paranoid search cho `alphabeta` không sương; trong sương với hơn hai người `alphabeta` chấm nước như `greedy`.
- **Host**: `Snapshot.players`; ván đấu bot: mọi ghế không phải người là bot cùng loại, cùng cấp. **Đồng hồ chỉ ván hai người** (`ClockView` giữ `white_ms`/`black_ms`). **Phòng online vẫn một chủ phòng và một khách**; với hơn hai người, các ghế còn lại là bot do chủ phòng chọn loại và cấp (`OpenRoom.bot`, `level`, mặc định `alphabeta` mức 3; giao diện chưa có ô chọn nên luôn dùng mặc định).
- **Giao diện**: bàn vuông xoay theo frame; bàn lục giác vẽ bằng các ô HTML đặt tuyệt đối và `clip-path` (không dùng SVG); hàng thanh đối thủ ở trên, người bị loại mờ đi; danh sách nước theo vòng; chọn màu và nhóm "Nhiều người và bàn khác hình" ở bước Bàn; đồng hồ bị khóa khi hơn hai người.

Test: `crates/core/tests/players.rs` (12), `crates/brain/tests/players.rs` (3), `crates/host/tests/players.rs` (6), vitest "games of more than two players" (8), `host:smoke` (bước 4 người, 6 người trong sương, đồng hồ bị từ chối), e2e `smoke.mjs` ảnh `33`–`36`.

## Để lại

- Phòng online có **nhiều khách** (hiện một khách, còn lại là bot), chọn loại và cấp bot của phòng trên giao diện.
- Đồng hồ cho ván hơn hai người.
- Mai phục với hơn hai người (va chạm, dò quân ẩn của nhiều đối thủ).
- ~~Quân tùy biến trên bàn lục giác~~: xong ở [roadmap 33](33-ban-do-va-ban-cua-co-khac.md) (quân tiên), [roadmap 35](35-luc-giac-tam-quoc-va-phong.md) (mọi loại cờ).
- ~~Bot trong sương cho hơn hai người (bộ nhớ và các lần đoán theo từng đối thủ)~~: xong ở [roadmap 35](35-luc-giac-tam-quoc-va-phong.md). Roadmap 29 thử hai cách tìm kiếm trên bàn nhìn thấy: đều thắng ít hơn cách cũ; roadmap 32 tính thêm quân bị ăn lại, hơn cách cũ một ít. Ghi ở roadmap 29: vẫn để lại ([bots.md](../rules/bots.md#nhiều-người-chơi)).
- ~~Chiếu hết trên bàn lục giác~~: xong ở [roadmap 35](35-luc-giac-tam-quoc-va-phong.md) cho ván hai người. Hơn hai người vẫn là bắt vua.
- ~~Bàn kim cương, bát giác, vành khuyên~~: xong ở [roadmap 40](40-viec-con-lai-4.md). Đối xứng `hex6`, `hex12` cho file quân: chưa có, các quân lục giác viết đủ từng hướng.

## Giao thức

v12: `Color` thêm 4 giá trị; `VariantInfo.players`, `geometry`, `frames`; `VariantSummary.players`, `geometry`; `PlayerView.out`; `Snapshot.players` thay `white`/`black`, `PlayerInfo.color`; `ZoneInfo.squares`; `ModeInfo.boards`; `BoardInfo.shape`, `players`; `OpenRoom.bot`, `level`; lý do thắng `adjudicated`. Chi tiết: [../protocol.md](../protocol.md).

## Trạng thái

Xong (17/12/2026). Xem `docs/progress.md`.
