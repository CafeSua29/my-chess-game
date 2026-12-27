# Roadmap 22 — Thả quân và các việc để lại

User yêu cầu (20/12/2026), không cần chốt:

> làm nốt các việc chưa làm đi

Việc chưa làm = mục "Để lại" của [roadmap 21](21-quan-va-luat-moi-2.md) (đứng đầu là thả quân) và những dòng của bảng "Ý tưởng chưa xếp lịch" mà lõi hiện tại đỡ được.

## Thiết kế

### Thả quân (`[drops]` của biến thể)

- Quân địch bị ăn (kể cả ăn phụ) vào **tay** bên ăn, đổi màu; thay cho một nước đi, thả một quân trong tay xuống ô trống. Quân đã phong cấp bị ăn thì về lại loại trước khi phong (`Piece.origin`). Không vào tay: quân royal, quân bị thu phục hay đẩy lùi, quân hồi sinh được, quân chết vì nổ.
- Nước thả là **hành động** `drop`: `e4e4=knight*drop` (`promotion` là loại quân thả), nên mọi code đã bỏ hành động ra vẫn đúng. Ký hiệu `N@e4`.
- Ô thả: trống, thuộc bàn, quân đứng được, không phải đầu cổng hay ô bom; không thả vào ô mà từ đó loại quân ấy không bao giờ đi được nữa (tốt ở hàng cuối, Mã shogi ở hai hàng cuối). Luật thêm, khai theo loại quân: `one_per_file` (nhị bộ), `no_mate` (không chiếu hết bằng tốt thả), `not_first_rank` (tốt cờ vua không thả ở hàng 1).
- Chiếu hết: thả để che chiếu được; nước thả không được để vua mình bị chiếu.
- **Sương**: chỉ thả vào ô **đang thấy** (danh sách nước không nói gì về ô sương). Ô thấy trống mà có quân bị che thì nước thả không xảy ra, quân vẫn ở trong tay, quân bị che lộ ra, mất lượt. Tay của đối thủ chỉ có trong view khi không có gì bị che (không sương, mai phục, rừng, màn khói) hoặc ván đã xong.
- Lặp thế tính cả tay và quân đã phong; ăn quân không xóa lịch sử lặp (quân ăn rồi có thể thả lại).
- Hai người. Không cùng `circe` (cả hai đều nói quân bị ăn đi đâu).
- Biến thể: `crazyhouse`, `shogi` (đủ luật thả), `crazyhouse-fog`; cách chơi `drops`.

### Luật khác

| Field | Luật |
|---|---|
| `benedict = true` | Không ăn quân. Sau mỗi nước, mọi quân địch mà quân vừa đi **tấn công được từ ô mới** đổi sang phe nó; làm vua địch đổi phe thì thắng. Nước đụng quân bị che thì không xảy ra. `capture_royal`, hai người; không cùng các luật chỉ nói về ăn quân |
| `win = "capture_all"` | Không có quân royal: ăn hết quân địch thì thắng (lý do `all_captured`). Với `stalemate_loses` thành cờ đam thật |
| `max_capture = true` | Bắt buộc ăn chuỗi nhiều quân nhất (cờ đam quốc tế). Cần `forced_capture` và `chain_captures`, không sương |
| `[counting]` | Đếm nước của makruk: không còn tốt thì đếm tới `board`; một bên chỉ còn vua thì đếm tới số theo quân mạnh nhất của bên kia, tính cả số quân trên bàn. Hết số đếm thì hòa (`counting`) |
| `circe` | Sửa theo luật gốc: quân tái sinh coi như **chưa đi** (Xe nhập thành lại được, Tốt đi 2 ô được) |

Biến thể: `benedict`, `draughts-10` (cờ đam quốc tế), `checkers` (cờ đam Anh 8x8); `makruk` bật đếm nước. Cách chơi `benedict`.

### Bot và Fairy-Stockfish

- Lượng giá: quân trong tay, khoảng cách tới đích; quiescence thấy ăn phụ. Bot trong sương đoán quân địch thả từ tay.
- FSF dịch thêm: thả quân (`crazyhouse`, `shogi`), đích (`hill`), chiếu n lần (`three-check`); cái gì không khớp tập nước thì vẫn từ chối kèm lý do.

## Test bắt buộc

Mỗi luật có test hành vi. Tay đối thủ không lộ trong sương (hai thế khác nhau ở tay địch cho cùng view), ván ngẫu nhiên giữ bí mật. FSF so tập nước trên thế ngẫu nhiên. Perft `crazyhouse` và `shogi` khớp số công bố.

## Tiến độ

**XONG** 21/12/2026. Giao thức v17, 322 quân, 62 biến thể, 18 cách chơi; `fsf` chơi 14 biến thể.

### Đã làm

- Core: `[drops]`, `benedict`, `capture_all`, `max_capture`, `[counting]`, Circe theo luật gốc; FEN có tay (`[NNb]`) và dấu `~` của quân đã phong; `GameState::from_setup`. Chi tiết: `docs/rules/game.md`, `docs/rules/fog.md`, `docs/rules/ambush.md`.
- 4 quân họ `draughts` (`draughts_man`, `flying_king`, `english_man`, `english_king`); 7 biến thể `crazyhouse`, `crazyhouse-fog`, `shogi`, `minishogi`, `benedict`, `draughts-10`, `checkers`; cách chơi `drops`, `benedict`.
- Bot: tay quân, đích, bắt buộc ăn, ăn phụ, Benedict, đoán tay địch trong sương (`docs/rules/bots.md`, có số đo). FSF: thả quân, đích, chiếu ba lần, đếm nước (`docs/rules/fsf.md`).
- Giao diện: khung tay quân trên thanh người chơi (bấm hoặc kéo để thả), số đếm nước, chữ cho các luật, mục "Thả quân" trong Hướng dẫn, hình quân đam.

### Khác với thiết kế

- Lặp thế 3 lần là hòa ở mọi biến thể, kể cả shogi (luật gốc: 4 lần, bên chiếu mãi thua).
- Tốt thả xuống hàng 2 vẫn đi được hai ô (như crazyhouse ở nơi khác); Xe thả ở góc không nhập thành được.
- Với `max_capture`, quân bị ăn rời bàn ngay nhưng ô của nó chặn đường tới hết chuỗi (`GameState.struck`), cho kết quả như luật quốc tế (nhấc quân sau khi ăn xong); `checkers-10` không bật luật này nên như cũ.

### Để lại

- Luật chiếu mãi, đuổi mãi; đổi Lion của chu shogi; địa hình đổi khi có quân bước vào, cổng dời chỗ, ô bẫy; chi tiết Pháo và cung của janggi.
- Nhiều khách trong một phòng online; đồng hồ và mai phục cho hơn hai người; máy chủ TURN.
- Trên `race-fog` bot mới chưa hơn bot cũ (47,9% qua 96 ván). Chưa đo bot trên `crazyhouse`, `shogi`, `benedict`.
- Bot trong sương có thể tưởng địch vừa thả quân khi không rõ quân nào đã ăn.
