# Roadmap 21 — Thêm quân tùy biến và luật đặc biệt (đợt 2)

User yêu cầu lại (18/12/2026), không cần chốt:

> game vẫn quá ít các quân cờ custom và luật đặc biệt, làm thêm nhiều nhất có thể cho tôi

Roadmap 20 đã làm một đợt (7 kỹ năng, 4 luật, 46 quân). Đợt này thêm những cơ chế **chưa có kiểu nào tương tự** trong game, lấy ý từ các biến thể cờ cổ điển (Ultima, Rococo, Andernach, Circe, Monster, Progressive, ba lần chiếu) và từ bảng "Ý tưởng chưa xếp lịch". Như roadmap 20: mọi kỹ năng và luật là field dữ liệu; tổ hợp chưa chạy được bị từ chối kèm lý do.

## Thiết kế

### Kỹ năng mới của quân (field trong `data/pieces/*.toml`)

| Field | Tên | Luật |
|---|---|---|
| `approaches = true` | Áp sát | Sau một nước đi theo đường thẳng (ngang, dọc, chéo), quân địch đứng ở ô **ngay phía trước** ô nó dừng (cùng hướng đi) bị ăn (Advancer của cờ Rococo, ăn kiểu Fanorona). Ngược với rút lui. |
| `coordinates = true` | Phối hợp | Sau nước của nó, quân địch đứng ở hai "góc" của hình chữ nhật tạo bởi nó và quân royal phe mình (cột của nó × hàng của quân royal, cột của quân royal × hàng của nó) bị ăn (Coordinator của Ultima). |
| `pushes = true` | Đẩy lùi | Ăn quân không royal bằng một nước thẳng thì quân đó **không chết** mà bị đẩy sang ô kế tiếp theo hướng đi, nếu ô đó trống, nó đứng được, không phải đầu cổng hay ô bom; không đẩy được thì nó chết. |
| `cloaks = true` | Màn khói | Quân không royal phe nó đứng kề nó (8 ô, trừ chính nó) bị che với đối thủ như quân trong rừng. Cần sương. |
| `copies = "victims"` | Tắc kè | Ăn quân địch chỉ bằng **chính cách đi của quân bị ăn**: với mỗi loại quân địch đang thấy, nó ăn được quân loại đó nếu rule của loại đó (đi từ ô của nó) với tới (Chameleon của Ultima, bản đơn giản). Không ăn thì đi bằng rule của chính nó. |
| rule `jump` có `multi = true` | Nhảy dài | Như `jump`, nhưng sau quân bị nhảy qua thì hạ xuống **bất kỳ ô trống nào** phía sau trên cùng đường, và có thể nhảy tiếp qua quân địch khác (mỗi quân phải có ô trống ngay sau): mọi quân bị nhảy qua đều bị ăn (Long Leaper của Ultima). |

Áp sát, phối hợp và nhảy dài ăn quân không nằm ở ô đích: là **ăn phụ** như rút lui, kẹp của roadmap 20 (tôn trọng mọi luật bảo vệ, chết như bị ăn, ăn được vua). Áp sát, phối hợp, đẩy lùi, tắc kè, nhảy dài chỉ dùng với `capture_royal`; màn khói dùng được với cả hai (nhưng cần sương, nên thực tế là `capture_royal`).

### Luật mới của biến thể

| Field | Tên | Luật |
|---|---|---|
| `andernach = true` | Đổi phe khi ăn | Quân ăn được quân (hạ xuống, nhảy qua, bắt qua đường) **đổi sang phe của quân bị ăn**, trừ quân royal (cờ Andernach). Ăn phụ không đổi phe. Dùng được với `checkmate` (luật chiếu tính cả việc đổi phe). |
| `circe = true` | Tái sinh (Circe) | Quân không royal chết thì sống lại ở **ô xuất phát** của loại đó bên nó (ô trong thế ban đầu có quân cùng loại, cùng bên, gần ô nó chết nhất theo cột rồi theo hàng), nếu bên nó không biết ô đó có quân; không có ô như vậy thì chết hẳn. Chỉ `capture_royal`, hai người. |
| `moves_by_side = [w, b]` | Quái vật | Trắng đi `w` nước mỗi lượt, Đen `b` nước (cờ Monster: `[2, 1]`), từ lượt đầu. Như `moves_per_turn` về mọi mặt khác. |
| `progressive = n` | Lũy tiến | Lượt thứ k (tính từ 1, cả hai bên) có `min(k, n)` nước (cờ Progressive): Trắng 1, Đen 2, Trắng 3… n từ 2 tới 8. |
| `checks_to_win = n` | Chiếu n lần | Bên nào chiếu đối thủ (quân royal của bên tới lượt bị tấn công sau một lượt) đủ n lần thì thắng, lý do `checks` (cờ ba lần chiếu khi n = 3). Không sương, không mai phục, không quân bị che, hai người. Số lần chiếu của mỗi bên là công khai (`PlayerView.checks`). |

### Cách chơi mới (`data/modes/`)

`andernach`, `circe`, `progressive`, `checks` (luật, ba lần chiếu) và `legion` (loại cờ: như `custom` nhưng bốc quân trong họ mới `legion`). Hai luật về số nước mỗi lượt (`double`, `progressive`) không ghép với nhau, `checks` không ghép với `fog`, `forest`, `ambush`: `ModeInfo.clashes` liệt kê, giao diện khóa thẻ cách chơi đụng nhau.

### Quân và biến thể mới

Họ quân mới `legion` (Quân đoàn), không nằm trong túi quân của loại cờ `custom` (ván lưu cũ ghép lại đúng quân cũ). Biến thể mới: `ultima` (đủ bộ quân Ultima: Kẹp, Phối hợp, Nhảy dài, Tắc kè, Rút lui, Bất động, Vua), `andernach`, `circe`, `monster`, `progressive`, `three-check`, `legion-10` (quân đoàn trên bàn 10x10), `smoke-fog` (màn khói trong sương), `siege-10` (đẩy lùi, áp sát).

## Ảnh hưởng tới code

- `chess-core`: `PieceDef`/`PieceKind`/`PieceInfo` (4 field, `Copies::Victims`), `MoveRule`/`CompiledRule`/`RuleInfo` (`multi`), `VariantDef`/`Variant`/`VariantInfo` (5 field), `WinReason::Checks`, `GameState` đếm số lần chiếu, `PlayerView.checks`, movegen (nhảy dài, tắc kè), `GameState::apply`/`settle` (áp sát, phối hợp, nhảy dài, đẩy lùi, đổi phe, tái sinh), `ambush` (màn khói, va chạm của nhảy dài), compose (cách chơi mới).
- `chess-brain`: khóa thế tính số lần chiếu; bot dựng thế từ view nhận số lần chiếu.
- `chess-fsf`: từ chối kỹ năng và luật mới kèm lý do.
- Giao thức v16.
- Giao diện: chữ cho kỹ năng, luật, kết quả `checks`, họ quân mới, số lần chiếu trên thanh người chơi.

## Test bắt buộc

Mỗi kỹ năng và luật có test hành vi; màn khói và tái sinh có test không rò rỉ trong sương; ván ngẫu nhiên trên biến thể sương mới giữ bí mật; mỗi quân mới có dòng trong `EMPTY_BOARD` (đếm bằng chương trình độc lập); compose ghép mọi cách chơi mới; FSF từ chối kèm lý do.

## Tiến độ

**XONG** 18/12/2026.

- 5 kỹ năng (`approaches`, `coordinates`, `pushes`, `cloaks`, `copies = "victims"`), rule `jump` có `multi`, 5 luật biến thể (`andernach`, `circe`, `moves_by_side`, `progressive`, `checks_to_win`), `WinReason::Checks`, `GameState.checks`, `PlayerView.checks`, `Variant::moves_in_turn`; giao thức v16.
- 38 quân mới họ `legion` (Advancer, Coordinator, Long Leaper, Chameleon, Behemoth, Titan, Smoke Rider, Veil, Warhorse, Springbok, Phalanx…). Catalog có 318 quân trong 12 họ.
- 9 biến thể mới (55 biến thể): `ultima`, `andernach`, `circe`, `monster`, `progressive`, `three-check`, `legion-10`, `smoke-fog`, `siege-10`.
- Loại cờ `legion` và 4 cách chơi mới `andernach`, `circe`, `progressive`, `checks` (20 file chế độ: 4 loại cờ, 16 cách chơi); `ModeInfo.clashes`, `chess-data` chỉ ghép thử các cách chơi không đụng nhau.
- Bot `alphabeta`: lượng giá cộng `CHECK_GIVEN × n²` cho số lần chiếu, khóa bảng chuyển vị có số lần chiếu, thế dựng từ view lấy `view.checks`. Lượt nhiều nước của `moves_by_side`, `progressive` dùng lại `Pending.any_piece`.
- Bot `fsf` từ chối kỹ năng và luật mới kèm lý do (vẫn 9 biến thể; 153 / 318 quân biểu diễn được).
- Giao diện: chữ cho 5 kỹ năng, nhảy dài, 5 luật, kết quả `checks`, họ `legion`; huy hiệu số lần chiếu trên thanh người chơi (`checksBadge`); thẻ cách chơi đụng nhau bị khóa kèm lý do (`ruleClash`).
- Test: `crates/core/tests/legion.rs` (21 test, gồm màn khói không rò rỉ và ván ngẫu nhiên giữ bí mật), thêm 1 test trong `compose.rs` (ghép cả `legion+fog+ambush+progressive+circe`), 1 test bot (`alphabeta_gives_the_winning_check_over_a_capture`), lý do FSF mới, vitest cho chữ và hai hàm mới, bước e2e khóa thẻ `checks`. Chi tiết ở `docs/dev/testing.md`.

## Để lại

- **Thả quân** (crazyhouse, shogi cầm quân): **xong ở [roadmap 22](22-tha-quan-va-viec-de-lai.md)**.
- FSF chưa dịch `andernach`, `circe`, `moves_by_side`, `progressive`, `checks_to_win` (Fairy-Stockfish có `checkCounting`, `circe`… nhưng cần test so tập nước); biến thể `three-check` vì vậy không chơi được với `fsf`. (Roadmap 22: `three-check` đã chơi được; bốn luật kia vẫn từ chối.)
- Circe: quân tái sinh tính là đã đi (không nhập thành, Tốt không đi 2 ô), khác Circe gốc. **Sửa ở roadmap 22**: nay tính là chưa đi.
- Đẩy lùi: ô phía sau có quân bị che thì quân bị ăn chết, nên bên đi đoán được có gì đó ở ô đó (cùng kiểu suy luận với hộ vệ trong sương).
- Tắc kè là bản đơn giản: chỉ mượn cách ăn của những loại quân địch nó thấy bằng luật riêng (như `enemy_kinds`), không mượn của quân bắt chước hay dịch chuyển; trong Ultima gốc nó mượn được của mọi quân trên bàn.
- `checks_to_win` chỉ không sương, không mai phục (đếm chiếu cần thấy vua địch).
- Lượng giá chưa hiểu riêng áp sát, phối hợp, nhảy dài, đẩy lùi, màn khói (bot vẫn đi đúng luật vì nước lấy từ core). (Roadmap 22: quiescence đã thấy ăn phụ bằng áp sát, phối hợp, rút lui, kẹp.)
