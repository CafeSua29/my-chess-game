# Lịch sử roadmap 04: kỹ năng của quân

Xong 15/12/2026. Đặc tả gốc, đề xuất K1–K10 và câu trả lời Q1–Q6 của user: [roadmap/04-ky-nang.md](../roadmap/04-ky-nang.md). Luật: [rules/pieces.md](../rules/abilities.md#kỹ-năng) (kỹ năng), [rules/map.md](../rules/map.md) (ô bom), [rules/fog.md](../rules/fog.md), [rules/ambush.md](../rules/ambush.md), [rules/game.md](../rules/game.md) (lượt nhiều nước). Giao thức v6: [protocol.md](../protocol.md).

## Đã làm

- **Lõi**:
  - Field mới của quân: `becomes`, `promotes_on_capture`, `only_royal_captures`, `infects`, `moves_again`, `steps` (tối đa `MAX_STEPS` = 8), `copies` (`last_enemy_mover`, `enemy_kinds`), `sight`.
  - Kiểu nước `teleport`.
  - Loại ô có `explodes`.
  - Lượt nhiều nước: `GameState.pending` (`Pending { square, moves_left }`) và hành động `*stop` (`STOP_ACTION`). `MoveEvent` có thêm `transformed` và `destroyed`.
  - Thứ để quân bắt chước nằm trên `Board::borrowed` (`Borrowed`, `LastEnemy`).
  - Tầm nhìn tính thêm `sight` và luật mượn.
- **Dữ liệu**:
  - 12 quân họ `rogue` (tổng 157 quân): `shifter_rook`, `shifter_bishop`, `squire_errant`, `undying`, `plaguebearer`, `reaver`, `whirlwind`, `raider`, `marauder`, `mimic`, `doppel`, `blinker`.
  - Ô `bomb` (tổng 5 loại ô).
  - Biến thể `chaos-10` (không sương) và `chaos-fog` (sương, mai phục 1 quân); tổng 21 biến thể.
- **Giao thức v6**:
  - `PlayerView.continuation` (chỉ bên tới lượt) và `PlayerView.copying` (chỉ bên có quân bắt chước).
  - `PieceInfo` có thêm các field kỹ năng; `TileInfo` có thêm `explodes`.
- **Bot**:
  - `Position::from_view` dựng lại lượt dở và phần bắt chước.
  - `position_key` tính thêm lượt dở, phần bắt chước và ô bom.
  - Tìm kiếm không đảo dấu khi cùng một bên đi tiếp; quiescence hiểu lượt dở.
  - `greedy` và `random` không cần sửa: chúng chọn trong `legal_moves`.
- **CLI**: `show` in kỹ năng của quân và bán kính nổ của bom; `play` báo lượt chưa xong và cách gõ `XX*stop`.
- **Giao diện**:
  - Tự chọn quân đang đi dở và có nút "Dừng lượt".
  - Chú thích quân ghi kỹ năng; ô bom được vẽ.
  - Ghi Mimic/Doppel đang đi như quân nào.
- **Test**:
  - `crates/core/tests/abilities.rs` (24 test, có test ván ngẫu nhiên không rò rỉ trên `chaos-fog`).
  - 2 test `alphabeta`, 1 test host, 4 nhóm test vitest.
  - Bước `chaos-10` trong e2e (ảnh 12, 13).
- **Kết quả** (200 ván, 100 ms/nước):

  | Cặp đấu | `chaos-10` | `chaos-fog` |
  |---|---|---|
  | `alphabeta` đấu `greedy` | 98,5% | 61,5% |
  | `greedy` đấu `random` | 100% | 99,5% |

## Quyết định

- **Kỹ năng là luật thụ động của quân**, đi kèm nước đi; không có hành động "dùng phép", không hồi chiêu (Q6). Field `abilities` (phép có mục tiêu) vẫn bị từ chối.
- **Lượt dở không đổi `to_move` và `ply`**, địa hình chưa đổi. Mỗi bước có một `MoveEvent` riêng trong lịch sử. Hành động dừng có event nhưng không bao giờ là "nước vừa đi" (`my_last_move`, `opponent_last_move` bỏ qua nó). Đối thủ biết có lượt dở (vẫn chưa tới lượt mình) nhưng không biết quân nào, ở đâu.
- **Luật chiếu không đi cùng lượt nhiều nước, bắt chước và bom**: các quân đó và ô bom chỉ dùng được với `capture_royal`, vì lọc chiếu phải xét cả lượt.
- **Quân bắt chước chọn rule bằng tầm nhìn của luật riêng** (`visible_to_copy`): nếu tính bằng tầm nhìn có cả luật mượn thì thứ được mượn phụ thuộc vào chính nó (vòng lặp), và test ván ngẫu nhiên đã bắt được một trường hợp Doppel mượn quân nó không thấy. Tầm nhìn của view cho quân bắt chước là hợp của luật riêng và luật mượn, nên thứ được mượn luôn nằm trong phần người chơi thấy.
- **Quân dịch chuyển trong sương** sinh nước trên bàn có mặt nạ `unseen`: ô không thấy coi là trống, nên danh sách nước không lộ quân trong sương. Không có sương thì không dùng mặt nạ.
- **Tìm kiếm**: con cùng bên đi thì không đảo dấu điểm và cửa sổ; mỗi bước tốn một ply độ sâu; trong quiescence "đứng yên" khi có lượt dở là dừng lượt.
- **Thứ tự biến đổi**: lây nhiễm > phong cấp thường > `promotes_on_capture` khi ăn > `becomes`. Quân bị chặn đứng yên thì không đổi.

## Cách hiểu của Claude

User có thể đổi các điểm sau; phần lớn đổi được bằng dữ liệu.

- **Blinker** (Q1, "như game gốc"):
  - Đi bằng `teleport mode = "move"` tới mọi ô trống, và ăn bằng bước Vua. Vì vậy quân địch **nhìn thấy** ở xa không bị ăn bằng dịch chuyển.
  - Trong sương, ô không thấy coi là trống: dịch chuyển vào đó mà gặp quân địch thì ăn luôn.
  - Gặp quân royal hay Undying khuất thì nước bị chặn như va chạm quân ẩn (Q4 áp dụng cho dịch chuyển).
  - `sight = 1`: thấy 8 ô kề ("làm lộ các ô xung quanh").
- **Bom** (Q5, "như game gốc"):
  - Nổ khi quân dừng trên ô, không nổ khi trượt qua.
  - Bán kính 1, xóa mọi quân của cả hai bên kể cả quân vừa tới và quân royal; Undying sống sót.
  - Ô bom thành ô thường. Nổ công khai.
  - Hai vua cùng nổ thì người đi thắng.
- **Mimic**: trước nước đầu của địch, khi không thấy nước đó, hoặc khi quân địch vừa đi là quân bắt chước hay quân dịch chuyển, nó đi như Vua (luật riêng). Doppel không mượn Mimic, Doppel, Blinker.
- **Raider và Marauder**: tối đa 3 bước, được dừng sau bất kỳ bước nào. Reaver và Whirlwind được đi thêm một nước sau **mỗi** lần ăn, không giới hạn số lần.
- **Tên, chữ, giá trị** của 12 quân mới là tên riêng của Fog Chess và ước lượng của Claude. Bố cục `chaos-10` và `chaos-fog` (bom ở c5, c6, h5, h6) cũng vậy.

## Chuyển từ `docs/progress.md` (27/12/2026)

### Cách hiểu của Claude (đổi được)

- **Roadmap 04, cách hiểu của Claude** (đổi được, chi tiết ở `docs/history/04-ky-nang.md`, mục cuối):
  - Blinker dịch chuyển tới ô trống và ăn bằng bước Vua, nên quân địch nhìn thấy ở xa không bị ăn bằng dịch chuyển. Trong sương, ô không thấy coi là trống: dịch chuyển vào mà gặp quân địch thì ăn luôn; gặp Vua hay Undying khuất thì nước bị chặn và lộ quân đó. Blinker thấy 8 ô kề.
  - Bom nổ khi quân dừng trên ô, không nổ khi trượt qua. Bán kính 1, xóa mọi quân kể cả quân vừa tới, Vua và Undying (sửa 15/12/2026 theo game gốc), trừ quân `bomb_proof` (Zealot); nổ công khai. Hai Vua cùng nổ thì người đi thắng.
  - Mimic đi như Vua khi chưa có nước của địch, khi không thấy nước đó, hoặc khi quân địch vừa đi là Mimic, Doppel, Blinker hay Wraith.
  - Biến đổi xét theo thứ tự: lây nhiễm, rồi phong cấp thường, rồi phong cấp khi ăn, rồi đổi dạng.
  - Quân nhiều bước, quân bắt chước và bom chỉ dùng với luật bắt vua.
  - Đối thủ biết có lượt dở (vẫn chưa tới lượt mình) nhưng không biết quân nào.
  - Tên, giá trị của 12 quân mới và bố cục `chaos-10`, `chaos-fog`.
- **Phép có mục tiêu và hồi chiêu** (thiết kế gốc của 04) chưa làm vì user chốt không cần hồi chiêu (Q6). Muốn có thì cần một roadmap mới.
