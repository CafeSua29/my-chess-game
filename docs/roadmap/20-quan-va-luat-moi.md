# Roadmap 20 — Thêm nhiều quân tùy biến và luật đặc biệt

User yêu cầu (18/12/2026), không cần chốt:

> game vẫn quá ít các quân cờ custom và luật đặc biệt, làm thêm nhiều nhất có thể cho tôi

## Thiết kế

Ba phần: kỹ năng mới của quân, luật mới của biến thể, và dữ liệu (quân, biến thể, cách chơi) dùng chúng. Mọi kỹ năng và luật mới là field dữ liệu như các roadmap trước; tính năng nào chưa đi được với một tổ hợp thì bị từ chối kèm lý do.

### Kỹ năng mới của quân (field trong `data/pieces/*.toml`)

| Field | Tên | Luật |
|---|---|---|
| `stealth = true` | Ẩn thân | Quân không royal luôn bị che với đối thủ như quân đứng trong rừng: đối thủ chỉ thấy nó khi một quân của họ ở trong tầm `detect`. Cần sương (`fog = true`). Dùng lại toàn bộ luật mai phục (bàn tin, va chạm, dò). |
| `withdraws = true` | Rút lui | Đi một nước theo đường thẳng (ngang, dọc, chéo) mà ô ngay **phía sau** ô xuất phát (ngược hướng đi) có quân địch thì quân đó bị ăn (Withdrawer của cờ Ultima). |
| `pinches = true` | Kẹp | Sau mỗi nước của nó, quân địch đứng kề ngang/dọc ô nó dừng mà ô bên kia (cùng đường) có quân phe mình thì bị ăn (Pincer của Ultima, cờ hasami). |
| `paralyzes = true` | Làm tê liệt | Quân **địch** đứng kề nó không đi được (Immobilizer của Ultima). Khác `freezes` (cả hai phe). |
| `guards = n` | Hộ vệ | Quân không royal phe nó cách nó tối đa n bước vua (trừ chính nó) không bị ăn. Như `shields` nhưng cho quân thường. |
| `converts = true` | Thu phục | Ăn một quân không royal (không nổ, không hồi sinh, không chết theo) thì quân đó đổi sang phe mình và đứng ở ô nó vừa rời. |
| `perishes = true` | Liều thân | Ăn quân xong (kể cả ăn kiểu rút lui, kẹp) thì nó chết. |

Ăn kiểu rút lui và kẹp là ăn thật: tôn trọng mọi luật bảo vệ (bất tử, thánh địa, che chắn, hộ vệ, tha quân royal), quân bị ăn chết như bị ăn (nổ, hồi sinh, chết theo). Chỉ dùng với `capture_royal` (luật chiếu không tính được chúng), như `converts`, `perishes`.

### Luật mới của biến thể

| Field | Tên | Luật |
|---|---|---|
| `stalemate_loses = true` | Hết nước là thua | Bên tới lượt không còn nước nào (không bị chiếu) thì thua, lý do `stalemate`. Bật cho `xiangqi`, `xiangqi-fog`, `shogi-lite`, `shatranj` (đúng luật gốc). |
| `extinction = true` | Tuyệt chủng | Bên nào mất hết quân của một loại có trong thế ban đầu của mình thì thua, lý do `extinction`. Hai người chơi. |
| `moves_per_turn = 2` | Hai nước mỗi lượt | Mỗi lượt đi 2 nước, bằng quân nào cũng được (cờ Marseillais); lượt đầu của Trắng chỉ 1 nước. Chỉ `capture_royal`, hai người; không đi cùng quân nhiều bước, đi thêm, ăn liên tiếp. |
| `rifle = true` | Bắn tại chỗ | Mọi nước ăn quân, quân ăn đứng nguyên ô (như `returns` cho mọi quân); ăn ở hàng cuối thì không phong cấp. |

### Cách chơi mới (`data/modes/`, ghép được với mọi loại cờ)

`shuffle` (Xáo hàng sau, kiểu Fischer Random: hàng sau xáo theo seed, Tượng hai màu ô, Vua giữa hai Xe, hai bên đối xứng), `atomic`, `forced` (bắt buộc ăn), `extinction`, `double` (hai nước mỗi lượt), `rifle`, `stalemate`. Loại cờ mới `arcane` (Quân huyền thuật): như `custom` nhưng bốc quân trong họ mới `arcane`.

### Quân và biến thể mới

Họ quân mới `arcane` (Huyền thuật), không nằm trong túi quân của loại cờ `custom`, để ván lưu cũ ghép lại đúng quân cũ. Biến thể mới: `marseillais`, `extinction`, `rifle`, `knightmate` (vua đi như Mã), `arcana` (bộ quân kiểu Ultima), `shadows-fog` (quân ẩn thân), `conclave-10` (thu phục, hộ vệ, liều thân, kẹp).

## Ảnh hưởng tới code

- `chess-core`: `PieceDef`/`PieceKind`/`PieceInfo` (7 field), `VariantDef`/`Variant`/`VariantInfo` (4 field), `WinReason::Stalemate`, `WinReason::Extinction`, `Pending.any_piece` (lượt nhiều nước bằng quân nào cũng được), `ambush::is_covered` (ẩn thân), movegen (tê liệt, hộ vệ, bắn tại chỗ), `GameState::apply`/`settle` (rút lui, kẹp, thu phục, liều thân), compose (cách chơi mới, xáo hàng sau, họ quân của loại cờ).
- `chess-brain`: bot trong sương giải thích được nước bị chặn bởi quân tê liệt, hộ vệ; khóa thế tính `any_piece`.
- `chess-fsf`: từ chối kỹ năng và luật mới kèm lý do; `stalemate_loses` dịch thành `stalemateValue = loss`.
- Giao thức v15: field mới của `PieceInfo`, `VariantInfo`, `Continuation`, `WinReason`.
- Giao diện: chữ cho kỹ năng, luật, lý do thắng, họ quân mới, dòng trạng thái "nước thứ hai của lượt".

## Test bắt buộc

Mỗi kỹ năng và luật có test hành vi; ẩn thân, tê liệt, hộ vệ có test không rò rỉ trong sương; ván ngẫu nhiên trên biến thể sương mới giữ bí mật; mỗi quân mới có dòng trong `EMPTY_BOARD` (đếm bằng chương trình độc lập); compose ghép mọi cách chơi mới; FSF từ chối kèm lý do.

## Tiến độ

**XONG** 18/12/2026.

- 7 kỹ năng, 4 luật biến thể, `WinReason::Stalemate`/`Extinction`, `Pending.any_piece` trong `chess-core`; giao thức v15.
- 46 quân mới: 45 quân họ `arcane` và `royal_knight` (họ `fairy`, cho `knightmate`). Catalog có 280 quân trong 11 họ.
- 7 biến thể mới (46 biến thể): `marseillais`, `extinction`, `rifle`, `knightmate`, `arcana`, `shadows-fog`, `conclave-10`. `xiangqi`, `xiangqi-fog`, `shogi-lite`, `shatranj` bật `stalemate_loses`.
- Loại cờ `arcane` và 7 cách chơi mới: `shuffle`, `atomic`, `forced`, `extinction`, `double`, `rifle`, `stalemate` (15 file chế độ).
- Bot `fsf` dịch thêm `knightmate` (9 biến thể) và `stalemateValue`; từ chối kỹ năng và luật mới kèm lý do. 153 / 280 quân biểu diễn được.
- Giao diện: chữ cho 7 kỹ năng, 4 luật (chú giải và hướng dẫn qua `specialRuleLines`), 4 kết quả mới, họ `arcane`, dòng trạng thái của nước thứ hai trong lượt (không tự chọn quân khi `any_piece`).
- Test: `crates/core/tests/arcane.rs` (20 test), thêm 3 test trong `compose.rs`, 1 test bot trong `alphabeta.rs`, 1 test FSF, 1 test host (`two_moves_a_turn_go_through_the_host`), vitest cho chữ mới, bước e2e `marseillais`. `npm run check`, `host:smoke`, `e2e` pass. Chi tiết ở `docs/dev/testing.md`.

## Để lại

- FSF chưa dịch `moves_per_turn`, `rifle` (`extinction` dịch được từ roadmap 29) (Fairy-Stockfish có `extinctionValue`, `multimoves`… nhưng cần test so tập nước).
- Bot `greedy` và lượng giá của `alphabeta` không hiểu riêng các kỹ năng mới (chúng vẫn đi đúng luật vì nước lấy từ core); bot không biết lượt 2 nước có thể ăn vua ở nước thứ hai khi tính nước đầu ngoài phạm vi tìm kiếm.
- `moves_per_turn` cùng số cho hai bên; Progressive chess, Monster chess chưa có (bảng ý tưởng).
