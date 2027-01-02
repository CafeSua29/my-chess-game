# Mai phục

Tài liệu này mô tả luật **đã cài** (roadmap 09, user chốt ngày 14/12/2026; cùng chiếu hết từ roadmap 50). Code: `crates/core/src/ambush.rs`, `game.rs`, `view.rs`. Test: `crates/core/tests/ambush.rs`, `ambush_check.rs`.

## Luật

- **Mai phục là một hành động, tốn một nước đi.** Thay vì đi quân, bạn giấu một quân của mình: nó biến mất khỏi bàn cờ trong mắt đối thủ.
- **Quân ẩn vẫn là chính nó**: giữ nguyên loại quân, giá trị và cách đi. Nó đi, ăn, nhập thành, phong cấp như thường; đi mà không ăn quân thì vẫn ẩn.
- Quân royal (vua) không mai phục được.
- Quân ẩn để lại quân mới (`leaves`, Recruiter) thì quân mới **cũng ẩn**, kể cả khi vượt `max_hidden`: một quân hiện ra từ hư không sẽ lộ chỗ quân ẩn vừa rời. Quân hồi sinh (`respawns`) trở lại không ẩn.
- Mỗi bên chỉ được có tối đa `max_hidden` quân ẩn cùng lúc (khai báo trong biến thể). Đang đủ số thì không có hành động mai phục nào trong `legal_moves`.
- Đối thủ biết biến thể có mai phục và biết giới hạn số quân; chỉ không biết quân nào đang ẩn và ở đâu.

Quân ẩn **lộ ra** (hết mai phục, muốn ẩn lại phải tốn thêm một nước) khi:

- nó ăn quân;
- quân địch đụng phải nó (mục "Va chạm").

Quân ẩn **bị phát hiện** (đối thủ nhìn thấy nó, nhưng nó vẫn đang mai phục) khi có quân địch đứng trong tầm dò của quân đó. Tầm dò tính bằng số bước vua (khoảng cách Chebyshev; trên bàn lục giác đếm theo ô lục giác, trên bàn Tam Quốc đi được qua sông sang nước bên cạnh, roadmap 35), khai báo bằng `detect` trong file quân: mặc định 1 (các ô kề), **Scout là 2**. Quân địch rời đi thì quân ẩn lại biến mất. Phát hiện xuyên cả sương: ô có quân ẩn bị phát hiện luôn hiện ra.

Hết ván thì mọi quân ẩn hiện ra (kèm dấu đang mai phục).

**Hơn hai người chơi** (roadmap 24): mỗi đối thủ tự dò bằng quân của **chính mình**. Mã của Trắng đang ẩn mà cạnh Mã của Đen thì chỉ Đen thấy; Đỏ và Xanh vẫn thấy ô trống, và không được báo nước mai phục. Quân ẩn bị một người đụng phải thì **lộ ra với mọi người** (nó hết mai phục, như khi có hai người). `max_hidden` tính cho mỗi bên. Trước roadmap 24 mai phục cần đúng hai người; giờ chế độ `ambush` ghép được với bàn chữ thập và lục giác, từ roadmap 35 cả bàn Tam Quốc.

**Quân trong rừng** (ô `conceals`, roadmap 10, [map.md](map.md)) được xử lý **y như quân ẩn** ở mọi chỗ dưới đây (bàn mỗi bên tin, va chạm, phát hiện), kể cả ở biến thể không có `[ambush]`, chỉ khác: không tốn nước, không tính vào `max_hidden`, không có cờ `hidden` (`ViewCell.hidden` vẫn `false`), quân royal không bao giờ bị che, và quân hết bị che ngay khi rời rừng. Va chạm với quân trong rừng không làm nó "lộ" lâu dài: nó vẫn bị che nếu không quân địch nào đứng trong tầm dò (thường thì quân vừa bị chặn đứng kề nó nên dò ra nó). Code: `ambush::is_covered`, `is_secretive`.

**Quân ẩn thân** (`stealth`, roadmap 20, [pieces.md](pieces.md)) được xử lý y như quân trong rừng, nhưng ở **mọi ô**: quân không royal có kỹ năng này luôn bị che với đối thủ (bàn đối thủ tin không có nó, va chạm, phát hiện bằng `detect`), không tốn nước, không tính vào `max_hidden`, không có cờ `hidden`. Code: `ambush::is_covered` (cũng là `has_cover` của biến thể: biến thể có quân ẩn thân luôn dựng bàn mỗi bên tin, kể cả khi không có `[ambush]`). Quân ẩn thân vẫn mai phục được như quân khác ở biến thể có `[ambush]`.

**Quân cạnh màn khói** (`cloaks`, roadmap 21): quân không royal đứng kề một quân tung khói cùng phe cũng bị che như trong rừng (`ambush::is_covered`); biến thể có quân `cloaks` có `has_cover`. Quân rời khỏi màn khói (hay quân tung khói đi đi) thì hết bị che ngay.

**Nhảy dài** (rule `jump` có `multi`, roadmap 21): quân bị che đứng ở bất kỳ ô nào trên đường từ ô xuất phát tới ô hạ cánh (trừ quân bị nhảy qua đầu tiên, nằm trong danh sách vì bên đi thấy nó) chặn **cả nước nhảy**, như với `jump` thường: quân đứng yên ở ô xuất phát, quân bị che lộ ra, không quân nào bị ăn, lượt mất. Quân bị che đứng ngay ở ô hạ cánh cũng vậy.

**Đẩy lùi** (`pushes`, roadmap 21): ô phía sau quân bị ăn có quân bị che thì quân bị ăn chết thay vì bị đẩy (xem [pieces.md](pieces.md)); bên đi có thể đoán có gì đó ở ô đó.

## Bàn mỗi bên tin

Nếu nước hợp lệ tính trên bàn thật thì danh sách nước tự nó làm lộ quân ẩn (xe trượt tới d5 mà không tới được d6 dù d6 trông trống). Vì vậy:

- **Bàn một bên tin** = bàn thật bỏ đi các quân địch đang ẩn mà bên đó chưa phát hiện.
- `legal_moves`, tầm nhìn trong sương và `cells` của mỗi bên đều tính trên bàn bên đó tin. Quân ẩn vì thế "trong suốt": đối thủ thấy cả những ô phía sau nó.
- `GameState::apply` tìm nước trên bàn người đi tin, rồi thực hiện trên bàn thật.
- `opponent_last_move` bị che khi quân vừa đi đang ẩn với mình trước hoặc sau nước đó, và khi nước đó là hành động mai phục. Điều này áp dụng cả ở biến thể không sương.

## Va chạm

Khi nước đã chọn gặp một quân ẩn trên bàn thật:

| Tình huống | Kết quả |
|---|---|
| Ô đích có quân ẩn, rule của nước đi ăn được quân | Ăn quân ẩn, như ăn mọi quân khác |
| Đường trượt bị quân ẩn chặn giữa chừng | Quân đi dừng ở ô trống cuối cùng trước quân ẩn mà nó **đứng được** (không dừng trên vực hay trên đá) |
| Nước không ăn được quân (tốt đẩy thẳng) mà ô đích có quân ẩn | Dừng ở ô trống cuối cùng trước quân ẩn (tốt đẩy 2 ô dừng ở ô thứ nhất) |
| Nhập thành mà giữa vua và xe có quân ẩn | Không quân nào di chuyển; quyền nhập thành còn nguyên |
| Nước `hop` (Pháo) mà trên đường bắn có quân ẩn: thêm một ngòi không ngờ, hoặc ngòi thật không đúng chỗ | Nước đi không xảy ra, quân đứng yên (kể cả nước `hop` không ăn quân của Pháo janggi). Nước đi thường của Pháo cờ tướng là `slide`, nên nó dừng trước quân ẩn như mọi đường trượt |
| Nước nhảy `lame` mà chân bị quân ẩn chặn | Quân đứng yên |
| Nước trượt có `min` (Archer, Picket) bị quân ẩn chặn | Dừng ở ô cuối cùng trước quân ẩn mà nó đứng được **và** đã đủ `min` bước; không có ô nào như vậy thì đứng yên |
| Nước `bent` (Griffon, Manticore) mà quân ẩn đứng ở **ô chặng đầu** | Ăn nó nếu nước nhắm vào đúng ô đó; nước nhắm xa hơn thì không xảy ra, quân đứng yên |
| Nước `bent` mà quân ẩn chặn **chặng trượt** | Như nước trượt: dừng ở ô cuối cùng đứng được, đủ `min` bước, tính cả ô chặng đầu |
| Quân ẩn đứng trên **ô cổng** mình đi vào | Ăn nó tại ô cổng (nếu rule ăn được), không được dịch chuyển |
| Quân ẩn đứng ở **đầu ra** của cổng | Ăn nó (nếu rule ăn được); không thì quân đứng yên |
| Quân ẩn là quân **bất tử** (`only_royal_captures`) và quân đi không phải royal | Như nước không ăn được: dừng ở ô cuối cùng đứng được trước nó, hoặc đứng yên; quân bất tử lộ ra (Q4, user chốt 15/12/2026) |
| **Thả quân** (`[drops]`, roadmap 22) xuống ô trông trống mà có quân ẩn | Nước thả không xảy ra: quân vẫn ở trong tay, quân ẩn lộ ra, lượt đã mất |
| Nước ở **Benedict** (roadmap 22) đụng quân ẩn | Dừng như nước không ăn được quân; không quân nào đổi phe |
| Nước **dịch chuyển** | Ô mình không thấy được coi là trống ([fog.md](fog.md)); có quân ẩn hay quân khuất ở đó thì dịch chuyển ăn nó, trừ quân royal, quân bất tử và quân `warded`: khi đó quân dịch chuyển đứng yên, quân kia lộ ra. Dịch chuyển để ăn (Wraith) chỉ nhắm quân bên mình thấy, nên không gặp quân ẩn |
| Nước **`path`** (Raider, Drake) hoặc **chạy viền** (Prowler) mà quân ẩn đứng trên đường | Như nước trượt, theo đúng đường đã sinh ra nước đó (đường ngắn nhất qua ô trống): dừng ở ô cuối cùng trước quân ẩn mà nó đứng được, hoặc đứng yên. Quân ẩn ở ô đích thì bị ăn (nếu rule ăn được) |
| Nước **đổi chỗ** (Lure) | Không bao giờ va chạm: quân đổi chỗ và quân được chọn đều là quân mình, và không quân nào đang ẩn (quân ẩn không đổi chỗ được, cũng không được chọn) |
| Quân lượt nhiều nước (`steps`, `moves_again`) bị quân ẩn chặn | Lượt kết thúc ngay, như mọi va chạm (cả nước thêm bắt buộc của `moves_again`) |
| Basilisk hay Heir địch đang ẩn (hoặc trong sương) ngăn nước đi | Nước không xảy ra, quân đứng yên, quân ngăn lộ ra (xem [fog.md](fog.md), "Kỹ năng của quân hầm ngục") |
| Nước **`jump`** (cờ đam, Locust) mà quân ẩn đứng trên đường tới quân bị ăn hoặc ở ô hạ cánh | Nước không xảy ra, quân đứng yên, quân ẩn lộ ra (roadmap 11) |
| Nước dịch chuyển vào ô **thánh địa** có quân địch khuất | Như quân royal: quân dịch chuyển đứng yên, quân kia lộ ra (roadmap 10) |

Trong mọi trường hợp quân đi không ăn được quân ẩn: quân ẩn **lộ ra**, và **lượt vẫn mất** (nếu được đi lại thì người chơi dò quân ẩn miễn phí). Tốt bị chặn giữa nước đi hai ô thì không để lại ô bắt tốt qua đường.

Mọi quân hiện có đều dò được ô kề (`detect >= 1`), nên quân ẩn đứng sát bên luôn bị thấy trước: nước đi không bao giờ bị chặn ngay ở bước đầu, trừ nhập thành (ô chặn cách vua 2 ô) và quân khai báo `detect = 0`. Khi bị chặn ở bước đầu, quân đứng yên và chưa bị tính là đã đi.

Chân của Mã và mắt của Tượng nằm kề quân nên luôn bị dò thấy trước; chỉ nước `lame` dài hơn (Tượng janggi) hoặc quân `detect = 0` mới bị quân ẩn cản chân.

Người đi được báo qua `PlayerView.collision = { landed, blocker }`: ô quân mình thật sự dừng và ô của quân vừa lộ. `my_last_landing` cũng là ô đó. `my_last_move` vẫn là nước đã yêu cầu. Đối thủ (khi không có sương) thấy nước đi thật: từ ô đi tới ô dừng.

**Vật phẩm** (roadmap 51): dùng một món lên ô có quân ẩn (gọi quân, đặt ô) thì quân ẩn lộ ra, vật phẩm còn nguyên, lượt mất, như thả quân lên quân ẩn; quân ẩn không bao giờ là ô đích của món đánh hay thu phục, vì ô đích tính trên bàn người dùng tin ([quest.md](quest.md#vật-phẩm-trong-ván-core)).

## Cùng luật chiếu hết

Từ roadmap 50, `[ambush]` đi được cùng `win = "checkmate"`, và cách chơi "Mai phục" của menu là chiếu hết (trước đó là bắt Vua; ván lưu trước `version` 15 và PGN trước Edition 50 giữ luật cũ, `Choices.legacy_ambush`). Nguyên tắc: **luật chiếu xét trên bàn bên tới lượt tin**, còn ván kết thúc khi nào thì xét trên bàn thật.

- **Quân ẩn chiếu mà không báo.** Vua đứng trong tầm quân ẩn chưa bị phát hiện thì bên đó không được báo chiếu (`in_check` là `false`), và mọi nước đi vẫn được phép, kể cả nước để Vua ở lại hay đi vào tầm quân ẩn. Bên đang giấu quân thì thấy đó là chiếu.
- **Vua bị bỏ mặc thì bị bắt.** Vua đứng trong tầm quân ẩn mà bên đó không tránh thì lượt sau quân ẩn được ăn Vua: ván kết thúc với lý do `royal_captured`. Nước ăn Vua luôn đi được, kể cả khi chính bên ăn đang bị chiếu.
- **Đang bị chiếu thì không được giấu quân**: giấu quân không đỡ được nước chiếu đang thấy.
- **Nhập thành** qua ô bị quân ẩn nhắm vẫn được phép (bên đi không biết); qua ô bị quân mình thấy nhắm thì không.
- **Chiếu hết xét trên bàn thật.** Bên tới lượt không còn nước nào trên bàn nó tin thì có hai trường hợp:
  - bàn thật cũng vậy: chiếu hết (hay hết nước);
  - có quân ẩn của đối thủ đứng chắn đường chiếu, hoặc một nước trên bàn thật cứu được Vua: ván **chưa** hết. Lượt đó luật chiếu không cấm nước nào, người chơi tự đoán nước cứu Vua; đoán sai thì Vua bị bắt.

**Ngoại lệ có chủ ý của quy tắc không rò rỉ**: trong trường hợp cuối, việc ván chưa hết và danh sách nước không bị lọc cho người đó biết **có** gì đó đang ẩn cứu mình (không nói quân nào, ở đâu). Kết thúc ván khi Vua thật ra không bị chiếu hết thì sai luật hơn, và cách nào cũng nói ra điều đó. Mọi thế khác, view không phụ thuộc chỗ quân ẩn đứng (`random_games_tell_nothing_of_what_is_hidden`).

Danh sách nước ghi `+`, `#` theo điều **người đọc** thấy: nước chiếu bằng quân ẩn có `+` với bên đi, không có với bên bị chiếu, tới khi ván kết thúc.

Bot: `greedy` và `alphabeta` nhận cùng `PlayerView` như người, nên cũng không được báo khi quân ẩn chiếu.

## Cờ Tư Lệnh

Roadmap 30: mai phục và rừng với quân chở quân, bắn không rời chỗ và phòng không ([game.md](commander.md#cờ-tư-lệnh)). Code ở `crates/core/src/corps.rs` (`GameState::meet_truth`).

- **Ai ẩn được**: một quân hay cả nhóm chở nhau, trừ nhóm có Tư lệnh (như quân royal). Rừng cũng che nhóm, trừ nhóm có Tư lệnh.
- **Quân rời nhóm ẩn** vẫn ẩn, phần còn lại của nhóm cũng vậy. Quân **ăn** (đi tới ăn, hay bắn) thì lộ; phát bắn ở yên nên lộ chính nhóm bắn. Lên một nhóm không ẩn thì cả nhóm không ẩn.
- **Va chạm**: nước được tính trên bàn bên đi tin rồi đối chiếu với bàn thật. Trên bàn thật cũng có đúng nước đó thì nó xảy ra (quân ẩn ở ô đích bị ăn). Không thì quân ẩn đầu tiên trên đường (hay ở ô ra của cổng) là quân chặn:

| Tình huống | Kết quả |
|---|---|
| Quân hay nhóm đi, quân ẩn chặn giữa đường | Dừng ở ô trống cuối cùng trước quân ẩn mà quân đó đi tới được; không có ô nào thì đứng yên |
| Phát bắn (`*fire`) mà quân ẩn chắn đường bay | Không bắn, quân đứng yên |
| Súng phòng không đang ẩn bắn rơi máy bay | Súng lộ ra (mọi súng ẩn có tầm phủ ô máy bay rơi) |

Như mọi va chạm, quân ẩn lộ ra và hết lượt, kể cả khi nhóm còn quân chưa đổ.

## Dữ liệu

Biến thể bật mai phục bằng bảng `[ambush]`:

```toml
[ambush]
max_hidden = 1     # số quân ẩn tối đa của mỗi bên cùng lúc, >= 1
```

Quân khai báo tầm dò: `detect = 2` (mặc định 1; 0 = không bao giờ phát hiện; tối đa 16).

Bị từ chối: `max_hidden = 0`; field lạ trong `[ambush]`; `[ambush]` cùng `no_checks` hay `[drops] no_mate` (nước bị từ chối sẽ nói ra quân ẩn đang chiếu hay đang chắn); `detect` lớn hơn 16. `win = "checkmate"` thì được, từ roadmap 50 (mục "Cùng luật chiếu hết").

## Ký hiệu và giao thức

- Hành động viết `d1d1*ambush`: ô đi và ô đến trùng nhau, sau `*` là tên hành động. Trong JSON: `{"from": …, "to": …, "action": "ambush"}`.
- Hành động mai phục nằm **cuối** `legal_moves`, sau mọi nước đi thường. Giữa một lượt nhiều nước (roadmap 04) không có hành động mai phục; hành động cuối danh sách khi đó là `d5d5*stop`.
- `ViewCell::Piece.hidden = true`: quân của mình đang mai phục, hoặc quân địch đang mai phục mà mình đã phát hiện.
- `VariantInfo.max_hidden` (0 = không có mai phục), `PieceInfo.detect`.

## Biến thể `ambush-fog`

Bàn 8x8 có sương, `max_hidden = 1`, Scout (S) thay Mã ở cột g. Thế ban đầu có **33** nước: 18 nước đi thường (16 nước tốt, 2 nước Mã b1; Scout bị vây) và 15 hành động mai phục (mọi quân trừ vua).

## Chống rò rỉ

| Test (`crates/core/tests/ambush.rs`) | Kiểm gì |
|---|---|
| `where_a_hidden_piece_stands_does_not_change_the_opponents_view` | quân ẩn đi tới a4, a3 hay c1 thì view của đối thủ (cả `legal_moves`) giống hệt; dưới sương, giấu quân nào cũng cho cùng view |
| `ambush_costs_a_move_and_hides_the_piece_from_the_opponent` | ô có quân ẩn hiện là trống, nước mai phục không được báo, xe địch "trượt được" qua ô đó |
| `a_hidden_piece_is_transparent_under_fog` | các ô sau quân ẩn được nhìn thấy; sau va chạm thì sương trở lại |
| `brains_cannot_tell_where_a_hidden_piece_stands` (`crates/brain/tests/brains.rs`) | `greedy`, `random` và `alphabeta` chọn cùng nước dù quân ẩn của đối thủ ở đâu |
| `random_ambush_games_never_show_a_concealed_piece` | 40 ván ngẫu nhiên: không view nào chứa quân ẩn chưa bị phát hiện; mọi nước được mời đều được chấp nhận |
| `a_hidden_piece_shows_to_the_player_who_finds_it_and_to_nobody_else`, `random_ambush_games_of_more_players_keep_the_secrets` (`crates/core/tests/players.rs`) | bốn người: chỉ người dò được thấy quân ẩn, người khác không thấy cả nước mai phục; ván ngẫu nhiên 3 tới 6 người trên bàn chữ thập và lục giác, có và không sương, không view nào chứa quân bị che |
| `ambush_goes_through_the_host_without_leaking` (`crates/host/tests/host.rs`) | chơi trọn một ván qua host, kiểm mọi view trả về |
| `random_games_keep_the_map_and_the_secrets_intact` (`crates/core/tests/map.rs`) | ván ngẫu nhiên trên `wild-12` (mai phục + đá + cổng) và `mythic-fog` (mai phục + quân đi gãy khúc, quân có `min`): không view nào chứa quân ẩn chưa bị phát hiện |
| `a_hidden_piece_on_a_portal_is_captured_there`, `a_hidden_piece_on_the_exit_stops_what_cannot_capture`, `a_blocked_slide_stops_on_the_last_square_it_may_stand_on`, `a_hidden_piece_on_the_line_of_fire_stops_the_cannon`, `a_hidden_piece_on_the_leg_stops_a_lame_leaper` (`crates/core/tests/map.rs`) | từng ca va chạm với cổng, ô địa hình, Pháo và nước cản chân |
| `a_hidden_piece_stops_a_bent_move`, `a_blocked_mover_never_stops_short_of_its_minimum` (`crates/core/tests/bestiary.rs`) | va chạm của nước gãy khúc (quân ẩn ở ô chặng đầu, trên chặng trượt) và nước có `min` (không dừng trước `min` bước) |
| `running_into_a_hidden_undying_piece_stops_the_move_and_shows_it`, `random_chaos_games_keep_the_secrets` (`crates/core/tests/abilities.rs`) | va chạm với quân ẩn bất tử; ván ngẫu nhiên `chaos-fog` (mai phục + quân có kỹ năng + bom) không lộ quân ẩn |
| `a_path_that_meets_a_hidden_piece_stops_before_it`, `a_swap_never_involves_a_piece_in_ambush`, `a_recruiter_in_ambush_leaves_a_hidden_marcher`, `random_dungeon_games_keep_the_secrets` (`crates/core/tests/rogue.rs`) | va chạm của nước `path`; đổi chỗ không dùng quân ẩn; quân để lại của quân ẩn cũng ẩn; ván ngẫu nhiên `dungeon-fog` không lộ quân ẩn |
| `a_piece_in_the_forest_is_hidden_wherever_it_stands_there`, `a_slide_through_the_forest_stops_before_the_hidden_piece_and_finds_it`, `a_hidden_piece_on_the_landing_square_stops_the_jump`, `random_games_on_the_new_fog_maps_keep_the_secrets` (`crates/core/tests/mechanics.rs`) | quân trong rừng ở d5 hay e5 cho cùng view; va chạm trong rừng; quân ẩn chặn nước `jump`; ván ngẫu nhiên trên các biến thể sương mới không lộ quân bị che |
| `a_stack_goes_into_ambush_but_not_one_with_the_commander`, `where_a_hidden_stack_stands_does_not_change_the_view_of_the_enemy`, `a_unit_leaving_a_hidden_stack_stays_hidden_and_a_capture_shows_it`, `a_move_ends_before_a_hidden_ship_and_shows_it`, `a_hidden_piece_where_the_move_lands_is_taken`, `a_hidden_gun_that_fires_gives_itself_away`, `the_forest_covers_a_stack_but_not_one_with_the_commander`, `random_ambush_games_never_show_a_concealed_stack` (`crates/core/tests/corps_map.rs`) | Cờ Tư Lệnh (roadmap 30): nhóm quân vào mai phục, đứng đâu cũng cho cùng view; quân rời nhóm ẩn; va chạm; súng ẩn bắn thì lộ; rừng; ván ngẫu nhiên có mai phục không lộ nhóm bị che |
| `random_games_on_the_board_play_on_and_keep_the_fog` (`crates/data/tests/commander_board.rs`) | ván ngẫu nhiên trên bàn Cờ Tư Lệnh với sương, mai phục, rừng: view không lộ gì |
| `the_bookkeeping_of_the_enemy_stays_in_the_fog` (`crates/core/tests/fog.rs`) | biến thể có mai phục, kể cả không sương: view không có `en_passant`, `halfmove_clock`, và `unmoved` chỉ liệt kê quân của mình (cờ `moved` của quân địch sẽ lộ một quân ẩn đã đi) |
| `random_games_tell_nothing_of_what_is_hidden`, `a_hidden_attacker_gives_no_warning`, `a_mate_that_a_hidden_piece_stands_in_the_way_of_is_none` (`crates/core/tests/ambush_check.rs`) | mai phục cùng chiếu hết: bỏ mọi quân bị che khỏi bàn thì view không đổi (trừ ngoại lệ ở mục "Cùng luật chiếu hết"); quân ẩn chiếu không có báo trước |
| `the_move_list_tells_nobody_of_a_check_they_cannot_see` (`crates/host/tests/people.rs`) | danh sách nước ghi `+` theo điều mỗi người thấy |

## Giới hạn đã biết

- Bot `random` và `greedy` dùng hành động mai phục một cách ngẫu nhiên (greedy coi nó như nước không ăn quân). `alphabeta` nhớ quân biến mất trước mắt nó và đoán quân đó có nằm lại không từ roadmap 39 ([bots.md](bots-fog.md#quân-mai-phục-tại-chỗ-roadmap-39)).
- Quân bị địa hình đẩy bỏ qua ô đang có quân ẩn của đối thủ, nên có thể suy ra ô đó không trống ([map.md](map.md)).
- Trong biến thể **không sương**, đối thủ thấy quân biến mất ở ô nào nên biết điểm xuất phát của nó; mai phục phát huy tác dụng nhất khi có sương.
