# Luật chơi và biến thể

Tài liệu này mô tả luật **đã cài**. Phần chưa có nằm ở [roadmap](../roadmap/README.md).

## Luật

- Trắng đi trước. Mỗi lượt đi đúng một nước trong danh sách hợp lệ, trừ khi quân vừa đi có kỹ năng cho đi tiếp (xem "Lượt nhiều nước"), đang ăn liên tiếp (xem "Ăn liên tiếp") hoặc biến thể cho nhiều nước mỗi lượt (xem "Nhiều nước mỗi lượt", "Quái vật", "Lũy tiến").
- **Lượt nhiều nước** (roadmap 04): quân `steps > 1` (Marauder) đi được tới `steps` nước trong một lượt và dừng được sau nước nào cũng được; quân `moves_again` (Reaver, Whirlwind) ăn quân xong thì **phải** đi thêm đúng một nước, mỗi lượt một lần. Khi lượt chưa xong, `GameState.pending` ghi ô quân đó, số nước còn lại và có được dừng không (`may_stop`); `to_move` và `ply` chưa đổi, địa hình chưa đổi; nước hợp lệ chỉ gồm nước của quân đó, cộng hành động dừng `d5d5*stop` (cuối danh sách) khi được dừng. Lượt kết thúc khi dừng, hết số nước, quân hết nước đi, quân bị quân ẩn chặn, hoặc một bên mất hết quân royal. Chỉ dùng với `capture_royal`. Chi tiết các kỹ năng: [pieces.md](pieces.md), mục "Kỹ năng".
- **Kỹ năng khác** (biến đổi, bất tử, lây, bắt chước, dịch chuyển, đổi chỗ, hồi sinh, nổ, chết theo, ban nước, đóng băng, che chắn, ăn kiểu cờ đam, để lại ô…), **ô bom**, **ô đá bị phá** và **ô hiệu ứng** (rừng, tháp canh, thánh địa, bùn, dòng chảy, kho báu, cần gạt và cửa): [pieces.md](pieces.md), [map.md](map.md).
- **Cái chết của quân** được xử lý sau mỗi nước, theo thứ tự: quân bị ăn; quân ăn nó nếu nó `kills_captor` hoặc `explodes`; mọi quân trong vụ nổ của ô bom và vụ nổ `atomic` (trừ `bomb_proof`); rồi lần lượt từng quân chết: quân `explodes` nổ tiếp, quân `respawns` sống lại ở góc bàn (sau khi các vụ nổ đã xong). `MoveEvent.destroyed` ghi mọi quân chết ngoài quân bị ăn. Bên nào mất hết quân royal thì thua; hai bên cùng mất trong một nước thì người vừa đi thắng.
- **`capture_royal`**: thắng khi bắt hết quân royal của đối thủ. **Không có chiếu**: được đi vào ô bị khống chế và được để vua bị tấn công. Vì vậy nước pseudo-legal chính là nước hợp lệ. Hòa: `ply >= max_plies` → `move_limit`; bên tới lượt không còn nước nào → `no_moves` (thua `stalemate` nếu biến thể có `stalemate_loses`). Thứ tự kiểm sau mỗi nước: thắng (bắt vua, rồi tuyệt chủng, rồi đích nếu có), rồi `move_limit`, rồi hết nước. Lặp thế chỉ là hòa khi biến thể đặt `repetition`.
- **`checkmate`** (cờ vua chuẩn): không được để quân royal của mình bị tấn công sau nước đi. Bên tới lượt hết nước hợp lệ thì thua nếu đang bị chiếu (`checkmate`), hòa nếu không (`no_moves`; thua `stalemate` nếu biến thể có `stalemate_loses`). Hòa thêm bởi **luật 50 nước** (100 nửa nước liền không ăn quân và không đi quân có `promotes_to`, tức tốt → `fifty_moves`) và **lặp thế** đủ `repetition` lần (mặc định 3, tự động, không cần yêu cầu; xem "Lặp thế, chiếu mãi, đuổi mãi"). Thứ tự kiểm: tuyệt chủng, đích, chiếu hết hoặc hết nước, không đủ quân (roadmap 35), 50 nước, lặp thế, `move_limit`. Không dùng được cùng `fog = true` hay `[ambush]`: danh sách nước hợp lệ sẽ làm lộ quân đang chiếu.
- **Nhập thành**: quân có `castling = true` (vua) chưa đi, cùng hàng với một quân `castle_partner = true` (xe) chưa đi của mình, cách nhau ít nhất 3 cột và không có quân nào ở giữa. Nước đi là nước của vua sang ngang 2 ô (`e1g1`, `e1c1`); xe tự nhảy sang ô vua vừa đi qua. Ở `checkmate`, vua không được đang bị chiếu, không đi qua và không tới ô bị tấn công. Ở `capture_royal` không có hạn chế đó.
- **Nhập thành Chess960** (`fischer_castling = true`, roadmap 32): Vua và Xe chưa đi, cùng hàng, đứng ở **bất kỳ** cột nào. Về phía cột cuối, Vua tới cột áp chót và Xe đứng ngay bên trong (g và f trên bàn 8 cột); về phía cột a, Vua tới cột c và Xe tới cột d. Mọi ô hai quân đi qua hay dừng (trừ hai ô chúng đang đứng) phải trống và là ô thường, không có cổng. Nước đi viết là **Vua đi vào ô của Xe** (`e1h1`), vì Vua có thể không đổi ô hay chỉ đi một ô; danh sách nước ghi `O-O`, `O-O-O`. Ở `checkmate`, Vua không được bị chiếu ở bất kỳ ô nào từ chỗ đứng tới chỗ đến. Trong sương, ô trên đường chưa thấy thì nước nhập thành **không có** trong danh sách (danh sách không được nói gì về ô đó). Chỉ hai người, bàn ô vuông rộng từ 6 cột; dùng cho ván ghép có `shuffle` và ván nhập từ thế Chess960.
- **Bắt tốt qua đường**: quân có `en_passant = true` vừa tiến thẳng 2 hàng thì trong đúng một nước kế tiếp, quân `en_passant` của đối thủ được ăn nó bằng rule `mode = "capture"` đi vào ô nó vừa bỏ qua.
- **Mai phục** (biến thể có bảng `[ambush]`): xem [ambush.md](ambush.md).
- **Đích** (bảng `[goal]`, roadmap 10): một bên còn thắng (lý do `goal`) khi, **cuối một lượt**, một trong các quân được liệt kê của nó đứng trong vùng đích của nó (vùng viết theo phía Trắng, Đen dùng ảnh lật, như mọi vùng). Vua đồi: `goal.zone` là 4 ô giữa bàn, quân là quân royal (để trống `pieces`); vượt sương: hàng cuối bên kia, chỉ Vua. Xét bên vừa đi trước rồi tới bên kia (quân bị dòng chảy hay địa hình đẩy vào vùng của đối thủ cũng tính). Ở `capture_royal` thứ tự kiểm là: bắt vua, đích, `move_limit`, hết nước; ở `checkmate` đích được xét **trước** chiếu hết (vua lên đồi là thắng dù đối thủ đang bị chiếu hết hay không). Trong sương: hai bên đều biết vùng đích (bản đồ công khai), nhưng không ai được báo quân đối thủ đang ở gần đích.
- **Atomic** (`atomic = n`, roadmap 10): mỗi nước ăn quân gây nổ ở **ô quân bị ăn**: mọi quân cách ô đó tối đa n bước vua đều chết, của cả hai bên, kể cả quân vừa ăn và quân royal, trừ quân `bomb_proof` (như vụ nổ của ô bom; cách Claude hiểu: tốt cũng chết, khác cờ nguyên tử của lichess, nơi tốt không bị nổ). Nổ dây chuyền và hồi sinh như mọi cái chết. Bên mất hết quân royal thì thua; cả hai cùng mất thì người vừa đi thắng. Không dùng với `checkmate` (nổ có thể làm mất vua mà luật chiếu không lường trước); `n` tối đa 16.
- **Bắt buộc ăn** (`forced_capture = true`, roadmap 12): khi bên tới lượt có nước ăn quân trong danh sách hợp lệ thì danh sách **chỉ còn các nước ăn**, chọn nước nào cũng được (trừ khi có `max_capture`, xem "Ăn nhiều nhất"). Mọi quân đều tính, kể cả Vua. Lúc đó hành động mai phục cũng không được dùng; hành động dừng `*stop` của lượt dở vẫn được. Ở `checkmate` nước ăn được chọn trong các nước gỡ chiếu. Host từ chối nước không ăn với lỗi `capturing is forced in this variant, and a capture is available`. Danh sách tính trên bàn bên đó tin, và chỉ tính quân địch nó **thấy**: quân trong ô sương mà nước dịch chuyển có thể đáp vào không bắt ai phải ăn, nên danh sách không lộ gì về sương.
- **Ăn liên tiếp** (`chain_captures = true`, roadmap 12): quân vừa ăn bằng rule `jump` mà từ ô hạ cánh còn nhảy ăn được thì **phải** nhảy ăn tiếp trong cùng lượt, bằng chính quân đó. Giữa chuỗi, `GameState.pending` có `chain = true` và `may_stop = false`: `to_move`, `ply` và địa hình chưa đổi, danh sách hợp lệ chỉ gồm các nước `jump` của quân đó, không có `*stop`. Mỗi bước nhảy là một nước riêng (`b2d4`, rồi `d4f6`), có nhiều đường thì người chơi chọn. Chuỗi hết khi quân không còn nhảy ăn được, khi quân phong cấp hay đổi loại (quân đam lên hàng cuối thành Đam vương thì hết lượt; ở `max_capture` quân chỉ phong cấp khi dừng ở hàng cuối, đi ngang qua hàng cuối giữa chuỗi thì không), khi một bên mất hết quân royal, hoặc khi bước nhảy bị quân ẩn chặn. Quân bị ăn biến mất ngay sau từng bước, trừ khi có `max_capture` (nhấc ra sau cả chuỗi). Cần ít nhất một quân có rule `jump`; không dùng với `checkmate`.
- **Hết nước là thua** (`stalemate_loses = true`, roadmap 20): bên tới lượt không còn nước hợp lệ mà không bị chiếu thì **thua** (lý do `stalemate`) thay vì hòa `no_moves`. Bật ở `xiangqi`, `xiangqi-fog`, `shogi-lite`, `shatranj` như luật gốc của các hệ cờ đó (trước roadmap 20 chúng hòa).
- **Tuyệt chủng** (`extinction = true`, roadmap 20, cờ Extinction): mỗi bên nhớ các **loại quân** có trong thế ban đầu của mình; sau một nước, bên nào không còn quân nào của một trong các loại đó thì thua (lý do `extinction`). Phong cấp quân cuối cùng của một loại (Tốt cuối) cũng là tuyệt chủng, như luật gốc (cách Claude hiểu: quân phong cấp lên không cứu loại cũ). Xét đối thủ của người vừa đi trước, rồi người vừa đi; ở `capture_royal` xét sau bắt vua, ở `checkmate` xét trước chiếu hết. Chỉ hai người; không dùng cùng quân `becomes` (quân tự đổi loại sau mỗi nước sẽ tự tuyệt chủng).
- **Nhiều nước mỗi lượt** (`moves_per_turn = n`, 2 hoặc 3, roadmap 20, cờ Marseille khi n = 2): mỗi lượt gồm n nước liền nhau, **bằng quân nào cũng được** (cùng một quân hay khác quân). Lượt đầu tiên của Trắng chỉ một nước (bù lợi thế đi trước). Giữa lượt, `GameState.pending` có `any_piece = true`, `may_stop = false`: `to_move`, `ply`, địa hình chưa đổi; nước hợp lệ là mọi nước của bên đó (kể cả mai phục), không có `*stop`. Bắt vua ở nước nào trong lượt cũng thắng ngay. Bắt tốt qua đường chỉ được ngay nước sau nước tiến 2 ô (nên đối thủ chỉ ăn được tốt đi 2 ô ở nước cuối của lượt trước). Quân bị quân ẩn chặn thì lượt vẫn tiếp tục (nước bị chặn tính là một nước). Chỉ `capture_royal` (chiếu không tính được qua nhiều nước), hai người; không dùng cùng quân `steps > 1`, `moves_again` hay `chain_captures`.
- **Bắn tại chỗ** (`rifle = true`, roadmap 20, cờ Rifle): mọi nước ăn quân thì quân ăn **đứng nguyên ô** (như `returns` cho mọi quân); nước không ăn đi như thường. Tốt ăn ở hàng cuối thì không phong cấp (nó không tới hàng cuối), nên danh sách không có lựa chọn phong cấp cho nước đó; trong sương "nước này ăn quân" chỉ tính quân bên đi thấy, như bắt buộc ăn. Chiếu tính như thường: quân chiếu là quân ăn được vua.
- **Đổi phe khi ăn** (`andernach = true`, roadmap 21, cờ Andernach): quân ăn được quân bằng nước của nó (hạ xuống, nhảy qua, bắt qua đường, bắn tại chỗ) **đổi sang phe của quân bị ăn**, trừ quân royal; nó vẫn đứng ở ô nó dừng. Ăn phụ (rút lui, kẹp, áp sát, phối hợp) không đổi phe; quân bị đẩy lùi (`pushes`) không chết nên cũng không đổi. Đổi phe xét sau biến đổi quân và ô hiệu ứng, trước cái chết. Dùng được với `checkmate`: nước ăn mà quân vừa đổi phe chiếu vua mình là không hợp lệ (`is_legal` mô phỏng cả việc đổi phe).
- **Tái sinh** (`circe = true`, roadmap 21, cờ Circe): quân **không royal** chết (bị ăn, ăn phụ, nổ…) thì sống lại ngay ở **ô xuất phát** của nó: trong thế ban đầu của biến thể, ô có quân cùng loại, cùng bên, gần ô nó chết nhất theo cột rồi theo hàng (Tốt về ô xuất phát trên cột của nó; Mã chết ở f6 về g8). Không tái sinh khi: không có ô như vậy, ô đó là ô quân vừa đi đứng, đầu cổng, ô bom hay ô nó không đứng được, hoặc có quân phe nó, hoặc có quân địch mà bên nó **biết** (thấy, khi có sương); quân địch đứng đó mà bên nó không biết thì bị đè chết như khi hồi sinh (`respawns`), để chỗ tái sinh không lộ gì. Quân tái sinh coi như **chưa đi**, như Circe gốc: Xe tái sinh nhập thành lại được, Tốt tái sinh đi 2 ô được (sửa ở roadmap 22; trước đó tính là đã đi). Chỉ `capture_royal` (chiếu không tính được với quân sống lại), hai người.
- **Quái vật** (`moves_by_side = [w, b]`, roadmap 21, cờ Monster): Trắng đi `w` nước mỗi lượt, Đen `b` nước, mỗi số từ 1 tới 3, **ngay từ lượt đầu** (không bù như `moves_per_turn`). Mọi thứ khác như "Nhiều nước mỗi lượt".
- **Lũy tiến** (`progressive = n`, n từ 2 tới 8, roadmap 21, cờ Progressive): lượt thứ k (tính từ 1, cả hai bên) có `min(k, n)` nước: Trắng 1, Đen 2, Trắng 3… Mọi thứ khác như "Nhiều nước mỗi lượt". `moves_per_turn`, `moves_by_side`, `progressive` loại trừ nhau ("pick one"). `Variant::moves_in_turn(color, ply)` cho số nước của một lượt.
- **Chiếu n lần** (`checks_to_win = n`, n từ 1 tới 9, roadmap 21, cờ ba lần chiếu khi n = 3): sau mỗi lượt, nếu quân royal của bên tới lượt bị tấn công thì bên vừa đi được tính thêm một lần chiếu (`GameState.checks`); đủ n lần thì thắng (lý do `checks`). Số lần chiếu là công khai (`PlayerView.checks`, có cả ở giao diện), nên luật này **không dùng cùng sương hay mai phục** (đếm sẽ lộ quân tấn công ngoài tầm nhìn), và chỉ hai người. Ở `capture_royal` xét sau bắt vua; ở `checkmate` xét đầu tiên (chiếu lần thứ n mà cũng là chiếu hết thì lý do là `checks`). Lặp thế tính cả số lần chiếu.
- **Thả quân** (bảng `[drops]`, roadmap 22: Crazyhouse, shogi): quân bị ăn (cả ăn phụ) đổi màu và vào **tay** bên ăn (`GameState.hands`); thay cho một nước đi, bên tới lượt thả một quân trong tay xuống một ô trống. Quân đã phong cấp mà bị ăn thì vào tay là loại trước khi phong. Không vào tay: quân royal, quân đổi phe hay bị đẩy lùi, quân tự hồi sinh, quân chết vì nổ.
  - Nước thả là hành động `drop`: `e4e4=knight*drop`, trong danh sách nước viết `N@e4`. Quân vừa thả coi như đã đi, trừ quân có luật nước đầu thả đúng ô xuất phát của nó: Tốt thả ở hàng 2 vẫn đi được 2 ô. Xe thả vào góc không nhập thành được.
  - Ô thả: trống, quân đó đứng được, không phải đầu cổng hay ô bom, và từ đó loại quân ấy còn nước đi trên bàn trống (nên Tốt không thả ở hàng cuối, Mã shogi không thả ở hai hàng cuối). Luật riêng theo loại quân: `one_per_file` (không hai quân cùng loại chưa phong trên một cột, "nhị bộ"), `no_mate` (không chiếu hết bằng quân vừa thả), `not_first_rank` (Tốt cờ vua không thả ở hàng 1).
  - Ở `checkmate`, thả quân che chiếu được, và "hết nước" tính cả nước thả. Nước thả đặt lại bộ đếm 50 nước như nước ăn. Lặp thế tính cả hai tay và quân nào đã phong cấp.
  - **Trong sương** chỉ thả được vào ô **đang thấy**. Ô thấy trống mà có quân bị che (mai phục, rừng, màn khói) thì nước thả không xảy ra: quân vẫn ở trong tay, quân bị che lộ ra, lượt đã mất. Tay của đối thủ không được báo khi biến thể có gì đó bị che ([fog.md](fog.md)).
  - Dùng được với `capture_royal`, sương, mai phục, bản đồ, nhiều nước mỗi lượt. Chỉ bàn vuông hai người; không cùng `circe`, `capture_all`, `benedict`.
- **Benedict** (`benedict = true`, roadmap 22): không ai ăn quân. Sau mỗi nước, mọi quân địch mà quân vừa đi **ăn được từ ô mới** đổi sang phe nó; quân đổi phe không kéo theo quân khác. Làm quân royal địch đổi phe là thắng (lý do vẫn là `royal_captured`; giao diện viết "đổi phe"). Nước ăn không có trong danh sách. Nước đụng quân bị che thì dừng như va chạm thường và không đổi phe ai. Chỉ `capture_royal`, hai người; không cùng các luật chỉ nói về ăn quân (`forced_capture`, `chain_captures`, `rifle`, `atomic`, `andernach`, `circe`, `[drops]`, `checks_to_win`).
- **Ăn hết quân** (`win = "capture_all"`, roadmap 22, cờ đam): biến thể không có quân royal; bên mất hết quân thua (lý do `all_captured`). Thường đi với `stalemate_loses` (hết nước cũng thua). Hai người, không sương, không mai phục.
- **Ăn hết để thắng** (`win = "lose_all"`, roadmap 29, biến thể `antichess`, cách chơi `giveaway`): ngược lại: bên **mất hết quân, hoặc tới lượt mà không còn nước nào, thắng** (lý do `gave_away`). Không có quân royal: `Variant::build` bỏ `royal` và `castling` của mọi quân (Vua là quân thường, không nhập thành, bị ăn như mọi quân), nên mọi quân đều tính khi đếm quân. Thường đi với `forced_capture` (có nước ăn thì phải ăn). Lặp thế, hết `max_plies` vẫn hòa. Bị từ chối cùng: sương, `[ambush]`, hơn hai người, `[drops]`, `circe`, `[perpetual]`, `[goal]`, `[points]`, `[[lineups]]`, `[[losses]]`, `extinction`, `checks_to_win`, `pass`, `bikjang`, `benedict` (mỗi luật đó hoặc che quân, hoặc trả quân về, hoặc thêm cách kết thúc ván khác).
- **Ăn nhiều nhất** (`max_capture = true`, roadmap 22, cờ đam quốc tế): trong các nước ăn chỉ được chọn nước mở đầu một chuỗi ăn được nhiều quân nhất, và giữa chuỗi cũng vậy. Quân đã bị nhảy qua **vẫn nằm trên bàn tới hết chuỗi** (`Pending.struck`, giao diện vẽ mờ): chắn đường và không được nhảy qua lần hai. Cần `forced_capture` và `chain_captures`; không sương, không mai phục (danh sách nước sẽ lộ quân ngoài tầm nhìn).
- **Đếm nước** (bảng `[counting]`, roadmap 22, makruk): khi không còn quân nào có `promotes_to` (bia), bên **yếu hơn** đếm nước của chính nó; quá giới hạn mà chưa bị chiếu hết thì hòa (lý do `counting`). Còn quân ngoài Vua: giới hạn là `board` (64), đếm từ 0. Chỉ còn Vua: giới hạn là số **nhỏ nhất** trong bảng theo quân bên kia đang có (makruk: hai Xe 8, một Xe 16, hai Khon 22, một Khon 44, hai Mã 32, một Mã 64, còn lại 64), và bắt đầu đếm từ **số quân đang có trên bàn**. Số đếm là công khai (`PlayerView.count`, hiện trên thanh của bên đang đếm) và nằm trong hash lặp thế. Chỉ `checkmate`, hai người.
- **Lặp thế, chiếu mãi, đuổi mãi** (roadmap 24, 26, `crates/core/src/repetition.rs`): thế xuất hiện đủ `repetition` lần (2 tới 9; mặc định 3 ở `checkmate`, tắt ở `capture_royal`; các loại shogi đặt 4) thì hòa, trừ khi biến thể có bảng `[perpetual]` và có bên **ép** ván lặp:
  - **Chiếu mãi**: từ lần đầu của thế ấy tới giờ, nước nào của một bên cũng chiếu thì bên đó **thua** (lý do `perpetual_check`). Có ở `xiangqi`, `janggi`, `shogi`, `shogi-lite`, `minishogi` và bốn biến thể nêu dưới đây.
  - **Đuổi mãi** (`chase = true`; `xiangqi`, `three-kingdoms` và bản sương của chúng): nước nào của một bên cũng tạo ra một mối đe dọa **mới** ăn cùng **một** quân địch thì bên đó thua (`perpetual_chase`), dù đuổi bằng một hay nhiều quân thay nhau. Luật theo chương 4 của luật Liên đoàn Cờ tướng châu Á (AXF); `crates/core/tests/asian_rules.rs` đi lại 97 hình của chương đó và so với phán quyết trong sách:
    - Đe dọa chỉ tính khi ăn thật sự có lợi: không ai ăn lại được, hoặc quân bị đuổi thuộc `prized` (Xe) mà quân đuổi thì không. Quân bị ghim (ăn lại là hở Tướng) thì không bảo vệ được ai.
    - Tướng và quân trong `free` (Tốt) đuổi thoải mái. Đuổi Tốt chưa qua sông không tính. Hai quân cùng loại nhìn nhau là mời đổi quân, trừ khi quân kia bị ghim.
    - Nước chiếu là chiếu, không phải đuổi: vừa chiếu vừa đuổi xen kẽ thì hòa. Đuổi hai quân thay nhau cũng hòa.
    - Quân đứng yên bị dọa sẵn, chỉ vì quân khác thôi che mà lại bị dọa, thì không phải bị đuổi.
  - Hai bên phạm lỗi như nhau thì hòa; một bên chiếu mãi, bên kia đuổi mãi thì bên chiếu thua.
  - **Hơn hai người** (`three-kingdoms`, roadmap 26): người phạm lỗi **bị loại**, những người còn lại chơi tiếp; mọi người cùng phạm thì hòa.
  - **Ván có gì bị che** (`xiangqi-fog`, `three-kingdoms-fog`, roadmap 26): không có hòa vì lặp thế, vì điều đó sẽ nói rằng ngoài tầm nhìn cũng không có gì đổi. Mỗi người chỉ bị xét theo **những gì chính người đó thấy**: khi cảnh mình thấy sau nước của mình trở lại lần thứ `times` (mặc định 3), mà mọi nước của mình ở giữa đều là chiếu, hay đều dọa đúng một quân, thì thua. Trước lúc ván hết, luật này không nói cho ai điều gì họ chưa biết ([fog.md](fog.md)).
  - Bot: `alphabeta` tìm kiếm thấy luật này như mọi kết thúc ván, và trong sương tự đếm số lần nó thấy lại một cảnh; `fsf` chỉ nhận thế trên bàn nên được chặn không cho đi lại nước sẽ thua vì lặp ([fsf.md](fsf.md)).
- **Lion và luật đổi Lion** (roadmap 24, `chu-shogi`): Lion đi một bước Vua rồi được đi thêm một bước nữa theo hướng bất kỳ (kể cả quay lại: ăn quân cạnh mà không rời chỗ), bước nào cũng ăn được; hoặc nhảy thẳng tới ô cách hai ô. Soaring Eagle và Horned Falcon làm thế trên đường chéo tới trước, hay thẳng tới trước. Bước thứ hai là một nước riêng trong cùng lượt (`Pending.again`), dừng được bằng `*stop`. Bảng `[trade]` cấm đổi Lion dễ dàng:
  - Lion ăn Lion địch **đứng cạnh** thì luôn được. Ăn Lion ở xa thì chỉ khi không quân nào ăn lại được, hoặc khi bước đầu vừa ăn một quân khác không nằm trong `small` (Tốt, Go-between).
  - Quân khác Lion vừa ăn Lion thì lượt sau đối thủ không được ăn Lion **ở ô khác** bằng quân khác Lion.
  - Trong sương (`chu-shogi-fog`, roadmap 26) cả hai điều xét trên bàn bên đi **thấy**: Lion ở xa có quân ẩn canh giữ thì vẫn ăn được (và mất Lion); đối thủ mất Lion ngoài tầm nhìn của mình thì không bị cấm gì. Nước không có trong danh sách vì luật này không bao giờ nói gì về quân ẩn.
- **Phong cấp theo biến thể** (bảng `[promotions]`, roadmap 24): thay cho `promotes_to`, `promotes_in` của file quân; chỉ quân được nêu mới phong, mỗi quân **một lần** (Vàng phong thành Xe thì Xe đó không phong tiếp thành Long vương), luôn tùy chọn (chỉ ở biến thể có thả quân mới bắt buộc, khi quân sẽ không còn nước đi). `on_entry = true` (chu shogi): chỉ được phong khi **đi vào** vùng, hoặc ăn quân từ trong hay vào vùng (trong sương: ăn một quân mình thấy). Voi Say phong thành Thái tử: quân royal thứ hai, phải bắt cả hai mới thắng.
- **Bỏ lượt, bikjang** (`pass`, `bikjang`, roadmap 24, janggi): được bỏ lượt khi không bị chiếu (hành động `*pass` trên ô quân royal, giao diện có nút "Bỏ lượt", danh sách nước viết `--`); hai bên bỏ lượt liền nhau thì hòa (`passes`; ở `janggi` thì tính điểm). `PlayerView.passed` báo cho cả hai biết đối thủ vừa bỏ lượt, chỉ ở ván không che gì. `bikjang`: khi tới lượt mà hai Tướng đứng cùng cột, giữa không có quân nào, thì bên đó phải đi nước làm chúng hết đối mặt, hoặc bỏ lượt để nhận hòa (`bikjang`); bên chủ động đưa Tướng ra đối mặt là bên mời hòa. `PlayerView.facing` báo thế này (luật chỉ có ở ván không che gì).
- **Tính điểm quân còn lại** (`[points] counts = "kept"`, roadmap 26, `janggi`): ván đáng lẽ hòa (bikjang, hai bên bỏ lượt, lặp thế mà không ai ép, hết `max_plies`) thì cộng điểm quân còn trên bàn của mỗi bên, bên nhiều điểm hơn thắng (lý do `points`). Janggi: Xe 13, Pháo 7, Mã 5, Tượng 3, Sĩ 3, Tốt 2, mỗi bên 72 điểm lúc đầu; bên đi sau (Đen) cộng 1,5 (`second_tenths = 15`), nên không bao giờ bằng điểm. Hai bên **đồng ý** hòa thì vẫn hòa. Chiếu mãi vẫn thua. Chỉ cho ván hai người. Ván có gì bị che (roadmap 33: janggi ghép sương mù, mai phục) vẫn tính điểm, nhưng điểm chỉ hiện khi ván hết: giữa ván `PlayerView.points` rỗng, vì điểm sẽ lộ quân ngoài tầm nhìn ([fog.md](fog.md#luật-thi-đấu-trong-sương)). Không cài luật "chênh 30 điểm thì xử thắng" và luật đuổi mãi của janggi: Claude không tìm được bản luật chính thức nào nói rõ hai điều này.
- **Xếp quân trước ván** (`[[lineups]]`, roadmap 26, `janggi`): trước nước đầu tiên mỗi bên chọn một cách xếp Mã và Tượng: trong (Mã Tượng Tượng Mã), ngoài (Tượng Mã Mã Tượng), trái (Tượng Mã Tượng Mã), phải (Mã Tượng Mã Tượng), đọc từ trái sang phải khi **người đó** nhìn bàn. Đen (đi sau) chọn trước, Trắng chọn khi đã thấy Đen xếp gì, rồi Trắng đi. Đó là hành động `*arrange` với `promotion` = id cách xếp (`e9e9*arrange=outer`): không phải nước đi (không vào danh sách nước, không tính ply, đồng hồ không chạy), nhưng có trong file lưu và PGN (`[Lineups "outer inner"]`, Đen trước). Đi lại không bao giờ xóa cách xếp. Ván dựng từ FEN, file lưu cũ và PGN không có `Lineups` thì dùng thế viết trong file biến thể (Mã Tượng Tượng Mã). Roadmap 33: cách xếp là **công khai**, cả khi có sương hay mai phục (người chơi janggi thật vẫn thấy đối thủ xếp gì trước khi đi): `PlayerView.lineups` là id các cách xếp đã chọn, Đen trước; bot trong sương đặt quân ma theo đó.
- **Hiệp đồng binh chủng** (roadmap 23: quân chở quân, bắn không rời chỗ, phòng không, anh hùng) và **mất một nhóm quân là thua** (`[[losses]]`): xem mục "Cờ Tư Lệnh".
- **Cờ úp** (`facedown`, roadmap 44): quân của mỗi bên xáo rồi đặt úp, đi như quân vốn đứng ở ô đó, đi xong nước đầu thì lật. Ghép được với mọi loại cờ. Xem [facedown.md](facedown.md).
- **Đua Vua** (`no_checks = true` và `[goal] reply = true`, roadmap 45, `racing-kings`): không nước nào được chiếu Vua đối thủ, cũng không được để Vua mình bị chiếu. Trắng tới đích trước thì Đen, bên đi sau, còn đúng một lượt: cũng tới đích thì hòa (`Draw { reason: "both_goals" }`), không thì Trắng thắng. Đen tới trước thì thắng ngay. Khớp số nước công bố của Racing Kings (d1..d3 = 21, 421, 11 264).
- **Một bên không có Vua** (`kingless = "White"`, roadmap 45, `horde`): bên đó không có quân royal và thua khi **mất hết quân** (`all_captured`); bên kia thua khi bị chiếu hết như thường. Bên không có Vua hết nước đi thì hòa. Ở `horde`, quân `horde_pawn` đi được hai ô từ hai hàng đầu dù đã đi hay chưa, và chỉ nước hai ô từ hàng 2 mới bị bắt qua đường (`en_passant_from`).
- **Con vịt** (`duck = true`, roadmap 45, `duck` và cách chơi `duck`): hai bên chung một con vịt. Đi quân xong, vẫn trong lượt đó, phải dời vịt sang một **ô trống khác** (hành động `*duck`, `e5e5*duck`; lượt dở có `Continuation.duck`). Vịt là loại ô `duck`: không quân nào đứng lên hay trượt qua, quân nhảy vẫn nhảy qua, không ai ăn được. Không có chiếu: thắng bằng bắt Vua, và ăn Vua thì ván dừng ngay, không phải đặt vịt. Lượt đầu tiên vịt chưa ở trên bàn.
- **Hết nước là thắng** (`stalemate_wins = true`, roadmap 45, cờ vịt): bên tới lượt không còn nước nào thì **thắng** (lý do `stalemate`).
- **Cờ nửa bàn** (`covered = "<quân bìa>"`, roadmap 46, `banqi`): 32 quân của cả hai phe xáo chung, úp hết. Mỗi lượt lật một quân (hành động `*flip`, `c3c3*flip`) hoặc đi một quân của mình một ô ngang, dọc. Quân lật đầu tiên luôn là của người lật nó. Quân chỉ ăn được các loại nêu trong `prey` của nó ([pieces.md](pieces.md)): ngang bậc hoặc thấp hơn; Tốt ăn được Tướng, Tướng không ăn được Tốt, Pháo nhảy qua đúng một quân để ăn mọi bậc. Quân úp không ai ăn được, và làm ngòi cho Pháo được. Thắng khi ăn hết quân đối thủ hay đối thủ hết nước (`stalemate_loses`; còn quân úp thì luôn còn nước lật). Ai biết gì: [facedown.md](facedown.md#cờ-nửa-bàn-banqi).
- **Hòa khi lâu không có gì xảy ra** (`quiet_limit`, roadmap 46): số ply liền không ăn quân, không đi Tốt, không lật quân. Bỏ trống là 100 (luật 50 nước). `banqi` đặt 80.
- **Bốn người hai bàn** (`tables = 2`, roadmap 46, `bughouse`): hai bàn cờ vua đặt cạnh nhau trên một bàn 18 cột, giữa là hai cột `void`. Trắng (dưới) đấu Lam (trên) ở bàn trái; Đỏ (dưới) đấu Đen (trên) ở bàn phải. Trắng và Đỏ một đội, Đen và Lam một đội. Lượt đi theo vòng Trắng, Đen, Đỏ, Lam: hai bàn thay nhau đi, không đi cùng lúc như bughouse ngoài đời.
  - Quân ăn được vào tay **đồng đội**, người đó thả ở bàn của mình thay cho một nước đi. Tốt phong cấp bị ăn thì về lại Tốt. Tốt không thả ở hàng 1 và hàng cuối.
  - Không có chiếu. Đội nào bắt được một Vua đối thủ trước là cả đội thắng, ván ở cả hai bàn dừng. Hết giờ hay đầu hàng thì cả đội thua. Lý do thắng như thường, `winner` là người bắt Vua hay người cùng bàn còn lại: hỏi `Variant::same_side` để biết ai thắng cùng.
  - Một người hết nước đi mà tay trống thì lượt bỏ qua họ tới khi đồng đội gửi quân sang.
  - Hai tay của cả bốn người là công khai (`PlayerView.hands`).
  - **Nhờ đồng đội** (roadmap 48): dưới bàn cờ có bảng để nói "cần quân này" hay "đừng để mất quân này". Chỉ đồng đội thấy. Bot nghe theo khi cái giá không quá đắt, và bot đồng đội cũng tự nói khi một quân chắc chắn làm nó thắng hay thua ([bots.md](bots.md#phối-hợp-ở-bughouse-roadmap-48)).
- **Bản đồ** (ô địa hình, cổng, vùng, địa hình đổi giữa ván): xem [map.md](map.md). Địa hình đổi **giữa hai lượt**; quân đứng trên ô vừa đóng lại bị đẩy sang ô trống gần nhất.
- **Đầu hàng** → bên kia thắng với lý do `resignation`.
- **Hòa thỏa thuận** (roadmap 16) → `Draw { reason: "agreement" }` (`GameState::agree_draw`). Core chỉ ghi kết quả; lời đề nghị, câu trả lời và luật "mỗi lượt một lần" do host giữ (mục "Đề nghị hòa, đi lại, xem lại ván"). Chỉ ván hai người; ván hơn hai người bị từ chối.
- **Hòa vì không còn đủ quân** (roadmap 35) → `Draw { reason: "material" }` ngay khi không bên nào còn chiếu hết được: chỉ còn hai Vua, thêm đúng một Mã hay một Tượng, hoặc chỉ còn Tượng đứng trên ô cùng một màu (`Variant::is_dead`). Có ở ván chiếu hết trên bàn vuông hai người mà không có gì khác kết thúc được ván hay thêm quân: không địa hình, cổng, thả quân, `circe`, `andernach`, `rifle`, `extinction`, `stalemate_loses`, đếm nước, tính điểm, đích, đếm chiếu, nhiều nước mỗi lượt. Quân ngoài cờ vua (kể cả quân yếu) thì không xét, vì không tính chắc được. Xét sau chiếu hết và trước luật 50 nước. Ván lưu và PGN cũ không có luật này.
- **Hết giờ** (roadmap 06) → bên kia thắng với lý do `timeout` (`GameState::time_out`). Riêng ở ván có luật hòa vì không đủ quân, bên kia chỉ còn một mình Vua thì **hòa** (`material`), vì nó không thắng được bằng cách nào (roadmap 35). Core không có đồng hồ: host đo giờ rồi gọi hàm này (mục "Đồng hồ").
- **Phong cấp**: quân có `promotes_to` tới hàng cuối (theo hướng tiến) thì *bắt buộc* chọn quân, và mỗi lựa chọn là một nước riêng (`e7e8=queen`). Nước tới hàng cuối mà không có `promotion` là không hợp lệ. Quân có `promotes_in` (shogi) thì phong cấp là tùy chọn trong vùng đó; xem [pieces.md](pieces.md).
- **Hai Tướng đối mặt** (cờ tướng): là một rule `royal_only` của quân `general`, không phải luật riêng của ván. Janggi khác: xem "Bỏ lượt, bikjang".
- Cờ `moved` của quân được bật khi quân đi lần đầu.
- Ván đã kết thúc thì không còn nước hợp lệ nào; đi tiếp hay đầu hàng đều bị từ chối.
- Nếu ngay thế ban đầu Trắng không có nước nào thì ván hòa `no_moves` luôn.

Hệ quả của việc không có chiếu: perft của `capture_royal` khác cờ thường từ độ sâu 4. Trên biến thể `open` từ thế ban đầu: d1 = 20, d2 = 400, d3 = 8902, **d4 = 197742**. Trên `standard` thì khớp cờ vua: d4 = 197281, d5 = 4865609.

Lặp thế so bằng hash kiểu Zobrist của: vị trí quân, bên tới lượt, quyền nhập thành còn lại, quyền đi nước đầu của tốt, ô bắt tốt qua đường khi thật sự có nước ăn, lưới ô địa hình khi biến thể có địa hình động, số lần chiếu khi biến thể đếm chúng (`checks_to_win`), hai tay và quân đã phong cấp khi có `[drops]`. Khóa hash sinh từ một hàm trộn cố định, nên kết quả giống nhau ở mọi lần chạy.

## Ký hiệu

- Ô: chữ cái cột `a`..`p` rồi số hàng `1`..`16`, ví dụ `e4`, `p16`. Cột `a`, hàng `1` là góc dưới trái nhìn từ phía Trắng.
- Nước đi: ô đi + ô đến, ví dụ `e2e4`, `a10a12`. Nước vào cổng viết ô cổng, không viết ô ra. Phong cấp thêm `=<id quân>`: `e7e8=queen`. Hành động thêm `*<tên>`, hai ô trùng nhau: `d1d1*ambush` (mai phục), `d5d5*stop` (dừng lượt nhiều nước), `e4e4=knight*drop` (thả Mã xuống e4). Riêng `*fire` (bắn không rời chỗ, roadmap 23) có ô đích: `i2i6*fire`. Khi nhiều quân chung một ô, `@<id quân>` nói quân nào đi: `c4c5@infantry`, `c4e6@air_force*fire`; không có thì cả nhóm đi; hai trong ba quân đi cùng nhau thì nối bằng `+`, quân chở viết trước: `c4g4@air_force+tank` (roadmap 25). Thứ tự: `từ đến @quân =phong *hành động`.
- **FEN**: `GameState::from_fen(variant, fen)` và `chess-cli perft --fen "<fen>"`. Chữ cái là symbol quân của biến thể; chỉ bắt buộc phần bàn cờ, các phần còn lại mặc định `w - - 0 1`. Quân được coi là chưa đi khi đứng đúng ô mà thế ban đầu của biến thể có cùng quân đó. Quyền nhập thành vắng mặt trong trường thứ ba (`K`/`k` = phía cột cuối, `Q`/`q` = phía cột a) thì xe phía đó bị coi là đã đi. Với `fischer_castling`, chỉ trường thứ ba quyết định quân nào còn nhập thành được: `KQkq` là Xe ngoài cùng về phía đó, chữ `A`–`P` là Xe ở cột đó (X-FEN và Shredder-FEN); quyền không có Vua, Xe tương ứng thì FEN bị từ chối. FEN không ghi bản đồ: lưới ô lấy theo lịch của biến thể tại ply của FEN, và quân đặt lên ô nó không đứng được thì FEN bị từ chối. Biến thể có `[drops]` viết tay ngay sau phần bàn cờ, `…/RNBQKBNR[QNp]` (HOA = tay Trắng), và `~` sau quân đã phong từ Tốt (`Q~`). Quân chung ô viết trong ngoặc, quân chở đứng trước: `2(NTI)8`. Cờ vịt viết con vịt bằng `*` ở ô của nó, `6*1` (roadmap 46; trước đó chép FEN là mất con vịt). Ván xáo quân úp (`facedown`, `covered`) không có FEN khi còn quân úp: chữ của quân bìa bị từ chối, vì không gì nói nó là quân nào. `banqi` đã lật hết thì đọc và viết được (roadmap 48).
- **FEN của hai bàn** (`tables = 2`, roadmap 48): mỗi trường có hai phần cách nhau bằng `|`, bàn trái trước: `<bàn>[<tay>]|<bàn>[<tay>] <bên đi> <nhập thành>|<nhập thành> <qua đường>|<qua đường> <số> <số>`. Chữ HOA là người ngồi dưới (Trắng, Đỏ), chữ thường là người ngồi trên (Lam, Đen); bên đi là `w`, `b`, `r` hay `u` (Lam). Ví dụ: `4k3/8/8/8/8/8/8/K3R3[N]|7k/8/8/8/8/8/8/7K[p] w -|- -|- 0 1`. Chép FEN, nhập FEN và câu đố đều dùng nó.

## Biến thể: `data/variants/<id>.toml`

```toml
id = "fog"
name = "Fog of War"
description = "…"
name_en = ""           # tùy chọn: rỗng = dùng name; bắt buộc khi name có chữ tiếng Việt
description_en = "…"   # mô tả trên giao diện tiếng Anh; bắt buộc với biến thể có sẵn (test the_english_interface_has_every_name_it_needs)
width = 8              # 1..16
height = 8             # 1..16
pieces = ["pawn", "knight", "bishop", "rook", "queen", "king"]
fog = true
win = "capture_royal"  # hoặc "checkmate", "capture_all", "lose_all" (ba luật này không dùng cùng fog = true hay [ambush])
max_plies = 300        # hòa khi đạt; 0 = không giới hạn; mặc định 300
setup = ["rnbqkbnr", "pppppppp", "8", "8", "8", "8", "PPPPPPPP", "RNBQKBNR"]  # từ hàng TRÊN xuống, cú pháp hàng FEN dùng symbol

[ambush]               # tùy chọn: bật hành động mai phục (xem ambush.md)
max_hidden = 1

atomic = 0             # tùy chọn: bán kính nổ của mỗi lần ăn quân (cờ nguyên tử); 0 = không; tối đa 16; không dùng với checkmate
forced_capture = false # tùy chọn: có nước ăn thì phải ăn (cờ đam)
chain_captures = false # tùy chọn: quân vừa nhảy ăn (`jump`) còn ăn được thì phải ăn tiếp; cần quân `jump`, không dùng với checkmate
fischer_castling = false # tùy chọn: nhập thành Chess960 (hai người, bàn ô vuông)
stalemate_loses = false # tùy chọn: hết nước mà không bị chiếu là thua (cờ tướng, shogi, shatranj)
extinction = false     # tùy chọn: mất hết quân của một loại có từ đầu ván là thua; hai người
bare_king = false      # tùy chọn: chỉ còn Vua là thua, trừ khi ngay lượt sau gỡ hòa được (roadmap 43)
blocked_pair = []      # tùy chọn: hai loại Tốt đi ngược chiều; chặn đầu nhau thì đối thủ được nhấc cả hai (roadmap 43)
facedown = false       # tùy chọn: cờ úp, quân xáo và đặt úp lúc đầu (roadmap 44, facedown.md)
no_checks = false      # tùy chọn: không nước nào được chiếu (roadmap 45); cần checkmate, không cùng checks_to_win
kingless = "White"     # tùy chọn: bên này không có quân royal, thua khi mất hết quân (roadmap 45); hai người
stalemate_wins = false # tùy chọn: tới lượt mà hết nước thì thắng (roadmap 45); không cùng stalemate_loses
duck = false           # tùy chọn: cuối mỗi lượt dời con vịt (roadmap 45); cần capture_royal, hai người, ô `duck` trong tiles
covered = ""           # tùy chọn: id quân bìa; quân hai phe xáo chung và úp hết, lật là một nước (roadmap 46, banqi)
quiet_limit = 100      # tùy chọn: hòa sau bấy nhiêu ply không ăn, không đi Tốt, không lật quân (roadmap 46); mặc định 100
tables = 1             # tùy chọn: 2 = hai bàn cạnh nhau cho hai đội hai người, quân ăn được sang tay đồng đội (roadmap 46, bughouse)
moves_per_turn = 1     # tùy chọn: số nước mỗi lượt, 1..3 (0 = 1); trên 1 cần capture_royal, hai người
rifle = false          # tùy chọn: ăn quân mà không di chuyển
andernach = false      # tùy chọn: quân ăn quân thì đổi sang phe quân bị ăn (trừ royal)
circe = false          # tùy chọn: quân bị ăn sống lại ở ô xuất phát; cần capture_royal, hai người
moves_by_side = []     # tùy chọn: [w, b] số nước mỗi lượt của Trắng và Đen (1..3), từ lượt đầu
progressive = 0        # tùy chọn: lượt thứ k có min(k, n) nước; 0 = tắt, 2..8
checks_to_win = 0      # tùy chọn: chiếu đủ n lần thì thắng (1..9); không sương, không mai phục
repetition = 3         # tùy chọn: thế xuất hiện n lần thì hòa (2..9); mặc định 3 ở checkmate, không có ở capture_royal; hai người, không che gì
pass = false           # tùy chọn: được bỏ lượt khi không bị chiếu; hai người
bikjang = false        # tùy chọn: hai Tướng đối mặt thì tránh hoặc bỏ lượt để hòa; cần pass và checkmate
benedict = false       # tùy chọn: không ăn quân, quân bị tấn công đổi phe; cần capture_royal, hai người
max_capture = false    # tùy chọn: phải chọn chuỗi ăn nhiều quân nhất; cần forced_capture và chain_captures

[drops]                # tùy chọn: quân bị ăn vào tay và thả lại được; mỗi danh sách là id quân, đều tùy chọn
one_per_file = []      # không thả vào cột đã có quân cùng loại chưa phong (tốt shogi)
no_mate = []           # không chiếu hết bằng quân vừa thả (tốt shogi); cần checkmate
not_first_rank = []    # không thả ở hàng 1 của mình (tốt cờ vua)

[perpetual]            # tùy chọn (roadmap 24, 26): bên ép lặp thế bằng chiếu mãi thì thua; không che gì thì cần repetition
times = 3              # chỉ khi có sương hay mai phục: thấy lại một cảnh mấy lần (2..9, mặc định 3)
chase = false          # đuổi mãi một quân cũng thua
free = []              # quân được đuổi mãi (tốt); cần chase
prized = []            # quân có người bảo vệ vẫn không được đuổi bằng quân kém hơn (xe); cần chase

[trade]                # tùy chọn (roadmap 24): không đổi hai quân loại này cho nhau dễ dàng (Lion)
piece = "lion"
small = ["shogi_pawn"] # ăn thêm quân này trên đường thì không bù được

[promotions]           # tùy chọn (roadmap 24): thay cho promotes_to, promotes_in của file quân; mỗi quân phong một lần
zone = "promotion_zone"
on_entry = false       # chỉ phong khi đi vào vùng hay ăn quân từ, trong vùng
[promotions.pieces]
lance = "white_horse"

[counting]             # tùy chọn: luật đếm nước của makruk; cần checkmate
board = 64             # giới hạn khi hai bên còn quân, và khi không quân nào dưới đây còn lại
[counting.pieces]      # giới hạn khi bên đếm chỉ còn Vua: [bên kia có một quân, có từ hai quân]
rukh = [16, 8]

[symbols]              # tùy chọn: đổi chữ cái của quân trong biến thể này, khi hai quân trùng symbol
chancellor = "H"

enlisted = []          # tùy chọn (roadmap 37, 40): quân của cờ khác đánh cạnh quân Cờ Tư Lệnh, phải có trong pieces, kể cả quân mà một con trong đó biến thành hay để lại (đặt trước mọi bảng [..])

[[losses]]             # tùy chọn, lặp lại được: bên không còn quân nào trong nhóm này là thua (Cờ Tư Lệnh); cần capture_royal, hai người
pieces = ["navy", "navy_hero"]

[points]               # tùy chọn (roadmap 25, 26): ván đáng lẽ hòa thì ai nhiều điểm hơn thắng; cần max_plies
counts = "taken"       # "taken": điểm quân đã diệt (Tổng lực, cần luật hiệp đồng); "kept": điểm quân còn lại (janggi)
bonus = 100            # chỉ "taken": cộng cho bên thắng trên bàn (bắt quân royal cuối cùng, hay hết một nhóm của [[losses]])
second_tenths = 0      # chỉ "kept": Đen, bên đi sau, được cộng thêm mấy phần mười điểm
[points.pieces]        # điểm của từng quân; kể ĐỦ mọi quân của biến thể, không tính thì ghi 0
navy = 80

[[lineups]]            # tùy chọn (roadmap 26), từ hai mục trở lên: các cách xếp quân để mỗi bên chọn trước ván
id = "inner"
name = "Hai Tượng ở trong"
name_en = "Elephants inside"
squares = { b1 = "horse", c1 = "janggi_elephant" }   # ô của Trắng; mọi mục cùng ô, cùng số quân mỗi loại; của Đen là bàn xoay nửa vòng

[goal]                 # tùy chọn: thắng khi đưa quân vào vùng đích (vùng khai báo bằng [[zones]], map.md)
zone = "hill"
pieces = []            # id các quân tính; rỗng = các quân royal
reply = false          # bên đi sau còn một lượt để cũng tới đích mà hòa (roadmap 45); hai người
```

Bản đồ khai báo thêm `tiles`, `map`, `portals`, `[[zones]]`, `[[events]]`, và `[scatter]` (roadmap 33: rải địa hình theo seed của ván): cú pháp và luật ở [map.md](map.md).

Cú pháp một hàng setup: chữ cái là symbol của quân (HOA = Trắng, thường = Đen), **dãy chữ số liên tiếp là một số** ô trống (`"12"` là 12 ô trống, không phải 1 rồi 2). Cần quy ước này vì bàn rộng tới 16.

`id` của biến thể dùng `[a-z0-9_-]` (cho phép dấu `-`, ví dụ `fantasy-fog`). `max_plies` mặc định 300; `[ambush]`, `[symbols]`, `[goal]`, `atomic`, `forced_capture`, `chain_captures`, `stalemate_loses`, `extinction`, `moves_per_turn`, `rifle`, `andernach`, `circe`, `moves_by_side`, `progressive`, `checks_to_win`, `benedict`, `max_capture`, `[drops]`, `[counting]`, `[[losses]]`, `[scatter]` và các field bản đồ tùy chọn; các field khác bắt buộc. Field lạ bị từ chối.

### Validate

Biến thể bị từ chối khi:

- `width` hoặc `height` nằm ngoài 1..16.
- `win = "checkmate"` mà có quân `steps > 1`, `moves_again`, `copies`, `respawns`, `kills_captor` hoặc `explodes`, hay có ô bom.
- `becomes`, `promotes_on_capture`, `leaves` hoặc `grants` của một quân trỏ tới quân không nằm trong biến thể.
- `win` không phải `"capture_royal"`, `"checkmate"`, `"capture_all"` hay `"lose_all"`; `"checkmate"` đi cùng `fog = true` hoặc `[ambush]`; `"lose_all"` cùng một luật kể ở mục "Ăn hết để thắng".
- `[ambush]` có `max_hidden = 0` hoặc có field lạ.
- `pieces` rỗng, có quân không tồn tại, hoặc lặp lại một quân.
- Hai quân trong biến thể trùng `symbol` sau khi áp `[symbols]` (hàng setup đọc theo symbol nên symbol phải duy nhất).
- `[symbols]` nêu quân không có trong `pieces`, hoặc cho symbol không phải một chữ HOA (từ roadmap 24 có dấu cũng được, như `É`, vì chu shogi có hơn 26 loại quân; chữ thường tương ứng phải là một ký tự).
- Một quân tham chiếu vùng (`from_zone`, `to_zone`, `promotes_in`) mà biến thể không khai báo.
- Bản đồ sai: các ca ở [map.md](map.md), mục "Validate".
- `promotes_to` của một quân trỏ tới quân không nằm trong biến thể.
- Số hàng `setup` khác `height`.
- Một hàng không phủ đúng `width` ô (lỗi dạng `covers 9 files, expected 8`).
- Hàng có chữ cái không phải symbol của quân nào trong biến thể, có ký tự lạ, hoặc có số ô trống bằng 0.
- Một bên không có quân royal nào trong setup (trừ `capture_all`, nơi quân royal lại bị từ chối, và `lose_all`, nơi quân royal thành quân thường).
- Hai file biến thể trùng `id`, hoặc thư mục không có biến thể nào (kiểm ở `chess-data`).
- `[goal]`: `zone` không có trong `[[zones]]` ("does not define"), `pieces` có quân không nằm trong biến thể, hoặc setup đặt sẵn một quân tính vào trong đích của nó ("inside its goal": ván sẽ kết thúc trước nước đầu).
- `atomic` cùng `win = "checkmate"`, hoặc lớn hơn 16.
- `chain_captures = true` cùng `win = "checkmate"` ("only works with"), hoặc không có quân nào có rule `jump` ("needs a piece that captures by jumping").
- `moves_per_turn` lớn hơn 3; lớn hơn 1 mà `win = "checkmate"`, khác hai người, có `chain_captures` hay có quân `steps > 1` hoặc `moves_again`.
- `extinction` khác hai người, hoặc có quân `becomes`.
- Có quân `stealth` mà `fog = false` ("needs fog"); quân `withdraws`, `pinches` trên bàn không vuông (xem [pieces.md](pieces.md)).
- Roadmap 21: hai trong ba luật `moves_per_turn`, `moves_by_side`, `progressive` cùng lúc ("pick one"); `moves_by_side` không đúng hai số trong 1..3, `progressive` ngoài 2..8, hai luật đó cùng `checkmate`, khác hai người, `chain_captures` hay quân `steps > 1`, `moves_again`; `circe` cùng `checkmate` hay khác hai người; `checks_to_win` lớn hơn 9, khác hai người, cùng sương hay `[ambush]`. Quân `cloaks` mà `fog = false`; kỹ năng mới trên bàn không vuông, bàn Tam Quốc ([pieces.md](pieces.md)).
- Roadmap 22: `[drops]` trên bàn không vuông hay khác hai người, cùng `circe` ("pick one") hay `capture_all`; `no_mate` mà không `checkmate`; `benedict` cùng một trong các luật kể ở mục "Benedict", hay không phải `capture_royal`; `max_capture` thiếu `forced_capture`, `chain_captures`, hay cùng sương, mai phục; `capture_all` cùng sương, mai phục, khác hai người; `[counting]` không phải `checkmate`, hay có giới hạn 0; danh sách quân trong `[drops]`, `[counting]` nêu quân không có trong biến thể.
- Roadmap 23: `[[losses]]` không phải `capture_royal`, khác hai người, cùng `[drops]`, hoặc có bên khởi đầu đã không có quân nào của nhóm. Có quân dùng luật hiệp đồng (`carries`, `flak`, `airborne`, `hero`, hay rule có `remote`, `targets`, `blocked_by`) thì biến thể phải có bàn ô vuông, hai người, `capture_royal`, chỉ các rule `leap`, `slide`, và không có kỹ năng khác. Từ roadmap 30 đi được cùng: vùng, mọi ô (kể cả ô hiệu ứng, ô nằm trên ô khác), cổng, sự kiện địa hình, sương, `[ambush]`, `forced_capture`, `extinction`, `checks_to_win`, `stalemate_loses`. Vẫn bị từ chối kèm tên ("does not go with … yet (roadmap 23)"): `[drops]`, `[goal]`, `atomic`, `chain_captures`, `moves_per_turn`, `moves_by_side`, `progressive`, `rifle`, `andernach`, `circe`, `benedict`, và ô biến quân (`transforms_to`, kho báu). Quân không được chở chính loại của nó; quân anh hùng phải chở, lên được và đứng được mọi nơi quân gốc làm được.
- Roadmap 25, 26, 33: `[points]` `counts = "taken"` trong biến thể không có luật hiệp đồng, hay có `second_tenths`; `counts = "kept"` khi khác hai người, hay có `bonus` (từ roadmap 33 có gì bị che vẫn được); `[points]` thiếu `max_plies`, bỏ sót một quân của biến thể hay nêu quân không có trong biến thể.
- Roadmap 26, 33: `[[lineups]]` có dưới hai mục, trùng id, nêu ô hay quân không có, hay các mục không cùng ô, cùng quân; không phải hai người, bàn không vuông (từ roadmap 33 có gì bị che vẫn được), cùng luật hiệp đồng hay `circe`; quân có cách đi phụ thuộc chỗ xuất phát.
- Roadmap 32: `fischer_castling` khi khác hai người hay không phải bàn ô vuông.
- Roadmap 24, 26: `repetition` ngoài 2..9, hay cùng sương, mai phục (kết thúc ván sẽ lộ nước ngoài tầm nhìn); `[perpetual]` không có quân royal để chiếu (`capture_all`), có `free`, `prized` mà không `chase`, không che gì mà thiếu `repetition` hay có `times`; `[trade]` khác hai người; `[promotions]` cùng `[drops]`, hay nêu quân không có trong biến thể; `pass` khác hai người hay cùng `forced_capture`, `stalemate_loses`, nhiều nước mỗi lượt, luật hiệp đồng; `bikjang` thiếu `pass` hay `checkmate`, có gì bị che, hay có bên không đúng một quân royal.

- Roadmap 46: `covered` nêu quân không có trong `pieces`, quân bìa đi được (phải `immobile`) hay có mặt trong `setup`; không phải `capture_all`, hai người, bàn ô vuông; hay cùng bất cứ luật nào phải biết một quân úp là của ai (bản đồ, cổng, `facedown`, `duck`, `[goal]`, `[points]`, nổ, bắt buộc ăn, nhiều nước mỗi lượt, bỏ lượt…). `tables` lớn hơn 2; `tables = 2` khi không phải bốn người, `capture_royal` và có `[drops]`, thiếu hai cột `void` ở giữa, có sương, mai phục, bản đồ, nổ, `annex`, bắt buộc ăn, hay có quân làm được nhiều hơn trượt và nhảy tối đa hai cột (quân phải ở lại bàn của nó). `prey` nêu quân không có trong biến thể.

### Các biến thể có sẵn

Trong giao diện, biến thể được nhóm theo cỡ bàn. "Mở đầu" là số nước hợp lệ của Trắng ở thế ban đầu.

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `fog` | 8x8 | có | bắt vua | 20 | Quân chuẩn. |
| `fantasy-fog` | 8x8 | có | bắt vua | 22 | Setup `rmbdkbmr`: Dragon thay Hậu, Mage thay Mã. `pieces` gồm cả queen và knight để tốt phong cấp được. |
| `open` | 8x8 | không | bắt vua | 20 | Giống `fog` nhưng thấy toàn bàn. Dùng để debug và đo engine. |
| `standard` | 8x8 | không | chiếu hết | 20 | Cờ vua chuẩn, `max_plies = 0`. |
| `ambush-fog` | 8x8 | có | bắt vua | 33 | Mai phục (`max_hidden = 1`), Scout thay Mã cột g. 18 nước đi + 15 hành động mai phục. |
| `rocks-fog` | 8x8 | có | bắt vua | 20 | Quân của `fantasy-fog`, 4 ô đá giữa bàn, cổng a4–h5. |
| `quake-fog` | 8x8 | có | bắt vua | 20 | Địa hình động: 4 ô giữa bàn thành đá rồi lại thành ô thường, chu kỳ 24 ply. |
| `shatranj` | 8x8 | không | chiếu hết | 16 | Cờ cổ Ba Tư: Shah, Rukh, Alfil, Ferz, tốt Baidaq đi 1 ô và phong thành Ferz; không nhập thành. |
| `makruk` | 8x8 | không | chiếu hết | 23 | Cờ Thái: Khon, Met (= `ferz`, chữ M), tốt Bia ở hàng 3, phong cấp tùy chọn thành Met từ hàng 6. Có luật đếm nước (`[counting]`, roadmap 22). |
| `capablanca` | 10x8 | không | chiếu hết | 28 | Cờ Capablanca: thêm Archbishop và Chancellor, setup `rnabqkbcnr`. |
| `courier` | 12x8 | không | chiếu hết | 20 | Cờ Courier trung cổ: Courier (= `bishop`), Alfil (chữ E), Mann (= `commoner`), Ferz, Schleich (= `wazir`); tốt đi 1 ô. |
| `shogi-lite` | 9x9 | không | chiếu hết | 30 | Quân và bàn shogi, phong cấp tùy chọn ở 3 hàng cuối, **không thả quân** (bản có thả quân: `shogi`). |
| `xiangqi` | 9x10 | không | chiếu hết | 44 | Cờ tướng: cung, sông, cản chân Mã, Pháo, hai Tướng không đối mặt. |
| `xiangqi-fog` | 9x10 | có | bắt vua | 44 | Cờ tướng trong sương; Tướng đối mặt thì ăn luôn Tướng kia. Chiếu mãi, đuổi mãi theo những gì mình thấy thì thua (roadmap 26). |
| `river-10` | 10x10 | có | bắt vua | 28 | Sông hai hàng giữa bàn có hai cây cầu; thêm Scout, Dragon, Mage. |
| `chaos-10` | 10x10 | không | bắt vua | 104 | 12 quân có kỹ năng (Shifter, Squire Errant, Undying, Plaguebearer, Reaver, Whirlwind, Raider, Marauder, Mimic, Doppel, Blinker) cùng Vua, Hậu, tốt Marcher; 4 ô bom c5, c6, h5, h6. 60 nước của Blinker, 5 của Doppel. |
| `chaos-fog` | 10x10 | có | bắt vua | 138 | Như `chaos-10`, có sương và mai phục 1 quân. Blinker dịch chuyển được tới cả 80 ô không có quân mình (ô trong sương coi như trống). 119 nước đi + 19 hành động. |
| `mythic-fog` | 10x10 | có | bắt vua | 84 | Bộ quân `rogue`: Warlord (royal) và Chimera, Griffon, Manticore, Archer, Trebuchet, Pilgrim, Sentinel, Skyrider, Squire, tốt Marcher. Mai phục 2 quân. Hai bên xếp lật nửa vòng để không Trebuchet nào đứng chung cột với Trebuchet đối phương. 60 nước đi + 24 hành động. |
| `dungeon-fog` | 10x10 | có | bắt vua | 118 | 18 loại quân hầm ngục (Wraith, Basilisk, Heir, Lure, Skirmisher, Raider, Drake, Prowler, Zealot, Ember, Firebird, Recruiter, Standard Bearer, Mirage, Arquebusier) cùng Vua, Hậu, tốt Marcher; mai phục 1 quân; 4 ô đá c5, c6, h5, h6. 24 nước tốt, 7 của Basilisk, 29 nước đổi chỗ của mỗi Lure, 29 hành động. |
| `wild-12` | 12x12 | có | bắt vua | 81 | Đá, hai cặp cổng, mai phục 2 quân, Pháo, Archbishop, Grasshopper. 54 nước đi + 27 hành động. |
| `bestiary-12` | 12x12 | không | bắt vua | 85 | 22 loại quân: cờ vua cùng Griffon, Manticore, Osprey, Mammoth, Lynx, Banshee, Raven, Caliph, Canvasser, Unicorno, Zurafa, Picket, Half-Duck, Colonel, Lion Hopper, Leon. |
| `dungeon-12` | 12x12 | không | bắt vua | 91 | 26 loại quân hầm ngục (mọi quân `rogue` mới của ngày 15/12/2026 trừ Skirmisher) cùng Vua, Hậu, tốt Marcher; 4 ô đá và 4 ô bom giữa bàn. Wraith ăn được ngay 18 quân địch cùng màu ô; Basilisk làm đông cứng 5 quân bên cạnh; hai tốt kề Standard Bearer đi như Hậu. |
| `mega-16` | 16x16 | có | bắt vua | 54 | 20 loại quân, đủ 4 loại ô, hai cặp cổng, cầu ngập theo chu kỳ. |

Biến thể của roadmap 10 và 11 (16/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `atomic` | 8x8 | không | bắt vua | 20 | Cờ nguyên tử (`atomic = 1`): mỗi lần ăn nổ 8 ô quanh ô bị ăn, cả quân vừa ăn. |
| `hill` | 8x8 | không | chiếu hết hoặc đích | 20 | Vua đồi: đưa Vua vào 4 ô giữa bàn (d4, e4, d5, e5) là thắng. |
| `hill-fog` | 8x8 | có | bắt vua hoặc đích | 20 | Vua đồi trong sương. |
| `race-fog` | 8x8 | có | bắt vua hoặc đích | 12 | Vượt sương: đưa Vua sang hàng cuối bên kia; Người cầm đuốc (nhìn 2 ô) thay tốt. |
| `builders-fog` | 8x8 | có | bắt vua | 16 | Thợ xây, Tu sĩ rừng, Phù thủy đầm lầy để lại đá, rừng, bùn; Người đá phá đá; 2 Người đá thay 2 tốt giữa. |
| `flag-fog` | 8x9 | có | bắt cờ | 12 | Cướp cờ: quân royal là Lá cờ (không đi được) sau hàng Rào chắn (chỉ cờ ăn được); Ngọn hải đăng nhìn 4 ô, Kiểm lâm, Người mang khiên. |
| `checkers-10` | 10x10 | không | bắt vua | 11 | Cờ đam có vua: quân đam ăn bằng cách nhảy qua, lên hàng cuối thành đam vua; mỗi bên có một Vua cần bảo vệ. Bắt buộc ăn (`forced_capture`), ăn liên tiếp (`chain_captures`). |
| `forest-fog` | 10x10 | có | bắt vua | 23 | Rừng che quân và tháp canh giữa bàn; Kiểm lâm, Tu sĩ rừng, Nhà tiên tri, Người cầm đuốc. |
| `sanctum-10` | 10x10 | không | chiếu hết | 78 | Thánh địa giữa bàn, kho báu a5, j6 (thành Rồng); Hiền giả, Kỵ binh nặng, Rồng. |
| `scattered` | 8x8 | không | chiếu hết | ≤ 20, tùy seed | Roadmap 33: quân chuẩn, mỗi ván rải lại đá, nước, bùn theo seed (`[scatter]`, 25%: 4 ô mỗi nửa bàn); từ roadmap 34 ở chỗ ngẫu nhiên trên cả bàn, không đối xứng. |
| `scattered-fog` | 8x8 | có | bắt vua | ≤ 20, tùy seed | Roadmap 33: như trên trong sương, thêm rừng và một tháp canh mỗi bên (30%: 5 ô mỗi bên). |
| `scattered-cross` | chữ thập 12x12 | có | bắt vua, người cuối cùng thắng | tùy seed | Roadmap 37: bốn người, quân như bàn `cross-12`; mỗi ván rải lại đá, nước, bùn, rừng và một tháp canh mỗi người, phần của ai cũng bằng nhau. |
| `scattered-hex` | lục giác 91 ô | không | bắt vua, người cuối cùng thắng | tùy seed | Roadmap 37: ba người, quân như bàn `hex-11-3`; mỗi ván rải lại đá, nước, bùn. |
| `scattered-quake` | 10x10 | có | bắt vua | tùy seed | Roadmap 37: rải đá, nước, bùn, rừng theo seed; bốn ô giữa trồi thành đá ở ply 16, 48…, sụt ở ply 32, 64…; một cặp cổng dời chỗ mỗi 12 ply qua ba chỗ. |
| `scattered-gates` | 8x8 | không | chiếu hết | tùy seed | Roadmap 40: quân chuẩn; cổng, chỗ cổng dời tới và ô biến đổi đều bốc theo seed ([map.md](map.md#rải-địa-hình-theo-seed-scatter)): hai cặp cổng dời mỗi 10 ply qua ba chỗ, hai ô bùn hay nước, bốn ô trồi thành đá ở ply 12, 36…, sụt ở ply 24, 48… |
| `scattered-gates-hex` | lục giác 91 ô | có | bắt vua, người cuối cùng thắng | tùy seed | Roadmap 40: ba người, quân như bàn `hex-11-3`; ba cặp cổng, mỗi người một tháp canh và hai ô nước dâng ở ply 15, 45…, rút ở ply 30, 60… |
| `marsh-fog` | 10x10 | có | bắt vua | 24 | Đầm lầy: dòng chảy hai hàng giữa, 4 ô sông, bùn; Kraken, Cướp biển bơi qua sông; Phù thủy đầm lầy. |
| `necropolis-fog` | 10x10 | có | bắt vua | 30 | Nghĩa địa: thánh địa, Pháp sư tử linh để lại Bộ xương, Ma cà rồng, Thủy xà hồi sinh, Cảm tử quân nổ, Tử sĩ chết kéo theo. |
| `beasts-10` | 10x10 | không | chiếu hết | 38 | Mãnh thú: Châu chấu (Hậu nhảy qua để ăn), Báo đen, Juggernaut phá đá; đá d5, g6. |
| `labyrinth-12` | 12x12 | không | bắt vua | 25 | Mê cung: tường có cửa, hai cần gạt d4, i9, kho báu a9, l4, hai cổng một chiều f3 → f10, g10 → g3. |
| `legends-12` | 12x12 | có | bắt vua | 84 | Huyền thoại: Hoàng đế (royal, nhìn 2 ô) và 20 quân mới; rừng và tháp canh. |

Biến thể của roadmap 19 (18/12/2026), ba người:

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `three-kingdoms` | 9x15, ba nửa bàn cờ tướng | không | bắt Chúa công | 39 | Cờ Tam Quốc: Thục, Ngụy, Ngô; mục "Cờ Tam Quốc" bên dưới. |
| `three-kingdoms-fog` | 9x15 | có | bắt Chúa công | 39 | Cờ Tam Quốc trong sương. |
| `red-cliffs` | 9x15 | không | bắt Chúa công | 39 | Trận Xích Bích (roadmap 39): Cờ Tam Quốc có con nước. Mỗi 30 lượt đi bờ sông của ba nước ngập rồi lại cạn, lần này nước chảy ra, lần sau chảy về ngã ba ([map.md](map.md#bàn-tam-quốc)). |

Biến thể của roadmap 20 (18/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `marseillais` | 8x8 | không | bắt vua | 20 | Cờ Marseille (`moves_per_turn = 2`): mỗi lượt hai nước, lượt đầu của Trắng một nước. |
| `extinction` | 8x8 | không | bắt vua hoặc tuyệt chủng | 20 | Cờ tuyệt chủng (`extinction`): mất hết Hậu, hai Xe, hai Tượng, hai Mã, mọi Tốt hay Vua là thua. |
| `rifle` | 8x8 | không | chiếu hết | 20 | Cờ súng trường (`rifle`): ăn quân mà không di chuyển. |
| `knightmate` | 8x8 | không | chiếu hết | 18 | Knightmate: quân royal là Vua-Mã (`royal_knight`, đi như Mã, nhập thành), hai Thường dân (`commoner`) thay hai Mã; tốt vẫn phong được Mã. |
| `arcana` | 8x8 | không | bắt vua | 32 | Bộ quân kiểu Ultima: hàng tốt là Kẹp (`pincer`), Rút lui, Bất động, Mê hoặc, Cai ngục, Chim săn. |
| `shadows-fog` | 8x8 | có | bắt vua | 22 | Sương với quân ẩn thân: Nightblade (S), Phantom (F), Umbra (U) thay Mã, Tượng, Hậu. |
| `conclave-10` | 10x10 | không | bắt vua | 32 | Enchanter và Siren thu phục quân, Templar hộ vệ, Jailer kẹp, Wasp liều thân (thay tốt c, h). |

Biến thể của roadmap 21 (18/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `ultima` | 8x8 | không | bắt vua | 32 | Bộ quân Ultima đủ: Kẹp (hàng tốt), Phối hợp, Nhảy dài, Tắc kè, Rút lui, Bất động, Vua. |
| `andernach` | 8x8 | không | chiếu hết | 20 | Cờ Andernach (`andernach`): quân ăn quân thì đổi phe. |
| `circe` | 8x8 | không | bắt vua | 20 | Cờ Circe (`circe`): quân bị ăn sống lại ở ô xuất phát. |
| `monster` | 8x8 | không | bắt vua | 10 | Cờ Quái vật (`moves_by_side = [2, 1]`): Trắng chỉ có Vua và Tốt c2–f2 nhưng đi hai nước mỗi lượt. |
| `progressive` | 8x8 | không | bắt vua | 20 | Cờ lũy tiến (`progressive = 5`): 1, 2, 3, 4 rồi 5 nước mỗi lượt. |
| `three-check` | 8x8 | không | chiếu hết hoặc 3 lần chiếu | 20 | Cờ ba lần chiếu (`checks_to_win = 3`). |
| `legion-10` | 10x10 | không | bắt vua | 14 | Quân đoàn: Lính giáo hàng trước, Xe công thành, Chiến mã, Nhảy dài, Áp sát, Người khổng lồ, Phối hợp, Tắc kè, Linh dương. |
| `smoke-fog` | 8x8 | có | bắt vua | 20 | Sương với màn khói: Kỵ sĩ khói (S) thay Mã, Mạng che (V) thay Tượng. |
| `siege-10` | 10x10 | không | bắt vua | 14 | Công thành: Đội hình (áp sát + kẹp) hàng trước, Xe phá thành, Chiến mã, Voi chiến, Bò rừng đẩy lùi; Người phóng lao, Kỵ binh xung kích áp sát. |

Biến thể của roadmap 22 (20/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `crazyhouse` | 8x8 | không | chiếu hết | 20 | Cờ vua có thả quân (`[drops]`). `max_plies = 600`: ăn và thả đều đặt lại bộ đếm 50 nước. |
| `crazyhouse-fog` | 8x8 | có | bắt vua | 20 | Crazyhouse trong sương: chỉ thả vào ô đang thấy, không biết tay đối thủ. |
| `shogi` | 9x9 | không | chiếu hết | 30 | Shogi đủ luật thả (nhị bộ, không chiếu hết bằng tốt thả). Quân royal hai bên là `king` (không phân biệt Vương, Ngọc). |
| `minishogi` | 5x5 | không | chiếu hết | 14 | Shogi nhỏ: Vua, Vàng, Bạc, Tượng, Xe, một Tốt; phong cấp ở hàng cuối. |
| `benedict` | 8x8 | không | làm vua đổi phe | 20 | Cờ Benedict (`benedict`): không ăn quân. |
| `checkers` | 8x8 | không | ăn hết hoặc hết nước | 7 | Cờ đam Anh: quân đam ăn về phía trước, Đam vương đi 1 ô, ăn cách nào cũng được. |
| `draughts-10` | 10x10 | không | ăn hết hoặc hết nước | 9 | Cờ đam quốc tế (`max_capture`): quân đam ăn cả lùi, Đam vương bay. |

Biến thể của roadmap 23 (21/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `commander-chess` | 11x12 | không | bắt Tư lệnh, hoặc diệt hết hải quân, không quân hay lục quân | 116 | Cờ Tư Lệnh Việt Nam (mục "Cờ Tư Lệnh"). `max_plies = 400`. |
| `commander-fog` | 11x12 | có | như trên | 116 | Cờ Tư Lệnh trong sương: phòng không chưa thấy vẫn bắn rơi máy bay. |

Biến thể của roadmap 24 (21/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `janggi` | 9x10 | không | chiếu hết | 32 | Cờ tướng Triều Tiên: Pháo nhảy qua quân để đi và để ăn, không nhảy qua Pháo, không ăn Pháo; quân đi theo đường chéo trong cung; bỏ lượt, bikjang; chọn cách xếp Mã, Tượng trước ván; ván đáng lẽ hòa thì tính điểm quân còn lại (roadmap 26). `max_plies = 400`. |
| `chu-shogi` | 12x12 | không | bắt mọi vua | 36 | Chu shogi, 46 quân mỗi bên: Lion, 21 loại quân lúc đầu, phong cấp khi vào bốn hàng cuối, luật đổi Lion; lặp thế 4 lần thì hòa. |
| `glacier-10` | 10x10 | không | bắt vua | 16 | Sông băng: ô băng mỏng nứt rồi tan khi quân rời đi ([map.md](map.md)); Khổng lồ băng, Thủy quái. |
| `ruins-fog` | 10x10 | có | bắt vua | 24 | Phế tích: bẫy sập, mầm cây mọc thành rừng, cổng dời chỗ mỗi 12 ply, đá; Zealot thoát được bẫy. |

Biến thể của roadmap 25 (21/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `commander-total` | 11x12 | không | chỉ khi bắt Tư lệnh; hết 90 lượt mỗi bên thì tính điểm | 116 | Cờ Tư Lệnh, cách chơi "Tổng lực" (`[points]`, `max_plies = 180`, không có `[[losses]]`). |
| `commander-total-fog` | 11x12 | có | như trên | 116 | Tổng lực trong sương: trong ván mỗi bên chỉ thấy phần điểm mình biết. |

Biến thể của roadmap 26 (22/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `chu-shogi-fog` | 12x12 | có | bắt mọi vua | 36 | Chu shogi trong sương, cùng 46 quân mỗi bên; luật đổi Lion và phong cấp xét theo những gì mình thấy; không có hòa vì lặp thế. |

Biến thể của roadmap 29 (22/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `antichess` | 8x8 | không | mất hết quân hoặc hết nước | 20 | Cờ ăn hết để thắng (losing chess, như antichess của lichess): bắt buộc ăn, Vua là quân thường không nhập thành, Tốt phong Hậu, Xe, Tượng, Mã. Perft 20 / 400 / 8 067 / 153 299. `max_plies = 300`. |

Nhập thành và bắt tốt qua đường là thuộc tính của vua, xe, tốt, nên có ở **mọi** biến thể dùng các quân đó. Nhập thành tính theo khoảng cách (vua sang ngang 2 ô về phía xe), nên chạy trên mọi cỡ bàn.

Biến thể của roadmap 41 (24/12/2026), trên [bàn tròn](#bàn-tròn) 16 múi, 4 vòng, giữa là lỗ:

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `circular` | 64 ô, vành khăn | không | chiếu hết | 12 | Cờ vòng (circular chess) với quân cờ vua hiện đại: hai cột quân đứng lưng vào nhau, bốn Tốt mỗi phía đi vòng về hai chiều, được chọn phong cấp sau sáu ô (vùng `far_line`: hai múi quân đối thủ đứng lúc đầu). Không nhập thành, không bắt qua đường. |
| `byzantine` | 64 ô, vành khăn | không | chiếu hết | 14 | Zatrikion, cờ của người Byzantine (từ khoảng thế kỷ 10), quân của shatranj; Tốt không phong cấp (bảng `[promotions]` rỗng); hết nước đi là thua. Từ roadmap 43 có đủ hai luật riêng của nó: [chỉ còn Vua là thua](#cờ-byzantine) và [nhấc hai Tốt chặn đầu nhau](#cờ-byzantine). |

Biến thể của roadmap 44 (25/12/2026), luật ở [facedown.md](facedown.md):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `xiangqi-facedown` | 9x10 | không, quân úp | chiếu hết | 44 | Cờ tướng úp (jieqi): mọi quân trừ Tướng xáo và úp; Sĩ, Tượng đã lật đi được khắp bàn. Hết nước là thua, chiếu mãi và đuổi mãi là thua như `xiangqi`. |
| `standard-facedown` | 8x8 | không, quân úp | chiếu hết | 20 | Cờ vua úp: mọi quân trừ Vua, kể cả Tốt, xáo và úp. |
| `racing-kings` | 8x8 | không | Vua tới hàng 8 | 21 | Đua Vua (roadmap 45): không Tốt, hai đội quân cùng đứng ở hai hàng đầu, không ai được chiếu. |
| `horde` | 8x8 | không | chiếu hết, hoặc ăn hết quân Trắng | 8 | Bầy Tốt (roadmap 45): Trắng 36 Tốt không Vua, Đen đội quân cờ vua. |
| `duck` | 8x8 | không | bắt vua | 20 | Cờ vịt (roadmap 45): đi xong thì dời con vịt sang ô trống khác. |
| `banqi` | 8x4 | không, quân úp | ăn hết quân, hoặc đối thủ hết nước | 32 | Cờ nửa bàn (roadmap 46): 32 quân cờ tướng xáo chung và úp, mỗi lượt lật hay đi một quân, ăn theo bậc. |
| `bughouse` | hai bàn 8x8 (18x8) | không | đội bắt được một Vua | 20 | Bughouse (roadmap 46): bốn người, hai đội; quân ăn được sang tay đồng đội. `max_plies = 800`. |

Khác với luật gốc của các hệ cờ nhập về: xem mục "Chưa cài" của [pieces.md](pieces.md).

## Chế độ chơi và bàn

Roadmap 14, 18, 20–22, 24, 29. Ngoài 89 biến thể viết tay, người chơi chọn một hay nhiều **loại cờ**, các **cách chơi** và **bàn** (cỡ, số người, hàng quân), host ghép ra một biến thể mới cho mỗi ván bằng hàm thuần `chess_core::compose::compose(mode, board, pieces, tiles, seed)`, rồi `Variant::build` kiểm như mọi biến thể. Cùng lựa chọn, bàn và seed thì cùng ván.

### Chế độ: `data/modes/<id>.toml`

Từ roadmap 18 mỗi file là **một lớp** của lựa chọn: `layer = "army"` là loại cờ (ít nhất một, từ roadmap 24 chọn nhiều được), `layer = "rule"` là một cách chơi (bao nhiêu cũng được, mỗi cái một lần). Chuỗi chế độ nối các phần bằng `+`, các loại cờ đứng đầu: `classic`, `custom+fog`, `classic+eastern+fog`, `classic+fog+terrain+ambush`. Host xếp các cách chơi theo `order` (`custom+terrain+fog` thành `custom+fog+terrain`); thiếu loại cờ thì dùng loại cờ đầu tiên (`fog` là `classic+fog`). `chaos` của roadmap 14 vẫn đọc được (ván lưu): nó là `custom+fog+terrain+forest+objects+ambush` nhưng giữ 20% địa hình như trước (các phần cộng lại là 35%) và id `chaos`, nên ván lưu cũ ghép lại đúng bản đồ cũ (`LEGACY_MODES` trong `crates/data/src/lib.rs`). Các chế độ cũ khác (`fog`, `terrain`, `objects`, `ambush`) thành `classic+<cách chơi>` và ra đúng bàn cũ.

```toml
id = "terrain"
layer = "rule"               # "army" (loại cờ) hoặc "rule" (cách chơi); mặc định "army"
name = "Địa hình"
name_en = "Terrain"
description = "…"            # hiện trên thẻ
description_en = "…"
order = 2                    # thứ tự trong lớp của nó
win = "checkmate"            # hoặc "capture_royal"
fog = false                  # mặc định false
ambush = 0                   # số quân ẩn tối đa mỗi bên; 0 = không có mai phục
custom_pieces = false        # thay Mã, Tượng, Xe, Hậu bằng quân tùy biến
terrain = ["rock", "water", "mud"]  # loại ô rải ở chỗ ngẫu nhiên trên bàn (mục "Bản đồ")
terrain_percent = 25         # số ô địa hình, theo phần trăm số ô trống giữa hai đội quân (1..=50)
objects = []                 # mỗi bên một ô của mỗi thứ: bomb, treasure, sanctuary, watchtower
portals = 0                  # số cặp cổng tính cho mỗi bên
river = false                # roadmap 33: một con sông chảy ngang bàn (mục "Bản đồ")
# Roadmap 20:
families = []                # loại cờ có custom_pieces: họ quân để bốc; rỗng = original, rogue, fairy, historic, makruk
shuffle = false              # xáo hàng sau (kiểu Fischer Random)
atomic = 0                   # bán kính nổ của mỗi lần ăn (cần capture_royal)
forced_capture = false       # có nước ăn thì phải ăn
extinction = false           # mất hết quân một loại là thua
moves_per_turn = 0           # số nước mỗi lượt; 0 và 1 = một (trên 1 cần capture_royal)
rifle = false                # ăn quân mà không di chuyển
stalemate_loses = false      # hết nước là thua
# Roadmap 21:
andernach = false            # quân ăn quân thì đổi phe
circe = false                # quân bị ăn sống lại ở ô xuất phát (cần capture_royal)
progressive = 0              # lượt thứ k có min(k, n) nước; 0 = tắt, 2..8 (cần capture_royal)
checks_to_win = 0            # chiếu đủ n lần thì thắng, 1..9
# Roadmap 22:
drops = false                # quân bị ăn vào tay và thả lại được; tốt không thả ở hàng 1
benedict = false             # không ăn quân, quân bị tấn công đổi phe (cần capture_royal)
# Roadmap 24:
portal_stops = 0             # số chỗ các cổng lần lượt đứng, gồm chỗ đầu (từ 2); 0 = không dời; cần portals
portal_every = 0             # cứ n ply thì cổng dời sang chỗ kế tiếp; đặt cùng portal_stops
# Roadmap 34:
ranks = 0                    # số hàng quân mỗi bên, hàng đầu là Tốt (3..=7); 0 = hai hàng như cờ vua
front = false                # hàng Tốt bốc thăm quân yếu thay cho Tốt
# Roadmap 44:
facedown = false             # cờ úp: quân của mỗi bên xáo và đặt úp (facedown.md)
# Roadmap 45:
duck = false                 # cuối mỗi lượt dời con vịt; cần win = "capture_royal"
```

| id | Lớp | Thắng | Thêm gì |
|---|---|---|---|
| `classic` | loại cờ | chiếu hết | không gì: quân cờ vua |
| `custom` | loại cờ | chiếu hết | quân tùy biến |
| `fog` | cách chơi | bắt vua | sương mù |
| `terrain` | cách chơi | chiếu hết | đá, nước, bùn (25%) |
| `forest` | cách chơi | bắt vua | rừng che quân (10%); kéo theo sương (rừng chỉ có nghĩa trong sương) |
| `objects` | cách chơi | bắt vua | bom, kho báu, thánh địa, tháp canh, 1 cặp cổng |
| `ambush` | cách chơi | bắt vua | mai phục, tối đa 2 quân ẩn |
| `arcane` | loại cờ | bắt vua | quân huyền thuật (roadmap 20): như `custom` nhưng bốc trong họ `arcane`; quân ẩn thân chỉ khi có sương |
| `shuffle` | cách chơi | chiếu hết | hàng sau xáo theo seed (roadmap 20) |
| `atomic` | cách chơi | bắt vua | mỗi lần ăn nổ 1 ô quanh ô bị ăn |
| `forced` | cách chơi | chiếu hết | bắt buộc ăn |
| `extinction` | cách chơi | bắt vua | tuyệt chủng; hai người |
| `double` | cách chơi | bắt vua | hai nước mỗi lượt; hai người |
| `rifle` | cách chơi | chiếu hết | ăn quân mà không di chuyển |
| `stalemate` | cách chơi | chiếu hết | hết nước là thua |
| `legion` | loại cờ | bắt vua | quân đoàn (roadmap 21): như `custom` nhưng bốc trong họ `legion`; quân tung khói chỉ khi có sương |
| `eastern` | loại cờ | chiếu hết | quân phương Đông (roadmap 24): như `custom` nhưng bốc trong họ `xiangqi`, `janggi`, `shogi` |
| `andernach` | cách chơi | chiếu hết | quân ăn quân thì đổi phe (roadmap 21) |
| `circe` | cách chơi | bắt vua | quân bị ăn sống lại ở ô xuất phát; hai người |
| `progressive` | cách chơi | bắt vua | lũy tiến tới 5 nước mỗi lượt; hai người |
| `checks` | cách chơi | chiếu hết | chiếu 3 lần thì thắng; không cùng sương, rừng, mai phục; hai người |
| `drops` | cách chơi | chiếu hết | thả quân (roadmap 22); không cùng tái sinh; hai người |
| `benedict` | cách chơi | bắt vua | không ăn quân (roadmap 22); không cùng các cách chơi về ăn quân, thả quân, đếm chiếu; hai người |
| `traps` | cách chơi | bắt vua | bẫy sập, băng mỏng, đất lún (25%, roadmap 24) |
| `wander` | cách chơi | chiếu hết | cổng ở chỗ ngẫu nhiên, và mọi cổng dời chỗ sau mỗi 10 ply, vòng qua 4 chỗ (roadmap 24) |
| `uneven` | cách chơi | chiếu hết | mỗi bên bốc một bộ quân riêng, tổng điểm gần bằng nhau; cần một loại cờ bốc quân ([prepare.md](prepare.md#hai-bên-khác-quân-uneven), roadmap 28) |
| `giveaway` | cách chơi | ăn hết để thắng | mất hết quân hay hết nước thì thắng, bắt buộc ăn (roadmap 29); hai người, bàn vuông; không cùng sương, rừng, mai phục, tái sinh, thả quân, đếm chiếu, tuyệt chủng, hết nước là thua, `benedict` |
| `river` | cách chơi | chiếu hết | sông chảy ngang bàn ở chỗ ngẫu nhiên giữa hai đội quân, chừa chỗ cạn (roadmap 33, 34); bàn vuông từ 9 hàng (roadmap 40: shogi có sông một hàng) và bàn Tam Quốc (roadmap 39) |
| `gates` | cách chơi | bắt vua | cửa đóng, cửa mở (15%) và mỗi bên một cần gạt (roadmap 33) |
| `ranks3` … `ranks7` | cách chơi | chiếu hết | 3 tới 7 hàng quân mỗi bên, hàng đầu vẫn là Tốt (roadmap 34, mục "Số hàng quân"); chỉ một trong năm; bàn nào đủ sâu (roadmap 36: cả chữ thập, lục giác, bàn của cờ khác) |
| `front` | cách chơi | chiếu hết | hàng Tốt bốc thăm quân yếu (roadmap 34, mục "Hàng Tốt ngẫu nhiên"); mọi bàn trừ `minishogi` và `commander` (roadmap 36) |
| `facedown` | cách chơi | chiếu hết | cờ úp (roadmap 44, [facedown.md](facedown.md)); đi với mọi loại cờ, mọi bàn, mọi cách chơi khác |
| `duck` | cách chơi | bắt vua | cờ vịt (roadmap 45): cuối mỗi lượt dời con vịt, hết nước là thắng; hai người; không cùng sương, rừng, mai phục |

Thứ tự trong giao diện: loại cờ `classic`, `custom`, `arcane`, `legion`, `eastern`; cách chơi `fog`, `terrain`, `forest`, `objects`, `ambush`, `shuffle`, `atomic`, `forced`, `extinction`, `double`, `rifle`, `stalemate`, `andernach`, `circe`, `progressive`, `checks`, `drops`, `benedict`, `traps`, `wander`, `uneven`, `giveaway`, `river`, `gates`, `ranks3` … `ranks7`, `front` (cuối danh sách để thứ tự của ván lưu cũ giữ nguyên).

**Ghép các phần** (`ModeDef::combine`): thắng bằng ăn hết để thắng nếu có một phần `lose_all` (`giveaway`; khi đó không phần nào có quân royal), không thì bắt vua nếu có một phần bắt vua, không thì chiếu hết; `fog`, `custom_pieces`, `shuffle`, `forced_capture`, `extinction`, `rifle`, `stalemate_loses` là "có một phần bật"; `ambush`, `atomic`, `moves_per_turn`, `progressive` lấy số lớn nhất; `andernach`, `circe`, `drops`, `benedict`, `front` là "có một phần bật"; `ranks` là của phần duy nhất nói số hàng; `checks_to_win` lấy số nhỏ nhất khác 0; `families` lấy của loại cờ (nhiều loại cờ: mỗi loại giữ túi của mình, `ModeDef.mix`, xem "Trộn loại cờ"); `terrain`, `objects` gộp lại (bỏ trùng); `terrain_percent` cộng lại, tối đa 50; `portals` cộng lại; `portal_stops` lấy số lớn nhất, `portal_every` lấy số nhỏ nhất khác 0 (nên cổng của `objects` cũng dời khi chọn thêm `wander`). Tên là tên các phần nối bằng " + ". Biến thể ghép có id là các phần nối bằng `_`, rồi `-<bàn>` (ví dụ `classic-square-8`, `custom_fog-square-10`, `classic_fog_terrain-square-12`) và tên `<tên chế độ> · <tên bàn>`. Một tổ hợp chơi được trên bàn khi **mọi phần** chơi được trên bàn đó.

**Phần không ghép được** (`ModeDef::clash`; roadmap 34 rà lại mọi cặp). Mỗi cặp có lý do bằng hai thứ tiếng, và là một trong hai loại:

| Loại | Cặp | Lý do |
|---|---|---|
| cứng | `double` – `progressive` | cả hai đều quy định số nước đi trong một lượt |
| cứng | hai trong `ranks3` … `ranks7` | cả hai đều quy định số hàng quân |
| cứng | `checks` – `fog`, `forest`, `ambush` | số lần chiếu là công khai, sẽ lộ quân bị che |
| cứng | `giveaway` – `fog`, `forest`, `ambush`, `circe`, `drops`, `checks`, `extinction`, `stalemate` | cần thấy mọi quân, quân bị ăn mất hẳn, không có cách kết thúc ván khác |
| cứng | `circe` – `drops` | cả hai đều quy định quân bị ăn đi về đâu |
| cứng | `benedict` – `atomic`, `forced`, `rifle`, `andernach`, `circe`, `drops`, `checks`, `giveaway` | không có nước ăn hay nước chiếu nào |
| cứng | `duck` – `fog`, `forest`, `ambush` | vịt chỉ tới ô trống, nên ô nào không tới được sẽ lộ quân bị che |
| cứng | `duck` – `stalemate` | cờ vịt đã quy định hết nước là thắng |
| mềm | `uneven` – `shuffle` | một bên cho mỗi người một bộ riêng, bên kia xáo hàng sau **giống nhau** cho mọi người |
| mềm | `atomic` – `andernach` | quân vừa ăn nổ tung, không còn để đổi phe |
| mềm | `benedict` – loại cờ `arcane`, `legion` | bộ quân sống nhờ những cách ăn riêng |

Cặp **cứng** thì `combine` từ chối. Cặp **mềm** ghép được về kỹ thuật và đã có trong ván lưu cũ, nên `combine` vẫn nhận; nhưng ván **mới** thì host từ chối kèm lý do (`Catalog::check_offered`, gọi ở `NewGame`, `OpenRoom`). `ModeInfo.clashes` có cả hai loại, và giao diện khóa ô kèm lý do.

**Phần có sẵn trong phần khác** (roadmap 34, `ModeDef::includes`, `ModeInfo.includes`): `forest` đã gồm `fog`, `giveaway` đã gồm `forced`. Chọn cả hai không sai nhưng không thêm gì, nên giao diện tự đánh dấu và khóa phần được gồm.

**Phần không có việc gì để làm**: `uneven` cần có gì được bốc thăm (một loại cờ bốc quân, hoặc `front`); không có thì bị từ chối kèm lý do. Trên bàn của cờ khác, cách chơi không đổi gì (`stalemate` trên bàn cờ tướng, nơi hết nước vốn đã là thua) thì bàn đó không có trong `ModeInfo.boards` (`ModeDef::adds_to`).

### Bàn: `data/boards/<id>.toml`

```toml
id = "square-10"
name = "10×10"
width = 10
height = 10
back = ["rook", "knight", "bishop", "bishop", "queen", "king", "bishop", "knight", "knight", "rook"]
```

`back` là hàng sau của Trắng, đúng `width` quân cổ điển (`king`, `queen`, `rook`, `bishop`, `knight`), đúng một `king`. Hàng 2 là tốt. Đen là ảnh gương theo hàng. Cạnh bàn từ 6 tới 16. Có 15 bàn: vuông 8, 10, 12, 14, 16 (hai người), 5 bàn của roadmap 15, 2 bàn của roadmap 24 (`cross-14-3`, `hex-13-5`) và 3 bàn của roadmap 36 (`cross-16`, `cross-16-3`, `hex-15`), đủ cho 2, 3, 4, 5, 6 người; roadmap 40 thêm 6 bàn hình bát giác, kim cương, vành khuyên, roadmap 41 thêm 4 bàn tròn (bảng dưới). Roadmap 28 thêm 9 bàn của cờ khác, có `base` thay cho `back` ([prepare.md](prepare.md#bàn-của-cờ-khác)):

```toml
id = "cross-12"
name = "Chữ thập 12 · 4 người"
name_en = "Cross 12 · 4 players"
width = 12
height = 12
shape = "cross"        # "rectangle" (mặc định), "cross", "hexagon"; roadmap 40: "octagon", "diamond", "ring"; roadmap 41: "round"
players = 4            # chữ nhật: 2; chữ thập: 3 hoặc 4; lục giác: 2, 3, 5 hoặc 6; ba hình của roadmap 40 và bàn tròn: 2 tới 4
corner = 3             # chữ thập, bát giác, vành khuyên: cạnh của góc bị cắt
moat = 0               # bàn tròn: khoảng trống giữa hai đội quân kề nhau sâu mấy vòng
hole = 0               # vành khuyên: lỗ ở giữa rộng mấy ô (từ 4 thì bốn góc của lỗ vẫn là ô của bàn)
back = ["rook", "knight", "queen", "king", "bishop", "rook"]  # chữ thập: width - 2·corner quân, từ cột `corner`

# lục giác, kim cương: không có `back`; đặt quân của Trắng theo ô. Bát giác, vành khuyên: viết cách nào cũng được
[army]
hex_king = ["g1"]
hex_pawn = ["b5", "c5", "d5"]
```

| id | Hình | Người | Quân |
|---|---|---|---|
| `hex-11` | lục giác 91 ô (bán kính 5) | 2 | bộ quân lục giác kiểu Gliński (9 tốt, 3 tượng) |
| `hex-11-3` | lục giác 91 ô | 3 | bộ nhỏ: vua, xe, mã, tượng, 5 tốt |
| `cross-12` | chữ thập 12x12, góc 3x3 | 4 | Xe, Mã, Hậu, Vua, Tượng, Xe và 6 tốt |
| `cross-14` | chữ thập 14x14, góc 3x3 | 4 | hàng sau cổ điển 8 quân và 8 tốt (như cờ 4 người quen thuộc) |
| `cross-14-3` | như `cross-14` | 3 | như `cross-14`, cạnh thứ tư để trống |
| `hex-13-6` | lục giác 127 ô (bán kính 6) | 6 | bộ nhỏ như `hex-11-3`, xếp khác |
| `hex-13-5` | như `hex-13-6` | 5 | như `hex-13-6`, góc thứ sáu để trống |
| `cross-16` | chữ thập 16x16, góc 4x4 | 4 | như `cross-14`; đủ sâu cho 3 hàng quân (roadmap 36) |
| `cross-16-3` | như `cross-16` | 3 | như `cross-16`, cạnh thứ tư để trống |
| `hex-15` | lục giác 169 ô (bán kính 7) | 2 | bộ quân của `hex-11`; đủ sâu cho 3 và 4 hàng quân (roadmap 36) |
| `octagon-10` | bát giác 88 ô, lưới 10x10, góc 2 | 2 | 8 quân, 8 tốt xếp theo viền: Xe và hai tốt trước nó cao hơn một hàng |
| `octagon-14` | bát giác 172 ô, lưới 14x14, góc 3 | 4 | hàng sau cổ điển và 8 tốt; thoáng hơn `cross-14` |
| `diamond-12` | kim cương 84 ô, lưới 12x12 | 2 | mỗi bên ở một mũi: 8 quân lấp đầy mũi, 8 tốt trên tám cột |
| `diamond-16` | kim cương 144 ô, lưới 16x16 | 4 | mỗi người một mũi: Vua, Hậu, hai Xe, Tượng, Mã và 6 tốt (8 tốt thì tốt hai người kề nhau ăn nhau ngay) |
| `ring-12` | vành khuyên 120 ô, lưới 12x12, góc 2, lỗ 12 ô | 2 | hàng sau cổ điển và 8 tốt |
| `ring-14` | vành khuyên 160 ô, lưới 14x14, góc 3, lỗ 12 ô | 4 | hàng sau cổ điển và 8 tốt |
| `round-18` | [bàn tròn](#bàn-tròn) 18 múi × 4 vòng, 68 ô | 2 | hàng sau cổ điển và 8 tốt |
| `round-22` | bàn tròn 22 múi × 5 vòng, 104 ô | 2 | 10 quân (thêm Archbishop, Chancellor) và 10 tốt |
| `round-18-3` | bàn tròn 18 múi × 6 vòng, 99 ô | 3 | Xe, Mã, Vua, Hậu, Tượng và 5 tốt |
| `round-20-4` | bàn tròn 20 múi × 6 vòng, 108 ô | 4 | Vua, Hậu, hai Xe, hai Tượng, hai Mã, 4 tốt, xếp ba hàng |

**Bát giác, kim cương, vành khuyên** (roadmap 40): lưới ô vuông có các ô `void` (`compose::is_cut`), nên mọi luật ô vuông giữ nguyên, kể cả chiếu hết khi có hai người; từ ba người trở lên là bắt vua. Kim cương có các hàng dài 2, 4, 6… ô rồi ngắn lại. Tốt phong cấp ở **mép bàn trước mặt nó**, nên trên bàn kim cương mỗi cột phong ở một hàng khác nhau; lỗ giữa vành khuyên thì **không** phải mép bàn: tốt đứng trước lỗ phải ăn chéo để đi vòng. Quân trượt dừng trước lỗ, quân nhảy qua được. Mọi loại cờ và cách chơi hợp số người đều có, trừ sông (cần bàn chữ nhật) và xáo hàng sau trên bàn xếp quân theo ô (`octagon-10`, `diamond-12`, `diamond-16`). Thêm hàng quân: 3 hàng trên `octagon-10`, `diamond-12`, `diamond-16`, `ring-12`; `octagon-14`, `ring-14` có góc 3 nên không đủ sâu.

Bàn chữ thập phải vuông, `corner` ≥ 1 và để lại ít nhất 4 cột giữa; bàn lục giác có lưới vuông cạnh lẻ (cạnh 11 = bán kính 5) và mỗi người chơi một góc của hình lục giác. **Lúc đầu không ai thấy hay ăn được quân của người khác** (test `on_every_board_of_more_players_nobody_starts_within_reach_of_another`): vì vậy `cross-12` cắt góc 3x3 (góc 2x2 thì tốt cạnh góc ăn nhau ngay nước đầu), bàn 6 người có bán kính 6 (ở bán kính 5, mọi cách xếp bộ quân nhỏ đều chạm nhau lúc đầu; đã thử hết bằng chương trình), và hai bộ quân nhỏ xếp sao cho Tượng, Mã không nhìn thẳng sang quân người khác.

### Cách ghép

- **Quân tùy biến**: mỗi loại quân cổ điển trừ Vua (tốt giữ nguyên) đổi sang một quân bốc theo seed trong các họ `original`, `rogue`, `fairy`, `historic`, `makruk` (loại cờ `arcane`: họ `arcane`; loại cờ `legion`: họ `legion`), có giá trị trong khoảng 3/5 tới 3/2 giá trị quân cũ; bỏ quân cần quân hay loại ô khác (biến đổi, để lại ô, ban nước…), quân bất động, quân royal; ván chiếu hết bỏ thêm quân chỉ chơi được với luật bắt vua (`PieceDef::capture_royal_only`: nhiều bước, đi thêm, bắt chước, hồi sinh, nổ, rút lui, kẹp, thu phục, liều thân, áp sát, phối hợp, đẩy lùi, tắc kè, nhảy dài…); ván không sương bỏ quân ẩn thân và quân tung khói; ván nhiều nước mỗi lượt (kể cả lũy tiến) bỏ quân `steps > 1`, `moves_again`. Hai bên cùng một bộ. Thêm họ quân mới vào túi của `custom` là đổi quân của ván lưu cũ: họ `arcane` và `legion` vì thế có loại cờ riêng. **Trên bàn lục giác** mỗi loại cờ bốc trong họ viết riêng cho ô lục giác, thay cho Hậu, Xe, Tượng, Mã lục giác, cùng khoảng giá trị: `custom` → `hex_fairy` (roadmap 33), `arcane` → `hex_arcane`, `legion` → `hex_legion`, `eastern` → `hex_eastern` (roadmap 35, [pieces.md](pieces.md#hex_arcane-12)). Ba họ sau không bao giờ vào túi quân của bàn khác. **Trên bàn Tam Quốc** (roadmap 35) loại cờ nào cũng bốc được, trong các quân tìm được đường qua sông: chỉ dùng `leap`, `slide`, `hop` và không có kỹ năng phải đi theo hướng hay đường thẳng (rút lui, kẹp, áp sát, phối hợp, đẩy lùi, dịch chuyển).
- **Trộn loại cờ** (roadmap 24, `deal_armies`): chọn từ hai loại cờ trở lên thì hàng sau được chia **từng ô**, theo thứ tự ngẫu nhiên của seed, mỗi ô cho một trong những loại cờ đang có ít ô nhất, nên loại nào cũng có mặt. `classic` giữ quân cờ vua ở ô của nó; loại khác bốc một quân trong túi của mình hợp với quân cổ điển ở ô đó (cùng điều kiện như trên), ưu tiên quân chưa bốc, nên hai ô Mã có thể ra hai quân khác nhau. Loại không có quân nào hợp thì nhường ô cho loại khác. Vua, tốt giữ nguyên; mọi bên cùng một bộ. Một loại cờ thì ghép như trước (ván lưu cũ không đổi). Từ roadmap 35 trộn được cả trên bàn lục giác và bàn Tam Quốc.
- **Xáo hàng sau** (`shuffle`, roadmap 20): sau khi bốc quân tùy biến, hàng sau của Trắng được xáo bằng một dòng ngẫu nhiên riêng (seed trộn với hằng `SHUFFLE_STREAM`), nên bản đồ và quân bốc giống hệt ván không xáo cùng seed. Quân không bao giờ đổi màu ô (mọi vector có tổng tọa độ chẵn, như Tượng) được đặt trước, xen kẽ hai màu ô trong mỗi loại; rồi Vua (quân `castling`) đứng giữa hai quân `castle_partner` nếu có; còn lại xếp ngẫu nhiên. Đen là ảnh gương như mọi bàn. Nhập thành theo luật Chess960 từ roadmap 32 (`fischer_castling`, mục "Luật"); ván lưu và PGN cũ giữ luật nhập thành cũ (`legacy_castling`: Vua đi 2 ô, cần cách Xe ít nhất 3 cột). Không dùng trên bàn lục giác.
- **Bản đồ** (roadmap 34, `crates/core/src/lay.rs`; user yêu cầu "không cần đối xứng cho hai bên, cũng đừng đặt giữa bàn, đặt random"): mỗi ô địa hình, mỗi vật thể, mỗi đầu cổng rơi vào một ô riêng, bốc ngẫu nhiên trên **cả bàn**, không có ảnh gương.
  - **Ô nào nhận được gì**: thứ chặn, giữ hay giết quân (đá, nước, bùn, bom, bẫy, cửa…) chỉ nằm trên ô trống và không kề quân royal. Thứ không cản quân đang đứng trên nó (rừng, tháp canh, thánh địa, băng mỏng, đất lún, cổng) nằm được cả dưới chân quân lúc bắt đầu, trừ quân royal. Hàng của Vua để trống, để nhập thành không bị vướng.
  - **Bao nhiêu**: mỗi bên một ô của mỗi vật thể, đặt ở nửa bàn của mình khi còn chỗ; số ô địa hình là `terrain_percent` phần trăm ô trống giữa hai đội quân, làm tròn lên cho hai nửa bằng nhau (bàn 10×10: 60 ô trống, 25% là 15, thành 8 ô mỗi bên); số cặp cổng bằng `portals × số người`, hai đầu ở đâu cũng được, cách nhau ít nhất 3 bước vua (thiếu chỗ thì 2). Một phần ba số ô trống luôn để trơn: hết chỗ thì bớt, nhưng thứ nào cũng có ít nhất một.
  - Loại ô vô dụng trong ván thì không đặt: tháp canh khi không có sương (`lay::has_a_use`).
  - Người chơi chỉnh được lượng của từng thứ (roadmap 36, [map.md](map.md#chỉnh-lượng-từng-thứ)).
  - **Sông** (`river`) đặt trước mọi thứ khác: hai hàng liền nhau ở bất kỳ đâu trong khoảng trống giữa hai đội quân ([map.md](map.md#sông-cửa-và-cần-gạt-của-ván-ghép)).
  - Cổng dời chỗ (`portal_stops`): mỗi chặng bốc lại từ đầu, tránh ô đã có loại ô.
  - Ô mà ô khác biến thành (băng nứt, nước, bùn) được thêm vào danh sách ô của biến thể.
  - Bản đồ có luồng ngẫu nhiên riêng (`MAP_STREAM`), nên cùng seed thì bộ quân giống hệt dù có bản đồ hay không.
  - Ván lưu trước `version` 7 và PGN không có header `Edition` giữ bản đồ đối xứng gương cũ (`Choices.legacy_maps`, hàm `mirrored_map`).
- **Lúc bắt đầu không ai được lợi ngay** (roadmap 34, `starts_fairly`): không bên nào ăn được quân qua cổng, bắt được Vua, hay ăn được gì bằng hàng đầu bốc thăm ở nước đầu tiên; mỗi bên có ít nhất `width × 3 / 4` nước. Không đạt thì bốc lại phần bị vướng (tối đa 16 lần): chỉ cổng vướng thì chỉ vẽ lại bản đồ, sau ba bản đồ thì cổng chỉ còn nằm trên ô trống; chỉ vài loại quân ở hàng đầu vướng thì bỏ các loại đó. Vì vậy ván vẫn là hàm của seed.
- **Số hàng quân** (`ranks3` … `ranks7`, roadmap 34; user yêu cầu "tùy chỉnh số hàng quân, hàng đầu vẫn là tốt"): hàng đầu là Tốt, hàng cuối là hàng sau của bàn, các hàng ở giữa lặp lại hàng sau với Hậu ở chỗ của Vua. Loại cờ bốc quân thì bốc riêng cho từng hàng thêm vào. Giữa hai đội quân luôn còn ít nhất hai hàng trống, nên bàn cao `h` nhận nhiều nhất `(h - 2) / 2` hàng: 3 trên bàn 8×8, 4 trên 10×10, 5 trên 12×12, 6 trên 14×14, 7 trên 16×16. Mức điểm của bộ quân tự xếp tính theo đội quân đã thêm hàng. Mỗi hàng thêm vào cho ván dài thêm 100 ply (`longer`). Từ roadmap 36 có trên mọi loại bàn đủ sâu:
  - **Bàn chữ thập**: đội quân phải ngắn hơn góc cắt ít nhất một ô (`ranks < corner`), nếu không hai đội quân kề nhau chạm nhau ở góc. Góc 4×4 của `cross-16`, `cross-16-3` nhận 3 hàng; góc 3×3 của các bàn cũ thì không.
  - **Bàn lục giác** (`deep_hexagon`): mỗi Tốt tiến lên một ô cho mỗi hàng thêm, quân lấp các ô nó rời. Từ chối khi Tốt ra ngoài bàn, đụng quân mình, hay hai đội quân có ô kề nhau (qua cạnh hoặc góc). `hex-11-3` nhận 3 hàng, `hex-15` nhận 3 và 4.
  - **Bàn của cờ khác** (`deep_base`): hàng đầu (Tốt, Binh) dời lên hàng cuối cùng của đội quân mới; quân đứng giữa (Pháo, Xe và Tượng của shogi) giữ ô; ô trống ở giữa nhận quân của hàng sau cùng cột, hoặc quân mạnh nhất của cờ đó (`strongest`) khi ở đó là quân royal hay trống. Số hàng tính cả khoảng trống có sẵn của cờ đó, nên cờ tướng (Binh ở hàng 4) chỉ nhận 4, bàn Tam Quốc chỉ nhận 5. Bàn `commander` từ chối vì quân không đứng thành hàng.
- **Hàng Tốt ngẫu nhiên** (`front`, roadmap 34; user yêu cầu "random cả hàng tốt đầu"): mỗi chỗ ở hàng đầu bốc một quân yếu có điểm từ 60 tới 260 (`FRONT_LEAST`, `FRONT_COST`; Tốt = 100), trong các họ của loại cờ tùy biến và Tốt; khoảng một loại cho mỗi hai chỗ (tối đa 6 loại), nên loại nào cũng có từ hai quân. Cả hai bên cùng một hàng, trừ khi có `uneven`. Quân ăn được ngay ở nước đầu thì bị bốc lại. Từ roadmap 36 (`FrontOf`): trên **bàn lục giác** bốc trong họ `hex`, `hex_light` và họ của loại cờ đang chơi; trên **bàn của cờ khác** Tốt, Binh của cờ đó luôn có trong túi, và quân lạ có phong cấp thì không (hàng cuối ở đó không phải chỗ chúng phong). Không có trên `minishogi` (quá chật) và `commander`.
- Danh sách quân của biến thể: các quân của hàng sau, tốt, quân tốt phong cấp lên, quân mà ô biến thành (kho báu). Mỗi quân một chữ cái riêng (đụng thì ghi vào bảng `symbols`).
- `max_plies` = 300, bàn lớn hơn 10x10 thì 600; ván nhiều người nhân thêm `players / 2`.
- **Bàn chữ thập, bàn lục giác** (roadmap 15): chỉ viết quân của Trắng, quân người khác là ảnh qua frame (mục "Nhiều người chơi"). Bản đồ từ roadmap 34 đặt như bàn vuông: mỗi người một ô của mỗi vật thể và phần địa hình bằng nhau ở phần bàn gần Vua mình nhất, không phải ảnh xoay của nhau; cổng ở đâu cũng được. (Trước đó mỗi ô kéo theo ảnh của nó qua frame của mọi người.) Góc chữ thập là ô `void`. Luật thắng là bắt vua (`capture_royal`), kể cả ở chế độ cổ điển; riêng bàn lục giác **hai người** từ roadmap 35 theo luật của chế độ, nên cổ điển, quân tùy biến, địa hình… là **chiếu hết**, và thêm được thả quân, tái sinh, ăn hết để thắng, chiếu n lần. Ván lưu và PGN cũ của bàn đó vẫn là bắt vua (`Choices.legacy_rules`).
- Chế độ không chơi được trên bàn thì `ModeInfo.boards` không có bàn đó (giao diện làm mờ thẻ bàn) và `compose` từ chối kèm lý do: tuyệt chủng, hai nước mỗi lượt, tái sinh, lũy tiến, đếm chiếu, thả quân, Benedict với hơn hai người; xáo hàng sau trên bàn lục giác và bàn Tam Quốc (từ roadmap 35 mọi loại cờ, `uneven` và nguyên tử đi được trên cả hai); sông ngoài bàn chữ nhật hai người từ 9 hàng (trừ bàn Tam Quốc, roadmap 39); thêm hàng quân (`ranksN`) trên bàn không đủ sâu; hàng Tốt ngẫu nhiên (`front`) trên `minishogi` và `commander`.
- **Hai bên cần có việc để làm ngay từ đầu** (roadmap 35): trên bàn lục giác (mọi loại cờ trừ `custom` một mình), bàn Tam Quốc, và các hình của roadmap 40, `starts_fairly` xét mọi ván, không chỉ ván có cổng hay hàng đầu bốc thăm.
- **Giao diện** (roadmap 18, 24) hỏi theo lớp: 1. loại cờ (ô đánh dấu, chọn nhiều được; Cờ Tam Quốc và Biến thể có sẵn thì chọn một mình); 2. cách chơi (bật tắt từng cái; chọn Rừng thì Sương mù tự bật và khóa; từ roadmap 34 các cách chơi về đội quân — số hàng quân, hàng Tốt ngẫu nhiên, xáo hàng sau, hai bên khác quân — nằm chung một nhóm, thẻ có ô địa hình thì kể tên và tác dụng từng loại ô, chọn rồi thì chỉnh được lượng từng thứ); 3. **người chơi** (số bên 2–6, số người ở máy này, còn lại là bot; ai cầm màu nào); 4. bàn (chỉ hiện bàn mọi phần chơi được, đúng số bên); 5. bot, mức (chung hay riêng từng ghế), đồng hồ. "Cờ Tam Quốc" không phải file chế độ: nó mở biến thể `three-kingdoms` hoặc, khi bật sương, `three-kingdoms-fog` (cách chơi khác không có, bàn cố định). "Biến thể có sẵn" mở danh sách 72 biến thể viết tay. Cách chơi không ghép được với cách chơi đã chọn thì bị khóa, kèm tên cách chơi gây ra và lý do; đã tự xếp bộ quân hay thế cờ thì các cách chơi bốc hay xáo quân cũng bị khóa, và ngược lại.

### Validate

`chess-data` nạp `modes/` và `boards/` (hai thư mục tùy chọn; có chế độ mà không có bàn thì lỗi), kiểm tên file khớp `id`, phải có ít nhất một loại cờ, rồi **ghép thử với seed 0 trên mọi bàn** ngay khi nạp: mỗi loại cờ một mình, mọi loại cờ trộn chung, mỗi loại cờ với từng cách chơi, và mỗi loại cờ với nhiều cách chơi nhất có thể cùng lúc (lấy lần lượt theo danh sách rồi theo chiều ngược lại, bỏ cách chơi không ghép được với cái đã lấy). Chuỗi chế độ sai bị từ chối: phần lạ (`unknown mode`), một phần hai lần (`twice`). Lỗi có lý do: loại ô không có, không còn chỗ đặt (`no room left`), `checkmate` đi cùng sương, mai phục hay bom (luật của core), rừng mà không có sương (`fog`), không có quân tùy biến nào hợp giá trị.

## Nhiều người chơi, bàn nhiều hình

Roadmap 15. **Ghế trống** (roadmap 24, `players::seats`): bàn có thể ít người hơn số chỗ (chữ thập 3 người, lục giác 5 người); chỗ trống không có quân, các người còn lại vẫn ngồi đúng hướng của mình. Biến thể có `players = N` (2..=6, mặc định 2) và `geometry = "square" | "hex" | "kingdoms"` (mặc định `square`; `kingdoms` là bàn Cờ Tam Quốc, roadmap 19). Người chơi theo thứ tự lượt: Trắng, Đen, Đỏ (`Red`), Lam (`Blue`), Lục (`Green`), Vàng (`Yellow`).

- **Hướng của từng người** (`Frame`, `crates/core/src/players.rs`): ô bàn = `m · ô riêng + t`, với `m` là ma trận nguyên 2x2. Quân viết vector theo hướng của Trắng; quân của người khác đi theo `m · vector`. Hai người trên bàn vuông: Đen là phép lật dọc như trước (mọi biến thể cũ không đổi). Bốn người trên bàn vuông: mỗi người xoay 90° so với người trước (Đen ngồi bên trái Trắng, Đỏ đối diện, Lam bên phải); chỉ bàn vuông. Bàn lục giác: xoay 60° · k quanh tâm (2 người: k = 3; 3 người: k = 2; 6 người: k = 1).
- **Bàn lục giác** lưu trong lưới vuông (2R+1)x(2R+1) bằng tọa độ trục (axial): `q` = cột − R, `r` = hàng − R (tính từ tâm); ô có `|q|`, `|r|`, `|q + r|` đều ≤ R là của bàn, các ô khác tự thành ô `void` (cột `a` có các ô `a6`..`a11`, góc `a1` và `k11` không thuộc bàn). Sáu hướng kề là (±1, 0), (0, ±1), (1, -1), (-1, 1); bộ quân `hex_*` (họ `hex`) viết vector theo các hướng này ([pieces.md](pieces.md)). Giao diện vẽ ô lục giác đầu bằng.
- **Ô `void`** (`data/tiles/void.toml`): không phải ô của bàn, không vào, không đi qua; quân đứng trước nó coi như ở mép bàn (trừ lỗ có ô của bàn ở phía bên kia, như giữa vành khuyên). Góc bị cắt của bàn chữ thập, bát giác, kim cương, vành khuyên, phần ngoài hình lục giác. Sự kiện địa hình không được đặt hay gỡ `void`.
- **Setup chung**: biến thể nhiều người hoặc lục giác chỉ viết quân của Trắng (chữ thường là lỗi); quân của từng người khác là ảnh qua frame của người đó (lỗi nếu ảnh rơi ra ngoài bàn hay đè lên quân khác). Vùng (`[[zones]]`) cũng mang theo frame: mỗi người có vùng riêng. Bản đồ (ô, cổng) viết cho cả bàn, không mang theo.
- **Phong cấp ở hàng cuối**: quân phong cấp khi ô ngay trước mặt nó (theo frame) nằm ngoài bàn hoặc là `void`. Tốt lục giác trên bàn 91 ô phong cấp ở mép đối diện.
- **Bắt tốt qua đường** dùng ô giữa của bước đôi, theo hướng của quân.
- **Luật thắng với hơn hai người**: chỉ `capture_royal`. Người mất hết quân royal thì **bị loại**: quân còn lại của người đó rời bàn (biến thể `annex = true`: về tay người vừa bắt, mục "Cờ Tam Quốc"). Lượt đi vòng theo thứ tự, bỏ qua người đã bị loại. Tới lượt mà không còn nước nào thì cũng bị loại. Còn một người thì người đó thắng (`royal_captured`). Hết `max_plies` thì hòa.
- **Đầu hàng, hết giờ** với hơn hai người: người đó bị loại, ván tiếp tục (`GameState::resign(variant, color)`, `time_out(variant, color)`).
- **Phân xử** (`WinReason::Adjudicated`): host kết thúc ván khi không còn người thật nào trong ván (chỉ còn bot): người còn trong ván có nhiều giá trị quân nhất thắng (`GameState::adjudicate`); bằng nhau thì người đi trước theo thứ tự lượt.
- **Khoảng cách trên bàn lục giác** (roadmap 35): "quanh nó", "cách n bước" (vụ nổ, bom, nguyên tử, tháp canh, tầm dò, hào quang, bùn) đếm theo ô lục giác: một ô có **sáu** ô kề, không phải tám (`Variant::apart`). Đường thẳng của rút lui, áp sát, đẩy lùi là sáu đường cạnh và sáu đường chéo của lục giác; kẹp theo ba trục cạnh. Trước đó đo trên lưới vuông lưu bàn, nên vụ nổ lệch về hai góc; ván lưu cũ giữ cách đo ấy (`Choices.legacy_rules`). Phối hợp (`coordinates`) cần hình chữ nhật nên bị từ chối.
- **Chiếu hết trên bàn lục giác** (roadmap 35): hai người thì được, như cờ Gliński. Không có luật hòa vì không đủ quân ở đây.
- **Bị từ chối kèm lý do**: chiếu hết với hơn hai người ("needs two players"); lặp thế, bỏ lượt, luật đổi Lion với hơn hai người; FEN và Fairy-Stockfish với bàn nhiều người hoặc lục giác.
- **Sương**: mỗi người chỉ thấy ô quân mình tới được; quân của mọi người khác là địch. `PlayerView.out` liệt kê người đã bị loại (công khai). Xem [fog.md](fog.md). Mai phục với hơn hai người (roadmap 24): mỗi người biết quân ẩn nào thì ghi riêng ([ambush.md](ambush.md)).

## Bàn tròn

Roadmap 41. `geometry = "round"` (`Geometry::Round`, `crates/core/src/players.rs`): bàn chia thành múi và vòng như mạng nhện. Trong lưới, **cột là múi** (`a`, `b`… sang phải khi nhìn từ mép vào; tối đa 22 múi, tới `v`; số múi chẵn), **hàng là vòng** (hàng 1 ở mép, hàng cuối sát tâm). Mỗi người giữ một phần bằng nhau, số múi liền nhau.

- **Các múi nối vòng**: múi cuối kề múi `a`. Xe đi ngang là đi vòng quanh bàn, không dừng lại trên ô xuất phát của nó và không đi hai vòng.
- **Tiến là đi vào tâm. Qua tâm**: từ vòng trong cùng đi tiếp thì sang vòng trong cùng của múi đối diện rồi đi ra mép (`round_step`). Đi thẳng thì ra đúng múi đối diện; đi chéo thì ra múi kế bên múi đối diện, và tiếp tục vòng về cùng phía. Vì vậy với hai người mỗi cột của bàn vuông thành một đường kính: 4 vòng qua tâm là 8 hàng như bàn thường.
- **Ở phần bàn của người khác, tiến là đi ra**: quân đã sang phần của đối thủ thì "phía trước" của nó là mép bên đó, nên Tốt đi hết đường kính và **phong cấp ở mép bên kia**. Tốt đi hai ô, bắt qua đường, nhập thành giữ như cờ vua.
- **Màu ô**: Tượng giữ màu ô trên `round-18` và `round-22` (nửa số múi là số lẻ), và cả `round-18-3`; trên `round-20-4` qua tâm thì đổi màu.
- **Khoảng cách** ("quanh nó", "cách n bước": nổ, tháp canh, hào quang, tầm dò) đo theo bước vua trên chính bàn này, kể cả vòng qua múi cuối và qua tâm (`Variant::apart`, `grid_apart`).
- **`moat`**: hai đội quân kề nhau ở mép sẽ chạm nhau, nên múi cuối của mỗi người bị cắt `moat` vòng từ mép vào (ô `void`). Đội quân sâu hơn `moat` hàng thì bị từ chối ("strike each other round the board"): `round-18` chỉ nhận 2 hàng, `round-22` và `round-18-3` nhận 3. `round-20-4` có đội quân sẵn 3 hàng, nên không có cách chơi thêm hàng quân.
- **Luật thắng**: hai người thì theo luật của chế độ, cổ điển là chiếu hết; ba, bốn người thì bắt vua, như mọi bàn nhiều người.
- **Mọi kiểu nước đi vòng được** (roadmap 43): `bent`, `path`, `edge`, `jump`, đi hai bước một lượt (`again`), dịch chuyển, cùng leap, slide, hop. Một nước được đi từng bước một trên chính bàn này (`Variant::stride`), nên đoạn sau của nước gấp khúc đi tiếp đúng hướng sau khi qua tâm. Chỉ còn nhập thành kiểu Chess960 (`fischer_castling`) bị từ chối.
- **Kỹ năng theo đường thẳng** (roadmap 43) đi theo đường quân vừa đi, không theo lưới:
  - **Rút lui**: quân địch ngay sau lưng, tính theo **đường ngắn hơn** quanh bàn. Đi từ `a3` sang `b3` là rời xa `r3`, dù trên lý thuyết Hậu cũng tới `b3` được bằng đường dài.
  - **Áp sát**: ô kế tiếp trên đường nó vừa tới, kể cả khi đường đó vừa qua tâm.
  - **Kẹp**: `c4`, `l4`, `l3` là một đường (qua tâm); `r3`, `a3`, `b3` cũng vậy (qua múi cuối).
  - **Phối hợp**: hai góc còn lại lấy theo múi và vòng của Vua và quân.
  - **Đẩy lùi**: quân bị đẩy đi tiếp cùng hướng, qua tâm thì ra phía bên kia. Không còn chỗ thì mất.
- **Ván cũ giữ luật cũ** (`Choices.legacy_round`): ván lưu trước `version` 12, hay PGN có `Edition` dưới 43, ghép lại với túi quân cũ (không có những quân trên) và hai biến thể bàn tròn theo luật cũ.
- **Vành khăn**: vòng trong cùng toàn ô `void` thì giữa bàn là lỗ, quân của `circular` và `byzantine` không qua được, kể cả Mã và Alfil.
- **Sương, mai phục, bản đồ, bot** chạy như trên bàn vuông: view tính theo nước đi trên chính bàn này nên không có đường riêng nào để rò rỉ (`the_fog_keeps_its_secrets_round_the_board`). Fairy-Stockfish chỉ chơi trên bàn ô vuông nên từ chối.
- **Giao diện** (`roundLayout`) vẽ mỗi ô là một mảnh vành khuyên, phần của người xem ở dưới, múi đầu ở bên trái; các vạch giữa bàn nối múi với múi đối diện.

### Cờ Byzantine

Roadmap 43, `crates/core/src/zatrikion.rs`. Hai luật tùy chọn, hiện chỉ `byzantine` dùng. Nguồn: [chessvariants.org](https://chessvariants.org/historic.dir/byzantine.html), [arXiv math/0701598](https://arxiv.org/pdf/math/0701598).

- **Chỉ còn Vua là thua** (`bare_king = true`): sau một lượt mà một bên chỉ còn Vua thì bên đó thua, `Win { reason: "bare_king" }`. Ngoại lệ: nếu **ngay lượt sau** bên đó cũng làm được cho bên kia chỉ còn Vua thì ván đi tiếp một lượt. Làm thật thì hòa (`Draw { reason: "bare_kings" }`), không làm thì thua. Hai bên cùng trơ Vua một lúc cũng hòa.
- **Hai Tốt chặn đầu nhau** (`blocked_pair = ["<tốt đi phải>", "<tốt đi trái>"]`): hai Tốt cùng bên đi ngược chiều trên một vòng, đứng ngay trước mặt nhau, thì không con nào đi được nữa. Tới lượt mình, **đối thủ** được nhấc cả hai khỏi bàn rồi vẫn đi nước của mình.
  - Là hành động `*lift` ở ô của Tốt loại đầu (`from == to`). Sau đó lượt còn dở (`Pending { any_piece, moves_left: 1, may_stop: false }`): `ply` và `to_move` không đổi, phải đi tiếp một nước. Nhiều cặp thì nhấc được từng cặp một.
  - Không bắt buộc. Không có nước thường nào nhưng còn cặp để nhấc thì chưa phải hết nước, vì nhấc xong có thể có nước.
  - Nhấc xong mà Vua mình bị chiếu thì cặp đó không được nhấc, trừ khi còn nước đỡ được sau đó.
  - Danh sách nước và PGN ghi `~j2k2` trước nước đi của lượt ấy. Chủ của hai Tốt thấy hai ô đó trong `lost`.
- Cả hai cần chiếu hết, hai người, không sương, không mai phục, và không đi cùng thả quân, tính điểm, bắt buộc ăn, nhiều nước một lượt, bỏ lượt, xếp quân trước ván: khác thì báo lỗi.
- Fairy-Stockfish không có hai luật này, nên `byzantine` do `alphabeta` chơi và phân tích.

## Đồng hồ

Roadmap 06. Đồng hồ là của host (`crates/host/src/clock.rs`), core không biết thời gian (quy tắc bất biến 2).

- Thời gian: `initial_ms` từ 10 giây tới 3 giờ, cộng thêm `increment_ms` tối đa 60 giây sau mỗi lượt. Giao diện đưa 7 mức cộng giây: 1+0, 3+0, 3+2, 5+0, 10+0, 15+10, 30+0, vài mức có trễ và byoyomi, và mức tự nhập; mặc định không tính giờ.
- **Lượt đầu của Trắng không tính giờ** và không được cộng thêm; đồng hồ Đen bắt đầu chạy khi Trắng đi nước đầu. Sau đó mỗi lượt trừ thời gian đã dùng rồi cộng `increment_ms`. Một **lượt** nhiều nước chỉ tính một lần, khi lượt xong.
- Đấu bot: thời gian bot nghĩ trừ vào đồng hồ của bot. Bot có thể hết giờ.
- Host xét hết giờ khi nhận `MakeMove`, `GetView` hay khi bot đi. Giao diện tự đếm lùi từ `ClockView` và gửi `GetView` khi một bên chạm 0; host mới là bên quyết định (giao diện không tự kết thúc ván). Nước đi tới sau khi giờ đã hết thì không được đi: ván kết thúc `timeout` và response vẫn là `View` (kèm `outcome`).
- Ván kết thúc (bất kỳ lý do nào) thì đồng hồ dừng.
- **Trễ** (`delay_ms`, roadmap 45, kiểu Mỹ): đầu mỗi lượt đồng hồ đứng yên bấy lâu rồi mới chạy; phần không dùng thì mất, không cộng dồn. Tối đa 60 giây.
- **Byoyomi** (`byoyomi_ms`, `periods`, roadmap 45, kiểu shogi và cờ vây): hết thời gian chính thì có `periods` kỳ (1 tới 10), mỗi kỳ từ 5 giây tới 10 phút. Đi xong trong một kỳ thì không mất gì; nghĩ quá một kỳ thì mất kỳ đó; hết kỳ cuối là hết giờ. Thời gian chính được bằng 0. `ClockView.periods` là số kỳ còn lại sau kỳ đang dùng.
- **Chấp giờ** (`odds = { color, initial_ms }`, roadmap 45): một bên bắt đầu với thời gian khác. Ở ván trên một máy viết trong đồng hồ; trong phòng thì theo người, vì hai bên đổi màu sau mỗi ván ([prepare.md](prepare.md#chấp-trong-phòng)).
- **Tạm dừng** (`Pause`, roadmap 45): chỉ ván ở máy này. Đồng hồ đứng, không ai đi được nước nào, bot cũng vậy; giao diện che bàn. `ClockView.paused` nói ván đang dừng.
- **Hơn hai người** (roadmap 24): mỗi người một đồng hồ, chạy theo lượt, bỏ qua người đã bị loại. Ai hết giờ thì **bị loại** (như đầu hàng), đồng hồ chạy tiếp cho người sau, tới khi còn một người.
- **Người đang mất mạng** (roadmap 35, phòng online): tới lượt một người đã mất kết nối thì đồng hồ của người đó **đứng lại**, tối đa 2 phút cho cả ván (`MAX_AWAY_MS`, mỗi người một phần riêng); hết phần đó thì đồng hồ chạy như thường. Quay lại thì chạy tiếp từ chỗ đứng. Phần chờ còn lại không hồi lại, và đi lại nước cũng không trả lại, nên không ai rút dây mạng để nghĩ thêm được quá 2 phút. `ClockView.waits_ms` nói còn chờ bao lâu; cả hai bên đều thấy.
- Online: đồng hồ chạy trên host của máy tạo phòng; khách mất kết nối thì đồng hồ của khách vẫn chạy.

## Đề nghị hòa, đi lại, xem lại ván

Roadmap 16, 17. Tất cả nằm ở host (`crates/host/src/game.rs`, `Match`); core chỉ có `agree_draw` và `revealed_view`.

- **Đề nghị hòa** (mọi số người từ roadmap 17): ván hòa thỏa thuận khi **mọi người còn trong ván** đồng ý. Mỗi người một lời đề nghị mỗi lượt của mình (đề nghị lại phải đi một nước trước); lời đề nghị của mình đang chờ thì không đề nghị thêm. Trong phòng online lời đề nghị đứng (`Snapshot.draw_offer { by, agreed }`); người kia đồng ý bằng `OfferDraw`, từ chối bằng `DeclineDraw`, và người **chưa đồng ý** đi xong một lượt là từ chối ngầm (người đã đồng ý đi nước thì lời đề nghị vẫn đứng, để ván ba người đợi được người thứ ba). Đấu bot: mọi bot trả lời ngay theo view của nó ([bots.md](bots.md), mục "Đề nghị hòa"); một bot từ chối là lời đề nghị mất. Hòa thì đồng hồ dừng. Ván lưu ghi `outcome` hòa thỏa thuận và nạp lại đúng như thế.
- **Đi lại** trong ván ở máy này: bỏ lượt cuối của người chơi cùng mọi nước bot đi sau nó, kể cả khi ván đã kết thúc bằng đầu hàng hay luật hòa (đầu hàng cũng được rút lại). Ván thua vì hết giờ thì không đi lại được. Host dựng lại ván từ đầu và chơi lại các nước còn giữ (như nạp ván lưu), nên bot nhớ ván đúng như nó đi bây giờ; đồng hồ giữ thời gian đang hiện và chạy tiếp cho bên tới lượt.
- **Xin đi lại** trong phòng online (roadmap 17; mọi số người từ roadmap 24): `Takeback` là lời xin (`Snapshot.takeback_offer { by, agreed }`), người khác `Takeback` là đồng ý (cần mọi người còn trong ván), `DeclineTakeback` là từ chối, có người đi một lượt là từ chối ngầm. Đồng ý thì ván bỏ lượt cuối của người xin (cùng mọi nước đi sau nó) như khi đấu bot, đồng hồ giữ thời gian đang có. Mỗi lượt của mình xin một lần; ván đã kết thúc thì không xin được.
- **Xem lại ván**: `GetPosition { turn }` trả thế cờ sau `turn` lượt đầu của danh sách nước người đó thấy. Khi ván còn chơi, đó đúng là view người đó đã nhận ở cuối lượt ấy (sương, quân ẩn như lúc đó, không có nước hợp lệ); khi ván đã kết thúc, đó là bàn thật không sương (như view cuối ván). Host chơi lại từ đầu, có điểm lưu mỗi 32 nước nên ván dài vẫn nhanh. Chi tiết về sương: [fog.md](fog.md), mục "Xem lại ván".
- **Gợi ý** (chỉ đấu bot, khi tới lượt người): một bot `alphabeta` 1 giây chọn nước từ view của người chơi ([bots.md](bots.md), mục "Gợi ý").

## Nhiều người ở một máy, phòng nhiều khách

Roadmap 24. Mỗi ghế của ván là một **người** hay một **bot**; mọi tổ hợp đều chơi được (toàn người cũng được), trừ ván không có người nào.

- **Ở một máy** (`NewGame.people`, `bots`): các người thay nhau ngồi trước màn hình. Ván **không che gì** (không sương, mai phục, rừng): sau mỗi lượt màn hình tự chuyển sang người tới lượt (cài đặt "Xoay bàn theo người tới lượt"). Ván **có gì bị che**: sau khi đi xong, màn hình vẫn là của người vừa đi; bấm "Chuyển máy" thì bàn bị che kín, người kế tiếp bấm nhận chỗ (`TakeSeat`) mới thấy bàn của mình. Host chỉ cho **người tới lượt** ngồi vào, nên không ai xem được bàn của người khác, kể cả khi sửa giao diện.
- Đi lại: người vừa đi được đi lại khi ván không che gì; ván có gì bị che thì không ai đi lại (lượt đó đã cho người đi thấy thêm thứ mới). Đề nghị hòa: người ở máy và bot đều phải đồng ý.
- **Phòng online** (`OpenRoom.guests`): tới năm khách; khách cầm các màu ngay sau chủ phòng, ghế còn lại là bot. Ván bắt đầu khi đủ khách hoặc khi chủ phòng bấm bắt đầu (ghế trống thành bot). Khách mất kết nối giữ ghế (đồng hồ vẫn chạy) tới khi quay lại hoặc chủ phòng cho ra (`RemoveGuest`). Đấu lại: mọi người đồng ý, mỗi người dịch một màu.
- Không còn người nào trong ván (đầu hàng, bị loại, rời phòng) thì ván được phân xử ngay.

## Phân tích sau ván, bàn phân tích

Roadmap 17 (`crates/host/src/analysis.rs`). Cả hai tìm kiếm trên **bàn thật**, nên chỉ mở khi không còn gì bị che: ván đã kết thúc, hoặc ván đấu bot ở máy này không có sương, không có mai phục (`Snapshot.analysis`). Ván mấy người cũng được (roadmap 32).

- **Chấm từng lượt** (`AnalyzeGame`): mỗi thế trong ván được tìm kiếm alpha-beta 40 000 nút (giới hạn nút, không giới hạn giờ: cùng ván thì cùng kết quả; host nhớ thế đã chấm). Điểm `before` là điểm của thế trước lượt theo người đi, `after` là điểm sau lượt theo cùng người đó. Người đi đúng nước máy chọn: **nước hay nhất** (`best`); không thì xét số điểm mất `before - after` (lời không tính): 0–50 **tốt**, 51–100 **thiếu chính xác**, 101–300 **sai lầm**, hơn 300 **sai lầm nghiêm trọng**. Lượt nhiều nước chấm cả lượt, nước tìm kiếm thích là bước đầu. Thế đã thắng hay thua là ±10 000. Giao diện hỏi từng đợt 4 lượt, hiện tiến độ, rồi tô màu từng nước trong danh sách (`?!`, `?`, `??`), đếm theo người chơi và hiện nước nên đi ở lượt đang xem.
- **Ai chấm** (roadmap 40): biến thể Fairy-Stockfish chơi được ([fsf.md](fsf.md#máy-phân-tích)) thì engine đó chấm, 80 000 nút mỗi thế, vì nó mạnh hơn tìm kiếm của mình; còn lại, hay khi không có engine, là `alphabeta`. Tổng kết ghi "Máy chấm: Fairy-Stockfish." (`Analysis.by`). Cả ván chỉ một máy chấm: engine hỏng giữa chừng thì chấm lại từ đầu bằng tìm kiếm của mình.
- **Bàn phân tích** (`AnalysisStart { turn }`…): bàn riêng của mỗi người, bắt đầu từ thế sau `turn` lượt, lộ hết, đi được cho cả hai bên (luật như ván thật), lùi lại, hỏi nước hay nhất (`AnalysisBest`, cùng máy chấm). Ván thật không đổi; trong lúc đang đấu bot, mở bàn phân tích không làm bot đi.
- **Ván hơn hai người** (roadmap 32): điểm của một người là phần hơn của người đó so với **trung bình các đối thủ còn trong ván**, cộng phần tìm kiếm thấy được (tìm kiếm paranoid: mọi người khác cùng chống lại người đi). `before`, `after` tính theo người đi của lượt đó, nên mức đánh giá không đổi nghĩa. Biểu đồ vẽ một đường cho mỗi người. Vì tìm kiếm coi mọi người khác là liên minh, điểm hơi bi quan so với ván thật.
- **Ván trong sương, có mai phục**: không phân tích được khi đang chơi (tìm kiếm trên bàn thật sẽ lộ quân); ván đã kết thúc thì được.

## Nhập PGN, FEN

Roadmap 17 (`crates/host/src/import.rs`, request `ImportGame`). Nội dung dán vào là:

- **FEN**: từ đầu tiên có dấu `/` (`rnbqkbnr/pppppppp/…`) và không bắt đầu bằng `[`. Đọc dòng đầu. Biến thể mặc định `standard`.
- **PGN**, header tùy chọn: `VariantId` (Fog Chess ghi khi chép PGN), `Mode`, `Board`, `Seed` (ván của chế độ ghép: dựng lại đúng biến thể, bàn và bản đồ), `Variant` (id hoặc tên biến thể), `FEN` (thế bắt đầu), `Prepare` (roadmap 28: bộ quân, quân cấm hay thế cờ đã chọn, JSON). Không có header nào nói biến thể thì là `standard`. Phần nước bỏ số thứ tự, kết quả (`1-0`…), chú thích `{…}`, `(…)`, `;`, `$n`. Mỗi nước so với danh sách nước hợp lệ ở thế đó theo cách danh sách nước viết; chấp nhận `0-0`, `e8Q`, thiếu hay thừa dấu `+ # ! ?`, thừa chữ phân biệt, nước thả viết `N@e4`, `@e4` hay `P@e4` (Tốt). Nước "?" (nước bị che của ván trong sương) không chơi lại được: báo lỗi nêu nước thứ mấy.
- **PGN của chương trình khác** (roadmap 29): tên biến thể so không phân biệt hoa thường với id, tên tiếng Việt, tên tiếng Anh, rồi với bảng tên của chương trình khác (`import::other_name`: `Chess960`, `Fischerandom` → `standard`; `King of the Hill` → `hill`; `Three-check`, `3check` → `three-check`; `Chinese Chess` → `xiangqi`; `Korean chess` → `janggi`; `Thai chess` → `makruk`; `Japanese chess` → `shogi`); header `Game` của chương trình cờ tướng (`[Game "Chinese Chess"]`) cũng được đọc. Chữ trong FEN mà biến thể không có được đổi theo chữ quen dùng (`plain_fen`: `n` là Mã, `b` là Tượng, `k` là Tướng, `p` là Tốt của cờ tướng và janggi), ô nhập thành kiểu Shredder-FEN (`HAha`, chữ là cột của Xe) đổi thành `KQkq` theo vị trí Vua. Nước viết theo ô (`g1f3`, `h2-e2`, `e7e8q`, như engine UCI và ICCS) được so **trước** cách so lỏng (nếu không, `g1f3` bị đọc thành nước Tốt `f3`); không chữ phong cấp thì là nước không phong. Cờ tướng viết kiểu **WXF** (`C2.5`, `H8+7`, `R9.8`; `B`/`E` là Tượng, `N`/`H` là Mã, `=` như `.`; hai quân cùng loại cùng cột viết `+R`/`R+` cho quân trước, `-R`/`R-` cho quân sau) được dịch trên bàn 9x10: cột tính từ tay phải mỗi bên, `+`/`-` là tiến/lùi, số sau là số hàng (Tướng, Xe, Pháo, Tốt đi thẳng) hay cột đích. **Chess960** (roadmap 32): header nói Chess960, hay FEN có quyền nhập thành mà Vua, Xe không ở ô quen thuộc, thì ván là `standard` với `fischer_castling`; `O-O` đi đúng luật Chess960. Từ **ba Tốt cùng cột** trở lên (cờ tướng, roadmap 32), WXF đánh số Tốt từ con gần nhà của người đi nhất: `35+1` là Tốt thứ 3 của cột 5 tiến 1; `+P`, `-P` là Tốt đi xa nhất và Tốt gần nhà nhất.

Ván nhập thành **ván đấu bot** với bot, mức đang chọn trong cài đặt; người cầm bên tới lượt hoặc bên đã chọn; bot đi ngay nếu tới lượt nó. Ván nhập có thể lưu, đi lại, phân tích như ván thường.

## Cờ Tam Quốc

Roadmap 19, biến thể `three-kingdoms` và `three-kingdoms-fog`. Cờ tướng ba người: **Thục** (Trắng trong code, đỏ trên giao diện, đi trước), **Ngụy** (Đen, xanh dương), **Ngô** (Đỏ, xanh lá), đi lần lượt ngược chiều kim đồng hồ.

- **Bàn** (`geometry = "kingdoms"`, `crates/core/src/players.rs`): ba nửa bàn cờ tướng 9 cột x 5 hàng, lưu chồng lên nhau trong lưới 9x15, mỗi nửa xuôi chiều của chủ nó: hàng 1–5 là của Thục, 6–10 của Ngụy, 11–15 của Ngô, hàng đầu mỗi nửa là hàng sau (cung, quân lớn), hàng cuối mỗi nửa (5, 10, 15) là **bờ sông**. Giao diện vẽ ba nửa bàn quanh một tam giác ở giữa (`kingdomsLayout`): các bờ sông nối với nhau.
- **Qua sông**: bước tới trước từ bờ sông sang bờ sông của nước láng giềng, ở cột đối xứng (`a` ↔ `i`), rồi đi tiếp theo chiều ngược lại. Đi từ cột bên trái tâm sang nước bên trái (`(h + 2) % 3`), từ cột bên phải sang nước bên phải (`(h + 1) % 3`), **cột giữa (`e`) rẽ sang cả hai** ("ngã ba tam giới": một nước đi tới được hai ô). Bước chéo sang phía mà nó cắt đường giữa. Nước dài (Xe, Pháo, Mã, Tượng) đi từng bước theo cách đó; quân chặn trên đường vẫn chặn, Mã vẫn bị cản chân.
- **Quân** mỗi nước (18): Chúa công (`kingdom_general`, royal, như Tướng: một bước thẳng trong cung), 2 Sĩ, 2 Tượng (không qua sông), 2 Mã, 2 Xe, 2 Pháo, 5 Tốt và 2 **Cờ hiệu** (`kingdom_banner`, Hỏa, Kỳ, Phong: đi thẳng hai điểm rồi chéo một điểm, tức nhảy (1, 3) theo 8 hướng, bị cản khi có quân đứng ở một trong hai điểm thẳng). Xếp như cờ tướng; Pháo ở b3, h3, Cờ hiệu ở c3, g3; Tốt đứng ngay **trên bờ sông** (a5, c5, e5, g5, i5), nên ngay nước đầu tốt đã chạm tốt nước bên cạnh (tốt e5 ăn được cả e10 lẫn e15). Tốt ở nước khác thì đi tới trước theo chiều của nửa bàn đó và đi ngang được.
- **Không có** luật hai tướng đối mặt, chiếu hết hay hết nước (bắt Chúa công là thắng: `win = "capture_royal"`).
- **Thu phục** (`annex = true`): người bắt Chúa công của một nước nhận mọi quân còn lại của nước đó (quân đổi màu, đứng nguyên chỗ, đi theo hướng của người mới ở nửa bàn nó đứng). Nước mất Chúa công bị loại (`PlayerView.out`). Nước cuối cùng còn Chúa công thắng; hết `max_plies` (600) thì hòa.
- **Lặp thế** (roadmap 26): thế lặp lại lần thứ ba thì hòa, trừ khi có nước chiếu mãi hay đuổi mãi một quân: nước đó **bị loại** (quân rời bàn, không ai thu phục), hai nước còn lại chơi tiếp.
- **Sương** (`three-kingdoms-fog`): như mọi biến thể sương ([fog.md](fog.md)); hai nước kia đều là địch. Chiếu mãi, đuổi mãi xét theo những gì mỗi nước tự thấy.
- **Khoảng cách qua sông** (roadmap 35): "quanh nó", "cách n bước" tính bằng số bước Vua đi thật, qua cả đường nối giữa ba nửa bàn (`Variant::apart`, bảng tính sẵn lúc dựng biến thể). Vụ nổ, tháp canh, rừng, bùn, tầm dò của quân mai phục ở bờ sông lan sang cả hai nước láng giềng.
- **Ghép với cách chơi** (roadmap 33, 35): bàn `kingdoms` trong nhóm "Bàn của cờ khác" nhận mọi loại cờ (quân tùy biến, huyền thuật, quân đoàn, phương Đông, trộn, mỗi nước một bộ khác nhau) và các cách chơi: sương mù, địa hình, rừng, vật thể (bom, tháp canh, cổng), mai phục, nguyên tử, bắt buộc ăn, súng trường, hết nước là thua, đổi phe khi ăn, bẫy, cổng dời chỗ, cửa và cần gạt, sông (roadmap 39), năm hàng quân và hàng Tốt ngẫu nhiên (roadmap 36) (`ModeInfo.boards`). Loại cờ bốc quân giữ Chúa công và Tốt; mỗi nửa bàn có số ô địa hình và vật thể bằng nhau ở chỗ khác nhau ([map.md](map.md#bàn-tam-quốc)). Mang bộ quân riêng, cấm quân, thế cờ xếp tay (roadmap 39): [prepare.md](prepare.md#bàn-tam-quốc). Không có: xáo hàng sau, số hàng quân khác năm, và các luật chỉ cho hai người (tuyệt chủng, hai nước mỗi lượt, chiếu n lần, thả quân…). Giao diện: chọn loại cờ Cờ Tam Quốc rồi bật cách chơi; chỉ Sương mù thì vẫn là `three-kingdoms-fog`, có cách chơi khác thì host ghép `classic+<cách chơi>` trên bàn `kingdoms` (id `classic_<cách chơi>-kingdoms`). Muốn quân khác thì chọn loại cờ đó rồi chọn bàn Tam Quốc.
- **Từ chối kèm lý do** trên bàn này: `checkmate`; kiểu nước khác `leap`/`slide`/`hop`; nhập thành, bắt tốt qua đường và các kỹ năng đi theo hướng (dịch chuyển, rút lui, kẹp, áp sát, phối hợp, đẩy lùi); số người khác 3; Fairy-Stockfish ([fsf.md](fsf.md)).

## Cờ Tư Lệnh

Roadmap 23, biến thể `commander-chess` và `commander-fog`; roadmap 25 thêm `commander-total`, `commander-total-fog` (cách chơi "Tổng lực"). Cờ do người Việt sáng tác (tác giả Nguyễn Quí Hải): hải, lục, không quân trên một bàn có biển, bờ biển và sông. Luật lấy từ luật của tác giả và các bản tiếng Anh; nguồn ở [roadmap 23](../roadmap/23-co-tu-lenh.md). Mọi luật dưới đây là **dữ liệu**: field của quân ở [pieces.md](pieces.md#hiệp-đồng-binh-chủng), code ở `crates/core/src/corps.rs`.

- **Bàn** 11 cột x 12 hàng. Biển: cột j, k, **bên phải của Trắng** (Đen ngồi đối diện nên thấy biển bên trái). Bờ biển: cột i và cửa sông g6, h6, g7, h7 (ô thường: tàu và quân bộ đều đứng được). Còn lại là đất liền. **Sông** chảy giữa hàng 6 và 7, có hai **ngầm** ở cột d và f. Tư lệnh đứng ở cột e. Trước [roadmap 38](../roadmap/38-bien-co-tu-lenh-ben-phai.md) cả bàn là ảnh gương trái–phải của bàn này (biển ở cột a, b); ván lưu và PGN cũ vẫn mở với bàn đó.
- **Quân** mỗi bên 19: Tư lệnh (C), 2 Bộ binh (I), Dân quân (M), 2 Công binh (E), 2 Xe tăng (T), 2 Pháo binh (A), 2 Cao xạ (G), Tên lửa (S), 2 Không quân (F), 2 Hải quân (N), 2 Sở chỉ huy (H).

| Quân | Đi | Ăn | Chở |
|---|---|---|---|
| Tư lệnh | ngang dọc, xa bao nhiêu cũng được | 1 ô ngang dọc; hai Tư lệnh nhìn thẳng thấy nhau thì bắt được nhau | |
| Bộ binh | 1 ô ngang dọc | như đi | |
| Dân quân | 1 ô, 8 hướng | như đi | |
| Công binh | 1 ô ngang dọc | như đi | 1 khí tài nặng (Pháo, Cao xạ, Tên lửa) |
| Xe tăng | tới 2 ô ngang dọc, bị chặn | như đi | 1 lính (Bộ binh, Dân quân, Tư lệnh) |
| Pháo binh | tới 3 ô, 8 hướng, bị chặn | tới 3 ô, 8 hướng, **bắn qua đầu** | |
| Cao xạ | 1 ô ngang dọc | như đi; phòng không 1 ô ngang dọc | |
| Tên lửa | tới 2 ô ngang dọc, 1 ô chéo | như đi; phòng không như tầm đó | |
| Không quân | tới 4 ô, 8 hướng, **bay qua mọi thứ** | tới 4 ô: chiếm ô, hoặc ném bom rồi bay về; máy bay địch thì phải chiếm ô | 1 lính hay xe tăng |
| Hải quân | tới 4 ô, 8 hướng trên biển và bờ, chỉ bị tàu chặn | tàu tới 4 ô; quân bộ, máy bay tới 3 ô, bắn qua đầu; phòng không 1 ô ngang dọc | 2 quân (lính, xe tăng, máy bay) |
| Sở chỉ huy | không đi | | Tư lệnh |

- **Khí tài nặng qua sông**: Pháo, Cao xạ, Tên lửa chỉ đi qua sông ở hai ngầm, hoặc nhờ Công binh chở; **ăn** thì qua sông ở đâu cũng được.
- **Bắn không rời chỗ** (`remote`): quân không đứng được ở ô đích thì ăn từ xa và ở yên (quân bộ bắn tàu ngoài biển, tàu bắn vào đất liền). Máy bay được chọn. Nước viết `*fire`.
- **Chở quân**: đi vào ô của quân phe mình mà một trong hai chở được quân kia (tối đa theo `carries`) thì cả hai đứng chung ô và là **một** quân trên bàn: đi cùng nhau, bị ăn cùng nhau, đổi vai khi cần (máy bay lên tàu, tàu chạy tới đón quân trên bờ). Lên xe tốn một nước. Ô của nhóm là ô quân chở đứng được, nên Bộ binh ra biển được khi ở trên tàu.
- **Đổ quân**: một quân của nhóm đi (hay ăn, hay bắn) riêng thì lượt **chưa xong**: các quân còn lại đi được tiếp trong cùng lượt, mỗi quân một lần, tới khi dừng (`*stop`) hay không còn ai đi được. Trong nhóm ba quân, **hai quân cùng rời đi bằng một nước** cũng được (roadmap 25), miễn một quân chở được quân kia: máy bay bế xe tăng rời tàu (`@air_force+tank`), tàu chở bộ binh đi và để máy bay lại bờ. Phần còn lại của nhóm cũng đi cùng nhau hay từng quân tùy ý. Hai quân cùng đi thì đánh theo cách của quân chở và không bắn từ xa. Cả nhóm cùng đi thì lượt xong. Không được bỏ lại quân ở ô nó không đứng được (tàu không bỏ Bộ binh giữa biển).
- **Phòng không** (`flak`): Cao xạ, Tên lửa, Hải quân bắn rơi máy bay địch bay **qua hoặc tới** ô trong tầm. Nếu mọi súng trên đường bay cũng che chính mục tiêu bị đánh thì máy bay đổi mạng: ăn được mục tiêu rồi mất. Gặp súng trước đó thì rơi mà chưa làm gì. Nước biết chắc là rơi vô ích không nằm trong danh sách. Súng đang **được chở** không bắn. Trong sương xem [fog.md](fog.md#cờ-tư-lệnh).
- **Anh hùng**: cuối lượt của mình, quân nào đang ăn được Tư lệnh địch ở nước sau thì thành anh hùng; quân cuối cùng còn lại ngoài Tư lệnh cũng vậy. Anh hùng đi và ăn xa thêm một ô, đủ 8 hướng, giá trị +100; Không quân anh hùng không sợ phòng không; Sở chỉ huy anh hùng đi được 2 ô. Đã là anh hùng thì mãi là anh hùng. Trong một biến thể mỗi quân có một chữ, nên anh hùng dùng chữ khác (I→J, M→L, E→K, T→W, A→B, G→Q, S→R, F→P, N→V, H→O).
- **Thắng** khi bắt Tư lệnh địch, hoặc khi địch không còn Hải quân, không còn Không quân, hay không còn cả Bộ binh, Xe tăng lẫn Pháo binh (`[[losses]]`, lý do `group_lost`; quân đang được chở và anh hùng vẫn tính). Mất hết ở cả hai bên trong một nước thì người vừa đi thắng.
- **Khác hay chưa có so với các bản luật khác**: không có "vùng kiểm soát" cấm Tư lệnh đi vào ô đang bị tấn công (đi vào thì bị bắt).
- **Tổng lực** (roadmap 25, `commander-total`, `commander-total-fog`): mất hết tàu, máy bay hay lục quân vẫn đánh tiếp; **chỉ bắt được Tư lệnh mới thắng**. Chưa ai thắng sau 180 ply (90 lượt mỗi bên) thì **ai nhiều điểm hơn thắng** (lý do `points`), bằng điểm thì hòa (`move_limit`). Hết nước đi cũng tính điểm. Hết giờ thì vẫn thua như mọi ván.
  - Điểm theo bảng của tác giả, tính theo quân bên kia mất: Bộ binh, Dân quân, Công binh, Cao xạ 10; Xe tăng, Tên lửa 20; Pháo binh 30; Không quân 40; Hải quân 80; Tư lệnh 100. Bắt Tư lệnh được cộng thêm 100. Bắn chìm tàu thì tính cả quân trên tàu. Máy bay đổi mạng hay bị bắn rơi cũng tính cho bên kia.
  - Tác giả cho chơi **30 phút**; ở đây dùng số lượt để ván không phụ thuộc đồng hồ (90 lượt ≈ 30 phút khi mỗi lượt 10 giây), ván với bot, ván lưu và ván xem lại cho cùng kết quả. Bảng của tác giả không nêu Sở chỉ huy (tính 0) và không nói anh hùng khác quân gốc (tính như quân gốc).
  - Điểm hiện cạnh tên mỗi bên. Trong sương xem [fog.md](fog.md#cờ-tư-lệnh).
  - **Trận hai lượt đi – về** (roadmap 27, cách đánh giải của tác giả; chọn khi tạo ván hay mở phòng, chỉ ở hai biến thể Tổng lực): xong lượt đi thì hai bên đổi màu đánh lượt về, cộng điểm hai lượt, nhiều hơn là thắng cả trận, bằng nhau là hòa. Đầu hàng, hết giờ hay rời phòng thì đối thủ được 200 điểm như bắt được Tư lệnh, để bỏ ván không có lợi hơn thua; điểm đã ăn trước đó của hai bên vẫn giữ. Đấu với bot, hai người một máy và phòng online đều được. Ván lưu nhớ đang ở lượt nào và điểm mang sang.
- **Ghép với cách chơi khác** (roadmap 30): bàn `commander` trong nhóm "Bàn của cờ khác" ([prepare.md](prepare.md#bàn-của-cờ-khác)) là Cờ Tư Lệnh thêm sương mù, mai phục, rừng, địa hình, vật thể, bẫy, cổng dời chỗ, hết nước là thua, tuyệt chủng, bắt buộc ăn hay chiếu n lần. Thế đầu giữ nguyên; ô của cách chơi chỉ nằm trên đất liền. Luật khi ghép:
  - **Bắt buộc ăn**: có nước ăn (kể cả phát bắn) thì phải ăn.
  - **Tuyệt chủng**: quân đang được chở vẫn tính là còn.
  - **Chiếu n lần**: nước để Tư lệnh địch bị ăn ở nước sau là một lần chiếu.
  - **Ô và cổng**: quân hay nhóm dừng trên ô thì ô có hiệu lực như với quân thường. Bùn giữ quân lại nhưng không giữ phát bắn của nó; bẫy nuốt cả nhóm nhưng không nuốt Tư lệnh; bom nổ diệt các nhóm quanh nó; băng chỉ nứt khi cả nhóm rời đi; thánh địa che nhóm không có Tư lệnh; địa hình đổi thì đẩy nhóm khỏi ô nó không đứng được. Bước vào cổng là dừng và ra ở đầu kia (tàu chở quân qua cổng trên biển được, quân bộ một mình thì không); phát bắn bay qua cổng như qua ô thường; súng phòng không che cả đầu kia của cổng. Ô của cách chơi **nằm trên** đất liền (`over`, [map.md](map.md#ô-nằm-trên-ô-khác)): ai không vào được đất liền thì không vào được ô đó.
  - **Bộ quân, cấm quân, thế cờ** (roadmap 33): xem [prepare.md](prepare.md#bàn-cờ-tư-lệnh).
  - **Quân của cờ khác** (roadmap 37, 40): đánh cạnh quân Cờ Tư Lệnh như quân bộ, luật ở mục dưới.
  - **Mai phục và rừng**: nhóm vào mai phục được trừ nhóm có Tư lệnh; quân rời nhóm ẩn vẫn ẩn, ăn hay bắn trúng thì lộ. Rừng che nhóm không có Tư lệnh. Va chạm với quân ẩn ở [ambush.md](ambush.md#cờ-tư-lệnh).
- Fairy-Stockfish từ chối kèm lý do ([fsf.md](fsf.md)).

### Quân của cờ khác trên bàn Cờ Tư Lệnh

Roadmap 37, 40. Gần như mọi quân đánh được cạnh quân Cờ Tư Lệnh (`PieceDef::may_enlist`): từ roadmap 37 là quân chỉ nhảy và trượt, từ roadmap 40 thêm quân **có cách riêng** (`has_own_ways`): Pháo và Mã cờ tướng, Tốt phong cấp, quân nhảy qua ngòi, quân có kỹ năng. Vẫn không được: quân royal, quân lục giác, quân nhập thành, và quân có kỹ năng truyền bản chất từ quân này sang quân khác (`copies`, `grants`, `converts`, `infects`, `mirrors`), để lại ô (`leaves_tile`), hay vừa bay vừa có cách riêng (phòng không bắn theo đường bay thẳng). File quân không đổi: biến thể ghi id của chúng trong `enlisted`, và `PieceDef::enlisted` cho mỗi quân thêm binh chủng:

| Quân | Trên bàn này là | Đứng ở |
|---|---|---|
| có tag `flying` | máy bay (`aircraft`, `airborne`): phòng không bắn rơi | đất liền, bờ; bay qua biển |
| có tag `swimming` | vừa quân bộ vừa tàu (`land`, `ship`) | mọi nơi, cả biển và sông |
| giá (`cost`) tới 350, không có cách riêng | bộ binh (`land`, `foot`): lên được xe, máy bay, tàu | đất liền, bờ |
| còn lại, và mọi quân có cách riêng | quân bộ nặng (`land`): không ai chở | đất liền, bờ |

- Đi và ăn đúng như ở cờ của nó. Quân địch đứng ở ô nó **không vào được** (tàu ngoài biển) thì nó bắn mà không rời chỗ, như mọi quân bộ. Quân mà việc ăn làm nó đổi khác, chết theo hay đi tiếp (`perishes`, `becomes`, `promotes_on_capture`, `moves_again`, nhiều bước, `again`) thì không bắn được.
- **Quân có cách riêng** (roadmap 40) theo luật của cờ nó, trên cùng bàn:
  - Nhóm quân (xe chở lính…) là **một** quân đối với nó: ăn là ăn cả nhóm, đẩy, kéo, đổi chỗ là cả nhóm; nổ thì diệt cả nhóm. Tổng lực tính điểm mọi quân bị diệt như thế.
  - Kỹ năng của nó tác dụng lên quân Cờ Tư Lệnh: quân bị đóng băng hay tê liệt không đi, không bắn, không đổ quân được; quân được khiên hay được bảo vệ thì phát bắn, bom cũng không ăn được; quân `kills_captor` giết cả nhóm ăn nó tại chỗ, nhưng không giết quân bắn từ xa.
  - Quân giết theo, nổ, hay chết khi ăn làm mất quân cuối của một binh chủng thì `[[losses]]` tính như thường.
  - **Phong cấp** ở hàng cuối của bàn, chọn quân như cờ của nó. Quân nó biến thành hay để lại cũng phải nằm trong `enlisted`.
  - Không ai nhập thành hay bắt tốt qua đường ở đây.
- Không chở ai, không thành anh hùng; quân có cách riêng cũng không lên phương tiện nào. Nhóm quân cho `[[losses]]`: ván ghép tính quân khách vào nhóm có cùng binh chủng, nên mất hết lục quân nghĩa là mất cả quân khách trên đất liền.
- Biến thể viết tay cũng dùng được `enlisted = ["knight", …]` (quân phải có trong `pieces`, cần ít nhất một quân Cờ Tư Lệnh). Quân không hợp bị từ chối kèm lý do.

## Chuẩn bị ván

Roadmap 28: bộ quân theo điểm, cấm quân, xếp thế cờ rồi chơi tiếp, bàn của cờ khác (cờ tướng, shogi…) ghép được với các cách chơi: [prepare.md](prepare.md). Câu đố, luyện tập, hạng: [club.md](club.md).

## Lưu ván

Roadmap 06. Lưu được ván ở máy này (đấu bot hay nhiều người chung máy) và, từ roadmap 35, ván của phòng online ở máy mở phòng; host ghi file JSON vào thư mục `--saves` (`crates/host/src/saves.rs`):

```json
{
  "format": "fog-chess-save",
  "version": 13,
  "name": "Ván thử",
  "saved_at": 1765800000,
  "variant": "fog",
  "mode": "fog",
  "board": "square-10",
  "human": "White",
  "bot": "alphabeta",
  "level": 4,
  "seed": 42,
  "clock": { "control": { "initial_ms": 180000, "increment_ms": 2000 }, "left_ms": [171000, 175500] },
  "moves": ["e2e4", "e7e5", "g1f3"],
  "outcome": { "type": "Win", "winner": "Black", "reason": "resignation" }
}
```

- `mode`, `board` (roadmap 14) chỉ có khi ván là một chế độ trên một bàn; khi đó `variant` là id của biến thể ghép (`fog-square-10`) và nạp ván ghép lại từ `mode`, `board`, `seed`.
- `moves` là mọi nước của cả hai bên theo ký hiệu ở mục "Ký hiệu" (kể cả `*ambush`, `*stop`, `=knight*drop`, `=queen`). Nạp ván là **chơi lại từ đầu** với cùng biến thể, bot, cấp và seed, nên bot ở ván nạp có cùng trí nhớ như lúc lưu. Một nước không chơi lại được (dữ liệu quân hay biến thể đã đổi) → `Error` nêu số nước.
- `clock` (khi ván có giờ): thời gian còn lại lúc lưu; đồng hồ chạy lại từ đó khi nạp. `outcome` chỉ cần cho kết thúc không phải nước đi (đầu hàng, hết giờ, phân xử, hòa thỏa thuận); `clock`, `outcome` vắng khi không có.
- `version` 2 (roadmap 24): `people` là mọi màu do người cầm (vắng khi chỉ có `human`; `human` là người đang ngồi), `bots` là các ghế có bot khác `bot`, `level`; `moves` có thêm chỗ một người rời ván giữa chừng (`"resign:Red"`, `"timeout:White"`), để nạp lại loại đúng người đúng chỗ; đồng hồ là `left_ms` theo thứ tự lượt. File `version` 1 vẫn nạp được.
- `version` 3 (roadmap 27): `series` (`{ "game": 2, "earlier": [200, 0] }`) khi ván thuộc một trận hai lượt: ván thứ mấy và điểm Trắng, Đen của ván này mang từ ván trước. Vắng ở ván lẻ; file cũ nạp như ván lẻ. `series` ở biến thể không tính điểm → từ chối.
- `version` 4 (roadmap 28): `prepared` (`bans`, `armies`, `position`), những gì đã chọn trước ván, đúng quân đã bốc. File cũ của ván ghép nạp với cách đặt cổng cũ (`legacy_portals`), nên bản đồ không đổi.
- `version` 5 (roadmap 32): ván có cách chơi `shuffle` nhập thành theo luật Chess960; `prepared.fischer_castling` khi ván nhập từ thế Chess960. File cũ hơn của ván ghép nạp với luật nhập thành cũ (`prepared.legacy_castling`).
- `version` 6 (roadmap 33): bàn của cờ khác ghép sương mù, mai phục hay rừng giữ cách xếp quân và điểm quân còn lại của cờ đó (janggi). File cũ hơn của ván ghép nạp như lúc lưu, không có hai luật này (`prepared.legacy_lineups`). Nhập PGN của ván ghép thử lần lượt luật mới, rồi `legacy_lineups`, rồi thêm `legacy_castling`, rồi thêm `legacy_portals`.
- `version` 7 (roadmap 34): bản đồ của ván ghép và của biến thể `[scatter]` đặt ở chỗ ngẫu nhiên trên cả bàn. File cũ hơn nạp với bản đồ đối xứng lúc lưu (`prepared.legacy_maps`). PGN chép ra có header `[Edition "34"]`; PGN không có header đó thì được thử với bản đồ cũ trước (rồi các cách cũ hơn nữa như trên), không được mới thử cách hiện nay.
- `version` 8 (roadmap 35): `room` (`{ "creator": "White", "guests": [{ "color": "Black", "name": "…" }] }`) khi ván là của một phòng online: ai cầm màu nào, tên khách. File cũ hơn nạp với luật cũ (`prepared.legacy_rules`): khoảng cách trên bàn lục giác đo theo lưới vuông, bàn lục giác hai người là bắt vua, không hòa vì không đủ quân. PGN chép ra có `[Edition "35"]`; PGN cũ hơn được thử với luật cũ trước.
- `version` 9 (roadmap 38): biển của Cờ Tư Lệnh ở bên phải Trắng. File cũ hơn nạp với biển bên trái (`prepared.legacy_sea`), nên nước, bộ quân và thế cờ trong file vẫn đúng ô; lưu lại thì vẫn là bàn cũ. PGN chép ra có `[Edition "38"]`; PGN ghi số nhỏ hơn mở với bàn cũ; PGN không có `Edition` thử bàn mới trước, không đi được mới thử bàn cũ.
- `version` 10 (roadmap 39): bộ quân bốc theo seed không còn ăn được Vua ngay nước đầu. File cũ hơn giữ bộ quân đã bốc (`prepared.legacy_starts`); PGN chép ra có `[Edition "39"]`.
- `version` 11 (roadmap 40): trên bàn Cờ Tư Lệnh, quân bốc theo seed gồm cả quân có cách riêng. File cũ hơn của ván ghép giữ túi quân cũ (`prepared.legacy_guests`), nên vẫn ra đúng bộ quân; PGN chép ra có `[Edition "40"]`, PGN cũ hơn cũng vậy.
- `version` 12 (roadmap 43): bàn tròn nhận mọi quân, và `byzantine` có đủ hai luật riêng. File cũ hơn của bàn tròn giữ túi quân và luật cũ (`prepared.legacy_round`). PGN chép ra có `[Edition "43"]`. PGN của bàn tròn không có `Edition` thì thử luật hôm nay trước, không khớp mới thử luật cũ.
- `deal` (roadmap 44, `version` không đổi): số dùng để xáo quân úp, khi khác `seed` (ván của phòng online). Vắng thì xáo bằng `seed`.
- `version` 13 (roadmap 45): `prepared.handicap` (ô đã bỏ quân), `watched` (chỉ có bot chơi), `clock.control` có thêm `delay_ms`, `byoyomi_ms`, `periods`, `odds` và `clock.periods` là số kỳ còn lại của từng người. Không có gì phải đổi khi nạp file cũ.
- `version` 14 (roadmap 46): `room.odds` (ai chấp ai những gì trong phòng). File cũ nạp như thường.
- **Ván dở tự lưu** (roadmap 45): sau mỗi request làm ván ở máy này đổi, host ghi ván vào `autosave.json` trong thư mục lưu. Chưa có nước nào thì chưa ghi, nên ván dở trước đó vẫn còn. Ván xong thì file bị xóa. `Saves.current` là ván đó (không nằm trong `saves`); mở nó bằng `LoadGame` rồi đi tiếp thì vẫn ghi vào file này. File hỏng thì coi như không có. Ván trong phòng không tự lưu.
- `SaveInfo.origin` (roadmap 45): seed, chế độ, bàn và quân đã chấp, để ván mở lại chép ra PGN đúng như lúc mới chơi. Vắng khi header PGN không kể hết được: ván của phòng, ván nhập từ thế cờ, file cũ, hay ván có bộ quân, cấm quân, thế cờ riêng.
- **Ván của phòng** (roadmap 35): chỉ người mở phòng lưu được, vì chỉ máy đó có cả ván. Ván chưa xong mở lại bằng `ResumeRoom`: host mở **phòng mới** với mã mới, chờ khách cũ vào. Khách vào thì được trả đúng ghế có tên mình (không phân biệt hoa thường), tên lạ thì lấy ghế trống đầu tiên. Đủ người thì ván chạy tiếp từ nước cuối với đồng hồ lúc lưu; người mở phòng bắt đầu sớm thì bot ngồi vào ghế còn trống. Mở ván ấy như ván ở máy này (`LoadGame`) bị từ chối, vì người ngồi trước máy sẽ thấy bàn của cả hai bên. Ván của phòng đã xong thì mở ra xem lại được như mọi ván.
- File có cả nước của bot trong sương: nó nằm trên đĩa của người chơi và không bao giờ gửi ra giao diện (giao diện chỉ nhận `SaveInfo` và các `Snapshot` của ván chơi lại).
- `format` khác → không phải file lưu. `version` lớn hơn bản đang chạy → từ chối kèm lý do. Field lạ → từ chối (`deny_unknown_fields`). Tên file do host đặt (`save-<giây>.json`); request chỉ nhận tên dạng `[A-Za-z0-9_-]+.json`, nên không ra được ngoài thư mục lưu.
- Thư mục: `saves/` trong thư mục `userData` của Electron (`app.getPath('userData')`, trên Windows nằm dưới `%APPDATA%`), đổi bằng `FOG_CHESS_SAVES_DIR`.

## Bot

Ba bot: `alphabeta` (tính trước nhiều nước, bot mặc định của giao diện, hiểu cả lượt nhiều nước), `greedy` (ăn quân giá trị nhất nó thấy), `random`; thêm `fsf` khi có Fairy-Stockfish. Mức độ khó 1–5, và mức 6 "Bất công" (roadmap 14, [bots.md](bots.md#mức-6-bất-công)). Bot chỉ nhận `PlayerView` của bên nó, nên cũng chơi trong sương như người. Cách chơi, giới hạn và kết quả đo: [bots.md](bots.md).
