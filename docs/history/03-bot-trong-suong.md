# Lịch sử roadmap 03: bot trong sương

Xong 15/12/2026. Đặc tả gốc và câu trả lời của user: [roadmap/03-bot-trong-suong.md](../roadmap/03-bot-trong-suong.md). Cách bot chơi: [rules/bots.md](../rules/bots.md), mục "Trong sương". Quân vừa bị ăn: [rules/fog.md](../rules/fog.md), mục "Quân vừa bị ăn". Giao thức v7: [protocol.md](../protocol.md).

## Đã làm

- **Lõi**:
  - `MoveEvent.captured_on`: ô quân bị ăn đứng (khác ô đích khi bắt tốt qua đường).
  - `PlayerView.lost`: ô quân của mình vừa bị địch ăn hoặc làm nổ trong lượt gần nhất của địch.
  - `movegen::threats`: số nước của một bên, và các nước sau đó bên đó tấn công một ô. Nó sinh nước mỗi quân một lần và chỉ nhấc quân lên đặt xuống, nhanh hơn nhiều so với đi thử từng nước rồi gọi `is_attacked`.
- **Giao thức v7**: field `lost` (luôn có, rỗng khi không mất quân).
- **Bot `alphabeta`**:
  - `belief.rs`: niềm tin về quân địch khuất (`Belief`, `Ghost`) và bộ đoán bàn (`Sampler`).
  - `fog.rs`: chấm mọi nước trên nhiều lần đoán, trên tối đa 4 thread, gộp kỳ vọng thắng theo thứ tự đoán.
  - `search.rs`: `score_moves` (điểm từng nước với cửa sổ đầy), `Eval::{Full, Fog}`, hằng `MATE_BOUND`.
  - `eval.rs`: `evaluate_fog`, `ROYAL_THREAT`.
  - `position.rs`: `view_board` (bàn chỉ có quân nhìn thấy) và `Position::from_view_and_board` (view cộng một bàn đoán).
  - Ở biến thể có sương bot luôn chơi bằng các lần đoán, kể cả khi thấy vua địch.
  - Mô tả bot trong `AVAILABLE` (hiện trên giao diện) đổi theo.
- **CLI**: `play` in "The enemy took your piece(s) on …".
- **Giao diện**: ô trong `lost` được tô đỏ (cả khi là sương, vẫn giữ sọc sương), nhãn ô có thêm "quân của bạn vừa bị ăn ở đây", dưới bàn có dòng "Quân của bạn vừa bị ăn ở …".
- **Test**:
  - `crates/core/tests/losses.rs` (5 test, có test không rò rỉ) và test `threats_lists_the_moves_that_attack_a_square`.
  - 4 test mới và 2 test sửa trong `crates/brain/tests/alphabeta.rs`.
  - Phần `lost` trong test host `fogged_views_never_carry_hidden_information`; một test vitest (`lostLine`).
  - Bước e2e cuối (ảnh 14): thua quân trong sương trước `greedy`.

## Quyết định

- **`lost` chỉ nêu ô**, không nêu quân nào đã ăn hay nó từ đâu tới: chủ quân luôn biết quân mình biến mất ở đâu, phần còn lại ở trong sương.
- **Bot luôn chơi bằng các lần đoán ở biến thể có sương**, kể cả khi thấy vua địch: tìm kiếm trên phần nhìn thấy coi ô sương là trống nên lao vào quân địch khuất (`xiangqi-fog` 47,5% → 100% trong 20 ván).
- **Mỗi lần đoán chỉ tìm một nước cộng quiescence**, thay cho tìm sâu trên ít lần đoán: nhiều lần đoán quan trọng hơn độ sâu khi phần lớn bàn là sương. Nguy cơ hai nước (địch đưa quân tới tấn công vua mình) và cơ hội (mình tấn công vua địch ở nước sau) được tính bằng `DANGER` và `APPROACH`, nhờ `movegen::threats`.
- **Ô an toàn của `APPROACH` xét trên bàn sau nước đó**: bản đầu xét trên bàn trước nước đi, nên một nước ăn quân ngay cạnh vua địch được coi là an toàn và bot thí quân để "tấn công" vua được che kín. Khi còn gộp theo centipawn, bản kiểm sai đo được cao hơn (bảng dưới); Claude vẫn giữ bản đúng và sửa chỗ gộp điểm, vì nước thí quân đó là lỗi thật (test `in_the_fog_alphabeta_sees_the_defenders_in_sight`).
- **Gộp các lần đoán theo kỳ vọng thắng** `½ + ½ · s / (|s| + 400)`, không theo centipawn. Xem lại một ván thua: niềm tin đúng (Hậu đen đã mất), bot đang hơn nhưng thí Hậu (`c2g6`, trung bình 1 459 so với khoảng 770 của nước yên lặng) vì khoảng 40% lần đoán cho rằng tốt f7 đã đi và Hậu chiếu được vua (+3 000). Trên thang kỳ vọng nước yên lặng được 0,83, nước liều 0,60. Đây là cách làm thường gặp khi gộp các lần đoán (determinization): gộp kết quả ván, không gộp điểm thô.
- **Đo theo số nút** (96 000 nút/nước = 48 lần đoán × 2 000 nút), không theo thời gian: máy đo đang chạy việc khác của user (tới 100% CPU), nên đo theo thời gian thì mỗi nước được ít lần đoán hơn tùy lúc và kết quả không tái hiện được.
- **Không hiển thị "bot đang nghĩ X%"** (user chốt).

## Số đo

`alphabeta` đấu `greedy`, `selfplay --seed 1 --nodes 96000`, 200 ván mỗi ô. Các bản thử trước khi chốt:

| Bản | `fog` | `fantasy-fog` |
|---|---|---|
| Gộp centipawn, kiểm `APPROACH` trên bàn trước nước đi, tìm kiếm đầy đủ khi thấy vua địch | 90,5% | 96,0% |
| Gộp centipawn, kiểm trên bàn trước nước đi, luôn đoán | 90,0% | 96,0% |
| Gộp centipawn, kiểm trên bàn sau nước đi, tìm kiếm đầy đủ khi thấy vua địch | 87,5% | 91,5% |
| Gộp centipawn, kiểm trên bàn sau nước đi, luôn đoán | 86,0% | 91,0% |
| **Gộp kỳ vọng thắng, kiểm trên bàn sau nước đi, luôn đoán (bản chốt)** | **94,0%** | **96,0%** |

Sai số chuẩn của 200 ván quanh 90% là khoảng ±2%, nên chỉ bước đổi cách gộp là rõ ràng. Bảng đủ các biến thể có sương: [rules/bots-measured.md](../rules/bots-measured.md), mục "Kết quả đo". Trước roadmap 03 (100 ms/nước, bàn nhìn thấy): `fog` 69,5%, `fantasy-fog` 51,5%.

## Cách hiểu của Claude

User có thể đổi các điểm sau.

- `lost` gồm cả quân bị nổ do nước của địch (bom). Quân mình tự làm nổ không tính: người đi đã biết.
- Lúc đầu bot biết vị trí mọi quân địch, vì thế ban đầu của biến thể là công khai.
- Quân địch biến mất khỏi ô đang thấy được coi là đã đi vào sương, kể cả ở biến thể có mai phục (có thể nó đang ẩn tại chỗ).
- Hằng số của bot (`ROYAL_THREAT` 3 000, `DANGER` 10 000, `APPROACH` 200, 400 điểm là ¾ ván thắng, tối đa 48 lần đoán theo nút, 480 lần đoán mỗi giây theo thời gian) chỉnh theo kết quả đấu `greedy`.

## Chuyển từ `docs/progress.md` (27/12/2026)

### Nhật ký

- **Bot yếu ở `dungeon-fog`** (16/12/2026, user yêu cầu tìm hiểu và sửa): hai nguyên nhân. (1) Mỗi lần đoán quá chậm (130–210 ms), nên ở 100 ms/nước 54% số nước rơi về bàn nhìn thấy. Sửa trong core, không đổi nước nào bot chọn: mặt nạ sương tính lười (`movegen::Unseen`), `movegen::captures_for` cho quiescence, `is_attacked` bỏ quân ngoài tầm ăn (`Variant::capture_reach`), đường tắt cho `threats`; thêm lỗi phụ: khóa thế của bot nay tính lưới ô khi có quân phá ô. (2) Bot lặp vòng tới hết 400 ply (quân hồi sinh ăn qua ăn lại; nước bị Basilisk trong sương chặn mà bot cứ đi lại): bot nay tin có quân ở ô chặn nước, và phạt nước đã đi từ cùng một cảnh. `dungeon-fog` **70,0% → 97,5%** (40 ván, 100 ms/nước; theo nút cũng 97,5%); đo lại cả bảng sương, không biến thể nào kém quá 1 ván. 5 test mới. → `docs/history/quan-game-khac.md` (phần 16/12/2026)

### Cách hiểu của Claude (đổi được)

- **Roadmap 03, cách hiểu của Claude** (đổi được, chi tiết ở `docs/history/03-bot-trong-suong.md`, mục cuối):
  - `lost` chỉ nêu ô, không nêu quân nào ăn; gồm cả quân bị bom nổ do nước của địch.
  - Lúc đầu bot biết vị trí mọi quân địch (thế ban đầu công khai). Quân địch biến mất khỏi ô đang thấy được coi là đã đi vào sương, kể cả ở biến thể có mai phục.
  - Hằng số của bot chỉnh theo kết quả đấu `greedy`. Chưa làm bot nhìn xuyên sương (`OmniscientBrain`) và hướng Obscuro.
