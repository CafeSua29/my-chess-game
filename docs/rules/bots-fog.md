# Bot `alphabeta`: trong sương và ở luật riêng

## `alphabeta`

Code ở `crates/brain/src/`: `position.rs` (dựng thế), `search.rs` (tìm kiếm), `eval.rs` (lượng giá), `alphabeta.rs` (bot), `belief.rs` và `fog.rs` (trong sương, roadmap 03), `sight.rs` (dự phòng trong sương).

### Dựng thế từ view

`Position::from_view` dựng một `GameState` chỉ từ những gì view cho biết: quân trong `cells` (kể cả cờ `hidden` của quân mình đang mai phục), lưới ô `tiles`, `unmoved` thành cờ `moved`, `en_passant`, `halfmove_clock` (vắng thì coi là 0), `ply`, bên tới lượt. Sổ sách này chỉ đủ ở biến thể không sương, không mai phục (xem [fog.md](fog.md)); khi đó thế dựng lại **đúng bằng** thế thật: cùng nước hợp lệ, cùng khóa (test `a_view_without_fog_rebuilds_the_whole_position`).

Kỹ năng (roadmap 04, [pieces.md](abilities.md#kỹ-năng)): lượt đang dở (`view.continuation`) thành `GameState.pending`, nên thế dựng lại chỉ cho quân đó đi tiếp hoặc dừng. Quân bắt chước của mình lấy luật từ `view.copying` (`last_enemy` vắng thì coi là chưa thấy nước nào, đi bằng luật của chính nó); Mimic của địch được coi là đã thấy nước vừa đi của mình (quân đứng ở `my_last_landing`). Từ đó trở đi core tự cập nhật phần bắt chước sau mỗi nước trong cây tìm kiếm.

Trong sương `from_view` coi ô sương là trống, quân địch là đã đi, quân địch ẩn chưa bị phát hiện là không có. Nếu **quân royal của địch nằm ngoài tầm nhìn** thì không dựng được thế (`PositionError::NoRoyalInSight`), vì engine sẽ coi ván đã kết thúc. Vì vậy ở biến thể có sương bot không tìm kiếm trên thế dựng từ view mà chơi bằng các lần đoán (mục "Trong sương" dưới), **kể cả khi thấy vua địch**: tìm kiếm trên phần nhìn thấy coi ô sương là trống, nên lao vào quân địch khuất. Ở `xiangqi-fog` hai Tướng thường thấy nhau từ sớm; khi bot còn tìm kiếm trên phần nhìn thấy những lúc đó, nó thua `greedy` (47,5% trong 20 ván, Pháo khuất ăn Tướng), chơi bằng các lần đoán thì thắng 100%.

### Dự phòng: bàn nhìn thấy

Khi không dựng được lần đoán nào, bot chơi trên **bàn nhìn thấy** (`sight.rs`, cách chơi trong sương trước roadmap 03):

- Mỗi nước được đi thử trên bàn chỉ có các quân trong tầm nhìn (`movegen::play`), rồi các nước ăn quân qua lại giữa những quân đó được tìm hết (quiescence, sâu tối đa 8). Bot vì thế thấy quân của mình sẽ bị quân địch nhìn thấy ăn, và thấy quân địch có quân bảo vệ trong tầm nhìn.
- Điểm chỉ là **vật chất**, không có điểm vị trí: các nước yên lặng bằng điểm nhau, nên bot chọn ngẫu nhiên giữa chúng (theo thứ tự đã trộn bằng seed). Quân tản ra và dò sương như `greedy`. Bản có điểm vị trí (trung tâm, độ cơ động, tiến về ô xuất phát của vua địch) thua `greedy` trên bàn lớn (`mega-16` 18%, `river-10` 27–39%), vì quân cứ đứng mãi ở cùng những ô "tốt".
- Đi quân royal mà không ăn quân bị trừ 60 điểm: vua đứng yên trong góc của mình thì khó bị tìm thấy hơn. Thiếu luật này bot chỉ ngang `greedy`.
- Bàn nhìn thấy dùng `movegen::play`, không có kỹ năng: mỗi bước của lượt nhiều bước được chấm như thể đối thủ đi ngay sau đó, quân không đổi dạng, bom không nổ. Hành động dừng lượt được chấm như mai phục (bàn không đổi). Bot vẫn luôn đi nước hợp lệ vì nước được chọn trong `view.legal_moves`.

### Trong sương (roadmap 03)

**Niềm tin** (`belief.rs`). Bot giữ một "bóng" cho mỗi quân địch: loại quân, ô biết lần cuối, ply lúc biết, có đang thấy không, đã rời ô đó chưa (`gone`), đã từng đi chưa. Lúc đầu là quân địch của thế ban đầu (thông tin công khai). Mỗi lượt (`Belief::update`):

- Quân địch nhìn thấy được ghép với bóng: đúng ô và loại, rồi cùng loại gần nhất, rồi cùng tính royal gần nhất (gần theo bước Vua, hòa thì theo Manhattan). Quân thấy mà không ghép được (phong cấp, đổi dạng) thành bóng mới.
- Bóng không còn thấy mà ô cũ đang thấy (và không có nó) thì là đã đi: `gone`.
- Mỗi ô trong `view.lost` ([fog.md](fog.md)) mà không thấy quân địch nào: bot chọn một bóng khuất, ưu tiên bóng tới được ô đó bằng một nước của chính nó, rồi bóng gần nhất, và đặt nó vào ô đó (phong cấp nếu ô đó là ô phong cấp của nó).
- Nước bot vừa đi ăn một bóng đang thấy mà không bị chặn (`Belief::chose`, không có `collision`) thì bóng đó bị xóa.
- Nước của bot bị chặn (`view.collision`) mà ô chặn nằm trong sương (Basilisk đóng băng quân vừa đi, Heir che quân royal bot định ăn, quân ở cuối nước dịch chuyển mà nước đó không ăn được): bot đặt vào ô chặn một bóng khuất **giải thích được** lần chặn (quân `freezes` hay `paralyzes` kề ô quân vừa đứng; quân `shields` đủ gần ô đích; quân `guards` đủ gần ô đích khi quân bot định ăn ở đó không phải royal (roadmap 20); quân royal, `warded` hay `only_royal_captures` ở chính ô đích, hoặc ô đích là thánh địa), không có thì bóng gần nhất. Nhờ vậy các lần đoán cũng chặn nước đó và bot không thử lại nó mãi (thêm ngày 16/12/2026: trước đó một ván `dungeon-fog` hết 400 ply vì bot cứ phong cấp bằng một quân đang bị Basilisk trong sương đóng băng).
- **Tay của đối thủ** (`[drops]`, roadmap 22; `Belief::hand`): view trong sương không cho biết tay địch, nhưng quân chỉ đổi phe chứ không mất. Mỗi loại: số quân lúc đầu trừ quân của bot (trên bàn và trong tay) trừ quân địch bot tin còn sống = quân địch đang cầm, hoặc đã thả khuất mắt. Thấy một quân địch lạ mà địch có thể đang cầm loại đó thì tin là nó vừa được thả, không phải một bóng ở xa chạy tới. Mỗi lần đoán bàn, mỗi quân trong tay địch có 1/3 khả năng (`DROPPED_ONE_IN`) được đặt đâu đó trong sương. Giới hạn: khi không rõ quân nào đã ăn (hai Tốt đều có thể), bot có thể tưởng địch vừa thả quân.

- **Cờ Tư Lệnh** (roadmap 23): mỗi quân của một nhóm là một bóng riêng, kể cả quân được chở (`view.carried`). Bóng ở cùng ô được xếp lại thành nhóm khi đoán bàn. Quân địch đổi loại bằng cách thành anh hùng, nên anh hùng mới thấy được ghép với bóng của loại gốc; từ roadmap 40 quân của cờ khác cũng phong cấp hay biến thành quân khác được, và bóng của chúng được ghép theo mọi loại nó có thể thành (`belief::may_become`). Máy bay của bot bị bắn rơi (`view.shot_down`) thì bot đặt một khẩu phòng không khuất mắt vào nơi che được ô đó, nên không bay lại vào cùng vùng.
- **Cờ Tư Lệnh, cân rủi ro bay** (roadmap 27): bot kiểm mọi lần đoán đã bốc, không chỉ những lần kịp chấm điểm, xem máy bay của nó có bị bắn rơi trên đường không (`chess_core::is_shot_down`, rất rẻ), rồi nhân kỳ vọng của nước bay theo tỉ lệ đó. Nhờ vậy vài lần đoán may mắn không che được khẩu súng ở những lần khác.
- **Cờ Tư Lệnh, nhiều lần đoán hơn cho ít nước hơn** (roadmap 27, chỉ khi giới hạn theo thời gian): có hơn trăm nước nên một lần đoán rất đắt. Mọi nước được chấm trên lần đoán đầu của mỗi thread, rồi chỉ 16 nước tốt nhất (`SHORTLIST`) đi tiếp qua các lần đoán còn lại. Giới hạn theo nút thì vẫn chấm đủ, để kết quả tất định. Nghĩ dưới 400 ms (`HURRY`, mức 3) thì các thread chia nhau các nước của lần đoán đầu tiên thay vì mỗi thread một lần đoán, để luôn có ít nhất một lần đoán xong: thắng bản không chia 49–36 ở 150 ms.
- **Cờ Tư Lệnh, nghĩ rất ngắn** (roadmap 30, dưới `HURRY`): các thread chia nhau các nước của lần đoán đầu theo thứ tự hứa hẹn trước (`hurry_order`): nước có máy bay bị bắn rơi ở ít lần đoán nhất, rồi nước `greedy` chấm cao nhất. Hết giờ thì giữ các nước đã chấm xong (`judge_until`), nước chưa tới lượt bị bỏ. Trước đó hết giờ là bỏ cả lần đoán: ở 100 ms trên máy bận, khoảng một nước trong năm rơi về bàn nhìn thấy. Số đo ở [mục roadmap 30](bots-measured.md#cờ-tư-lệnh-roadmap-30).

**Đoán bàn** (`Sampler`). Mỗi lần đoán đặt các bóng khuất lên bàn nhìn thấy. Bàn để tính đường đi (`known`) là quân nhìn thấy cộng bóng khuất ở ô cũ (làm vật cản).

- Mỗi lượt địch đi một quân. Xác suất một bóng vẫn đứng yên sau `t` lượt kể từ lúc biết là `(1 − p)^t`, với `p` là phần của nó trong tổng số nước của địch trên `known` (quân linh hoạt hay đi hơn). Bóng `gone` hoặc ô cũ không còn là sương thì chắc chắn đã đi.
- Bóng đã đi đứng ở một ô sương trống tới được trong tối đa `min(t, 3)` nước của chính nó; mỗi nước thêm thì nhẹ đi một nửa, chia đều cho các ô của nước đó. Không tới được ô nào thì đứng ở một ô sương trống bất kỳ; kẹt (không còn ô) thì đứng yên. Tới ô phong cấp thì thành quân phong cấp giá trị nhất.
- Bóng đứng yên được đặt trước, quân royal trước quân khác.

**Chọn nước** (`fog.rs`).

- Số lần đoán: giới hạn theo nút thì một lần mỗi 2 000 nút (1..48), mỗi lần tối đa 2 000 nút; theo thời gian thì 480 lần mỗi giây được phép (48..1 000), tìm trong 80% thời gian. Lần đoán là một `GameState` dựng bằng `Position::from_view_and_board`.
- Trên mỗi lần đoán, mọi nước trong `view.legal_moves` được chấm bằng `score_moves`: nước đó, rồi quiescence (các nước ăn quân qua lại), cửa sổ đầy. Lượng giá là `evaluate_fog`: vật chất của các quân không royal, trừ `ROYAL_THREAT` = 3 000 cho mỗi quân royal của mình đang bị tấn công, cộng chừng đó cho quân royal của địch. Không có điểm vị trí, nên các nước yên lặng ngang nhau và quân tản ra dò sương như trước.
- Nếu sau nước đó tới lượt địch, cộng thêm triển vọng của bàn (dùng `movegen::threats`): trừ `DANGER` = 10 000 nhân với tỉ lệ nước của địch mà sau đó quân royal của mình bị tấn công; cộng `APPROACH` = 200 nếu mình có một nước tấn công quân royal của địch từ ô mà quân địch không ăn được (xét trên bàn sau nước đó).
- Điểm `s` của mỗi lần đoán (thắng, thua chặn ở ±20 000; đi quân royal mà không ăn quân bị trừ 60 như trước) được quy ra **kỳ vọng thắng** `½ + ½ · s / (|s| + 400)`: 0 là thua, 1 là thắng, hơn 400 điểm là ¾. Kỳ vọng tính bằng số nguyên phần triệu để vẫn tất định. Bot chọn nước có kỳ vọng trung bình cao nhất; bằng nhau thì theo thứ tự đã trộn bằng seed.
- Lý do không lấy trung bình centipawn: khi đó một nước liều (thí Hậu để chiếu vua trong 4 trên 10 lần đoán, +3 000 mỗi lần) thắng nước yên lặng giữ ưu thế ở mọi lần đoán, và bot thua những ván đang thắng. Trên thang kỳ vọng, phần hơn càng lớn thì càng được thêm ít, nên bot giữ ưu thế chắc chắn (`fog` 86% → 94% trong 200 ván).
- **Không đi vòng tròn** (thêm ngày 16/12/2026): bot nhớ nó đã đi nước nào từ mỗi "cảnh" (mọi ô của view kể cả ô sương, lưới ô, lượt đang dở; không tính ply). Gặp lại đúng cảnh đó thì mỗi lần đã đi một nước từ đây làm nước ấy mất `REPEAT` = 20 000 phần triệu kỳ vọng (2%). Biến thể `capture_royal` không có luật lặp thế, và quân hồi sinh (Ember, Firebird) cho hai bên ăn qua ăn lại mãi mà vật chất không đổi: khi đó nước ăn chỉ hơn nước khác vài chục phần triệu, nên thiếu luật này bot lặp tới hết 400 ply (3 trong 40 ván `dungeon-fog`). Phạt tăng theo số lần lặp nên vòng nào cũng phải dừng. `Brain::observe` cũng ghi vào trí nhớ này, nên ván nạp lại chơi như ván gốc.
- Thread: tối đa 4; thread `k` chấm các lần đoán `k`, `k + n`, `k + 2n`…, rồi điểm được cộng theo thứ tự lần đoán. Theo thời gian, mỗi lần đoán kiểm hạn giờ giữa các nước và tìm kiếm tự dừng; lần đoán dở bị bỏ, vì mọi nước phải được so trên cùng các lần đoán.
- **Người chấm ở ngoài** (`trait Judge`, roadmap 41): một engine không biết sương là gì vẫn chấm được bàn đoán, vì trên đó không có gì bị che. Bot `fsf` cho mỗi thread một process Fairy-Stockfish; kỳ vọng thắng của mỗi nước trên mỗi bàn đoán là trung bình của điểm bot và điểm engine (`JUDGE_WEIGHT` = 50%). Nước engine không có điểm thì giữ điểm của bot; engine hỏng thì bot chơi như không có nó. `alphabeta` không dùng người chấm nào. Xem [fsf.md](fsf.md#trong-sương), số đo ở [mục dưới](bots-measured.md#fairy-stockfish-chấm-các-bàn-đoán-roadmap-41).
- Không hiển thị "bot đang nghĩ X%" (user chốt 15/12/2026).

Giới hạn:

- Quân địch biến mất khỏi ô đang thấy: đã đi, hay nằm lại mai phục. Từ roadmap 39 bot tính cả hai khả năng (mục [Quân mai phục tại chỗ](#quân-mai-phục-tại-chỗ-roadmap-39)).
- `ROYAL_THREAT` coi việc tấn công quân royal của địch là gần như thắng, vì trong sương bên kia thường không thấy quân đang tấn công. Đúng với `greedy`; người chơi thấy quân đó thì sẽ tránh.
- Mỗi lần đoán chỉ nhìn một nước cộng các nước ăn quân; xa hơn chỉ có qua `DANGER` và `APPROACH`. Bot không suy luận về việc đối thủ đoán gì về mình (hướng Obscuro): roadmap 41 đã làm thử và đo, [bot yếu đi](bots-measured.md#hướng-obscuro-roadmap-41-không-dùng) nên không dùng.

Lặp thế: bot nhớ khóa các thế nó đã thấy trong ván. Ở biến thể `checkmate`, gặp lại một thế đã có trong ván hoặc trên đường tìm kiếm thì tính là hòa (0 điểm). Trong sương bot không biết cả thế cờ, nên dùng cảnh nó thấy (mục "Không đi vòng tròn" ở trên). Khi biến thể có `[perpetual]` trong sương (roadmap 26, `xiangqi-fog`), nước đưa bot tới lần thấy **cuối cùng** được phép của một cảnh bị trừ gấp `LAST_TIME` = 25 lần `REPEAT`, tức nửa thang kỳ vọng: bot chỉ đi nó khi không còn gì khác đáng đi.

**Tính điểm và xếp quân** (roadmap 26, janggi): ván kết thúc bằng điểm trong cây tìm kiếm là thắng thua như mọi kết quả khác, nên bot đang hơn điểm thì bỏ lượt ngay khi đối thủ vừa bỏ lượt (`PlayerView.passed`; khóa thế cờ có tính nó). Thế lặp lại trong cây được `POINTS_LEAD` = 1 000 cho bên đang hơn điểm, thay cho 0. `greedy` cũng bỏ lượt khi đang hơn điểm và đối thủ vừa bỏ lượt, và không bỏ lượt lúc đó khi đang kém. Cách xếp Mã, Tượng thì bot nào cũng chọn ngẫu nhiên theo seed. Janggi trong sương hay mai phục (roadmap 33): cách xếp của đối thủ là công khai (`PlayerView.lineups`), nên lần cập nhật đầu tiên sau khi hai bên xếp xong (`alphabeta` bỏ qua các view đang xếp quân) dựng bàn đầu từ `Variant::initial_board` theo đúng cách xếp đó rồi mới đặt quân ma: Mã, Tượng ma đứng đúng ô thật lúc đầu (test `the_ghosts_stand_where_the_other_side_set_its_pieces_out`). Bot không được biết điểm (view không có `points` tới khi hết ván) hay việc đối thủ vừa bỏ lượt (`passed` chỉ có ở ván không che gì); các lần đoán của nó tính điểm trên bàn đoán.

### Quân mai phục tại chỗ (roadmap 39)

Trước roadmap 39 bot coi mọi quân biến mất khỏi ô nó đang nhìn là đã đi. Nay mỗi bóng có thêm `lurks`, phần nghìn khả năng nó đang ẩn đúng ở ô đó (`Belief::look_for_lurkers`):

- **Khi nào nghĩ tới**: biến thể có mai phục hay chỗ nấp; quân không royal; ô trông trống, bot không có quân dò kề đó, và không quân nào của bot vừa đi ngang qua ô ấy. Đứng ở chỗ nấp (rừng, cạnh quân tỏa khói) thì `COVERED` = 900.
- **Còn lại** so số cách nó rời đi mà bot không thấy với một lần mai phục (`AMBUSH_RATE` = 100, tức một phần mười các nước): quân không còn đường nào ra khỏi tầm mắt thì gần như chắc chắn nằm lại.
- **Mỗi lần đoán bàn** đặt quân ẩn ở ô cũ theo tỉ lệ đó (không quá số quân ẩn tối đa của một bên), nên bot vừa tránh đường của nó vừa không bỏ hẳn khả năng nó đã đi. Mỗi lượt địch đi mà bot không thấy là một lần quân ẩn có thể đã rời chỗ (`Ghost.stirs`).
- **Ván không sương**: nước của địch luôn hiện, trừ khi quân đi đang ẩn, nên quân vừa biến mất là nằm lại. Bot tìm kiếm trên bàn nhìn thấy cộng những quân ẩn chắc hơn một nửa (`with_lurkers`). Trước đó nó coi như các quân ấy không có.

Chỉ dùng view của bot: thế nào thì bóng ẩn cũng chỉ sinh từ quân bot **đã thấy**. Đo ngày 24/12/2026, bot mới đấu bot cũ, cùng số nút, bốn nước đầu ngẫu nhiên, mỗi thế chơi hai lượt đổi màu:

| Ván | Đối thủ | Kết quả của bot mới |
|---|---|---|
| `classic+ambush` 8x8, 2 000 nút | bot cũ, hai bên giấu quân 15% số lượt | +46 −24 =2, **65,3% ± 11** |
| | bot cũ, hai bên chơi thường | +34 −28 =22, 53,6% ± 11 |
| `ambush-fog`, 6 000 nút | bot cũ, hai bên giấu quân 15% số lượt | +57 −39, **59,4% ± 10** |
| | bot cũ, hai bên chơi thường | +43 −25, 63,2% ± 12 |
| | bot cũ giấu 15%, bot mới không giấu | +44 −24, 64,7% ± 11 (bot cũ ở chỗ bot mới: cũng +44 −24) |

Thời gian mỗi nước như nhau (chênh dưới 5%). Bot tự giấu quân ít, nên giữa hai bot chơi thường phần hơn nhỏ; người chơi hay giấu quân mới là lúc nó có ích. "15%" đo bằng một chương trình tạm bọc ngoài bot, không để lại trong repo.

### Cờ úp (roadmap 44)

Luật ở [facedown.md](facedown.md). Bot không biết dưới quân úp là gì, kể cả dưới quân của chính nó; view chỉ nói quân nào úp (`view.facedown.squares`) và mỗi bên còn những quân nào chưa lật (`pools`). Test `the_same_view_gives_the_same_move_whatever_lies_there`: đổi quân thật dưới các quân úp mà view không đổi thì bot đi đúng nước đó.

**Không sương** (`facedown.rs`, `alphabeta`, khi còn quân úp trên bàn):

- **Chia thử**: bốc ngẫu nhiên các quân chưa lật vào dưới những quân úp, theo đúng luật chia của ván (`chess_core::deal_under`), 8 lần (`DEALS`), mỗi thread hai lần. Giới hạn theo nút thì một lần mỗi 1 000 nút (`NODES_PER_DEAL`), tối đa 8.
- **Chấm**: trên mỗi lần chia, mọi nước hợp lệ được tìm như khi biết hết, sâu dần từng nước tới hết phần thời gian của lần chia đó; điểm là của vòng cuối cùng tính xong. Các lần chia nằm trên tối đa 4 thread, dùng 90% thời gian (`TIME_SHARE`).
- **Chọn**: điểm mỗi lần chia quy ra kỳ vọng thắng như trong sương, bot chọn nước có trung bình cao nhất. Vì vậy ăn một quân úp đáng giá bằng trung bình những gì có thể nằm ở đó, và bot lật quân ở chỗ mà lật ra gì cũng ổn.
- **Lặp thế**: các lần chia không biết thế đã gặp trong ván, nên nước đã đi từ đúng cảnh này mất 2% kỳ vọng mỗi lần (`REPEAT`, như trong sương); nước làm bot thua vì chiếu mãi bị trừ gấp 25 lần (`LAST_TIME`).
- Lật hết rồi thì bot tìm kiếm như ván thường.

**Trong sương** (`belief.rs`): mỗi bóng có thêm `showing`: đang ngửa, đang úp, hay đã đi khuất mắt nên đã lật mà bot không biết ra gì (`TurnedUnseen`). Mỗi lần đoán bàn chia các quân còn lại cho hai nhóm sau, trừ những quân bot đã thấy lật ra. Quân vừa thấy ngửa được ghép trước hết với bóng còn úp hay đã lật khuất mắt.

**Chỗ khác**: `greedy` và phần trả lời đề nghị hòa tính một quân úp bằng giá trị trung bình của những quân chưa lật (`facedown::average`). Mức "Bất công" biết hết mọi quân úp, như nó nhìn xuyên sương.

Giới hạn: trên mỗi lần chia, tìm kiếm coi cả hai bên đều biết quân úp là gì. Bot vì thế không đánh giá được việc lật quân để **biết thêm**, và không tính rằng đối thủ cũng đang đoán.

Đo ngày 25/12/2026, giới hạn theo nút, 4 nước đầu ngẫu nhiên, mỗi khai cuộc chơi một lần ở mỗi ghế với cùng một lần chia, 40 ván mỗi dòng (sai số 95% tính theo từng cặp ván):

| Ván | Nút mỗi nước | `alphabeta` đấu | Kết quả |
|---|---|---|---|
| `standard-facedown` | 16 000 | `greedy` | +40 −0 =0, 100% |
| `xiangqi-facedown` | 16 000 | `greedy` | +40 −0 =0, 100% |
| cờ vua úp trong sương | 16 000 | `greedy` | +33 −7 =0, 82,5% ± 13 |
| cờ vua úp trong sương | 96 000 | `greedy` | +36 −4 =0, 90,0% ± 9 |

"Cờ vua úp trong sương" là `standard-facedown` thêm `fog = true`, thắng bằng ăn Vua, đo bằng một file biến thể tạm không để lại trong repo; luật giống `classic+facedown+fog`. 96 000 nút là mức đo của bảng [trong sương](bots-measured.md#alphabeta-trong-sương-đấu-greedy-roadmap-03), ở đó `fog` được 94,0%.

**Chọn số lần chia** (`standard-facedown`, bot đấu chính nó, chỉ khác `DEALS`; mỗi lần chia được chia đều số nút):

| So sánh | Nút mỗi nước | Kết quả của bên đứng trước |
|---|---|---|
| 16 với 32 | 16 000 | +25 −15 =0, 62,5% ± 17 |
| 16 với 8 | 16 000 | +13 −24 =3, 36,3% ± 15 |
| 8 với 16 | 64 000 | +22 −14 =4, 60,0% ± 14 |
| 8 với 4 | 16 000 | +16 −22 =2, 42,5% ± 15 |

Ít lần chia mà tìm sâu hơn thì tốt hơn: gộp hai mức nút, 8 hơn 16 (+46 −27 =7 trong 80 ván). Riêng ở 64 000 nút, khoảng bằng mức 4 trên máy rảnh, 40 ván chưa đủ để nói chắc. Giữa 8 và 4 chưa phân định; giữ 8 vì càng nhiều thời gian thì mỗi lần chia càng đủ sâu.

### Cờ vịt, Đua Vua (roadmap 45)

- **Con vịt** (`crates/brain/src/duck.rs`): gần như ô trống nào cũng đặt vịt được, quá nhiều để duyệt hết. Bot chỉ xét vài ô: những ô cắt được nước ăn đắt giá nhất của địch, rồi những ô quân địch hay đi qua (24 ô ở gốc, 6 ở trong cây, 3 ở lá). Dời vịt không tốn độ sâu, và không chấm một nước khi vịt chưa đặt xong.
- **Đua Vua**: phần thưởng tới gần đích nhân 4 (`RACE`), vì ở đây tới đích là cách thắng duy nhất.
- Test `crates/brain/tests/popular.rs`: vịt chắn đúng cột có Xe nhìn vào Vua; cả hai bot chạy tới đích khi còn một bước; `alphabeta` 1 500 nút mỗi nước được từ 75% điểm trước `random` ở cả `duck`, `racing-kings`, `horde`.

**Đo với đối thủ mạnh hơn** (roadmap 46, 26/12/2026). `alphabeta` 5 000 nút mỗi nước đấu `greedy`, 40 ván, `--opening 6`, seed 1:

| Biến thể | Kết quả | Ply trung bình |
|---|---|---|
| `duck` | +40 −0 =0 | 21,6 |
| `horde` | +40 −0 =0 | 73,5 |
| `racing-kings` | +40 −0 =0 | 37,0 |

Elo của mức 2 trên thang Fairy-Stockfish ([cách đo](bots.md#elo-của-các-mức)), 60 ván mỗi ô, seed 46, ba phép đo chạy cùng lúc trên một máy đang bận nên chỉ so được với nhau:

| Biến thể | Elo mức 2 | Kết quả |
|---|---|---|
| `standard` (đối chứng) | 931 ± 86 | +32 −25 =3 |
| `horde` | 970 ± 82 | +29 −25 =6 |
| `racing-kings` | 1162 ± 86 | +31 −29 =0 |

Bot chơi hai trò này không kém cờ vua, nên không chỉnh gì thêm. Cờ vịt không có số Elo vì Fairy-Stockfish 14 không chơi được.

### Cờ nửa bàn, hai bàn (roadmap 46)

- **`banqi`**: quân úp không có chủ, nên không có thế cờ nào để tìm trước khi đoán. Mỗi lần đoán, bot chia mọi quân còn úp (của cả hai phe, đếm từ `facedown.pools`) xuống các ô úp rồi tìm như ở [cờ úp](#cờ-úp-roadmap-44); nước lật được chấm như mọi nước, trung bình trên các lần chia. Đề nghị hòa tính cả quân còn úp.
- **`bughouse`**: bot nghĩ trên **bàn của mình** như một ván hai người có thả quân (`GameState::at_its_table`), chỉ biết những gì `PlayerView` cho. Quân trong tay đồng đội tính ngang quân trong tay mình, nên nó thấy lợi khi ăn quân cho đồng đội thả. Tìm chiếu hết bằng quân thả thì tắt (không có chiếu). Từ roadmap 48 nó còn [phối hợp với đồng đội](#phối-hợp-ở-bughouse-roadmap-48).
- `selfplay` ở ván hai đội: A ngồi cả hai ghế của một đội, phần công bằng là một nửa số ván.

`--opening 6`, 24 ván với `banqi`, 12 ván với `bughouse`:

| | `alphabeta` đấu `greedy` | `alphabeta` đấu `random` | `greedy` đấu `random` |
|---|---|---|---|
| `banqi` | 24–0 (10 000 nút) | 20–0 (5 000 nút, 20 ván) | 40–0 (40 ván) |
| `bughouse` | 12–0 (5 000 nút) | 12–0 (3 000 nút) | 40–0 (40 ván) |

Test: `crates/brain/tests/tables.rs`.

### Phối hợp ở bughouse (roadmap 48)

`crates/brain/src/partner.rs`. Hai việc:

- **Tìm đòn thắng cần nước của cả hai người** (`win_together`): `MateSolver` xét cả hai bàn, tới 4 lượt của đội (Trắng ăn Mã, Đỏ thả Mã đó bắt Vua ở bàn kia). Không người nào tự thấy được đòn đó khi chỉ nhìn bàn mình. Nó chạy ở **một thread riêng** cạnh việc nghĩ bình thường: ở đây 100 ms chỉ đủ cho khoảng 2 nước, nên bớt giờ nghĩ là yếu hẳn.
- **Nghe lời nhờ** (`Call { wants, keep }`, `Brain::hear`): quân đồng đội cần được cộng `WANTED` (400), quân đồng đội xin giữ bị trừ `TO_KEEP` (600) khi mất. Ở đây một quân bị ăn tính hai lần (mất ở bàn này, thêm vào tay bên kia), nên 400 là khoảng hai Tốt. `greedy` chỉ nghe phần cần quân nào; `random` không nghe.

Bot cũng tự nói nó cần gì (`needs`): thử cho mình, rồi cho đối thủ cùng bàn, thêm từng loại quân; loại nào đổi kết quả của bàn (bắt được Vua, hay cứu được Vua) thì mới nêu. Host hỏi sau mỗi nước và chỉ gửi cho đồng đội.

Đo ở `bughouse`, `--opening 6`, bot mới đấu bot trước roadmap 48, 100 ms một nước:

| Cách phối hợp | Ván | Điểm của bot mới |
|---|---|---|
| Dành 20% số nút xem bàn kia, quân nào chắc chắn quyết định ở đó thì đáng giá hơn (8 000 nút một nước) | 320 | 50,0% ± 5,5 |
| Dành 30% giờ nghĩ tìm đòn thắng chung | 320 | 27,2% ± 4,9 |
| Tìm đòn thắng chung, không trừ giờ nghĩ | 320 | 57,8% ± 5,4 |
| Tránh đòn thắng chung của đối thủ, không trừ giờ nghĩ | 320 | 51,2% ± 5,5 |
| Cả hai việc trên, không trừ giờ nghĩ | 320 | 57,8% ± 5,4 |
| **Bản dùng: tìm đòn thắng chung ở thread riêng**, seed mới | 400 | **59,2% ± 4,8** |

Cách thứ hai thua không phải vì tìm sai (8 trên 8 đòn nó báo đều thắng thật) mà vì mất giờ nghĩ.

Fairy-Stockfish ở `bughouse`: thắng `alphabeta` (bản mới) 198–2 (99,0% ± 1,4; 200 ván, 100 ms một nước, `--opening 6`). Cách dịch luật và so với biến thể có sẵn của nó: [fsf.md](fsf-variants.md#bughouse-roadmap-48).
