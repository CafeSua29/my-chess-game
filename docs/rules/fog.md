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
- **Ẩn thân** (`stealth`, roadmap 20): quân địch không royal có kỹ năng này bị che **ở mọi ô**, y như quân đứng trong rừng: không có trên bàn mình tin, ô của nó mình thấy thì hiện là ô trống, trừ khi một quân mình đứng trong tầm dò của nó. Quân ẩn thân chỉ có trong biến thể có sương ([abilities.md](abilities.md), mục "Kỹ năng").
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

### Qua mắt một người chơi

Roadmap 64. Khi ván **đã kết thúc**, `GetPosition { turn, eyes }` trả view mà người chơi màu `eyes` có ở cuối lượt đó: cùng sương, cùng quân ẩn như họ thấy lúc ấy, không có nước hợp lệ. Nhờ vậy xem lại được "lúc đó đối thủ thấy gì" và vì sao bot đi như thế. Túi vật phẩm (`items`) chỉ giữ khi người hỏi chính là `eyes`.

- Ván còn chơi thì `eyes` luôn bị từ chối, kể cả khi đó là màu của người hỏi (việc đó đã có `GetPosition` không `eyes`). Màu không ai cầm cũng bị từ chối.
- Khách và người xem phòng hỏi được như chủ phòng: ván đã xong thì bàn thật đã lộ cho mọi người (mục "Hết ván"), view của một người không nói gì thêm.
- Giao diện: ván có gì bị che và đã xong thì dưới thanh xem lại có ô chọn "Xem ván qua mắt" (`select[name="eyes"]`): không ai (thấy hết) hay một người chơi.

Test: `the_eyes_of_another_player_open_once_the_game_is_over` (`crates/host/tests/lookout.rs`).

## Trợ giúp trong sương

Roadmap 64. Bốn thứ giúp người chơi đọc bàn trong sương. **Không thứ nào cho biết điều người đó chưa tự biết**: hai thứ đầu giao diện tự ghi lại từ các view đã nhận, hai thứ sau host tính bằng `chess_brain::lookout`, một module chỉ nhận `PlayerView` (dựng lại bàn bằng `position::view_board`, ô sương coi là trống). Vì thế chúng có ở mọi ván (đấu bot, phòng online, trận Phiêu lưu), không làm ván mất tính hạng, và tắt khi đang xem lại, mở bàn phân tích, màn che đang hiện, ván đã xong hay chỉ đang xem.

| Thứ | Lấy từ đâu | Giao diện |
|---|---|---|
| **Bóng mờ**: quân địch khuất vào sương để lại bóng ở ô cuối cùng thấy nó, kèm số lượt đã qua | Hai view liên tiếp của cùng người chơi (`fogAids.ts`: `sightings`, `remember`) | `.aid-ghost[data-ghost]` trên ô sương; mất khi ô đó được thấy lại, hoặc sau 10 lượt (`GHOST_TURNS`). Một quân cùng loại hiện ra ở chỗ khác **không** xóa bóng: đó có thể là quân khác, và bóng chỉ nói "lần cuối thấy ở đây". Đi lại nước, đổi người ngồi thì nhớ lại từ đầu; mỗi người ở một máy có trí nhớ riêng |
| **Tin sau lượt**: quân địch nào vừa hiện ra, quân nào vừa khuất, từ nước đi của mình tới lượt kế | Như trên (`Memory.news`) | Dòng `.aid-news` cạnh bàn. Nước địch đi ngay trong tầm nhìn không phải tin: bàn đã cho thấy |
| **Ô bị đe dọa**: ô mà quân địch *đang thấy* ăn tới được; bấm một quân địch để xem riêng tầm đi của nó | `Threats { of? }` | Phím `X` hay nút trong "Công cụ": `.aid-danger` (sọc đỏ); tầm đi của một quân: `.aid-reach` (chấm cam) |
| **Xem trước tầm nhìn**: chọn quân rồi rê chuột lên ô đích | `Foresee { mv }` | `.aid-gain` (ô sương sẽ thấy), `.aid-loss` (ô sẽ mất tầm nhìn), `.aid-exposed` (quân địch sẽ ăn được Vua) |

**Cảnh báo hở Vua**: ở biến thể ăn Vua là thắng (`win = capture_royal`), trước khi gửi một nước giao diện hỏi `Foresee`; nếu `exposed` không rỗng thì giữ nước lại và hỏi "Vẫn đi?" (thanh `.confirm-move[data-exposed]`, quân địch đó được tô đỏ). Chỉ tính quân địch đang thấy: quân trong sương vẫn có thể ăn Vua mà không có cảnh báo nào.

Giới hạn cố ý, để không rò rỉ:

- `Threats`, `Foresee` chỉ đọc view của người hỏi. Ô sương là ô trống với chúng: tia của quân địch đi xuyên qua, `gains` là "nếu trong sương không có gì chắn". Hai thế cờ chỉ khác nhau trong sương cho cùng câu trả lời (`what_the_fog_hides_changes_no_answer`).
- `Foresee` chỉ nhận nước trong `legal_moves` của người hỏi; nước không đi thử được trên bàn (hành động tại chỗ, thả quân, vật phẩm, bắt tốt qua đường) thì không xem trước gì.
- Người xem phòng không hỏi được (`Error`): họ không có view của riêng một người chơi.
- Bóng mờ là trí nhớ, không phải sự thật: quân có thể đã đi chỗ khác. Quân úp không để lại bóng.

Ba mục trong Cài đặt → "Khi chơi" (mặc định bật): "Nhớ quân địch trong sương" (`fogMemory`), "Xem trước tầm nhìn" (`foresight`), "Cảnh báo hở Vua" (`guardRoyal`).

Test: `crates/brain/tests/lookout.rs` (5), `crates/host/tests/lookout.rs` (4, có một bài hỏi trên mọi biến thể đi kèm game), `features/match/fogAids.test.ts` (8), e2e `play.mjs`.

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
- **Quân của cờ khác** (roadmap 37) nhìn và bắn theo cùng luật: quân bộ trên bờ thấy tàu ngoài biển nó bắn được, quân bay chưa thấy phòng không thì vẫn có nước bay qua và bị bắn rơi. Quân khách có kỹ năng (roadmap 40) theo mục "Chống rò rỉ" của [fog-leaks.md](fog-leaks.md) như ở cờ của nó: Basilisk hay Hộ vệ trong sương không đổi danh sách nước, và lộ ra khi chặn một nước.
- **Điểm của Tổng lực** (`PlayerView.points`, roadmap 25, `commander-total-fog`): mỗi bên thấy phần mình **biết**. Điểm của địch đếm quân mình mất, chủ quân luôn biết. Điểm của mình **không tính máy bay địch bị súng của mình bắn rơi**: chủ súng không được báo, nên số đang hiện có thể thấp hơn số thật. Hết ván thì hiện đủ, và host tính thắng thua bằng số thật. Trận hai lượt (roadmap 27): `Snapshot.series.total` cộng điểm mang từ lượt đi với đúng `points` này khi ván đang chơi, không cộng số thật (test `the_points_of_a_match_tell_nothing_the_fog_hides`).

## Luật thi đấu trong sương

Roadmap 26, `xiangqi-fog`, `three-kingdoms-fog`, `chu-shogi-fog`. Các luật này kết thúc ván hoặc bỏ bớt nước trong danh sách, nên mỗi luật chỉ xét những gì **người bị xét** thấy (`view::seen_board`: bàn người đó tin, ô ngoài tầm nhìn coi là trống):

- **Chiếu mãi, đuổi mãi**: cảnh người đó thấy sau nước của mình trở lại lần thứ `times`, và nước nào ở giữa cũng là chiếu hay cùng dọa một quân **theo cảnh đó**. Quân ẩn đang canh giữ con mồi không cứu được người đuổi, và cũng không ai nói cho họ biết có quân ẩn. Đối thủ đi gì ngoài tầm nhìn cũng không làm chậm lúc xử.
- **Lặp thế không làm hòa**: bàn thật lặp hay không là điều người chơi không biết.
- **Đổi Lion**: "không ai ăn lại được" nghĩa là *không ai mình thấy*. Danh sách nước vì vậy không đổi theo quân ẩn, còn ăn Lion có quân ẩn canh thì mất Lion.
- **Phong cấp khi vào vùng**: nước ăn trong vùng được phong khi mình thấy quân bị ăn. Đi vào ô có quân ẩn mà ăn nhầm thì không được hỏi phong.
- **Bỏ lượt** (`PlayerView.passed`) chỉ được báo ở ván không che gì.
- **Janggi trong sương, mai phục** (roadmap 33, bàn `janggi` ghép `fog` hay `ambush`): cách xếp Mã, Tượng là **công khai** như ở ván thật, nơi hai bên nhìn thấy nhau dàn quân: `PlayerView.lineups` có id các cách xếp đã chọn (Đen trước), Trắng chọn khi đã biết Đen xếp gì. Ngoài điều đó, Đen xếp cách nào thì `cells` của Trắng cũng giống hệt (hàng sau của Đen nằm trong sương). Điểm quân còn lại (`counts = "kept"`) vẫn quyết định ván đáng lẽ hòa, nhưng `PlayerView.points` **rỗng tới khi ván hết**: số điểm sẽ cho biết quân nào ngoài tầm nhìn đã mất. Bikjang không có (ván ghép bắt vua), lặp thế không làm hòa như mọi ván có gì bị che.

## Seed

Ở bản offline, giao diện tự sinh seed và gửi trong `NewGame`, nên seed không phải bí mật: nó được hiển thị để tái hiện ván và ghi trong file lưu. Phòng online (roadmap 07) không có bot nên không có seed; thứ ngẫu nhiên duy nhất (bốc màu, `token` của khách) do host của máy tạo phòng sinh và không gửi đi trước khi cần.
