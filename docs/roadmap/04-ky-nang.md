# 04 — Kỹ năng/phép của quân

**XONG 15/12/2026** (kỹ năng thụ động K1–K10). Việc đã làm, quyết định và cách hiểu của Claude: [history/04-ky-nang.md](../history/04-ky-nang.md). Luật: [rules/pieces.md](../rules/abilities.md#kỹ-năng) (kỹ năng), [rules/map.md](../rules/map.md) (ô bom). User chốt Q6 là không có hồi chiêu, nên **phép có mục tiêu và hồi chiêu** (`Cast`, `[[abilities]]` của đặc tả gốc) chưa làm: field `abilities` vẫn bị từ chối với thông báo rõ ràng. Đặc tả gốc và đề xuất giữ nguyên dưới đây.

**04 — Kỹ năng/phép của quân.** **CẦN CHỐT VỚI USER trước khi code**: danh sách kỹ năng và luật cụ thể (tầm, mục tiêu, hiệu ứng, hồi chiêu); dùng kỹ năng có thay cho nước đi không; dùng phép có làm lộ vị trí không, có mở tầm nhìn không. Thiết kế đề xuất: `Action = Move{…} | Cast{from, ability, target}` (tăng `PROTOCOL_VERSION`), `[[abilities]] kind/range/target/duration/cooldown` trong TOML, trạng thái và cooldown trong GameState, movegen sinh luôn cả `Cast` để bot ở 02/03 tự xét được. Fairy-Stockfish không hỗ trợ phần này.

## Đề xuất: quân cần kỹ năng từ các game cờ roguelike (14/12/2026)

User muốn thêm toàn bộ quân của các game cờ có quân tùy biến (có nhắc The Ouroboros King). Các quân chỉ khác ở **cách đi** đã được thêm như dữ liệu (họ `rogue`, `historic`, `fairy`; xem [pieces-sources.md](../rules/pieces-sources.md), mục "Quân lấy từ game khác"). Các quân dưới đây cần **trạng thái hoặc luật riêng**, tức là kỹ năng, nên đang chờ user chốt. Tên quân đề xuất là tên riêng của Fog Chess, không lấy tên nhân vật của game khác.

| # | Cơ chế | Quân đề xuất | Dạng dữ liệu đề xuất | Đụng tới sương, mai phục |
|---|---|---|---|---|
| K1 | **Đổi dạng sau mỗi nước**: đi như Xe, rồi thành quân đi như Tượng, và ngược lại | `shifter_rook` ↔ `shifter_bishop` | `after_move = "<id>"` ở quân: đi xong thì đổi kind | Đối thủ thấy quân đổi dạng nếu thấy ô đó; quân ẩn vẫn ẩn |
| K2 | **Phong cấp khi ăn**: đi như Vua hoặc nhảy chéo 2 ô; ăn được quân thì thành Hậu | `squire_errant` | `promotes_on_capture = "queen"` | Không |
| K3 | **Bất tử**: chỉ quân royal mới ăn được nó (đi như Vua) | `undying` | `capturable_by = ["royal"]` | Nước ăn quân ẩn bất tử thì sao? (câu hỏi Q4) |
| K4 | **Lây**: quân nào ăn nó thì biến thành nó, trừ quân royal | `plaguebearer` | `on_captured = "infect"` | Không |
| K5 | **Đi thêm sau khi ăn**: đi như Vua; ăn quân thì được đi thêm một nước nữa trong cùng lượt | `reaver` | `on_capture = "move_again"`: lượt chưa kết thúc, chỉ quân đó được đi | Đổi cấu trúc lượt: `GameState`, view, giao thức, bot đều phải biết "đang giữa lượt" |
| K6 | **Nhiều bước trong một lượt**: tối đa 3 bước ngang/dọc, được rẽ | `raider` | Hai cách, xem Q2 | Xem Q2 |
| K7 | **Bắt chước**: đi như quân đối thủ vừa đi nước trước | `mimic` | `moves_as = "last_enemy_mover"` | **Rò rỉ**: trong sương, bên đi không biết đối thủ vừa đi quân gì (Q3) |
| K8 | **Đi như bất kỳ quân địch nào** | `doppel` | `moves_as = "any_enemy_kind"` | Dùng danh sách quân của biến thể (công khai) hay chỉ quân địch đang thấy? (Q3) |
| K9 | **Dịch chuyển**: tới bất kỳ ô trống nào, ăn như Vua | `blinker` | `kind = "teleport"` | **Rò rỉ nặng**: nước hợp lệ = mọi ô trống, tức là lộ vị trí mọi quân địch (Q1) |
| K10 | **Ô bom**: quân nào ăn/đi vào ô bom thì nổ, xóa mọi quân quanh nó | ô `bomb` (map) | `[[tiles]]` có `explodes = 1` (bán kính) | Nổ làm lộ quân ẩn quanh đó? Xóa cả Vua? (Q5) |

Đề xuất thứ tự nếu user đồng ý: K1, K2, K3, K4 trước (chỉ thêm field cho quân, không đổi cấu trúc lượt, không đụng giao thức ngoài thông báo sự kiện). K5, K6, K7, K8 sau (đổi cấu trúc lượt hoặc cần chốt luật sương). K9, K10 cuối, sau khi chốt Q1, Q5.

### Câu hỏi cần user chốt

- **Q1 (dịch chuyển trong sương)**: quân dịch chuyển chỉ được tới ô **nó đang thấy** (không rò rỉ, nhưng yếu), hay tới **mọi ô** và nếu ô đó có quân địch đang khuất thì nước bị chặn như quân ẩn (va chạm, lộ quân)?
- **Q2 (nhiều bước)**: quân đi 3 bước có ăn được nhiều quân trên đường không? Nếu **không** (dừng ở quân đầu tiên) thì đây chỉ là một kiểu di chuyển mới, không cần kỹ năng, làm ngay được. Nếu **có** thì cần nước đi nhiều chặng (giống Lion của chu shogi).
- **Q3 (bắt chước trong sương)**: quân bắt chước dùng quân nào khi bên đi không thấy nước trước của đối thủ? Đề xuất: chỉ bắt chước khi nước đó nằm trong tầm nhìn, không thì đi như Vua.
- **Q4 (bất tử + mai phục)**: quân ăn nhầm quân bất tử đang ẩn thì sao? Đề xuất: nước bị chặn như va chạm quân ẩn, quân bất tử bị lộ.
- **Q5 (bom)**: nổ có xóa quân mình, quân royal (tức là thua ngay) không; nổ có làm lộ các ô xung quanh không?
- **Q6**: mấy kỹ năng này có cần hồi chiêu (cooldown) như thiết kế gốc của 04 không, hay chỉ là luật thụ động của quân?

### Trả lời của user (15/12/2026)

- **Q1**: làm giống game gốc: dịch chuyển tới mọi ô, gặp quân địch ở ô đó thì ăn, kèm các luật khác của game gốc như làm lộ các ô xung quanh.
- **Q2**: có, quân đi nhiều bước ăn được nhiều quân trên đường.
- **Q3**, **Q4**: như đề xuất.
- **Q5**, **Q6**: làm như game gốc (Q6: không có hồi chiêu).

### Tên trong file save của game

Thư mục save của The Ouroboros King trên máy user (`AppData\LocalLow\…\The Ouroboros King`) có hai file CSV nhỏ liệt kê tên quân user đã gặp. Ngoài các quân trên còn có `general_king`, `royal_guard`, `glass_queen`, `war_wagon`, `spirit`, `superknight`, `aoe`. Cách đi của chúng không có trong mô tả công khai nào tìm được, nên chưa thêm. User mô tả cách đi thì thêm được ngay nếu chỉ là cách đi (dữ liệu), hoặc đưa vào bảng trên nếu cần kỹ năng.

**Cập nhật 15/12/2026**: đã giải quyết. User cho đọc file của game; bảng đủ 57 quân có trong log của game, và mọi quân (cả 7 tên trên) đã có quân tương ứng. Xem `docs/history/quan-game-khac.md`, phần 15/12/2026.
