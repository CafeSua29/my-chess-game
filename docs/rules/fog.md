# Sương mù

## Tầm nhìn

Khi biến thể có `fog = true`, một bên thấy:

- ô có quân của mình;
- ô là đích của bất kỳ nước hợp lệ nào của quân mình, **tính cả khi không phải lượt mình**.

Mọi ô khác là sương: không biết ô đó trống hay có quân gì.

Hệ quả:

- Ô ngay trước một con tốt đang bị chặn là sương (tốt không đi tới đó được).
- Ô chéo trước tốt chỉ thấy khi có quân địch đứng ở đó (tốt chỉ ăn chéo).
- Ô phía sau quân chặn đường trượt là sương. Bản thân quân địch chặn đường thì thấy, vì ăn được nó.
- Lúc bắt đầu ván `fog`, mỗi bên thấy đúng 32 ô (4 hàng của mình) và không thấy quân địch nào.
- Khi có nước bắt tốt qua đường, bên được bắt thấy cả ô đích lẫn con tốt sắp bị bắt.
- Ô đích của nước nhập thành cũng được nhìn thấy.
- **Bản đồ không bị sương che**: ô địa hình, cổng và lịch đổi địa hình là thông tin công khai (`PlayerView.tiles` giống hệt nhau cho hai bên). Vật cản chặn đường trượt nên cũng chặn tầm nhìn.
- Nước vào cổng làm thấy cả ô cổng và ô ra của nó, đúng một ô. Cổng mà đầu ra đang có quân mình thì không đi vào được, nên ô cổng trống đó là sương. Xem [map.md](map.md).
- Pháo thấy các ô nó đi tới được và quân địch nó ăn được sau ngòi; bản thân quân địch làm ngòi thì không thấy (Pháo không ăn được nó).
- Quân có `min` (Archer, Picket, Zurafa) không thấy các ô gần hơn `min` bước, dù nó đi ngang qua chúng; quân đứng ở đó chặn cả đường đi lẫn tầm nhìn.
- Quân đi gãy khúc (Griffon, Manticore…) thấy ô chặng đầu và các ô trên chặng trượt; ô chặng đầu có quân thì không thấy gì phía sau góc đó.
- Quân chỉ ăn, không đi (Sentinel) chỉ thấy ô có quân địch nó ăn được; ô trống trên đường trượt của nó vẫn là sương.
- Quân bất tử (`only_royal_captures`) chặn đường trượt mà không bị ăn, nhưng vẫn **được thấy** bởi tia dừng trước nó, như quân địch ăn được.
- Quân có `sight` (Blinker) thấy thêm mọi ô cách nó tối đa `sight` bước vua. Nước dịch chuyển không cho tầm nhìn: ô trống mà quân dịch chuyển tới được vẫn là sương nếu không quân nào thấy.
- Quân đi `path` (Raider, Drake…) thấy các ô nó đi tới được theo đường qua ô trống, cùng quân địch mà một bước chạm tới; quân chạy viền (Prowler) thấy dọc mép bàn tới quân đầu tiên mỗi chiều. Nước đổi chỗ và nước dịch chuyển để ăn (Wraith) không cho tầm nhìn.
- Quân không đi được (Egg) chỉ thấy ô của nó. Quân được ban nước (kề Standard Bearer) thấy thêm theo nước được ban.
- **Tầm nhìn bỏ qua các luật bảo vệ**: quân bị đóng băng vẫn thấy các ô nó sẽ đi tới được; quân địch được che chắn (Heir) hay hộ vệ (Guardian), quân `warded`, quân royal trước một quân `spares_royal` vẫn được thấy như thể ăn được.
- Quân bắt chước (Mimic, Doppel) thấy theo cả cách đi riêng của nó lẫn cách đi đang mượn. Thứ để mượn (quân địch vừa đi, các loại quân địch đang thấy) chỉ tính theo cách đi riêng của quân bắt chước, nên luôn nằm trong phần view cho thấy.
- Với mai phục, tầm nhìn tính trên bàn mình tin: quân địch đang ẩn không chặn tầm nhìn, còn quân ẩn đã bị phát hiện thì luôn hiện ra dù đứng trong sương. Xem [ambush.md](ambush.md).
- **Tháp canh** (roadmap 10): quân đứng trên ô `sight = n` thấy mọi ô cách nó tối đa n bước vua (số lớn hơn giữa `sight` của quân và của ô).
- **Rừng** (roadmap 10): quân địch không royal đứng trong rừng bị che như quân mai phục (không có trên bàn mình tin) trừ khi một quân mình đứng trong tầm dò của nó; đã bị dò ra thì hiện ra dù ô đó là sương. Ô rừng mà mình thấy và có quân địch bị che thì hiện là ô trống. Xem [map.md](map.md), mục "Ô hiệu ứng".
- **Ẩn thân** (`stealth`, roadmap 20): quân địch không royal có kỹ năng này bị che **ở mọi ô**, y như quân đứng trong rừng: không có trên bàn mình tin, ô của nó mình thấy thì hiện là ô trống, trừ khi một quân mình đứng trong tầm dò của nó. Quân ẩn thân chỉ có trong biến thể có sương ([pieces.md](pieces.md), mục "Kỹ năng").
- **Màn khói** (`cloaks`, roadmap 21): quân địch không royal đứng **kề** một quân tung khói cùng phe (Mistweaver, Veil, Smoke Rider…) bị che y như quân trong rừng, trừ khi một quân mình đứng trong tầm dò của nó. Quân tung khói tự nó vẫn hiện (trừ khi nó cũng đứng cạnh quân tung khói khác). Chỉ có trong biến thể có sương.
- **Số lần chiếu** (`checks_to_win`, roadmap 21) là công khai (`PlayerView.checks`), nên luật này không dùng cùng sương hay mai phục: đếm chiếu sẽ lộ quân tấn công nằm ngoài tầm nhìn.
- Quân ăn kiểu cờ đam (`jump`) thấy các ô nó đi qua, quân địch nó nhảy qua được và ô hạ cánh phía sau; không thấy gì sau quân chặn mà nó không ăn được.
- Quân trong **bùn** chỉ thấy các ô kề bên mà nó đi tới được.
- **Tay quân** (`[drops]`, roadmap 22) không cho thêm tầm nhìn, và chỉ thả được vào ô đang thấy: danh sách nước không nói gì về ô sương.
- **Benedict** (roadmap 22): ô có quân địch mà quân mình làm đổi phe được thì thấy, như ăn được nó.

Khi `fog = false` thì thấy toàn bộ bàn.

## Nhiều người chơi

Roadmap 15. Mỗi người chỉ thấy ô quân của chính mình tới được; quân của **mọi** người khác là địch và bị che như nhau. `opponent_last_move` là nước gần nhất của **bất kỳ ai khác** (cùng quy tắc che). `lost` gồm quân của mình bị bất kỳ ai ăn từ lượt trước của mình. `PlayerView.out` (luôn rỗng ở ván hai người) liệt kê người đã bị loại theo thứ tự lượt: công khai, vì lượt đi bỏ qua họ trước mắt mọi người. Quân của người bị loại rời bàn. Test: `under_fog_with_four_players_each_sees_only_its_own_sight` (`crates/core/tests/players.rs`), `in_a_foggy_room_of_four_each_person_sees_only_their_own_side` (`crates/host/tests/players.rs`).

## Nước đi vừa rồi

- `my_last_move` luôn được biết, kèm `my_last_landing`: ô quân mình thật sự đứng sau nước đó (đầu ra của cổng, hoặc ô bị quân ẩn chặn lại).
- `opponent_last_move` chỉ có khi không có sương hoặc khi ván đã kết thúc. Trong sương, bạn chỉ suy ra nước của đối thủ qua những gì thay đổi trong vùng mình nhìn thấy. Kể cả không sương, nước của một quân đang ẩn với mình cũng bị che.

## Danh sách nước

Từ roadmap 06, mỗi `Snapshot` có danh sách nước (`moves`) làm riêng cho người nhận. Host ghi mỗi nước hai lần lúc nó được đi: một bản theo những gì **người đi biết**, một bản theo **sự thật** (`crates/host/src/notation.rs`).

- Nước của mình: bản người đi biết. Ăn quân chỉ ghi `x` khi lúc đi mình đã thấy quân đó (ăn trúng quân trong sương thì không có `x`; `lost` của đối thủ mới cho họ biết). Nước bị quân ẩn chặn vẫn ghi ô mình chọn. Mai phục ghi `(Nb1)`: chỉ chủ quân thấy.
- Nước của đối thủ: chỉ có ký hiệu khi nước đó công khai, đúng quy tắc của `opponent_last_move` (không sương và không phải nước của quân đang ẩn với mình), hoặc khi ván đã kết thúc (lúc đó ghi bản sự thật). Ngoài ra chỉ có `{ color }`: giao diện hiện "?". Bản thân việc đối thủ đã đi một lượt là công khai (`to_move`, `ply`).
- Lượt đối thủ đang đi dở (lượt nhiều nước) không có trong danh sách: một mục "?" xuất hiện sớm sẽ lộ rằng họ đã đi một bước.
- `piece` (id quân đi) đi cùng ký hiệu, nên cũng bị che như ký hiệu.
- Ký hiệu chỉ dùng chữ cái `symbol` và ô; tên quân không bao giờ đi kèm một nước bị che.

## Quân vừa bị ăn

`PlayerView.lost` (roadmap 03) là các ô mà quân của mình vừa bị địch ăn hoặc làm nổ trong lượt gần nhất của địch, theo thứ tự xảy ra (bắt tốt qua đường: ô con tốt bị bắt đứng). Đây là sự kiện công khai, như ở bàn cờ thật: chủ quân biết quân mình biến mất ở đâu, kể cả khi ô đó nằm trong sương. View **không** nói quân nào đã ăn hay nó từ đâu tới; ô đó vẫn là sương nếu không quân nào của mình còn thấy nó. Giao diện tô đỏ các ô này và ghi "Quân của bạn vừa bị ăn ở …"; bot `alphabeta` dùng nó để đoán có quân địch đang đứng ở đó ([bots.md](bots.md)).

## Người xem phòng online

Roadmap 39 (`chess_core::watched_view`, `crates/host/src/watch.rs`). Người xem không chơi, nhưng có thể là bạn của một người chơi. Nên khi ván còn che gì thì họ chỉ thấy những gì **mọi người chơi đều tự biết**:

- Có sương: mọi ô là sương. Còn thấy bản đồ (loại ô, chỗ cổng), tới lượt ai, số nước đã đi, ai đã bị loại.
- Không sương, có mai phục: thấy các quân không ẩn. Không có nước vừa đi, danh sách nước chỉ ghi ai đã đi: kể cả nước cả hai bên cùng thấy, vì người đi có thể chưa biết mình vừa ăn phải quân ẩn nào.
- Người chơi bật "Cho người xem thấy" (`ShowWatchers`) thì ai đứng sau lưng người đó thấy đúng view của người đó, trừ nước hợp lệ. Bot không cho xem.
- Câu người xem nói lúc ván đang chơi không tới người chơi.
- Ván hết thì thấy hết, như người chơi.

`watched_view` liệt kê **từng field** của `PlayerView`: thêm field mới thì compiler bắt phải nghĩ xem người xem có được biết không. Test `a_hidden_game_tells_a_watcher_nothing_new_until_it_is_over` so mỗi ô người xem thấy với view của cả hai người chơi, sau từng nước của năm kiểu ván che, cả khi xem lại ván.

## Hết ván

Kết thúc ván thì lộ toàn bộ bàn cho cả hai bên (kể cả quân đang mai phục), kèm nước cuối của đối thủ và toàn bộ danh sách nước thật.

## Xem lại ván

Roadmap 16. `GetPosition { turn }` cho thế cờ sau `turn` lượt đầu của danh sách nước người hỏi thấy:

- **Ván còn chơi**: host chơi lại tới cuối lượt đó và trả `view_for` của người hỏi, bỏ `legal_moves` và `continuation`. Đó đúng là view người đó đã nhận lúc ấy (cùng sương, cùng quân ẩn, cùng `lost`), nên xem lại không cho biết gì mới. Chỉ hỏi được tới số lượt trong danh sách của mình: lượt đối thủ đang đi dở không có trong danh sách nên cũng không xem được.
- **Ván đã kết thúc**: `revealed_view` (core): bàn thật, mọi ô thấy được, quân mai phục hiện ra, không có nước hợp lệ; đúng như view cuối ván (mục trên).
- Gợi ý của host (`Hint`) cũng chỉ dùng view của người chơi: bot `alphabeta` xem lại các view người đó đã nhận ([bots.md](bots.md), mục "Gợi ý").

## Phân tích, bàn phân tích, nhập ván

Roadmap 17. Chấm từng nước (`AnalyzeGame`) và bàn phân tích (`AnalysisStart`…) tìm kiếm trên **bàn thật** và cho thấy cả bàn, nên host chỉ mở chúng khi không còn gì để giấu (`Match::analysis_open`, `Snapshot.analysis`):

- ván đã kết thúc (lúc đó cả bàn đã lộ, mục "Hết ván"); hoặc
- ván đấu bot ở máy này mà biến thể không có sương, không có mai phục và không có quân úp: người chơi vốn đã thấy cả bàn, còn bot không bị lộ gì vì nó chỉ nhận `PlayerView`.

Ván trong sương, có mai phục, hay trong phòng online (người kia là người thật) chỉ phân tích được sau khi ván kết thúc, ván mấy người cũng vậy. Request khác lúc đó trả `Error` "the analysis opens once the game is over". Bàn phân tích là của riêng từng người (khách và chủ phòng mỗi người một bàn), không đổi ván thật, và không gửi gì cho người kia. Test `the_analysis_never_opens_on_a_game_that_still_hides_something` (`crates/host/tests/review.rs`): ván sương đấu bot và phòng sương đang chơi bị từ chối (cả chủ phòng lẫn khách), mở lại sau khi ván kết thúc, và bàn phân tích lúc đó không còn ô sương; ván bốn người không phân tích.

**Nhập ván** (`ImportGame`) chỉ chơi lại được nước có ký hiệu: PGN chép từ ván trong sương còn đang chơi có nước "?" của đối thủ, và host từ chối (không đoán nước bị che).

## Cờ Tam Quốc

Roadmap 19, `three-kingdoms-fog`: như mọi biến thể sương; hai nước kia đều là địch và bị che như nhau, `out` công khai nước đã mất Chúa công. Quân thu phục được (luật `annex`) đổi màu ngay khi bắt Chúa công: người bắt thấy thêm những gì các quân đó thấy, hai người còn lại chỉ biết qua `out` và những gì trong tầm nhìn của mình. Test `the_fog_of_three_kingdoms_keeps_its_secrets` (`crates/core/tests/kingdoms.rs`): Mã của Ngô dời chỗ trong sương thì view của Thục không đổi (view của Ngô thì đổi); qua 4 ván ngẫu nhiên, không ai thấy quân của người khác ngoài tầm nhìn và chỉ người tới lượt có nước hợp lệ.

Roadmap 35: rừng, tháp canh và mai phục có trên bàn này. Tháp canh nhìn, và quân dò, qua cả bờ sông (`Variant::apart`), nên quân ẩn cạnh sông có thể bị hai nước cùng dò ra, mỗi nước chỉ bằng quân của mình. Test `a_hidden_piece_is_run_into_over_the_river` (`crates/core/tests/kingdoms.rs`): quân ẩn bên kia sông chặn nước đi mà danh sách nước không cho biết trước.

## Cờ Tư Lệnh

Roadmap 23, `commander-fog`:

- Mỗi quân của một nhóm nhìn theo tầm của riêng nó, kể cả tầm bắn không rời chỗ (Pháo trên bờ thấy tàu ngoài biển nó bắn được) và kể cả khi đang được chở.
- **Thấy quân chở thì thấy quân nó chở** (`PlayerView.carried`). Không có gì nói về nhóm nằm trong sương.
- **Phòng không chưa thấy** không có dấu vết nào trong danh sách nước, và vẫn bắn khi máy bay bay qua. Chủ máy bay biết nó rơi ở ô nào (`shot_down`, ký hiệu `†`); **chủ súng không được báo**, vì điều đó cho biết có máy bay vừa bay qua ngoài tầm nhìn.
- **Anh hùng** xét theo những gì bên đó thấy: súng chưa thấy không làm lộ mình bằng cách ngăn một quân thành anh hùng. Anh hùng của địch chỉ hiện ra khi thấy quân đó.
- Mất hết một nhóm quân (`group_lost`) kết thúc ván, nên được biết như mọi kết quả.
- **Quân của cờ khác** (roadmap 37) nhìn và bắn theo cùng luật: quân bộ trên bờ thấy tàu ngoài biển nó bắn được, quân bay chưa thấy phòng không thì vẫn có nước bay qua và bị bắn rơi. Quân khách có kỹ năng (roadmap 40) theo mục "Chống rò rỉ" như ở cờ của nó: Basilisk hay Hộ vệ trong sương không đổi danh sách nước, và lộ ra khi chặn một nước.
- **Điểm của Tổng lực** (`PlayerView.points`, roadmap 25, `commander-total-fog`): mỗi bên thấy phần mình **biết**. Điểm của địch đếm quân mình mất, chủ quân luôn biết. Điểm của mình **không tính máy bay địch bị súng của mình bắn rơi**: chủ súng không được báo, nên số đang hiện có thể thấp hơn số thật. Hết ván thì hiện đủ, và host tính thắng thua bằng số thật. Trận hai lượt (roadmap 27): `Snapshot.series.total` cộng điểm mang từ lượt đi với đúng `points` này khi ván đang chơi, không cộng số thật (test `the_points_of_a_match_tell_nothing_the_fog_hides`).

## Luật thi đấu trong sương

Roadmap 26, `xiangqi-fog`, `three-kingdoms-fog`, `chu-shogi-fog`. Các luật này kết thúc ván hoặc bỏ bớt nước trong danh sách, nên mỗi luật chỉ xét những gì **người bị xét** thấy (`view::seen_board`: bàn người đó tin, ô ngoài tầm nhìn coi là trống):

- **Chiếu mãi, đuổi mãi**: cảnh người đó thấy sau nước của mình trở lại lần thứ `times`, và nước nào ở giữa cũng là chiếu hay cùng dọa một quân **theo cảnh đó**. Quân ẩn đang canh giữ con mồi không cứu được người đuổi, và cũng không ai nói cho họ biết có quân ẩn. Đối thủ đi gì ngoài tầm nhìn cũng không làm chậm lúc xử.
- **Lặp thế không làm hòa**: bàn thật lặp hay không là điều người chơi không biết.
- **Đổi Lion**: "không ai ăn lại được" nghĩa là *không ai mình thấy*. Danh sách nước vì vậy không đổi theo quân ẩn, còn ăn Lion có quân ẩn canh thì mất Lion.
- **Phong cấp khi vào vùng**: nước ăn trong vùng được phong khi mình thấy quân bị ăn. Đi vào ô có quân ẩn mà ăn nhầm thì không được hỏi phong.
- **Bỏ lượt** (`PlayerView.passed`) chỉ được báo ở ván không che gì.
- **Janggi trong sương, mai phục** (roadmap 33, bàn `janggi` ghép `fog` hay `ambush`): cách xếp Mã, Tượng là **công khai** như ở ván thật, nơi hai bên nhìn thấy nhau dàn quân: `PlayerView.lineups` có id các cách xếp đã chọn (Đen trước), Trắng chọn khi đã biết Đen xếp gì. Ngoài điều đó, Đen xếp cách nào thì `cells` của Trắng cũng giống hệt (hàng sau của Đen nằm trong sương). Điểm quân còn lại (`counts = "kept"`) vẫn quyết định ván đáng lẽ hòa, nhưng `PlayerView.points` **rỗng tới khi ván hết**: số điểm sẽ cho biết quân nào ngoài tầm nhìn đã mất. Bikjang không có (ván ghép bắt vua), lặp thế không làm hòa như mọi ván có gì bị che.

## Chống rò rỉ

Đây là quy tắc bất biến số 1 của dự án (CLAUDE.md, mục "Quy tắc bất biến"):

- Chỉ host giữ `GameState` (sự thật đầy đủ). Mọi thứ gửi ra giao diện, gửi cho bot hay lên mạng đều là `PlayerView` tạo bởi `chess_core::view_for`, gói trong `Snapshot` làm cho đúng một màu (`Match::snapshot`).
- **Online** (roadmap 07): ván chạy trong chess-host của máy tạo phòng. Khách chỉ nhận `Snapshot` của màu mình; chủ phòng chỉ nhận của màu mình. Dòng gửi cho khách không bao giờ đi qua cửa sổ game của chủ phòng (main chuyển thẳng sang cửa sổ mạng). Giới hạn: người chạy máy chủ phòng mà sửa app hay đọc bộ nhớ thì thấy được sương; xem [protocol.md](../protocol.md), mục "Chơi online".
- `PlayerView` không chứa: vị trí quân không nhìn thấy, quân địch đang mai phục chưa bị phát hiện, lịch sử nước đi (danh sách nước trong `Snapshot` theo mục "Danh sách nước" ở trên), `MoveEvent` (quân nào đã ăn, đi từ đâu, quân địch nào bị ăn), seed của bot. Từ `MoveEvent` chỉ có ô quân của chính mình bị mất (`lost`).
- Sổ sách của ván (dùng để bot dựng lại thế cờ, roadmap 02) chỉ gửi phần công khai. Khi biến thể **không sương và không mai phục**: `unmoved` liệt kê mọi quân chưa đi, có `en_passant` và `halfmove_clock`. Khi **có sương hoặc mai phục**: `unmoved` chỉ liệt kê quân của mình (cờ `moved` của quân địch cho biết nó từng rời ô lúc mình không thấy), không có `en_passant` (lộ một bước đôi ngoài tầm nhìn) và không có `halfmove_clock` (lộ việc có ăn quân hay đi tốt ở đâu đó). Hết ván thì `unmoved` đủ cả hai bên, như phần bàn cờ.
- `legal_moves` tính trên bàn người chơi tin, không phải bàn thật: danh sách nước không bao giờ phụ thuộc vào quân mà người đó không được biết.
- **Kỹ năng** (roadmap 04): nước dịch chuyển coi mọi ô mình không thấy là trống, nên danh sách nước không lộ quân trong sương; dịch chuyển trúng quân royal, quân bất tử hay quân `warded` đang khuất thì bị chặn (như va chạm). `continuation` (lượt nhiều nước) chỉ gửi cho bên đang đi; bên kia chỉ biết lượt chưa xong vì `to_move` chưa đổi. `copying` chỉ gửi cho chính bên đó và chỉ nêu quân mà view của bên đó cho thấy. Bom nổ là công khai (ô bom thành ô thường trên bản đồ), còn quân bị nổ ở lại trong `MoveEvent.destroyed`. Ô đá bị phá cũng là thay đổi bản đồ công khai.
- **Kỹ năng của quân hầm ngục** (15/12/2026):
  - Dịch chuyển để ăn (Wraith) chỉ nhắm quân bên mình thấy: quân trong sương không làm đổi danh sách nước.
  - **Đóng băng, tê liệt, che chắn và hộ vệ từ trong sương**: danh sách nước tính trên bàn bên mình tin và chỉ xét Basilisk, quân `paralyzes` (Warden, Immobilizer…), Heir và quân `guards` (Guardian…) của địch mà bên mình **thấy**. Những quân đó đứng trong sương (hoặc đang ẩn, ẩn thân) vẫn có hiệu lực thật: khi nước được gửi, `apply` thấy nó và **chặn** nước như va chạm (quân đứng yên, lượt mất, quân chặn lộ ra qua `revealed`/`collision`). Như vậy danh sách nước không lộ gì, và nước bị chặn chỉ lộ đúng quân đã chặn.
  - **Hồi sinh**: ô hồi sinh tính trên bàn bên đó tin. Quân địch bên đó không thấy đứng ở ô ấy thì bị đè chết (`MoveEvent.destroyed`), nên chỗ quân hồi sinh không phụ thuộc vào thứ trong sương.
  - Nổ, chết theo: quân của mình chết thì có trong `lost` như mọi quân bị mất; quân địch chết trong sương thì không biết.
  - Đổi chỗ không bao giờ dùng quân đang mai phục ([ambush.md](ambush.md)).
- **Quân úp** (roadmap 44): loại thật của quân úp là bí mật với mọi người, kể cả chủ của nó, ở cả ván không sương. `cells` ghi quân bìa, `facedown.real` rỗng tới khi hết ván, và nước hợp lệ tính bằng quân bìa. Ăn một quân úp thì chỉ người ăn biết nó là gì (`facedown.taken`); chủ của nó không được báo. Chi tiết: [facedown.md](facedown.md#ai-biết-gì). Vì vậy một ván "không sương" vẫn có thể có bí mật: hỏi `Variant::has_secrets()`, đừng hỏi `hides()`, khi quyết định có được cho xem bàn thật không.
- **Thả quân** (roadmap 22): khi có gì đó có thể bị che (sương, mai phục, rừng, màn khói), `opponent_hand` vắng mặt và `promoted` chỉ có quân của mình: tay địch vơi đi sẽ lộ nước thả ngoài tầm nhìn. Người chơi vẫn tự suy ra được tay địch từ quân mình đã mất, như ngoài đời. Nước thả của địch trong sương là "?" như mọi nước. Thả vào ô trông trống mà có quân bị che thì nước không xảy ra và quân đó lộ ra.
- `in_check` chỉ có ở biến thể `checkmate`, vốn không có sương và không có mai phục, nên là thông tin công khai.
- `MoveEvent` không derive `Serialize`, nên không thể vô tình đưa nó vào giao thức.
- Giao diện không tự tính tầm nhìn hay nước hợp lệ: nó chỉ vẽ `view.cells` và lọc `view.legal_moves`.

Những gì người chơi vẫn biết trong sương, vì là thông tin công khai: tới lượt ai, số ply, kết quả ván, bản đồ và lịch đổi địa hình, và việc quân của chính mình biến mất khỏi bàn khi bị ăn (kèm ô nó bị ăn, `lost`) hay bị địa hình đẩy sang ô khác.

Các test chứng minh không rò rỉ:

| Test | File | Kiểm gì |
|---|---|---|
| `what_lies_under_a_piece_shows_nowhere` | `crates/core/tests/facedown.rs` | cờ úp (roadmap 44): cùng một ván trên hai cách xáo chỉ khác ở quân chưa ai biết thì mọi view, nước hợp lệ và view của người xem giống hệt nhau |
| `watching_bots_in_the_fog_shows_one_side_only` | `crates/host/tests/extras.rs` | hai bot đấu nhau trong sương (roadmap 45): người xem chỉ thấy phần phía đang nhìn thấy, không nhận nước hợp lệ nào |
| `opening_fog_hides_half_the_board` | `crates/core/tests/fog.rs` | 32 ô sương, 0 quân địch nhìn thấy |
| `fog_hides_the_opponents_last_move` | `crates/core/tests/fog.rs` | sau `g1f3 b8c6` không bên nào thấy nước của bên kia |
| `hidden_moves_do_not_change_the_view` | `crates/core/tests/fog.rs` | ba nước đáp khác nhau trong sương cho ra view giống hệt nhau |
| `enemy_piece_appears_when_it_can_be_reached` | `crates/core/tests/fog.rs` | thấy quân chặn đường, không thấy ô phía sau |
| `pawn_vision_follows_its_moves` | `crates/core/tests/fog.rs` | tầm nhìn của tốt |
| `en_passant_under_fog_shows_both_squares` | `crates/core/tests/standard.rs` | chỉ thấy tốt bên cạnh khi thật sự bắt được qua đường |
| `finished_game_reveals_the_whole_board` | `crates/core/tests/fog.rs` | hết ván thì không còn sương |
| `fogged_views_never_carry_hidden_information` | `crates/host/tests/host.rs` | chơi trọn một ván qua host, kiểm mọi view trả về |
| `response_json_shape_is_fixed` | `crates/host/tests/host.rs` | JSON không có field thừa hay `null` |
| `greedy_cannot_use_what_the_fog_hides` | `crates/brain/tests/brains.rs` | bot không dùng được thông tin trong sương |
| `the_bookkeeping_of_the_enemy_stays_in_the_fog` | `crates/core/tests/fog.rs` | trong sương, ba nước đáp `c7c6`, `c7c5` (có ô bắt qua đường), `g8f6` (đổi đếm 50 nước) cho view giống hệt; `unmoved` chỉ có quân mình; ở biến thể mai phục không sương cũng không lộ sổ sách |
| `the_view_carries_the_public_bookkeeping` | `crates/core/tests/standard.rs` | không sương: `unmoved`, `en_passant`, `halfmove_clock` đúng với ván thật |
| `a_view_with_the_enemy_royal_in_the_fog_cannot_be_searched` | `crates/brain/tests/alphabeta.rs` | bot `alphabeta` không dựng được thế thật khi vua địch trong sương, nên chơi bằng các lần đoán |
| `alphabeta_in_the_fog_only_knows_what_its_views_tell` | `crates/brain/tests/alphabeta.rs` | hai ván khác nhau ngoài tầm nhìn cho cùng chuỗi view: bot (cùng seed) đi cùng nước, chấm điểm giống hệt |
| `a_loss_does_not_tell_what_took_the_piece_in_the_fog` | `crates/core/tests/losses.rs` | Xe hay Tượng ăn quân trong sương cho view giống hệt, `lost` chỉ nêu ô |
| `the_view_says_where_your_pieces_were_taken`, `a_pawn_taken_en_passant_is_lost_on_its_own_square`, `a_turn_of_several_moves_lists_every_loss_in_order`, `pieces_blown_up_by_the_enemy_are_lost_too` | `crates/core/tests/losses.rs` | `lost` đúng ô, đúng thứ tự, chỉ cho bên bị mất, hết hiệu lực sau lượt kế |
| `fogged_views_never_carry_hidden_information` (phần `lost`) | `crates/host/tests/host.rs` | qua host, mỗi ô trong `lost` là ô quân mình vừa đứng và giờ không còn quân mình |
| `fog_shows_both_ends_of_a_portal_and_never_hides_the_map` | `crates/core/tests/map.rs` | thấy đúng hai đầu cổng, không thấy quanh ô ra; lưới ô giống nhau cho hai bên |
| `hidden_moves_do_not_change_the_view_on_a_map` | `crates/core/tests/map.rs` | ba nước đáp khác nhau trong sương trên bàn có đá và cổng cho ra view giống hệt |
| `random_games_keep_the_map_and_the_secrets_intact` | `crates/core/tests/map.rs` | ván ngẫu nhiên trên 6 biến thể có bản đồ và `mythic-fog`: không lộ nước đối thủ, không lộ quân ẩn, `legal_moves` của view đúng bằng nước host chấp nhận |
| `imported_pieces_keep_the_fog_rules` | `crates/core/tests/pieces.rs` | Pháo trong sương: thấy quân sau ngòi, không thấy ngòi |
| `the_fog_of_the_mythic_variant_does_not_leak` | `crates/core/tests/bestiary.rs` | `mythic-fog`: lúc đầu chỉ thấy đúng một quân địch; bốn nước đáp khác nhau ngoài tầm nhìn (kể cả mai phục) cho view giống hệt |
| `the_sentinel_only_moves_to_capture` | `crates/core/tests/bestiary.rs` | quân chỉ ăn thấy quân nó ăn được, không thấy ô trên đường |
| `terrain_changes_reach_the_player_without_leaking_moves`, `a_big_map_with_ambush_plays_through_the_host` | `crates/host/tests/host.rs` | chơi qua host trên `quake-fog` và `wild-12` |
| `an_undying_piece_is_seen_by_the_ray_it_stops` | `crates/core/tests/abilities.rs` | quân bất tử chặn tia thì được thấy, ô sau nó là sương |
| `the_mimic_does_not_tell_which_piece_moved_in_the_fog` | `crates/core/tests/abilities.rs` | hai nước đáp khác quân trong sương cho view giống hệt; nước vào tầm nhìn thì được bắt chước |
| `the_doppel_only_copies_the_enemy_pieces_it_sees` | `crates/core/tests/abilities.rs` | ba loại quân địch khác nhau trong sương cho view giống hệt |
| `a_teleport_into_the_fog_takes_what_it_finds` | `crates/core/tests/abilities.rs` | quân địch đứng ở hai ô sương khác nhau cho view và `legal_moves` giống hệt; dịch chuyển vào ô đó thì ăn |
| `a_teleport_onto_a_piece_it_may_not_take_does_not_happen` | `crates/core/tests/abilities.rs` | dịch chuyển trúng Vua, quân bất tử hay quân `warded` (Doppel) khuất: không xảy ra, lộ ra qua `collision` |
| `only_the_side_to_move_sees_a_turn_in_progress` | `crates/core/tests/abilities.rs` | giữa lượt nhiều nước, bên kia không có `continuation` và `legal_moves` |
| `the_fog_hides_the_opponents_moves_from_the_list` | `crates/host/tests/play.rs` | ba nước đáp khác nhau trong sương cho snapshot giống hệt (nước đó là "?", không có `piece`); hết ván thì lộ cả danh sách |
| `an_ambush_is_written_down_for_its_owner_only` | `crates/host/tests/play.rs` | `(Nb1)` chỉ có trong danh sách của chủ quân |
| `a_turn_of_several_moves_is_one_entry_and_waits_for_its_end` | `crates/host/tests/play.rs` | lượt đi dở của đối thủ không có trong danh sách |
| `random_fog_games_never_show_an_unseen_move` | `crates/host/tests/play.rs` | ván ngẫu nhiên trong phòng trên `fog`, `fantasy-fog`, `ambush-fog`, `chaos-fog`, `commander-fog`: tới hết ván, danh sách của mỗi bên chỉ có ký hiệu cho nước của chính mình |
| `going_over_a_game_shows_nothing_the_player_was_not_shown` | `crates/host/tests/basics.rs` | phòng `fog`, `ambush-fog`, `forest-fog`: mỗi thế xem lại khi ván còn chơi giống hệt view người đó đã nhận ở cuối lượt ấy (cả hai bên); hỏi quá số lượt mình thấy thì bị từ chối |
| `a_revealed_view_lifts_the_fog_and_has_no_moves` | `crates/core/tests/fog.rs` | `revealed_view` chỉ dùng cho ván đã kết thúc: không sương, không nước hợp lệ |
| `a_room_never_shows_one_player_the_other_players_secrets` | `crates/host/tests/online.rs` | phòng `ambush-fog`: khách giấu quân nào thì snapshot của chủ phòng cũng giống hệt; snapshot của khách không có quân ẩn hay `(Nb1)` của chủ phòng |
| `moves_go_to_the_other_player_as_their_own_view`, `lines_carry_the_peer_both_ways` | `crates/host/tests/online.rs` | sự kiện gửi khách mang view Đen; dòng có `peer` chỉ đi tới khách đó |
| `the_wraith_only_takes_what_its_side_sees` | `crates/core/tests/rogue.rs` | quân địch ở hai ô sương khác nhau cho view giống hệt; Wraith không nhắm được nó |
| `a_basilisk_in_the_fog_freezes_without_warning` | `crates/core/tests/rogue.rs` | Basilisk ở hai ô sương cho view giống hệt; nước của quân kề nó bị chặn và lộ đúng Basilisk |
| `an_heir_in_the_fog_stops_the_capture_and_shows_itself` | `crates/core/tests/rogue.rs` | Heir ở hai ô sương cho view giống hệt; nước ăn vua bị chặn khi Heir ở gần, thắng khi ở xa |
| `a_paralyzing_piece_in_the_fog_stops_a_move_without_warning`, `a_guardian_in_the_fog_stops_the_capture_and_shows_itself` | `crates/core/tests/arcane.rs` | Roadmap 20: Warden, Guardian ở hai ô sương cho view giống hệt; nước bị chặn lộ đúng quân đã chặn |
| `a_stealthy_piece_is_hidden_until_a_piece_stands_next_to_it`, `random_games_with_stealthy_pieces_keep_the_secrets` | `crates/core/tests/arcane.rs` | Quân ẩn thân ở ô mình thấy hay ở xa cho view giống hệt; đụng phải thì dừng cạnh nó và dò ra nó; ván ngẫu nhiên `shadows-fog` không lộ quân ẩn thân chưa bị dò |
| `a_piece_next_to_a_friendly_smoke_caster_is_hidden_in_the_fog`, `random_smoke_games_keep_the_secrets` | `crates/core/tests/legion.rs` | Quân đứng cạnh quân tung khói, ở ô mình thấy hay ở xa, cho view giống hệt; đụng phải thì dừng cạnh nó và dò ra nó; Vua và quân của bên kia không được che; ván ngẫu nhiên `smoke-fog` không lộ quân bị che |
| `random_games_of_the_composed_fog_modes_keep_the_secrets` (thêm `legion+fog`, `legion+fog+ambush+progressive+circe`) | `crates/core/tests/compose.rs` | Ván ghép có quân đoàn, màn khói, tái sinh và lũy tiến trong sương không lộ quân bị che |
| `random_games_of_the_composed_fog_modes_keep_the_secrets` (`arcane+fog`, `arcane+fog+ambush+double`) | `crates/core/tests/compose.rs` | Ván ghép với quân huyền thuật, mai phục và hai nước mỗi lượt không lộ quân ẩn |
| `a_piece_coming_back_crushes_what_its_side_cannot_see` | `crates/core/tests/rogue.rs` | Mã địch ở góc hay cạnh góc (trong sương) cho view giống hệt sau khi Ember hồi sinh ở a1 |
| `random_dungeon_games_keep_the_secrets` | `crates/core/tests/rogue.rs` | ván ngẫu nhiên `dungeon-fog`: bản đồ (cả đá bị phá) công khai, không lộ quân ẩn, `legal_moves` của view đúng bằng nước host chấp nhận |
| `the_fog_hides_the_opponents_hand_and_their_drops` | `crates/core/tests/drops.rs` | Roadmap 22: thế khác nhau ở tay địch, và địch thả quân hay đi quân ngoài tầm nhìn, cho view giống hệt |
| `random_fog_games_with_drops_keep_the_secrets`, `once_the_game_is_over_both_hands_are_shown` | `crates/core/tests/drops.rs` | ván ngẫu nhiên `crazyhouse-fog` không bao giờ gửi tay địch; mọi nước thả được mời đều vào ô đang thấy; hết ván thì lộ cả hai tay |
| `a_drop_on_a_piece_in_ambush_fails_and_shows_it` | `crates/core/tests/drops.rs` | danh sách nước thả giống hệt dù có quân ẩn hay không; thả trúng thì nước hỏng, quân ẩn lộ, quân còn trong tay |
| `a_bot_cannot_tell_an_unseen_drop_from_an_unseen_move` | `crates/brain/tests/new_rules.rs` | bot `alphabeta` chọn cùng một nước dù địch vừa thả hay vừa đi trong sương |
| `guns_out_of_sight_change_nothing_until_they_fire` | `crates/core/tests/corps.rs` | Roadmap 23: tên lửa ở hai ô sương cho view và `legal_moves` giống hệt; nó vẫn bắn rơi máy bay; chỉ chủ máy bay có `shot_down` |
| `a_hidden_gun_neither_makes_nor_prevents_a_hero` | `crates/core/tests/corps.rs` | súng trong sương che đường bay hay không thì máy bay vẫn thành anh hùng như nhau |
| `the_view_shows_the_load_of_the_stacks_in_sight_only`, `random_fog_games_keep_the_secrets_of_the_stacks` | `crates/core/tests/corps.rs` | `carried` chỉ có nhóm đang thấy; tàu trong sương chở gì cũng cho view giống hệt; ván ngẫu nhiên `commander-fog` giữ bí mật từ đầu tới cuối |
| `the_fog_hides_the_points_of_an_unseen_shot` | `crates/core/tests/corps.rs` | Roadmap 25: máy bay rơi trong sương thì view của chủ súng giống hệt view khi không có gì xảy ra, kể cả `points`; chủ máy bay thấy điểm địch tăng; hết ván hai bên thấy đủ |
| `a_room_in_the_fog_keeps_moves_loads_and_losses_to_their_owner` | `crates/host/tests/corps.rs` | qua phòng online: nước, quân được chở và máy bay rơi chỉ tới chủ của chúng |
| `random_chaos_games_keep_the_secrets` | `crates/core/tests/abilities.rs` | ván ngẫu nhiên `chaos-fog`: không lộ nước đối thủ, quân ẩn; `continuation` chỉ cho bên đi; `copying` chỉ nêu quân đang thấy; `legal_moves` của view đúng bằng nước host chấp nhận |
| `perpetual_chase_in_the_fog_goes_by_what_the_hunter_sees`, `moves_out_of_sight_do_not_put_the_end_off`, `a_repetition_nobody_forces_means_nothing_in_the_fog` | `crates/core/tests/perpetual.rs` | Roadmap 26: có quân ẩn canh con mồi hay không, đối thủ đi gì ngoài tầm nhìn, thì người đuổi vẫn bị xử vào cùng một nước; thế thật lặp lại không làm hòa |
| `in_the_fog_a_lion_is_protected_by_what_its_hunter_sees`, `in_the_fog_a_lion_lost_out_of_sight_holds_nothing_back` | `crates/core/tests/lion.rs` | danh sách nước của Lion giống hệt dù trong sương có quân canh hay không; mất Lion ngoài tầm nhìn của đối thủ thì đối thủ không bị cấm gì |
| `a_pass_is_public_only_where_nothing_is_hidden` | `crates/core/tests/janggi.rs` | `passed` chỉ bật ở ván không che gì |
| `both_sides_know_the_lineups_and_nothing_else_of_the_other_side`, `random_games_of_janggi_in_the_fog_keep_the_points_until_the_end`, `the_points_are_told_when_both_sides_pass` | `crates/data/tests/janggi_fog.rs` | Roadmap 33: janggi ghép sương, mai phục: Đen xếp `inner` hay `outer` thì `cells` của Trắng trong sương giống hệt, chỉ `lineups` khác; ván ngẫu nhiên: `lineups` đúng những gì đã chọn, `points` rỗng tới khi hết ván; bỏ lượt trong sương không báo `passed` |
| `the_ghosts_stand_where_the_other_side_set_its_pieces_out` | `crates/brain/tests/janggi_fog.rs` | bot trong sương đặt quân ma theo cách xếp công khai của đối thủ, không theo thế thật |
| `random_games_of_three_kingdoms_with_rules_play_on_and_keep_the_fog` | `crates/data/tests/kingdoms_board.rs` | Roadmap 33, 35: bàn Tam Quốc ghép sương với địa hình, cửa, rừng, vật thể, mai phục và quân bốc thăm: không ai thấy quân nước khác ngoài tầm nhìn (`visible_squares`), bản đồ công khai, chỉ người tới lượt có nước |
| `random_games_on_drawn_maps_play_on` | `crates/data/tests/scatter.rs` | Roadmap 33: `scattered-fog`, bản đồ rải theo seed: bản đồ giống nhau cho hai bên, không lộ nước đối thủ; roadmap 37: thêm `scattered-quake` (sự kiện, cổng dời chỗ) và `scattered-cross` (bốn người) |
| `random_fog_games_keep_the_secrets_of_guests` | `crates/core/tests/corps.rs` | Roadmap 37: `commander-fog` có quân của cờ khác ở hai bên, có quân ở trên tàu, xe: đổi quân, đổi hàng chở, đổi chỗ những gì ngoài tầm nhìn thì view không đổi |

Test không rò rỉ của mai phục liệt kê ở [ambush.md](ambush.md). Mỗi thay đổi liên quan tới view phải kèm test loại này.

## Seed

Ở bản offline, giao diện tự sinh seed và gửi trong `NewGame`, nên seed không phải bí mật: nó được hiển thị để tái hiện ván và ghi trong file lưu. Phòng online (roadmap 07) không có bot nên không có seed; thứ ngẫu nhiên duy nhất (bốc màu, `token` của khách) do host của máy tạo phòng sinh và không gửi đi trước khi cần.
