# Test bắt buộc: luật lõi, quân, bản đồ

## core (con số đã được kiểm chứng)
- `Square` parse ↔ Display: `a1 e4 h8 p16`; từ chối `A1 a0 a17 q1`. `Move` parse ↔ Display: `e2e4 a10a12 e7e8=queen d1d1*ambush`; từ chối `e2`, `e7e8=` và `d1d1*`.
- Symmetry: all8 của [1,2] → 8; rotate4 của [1,0] → 4; all8 của [1,1] → 4; mirror của [1,1] → 2; mirror của [0,1] → 1.
- PieceDef: từ chối `abilities` khác rỗng (thông điệp chứa "not implemented") và từ chối field lạ.
- **Perft trên `open`** từ thế ban đầu: d1 = 20, d2 = 400, d3 = 8902 (bằng cờ thường). **d4 = 197742** (KHÁC con số 197281 của cờ thường vì không có chiếu. Đây là con số đúng, đừng "sửa").
- Số nước ban đầu: `fog` 20, `open` 20, `fantasy-fog` **22** (Dragon ở d1 nhảy được c3 và e3).
- Dragon đứng d4 trên bàn trống: 35 nước. Mage đứng d4: 21 nước. Scout đứng d4: 16 nước, đứng a1: 6 nước. (Dựng bàn bằng `Board::empty` và gọi `movegen::moves_from`; không dùng `custom()`, vì thế cờ không có vua bị validate từ chối.)
- Tốt bị chặn ở ô ngay trước: 0 nước đẩy. Tốt đã đi rồi không được đi 2 ô.
- Phong cấp: 4 nước; `e7e8` không kèm quân bị từ chối; `e7e8=knight` biến thành mã.
- Bắt vua thì thắng (`RoyalCaptured`), sau đó `legal_moves` rỗng và `apply` báo lỗi.
- Vua được đi vào ô bị xe địch khống chế.
- Đen không được đi trước; nước sai bị từ chối.
- Ván random với 2 vua trên bàn kết thúc bằng `MoveLimit` hoặc `RoyalCaptured`.
- **Sương lúc bắt đầu `fog`**: mỗi bên có đúng 32 ô `Fog` và 0 quân địch nhìn thấy.
- View chỉ có `legal_moves` cho bên tới lượt (20 và 0).
- Sương không lộ nước đi: sau `g1f3 b8c6`, Đen có `my_last_move = b8c6` và `opponent_last_move = None`; Trắng vẫn có `my_last_move = g1f3`. Trên `open` thì có `opponent_last_move`.
- Quân địch hiện ra khi với tới được: setup `["7k","8","8","n7","8","8","8","R6K"]` có fog thì Trắng thấy mã ở a5, a6 là sương, h8 là sương.
- Hết ván thì không còn ô `Fog` nào.
- **Sổ sách không rò rỉ** (`the_bookkeeping_of_the_enemy_stays_in_the_fog`): trên `fog`, sau `e2e4` ba nước đáp ngoài tầm nhìn `c7c6`, `c7c5`, `g8f6` cho view Trắng giống hệt; không có `en_passant`, `halfmove_clock`; `unmoved` có đúng 15 ô, đều ở hàng 1–2. Ở biến thể mai phục không sương, view Đen cũng không có hai field đó và `unmoved` chỉ có quân Đen.
- `GameState::from_board`: bản sao của một ván có cùng nước hợp lệ, giữ ply, bên đi, đếm 50 nước; từ chối bàn 9x8 cho biến thể 8x8, thiếu vua Đen (`Black has no royal piece`), chỉ số ô địa hình lạ. `movegen::mobility`: thế ban đầu `standard` = **28** (8 nước đi 1 ô và 16 nước của luật đi tối đa 2 ô, đếm cả phần trùng, cộng 4 nước Mã); vua một mình ở d4 = 8. `movegen::play` trên bàn trần: `e2e4`, `d7d5`, `e4d5` trả về tốt Đen bị ăn, quân đã đi có cờ `moved`; từ chối Xe bị chặn, hành động, phong cấp không có, và khi từ chối thì bàn không đổi. `movegen::threats`: Hậu h1 đứng sau Vua Trắng h4, đích h8 → **21** nước, đe dọa đúng `h1a1 h1a8 h4g3 h4g4 h4g5` (Vua rời cột h thì mở đường, đi dọc cột thì vẫn chặn); Đen có 3 nước, không nước nào đe dọa h1.
- Cùng seed thì toàn bộ ván random `fantasy-fog` giống hệt nhau.
- Validate data: từ chối piece lạ, setup sai bề rộng, thiếu royal, `promotes_to` nằm ngoài biến thể, symbol trùng, chữ cái trong setup không phải symbol nào, `max` khác 0 ở rule `leap`, `win` lạ, `checkmate` đi cùng `fog = true`.
- Số nhiều chữ số trong setup: trên bàn rộng 10, hàng `"10"` hợp lệ (10 ô trống), `"4k5"` hợp lệ, hàng `"11"` bị từ chối với `covers 11 files, expected 10`.
- **Nước để thử** (`the_moves_to_try_are_the_legal_moves_and_those_apply_refuses`, `tests/game.rs`, 27/12/2026): trên 12 biến thể, ván ngẫu nhiên, những nước của `moves_to_try` mà `apply` nhận đúng bằng `legal_moves` (cùng thứ tự); biến thể bắt buộc ăn thì hai danh sách giống hệt; phải gặp ít nhất 50 nước bị từ chối, để chắc test có thấy nước bỏ Vua cho bị chiếu.
- **Quân ăn được** (`what_can_be_taken_agrees_with_the_attack_tests`, roadmap 35): `takeable` của mỗi bên khớp `is_attacked` trên từng ô có quân địch, trên mọi biến thể, kể cả ba người.
- **Đường tắt của movegen không đổi kết quả** (`tests/movegen.rs`, 16/12/2026), trên các thế ở mỗi 10 ply của một ván ngẫu nhiên (tới ply 60) của cả 37 biến thể: `captures_for` đúng bằng phần ăn quân hoặc phong cấp của `moves_for`, cùng thứ tự; `is_attacked` (bỏ qua quân ở xa hơn tầm ăn) khớp với "có nước nào của `by` hạ xuống ô đó", ô trống thì đặt một quân royal địch vào; `threats` (đường tắt qua các ô bị đánh dấu) khớp với định nghĩa tính chậm (nhấc từng quân, đặt xuống từng ô, gọi `is_attacked` hoặc xét quân vừa đi), với đích là ô quân royal địch và ô trống gần nó nhất. Hai test sau đã được thử bằng cách cố ý làm sai (tầm nhảy ngắn đi 1, đường tắt bỏ qua ô bị đánh dấu): cả hai fail.

- **Đường ngắn cho quân thường không đổi kết quả** (`tests/quick.rs`, roadmap 50, 5 test): mỗi biến thể có quân đi đường này (đúng 45 biến thể, ghim trong test) được dựng hai bản, một bản tắt đường ngắn (`Variant::without_short_ways`). Trên các thế của ván ngẫu nhiên và trên bàn bị rải quân bừa: danh sách nước, nước ăn, số nước, "có nước nào không", ô ăn được, ô bị tấn công, view và kết quả `apply` giống hệt nhau, cả thứ tự. Luật mới về cách đi, ăn hay bảo vệ mà quên loại quân ra khỏi `quick_kinds` thì test này fail.

## core: cơ chế và quân mới (`tests/mechanics.rs`, roadmap 10, 11 và 12)

42 test, dựng biến thể nhỏ bằng `VariantDef` cùng loại ô thật của `data/tiles`:
- Tháp canh: Mã d4 thấy g7 chỉ khi đứng trên tháp; h8 (4 ô) vẫn là sương.
- Rừng: Mã Đen trong rừng ở d5 hay e5 cho **cùng view** Trắng (cả `legal_moves`: Xe d1 "đi được" d8); Xe trượt qua rừng dừng ở d4, `collision.blocker` = d5, rồi thấy Mã; Vua trong rừng luôn hiện, quân kề tốt địch bị dò ra; rừng không có sương bị từ chối.
- Thánh địa: không nước nào ăn quân không royal đứng trên đó; nổ vẫn giết; quân ẩn trên thánh địa chặn nước nhắm vào nó.
- Bùn: Xe trong bùn chỉ đi 1 ô; quân trượt vẫn đi qua bùn.
- Dòng chảy: chỉ trôi quân của bên vừa đi, từng ô một, tới mép thì đứng yên.
- Kho báu thành Rồng rồi biến mất; Vua không lấy kho báu. Cần gạt mở/đóng mọi cửa và đẩy quân đứng trong cửa vừa đóng (tốt f5 sang g6). Validate cần gạt, ô sai, kho báu trỏ tới quân không có hoặc quân royal.
- Cổng một chiều chỉ đưa quân từ lối vào; sự kiện địa hình không được đổi ô ra.
- Đích: Vua lên đồi (`e2e3 e7e6 e1e2 e8e7 e2d3 e7d6 d3d4`) thắng `goal`; setup đặt sẵn quân trong đích bị từ chối; vượt sương thắng ở hàng 8.
- Atomic: ăn quân nổ cả quân ăn và quân kề bên; hai Vua cùng nổ thì người đi thắng.
- `jump`: quân đam nhảy qua quân địch kề bên tới ô trống sau nó; đam vua ăn từ xa; tốt đam lên hàng cuối thành đam vua (`b7c8=checker_king`); Locust chiếu bằng nước nhảy qua Vua; trong sương quân nhảy thấy ô hạ cánh mà không thấy xa hơn (view không đổi khi đổi quân phía sau); quân ẩn ở ô hạ cánh chặn nước; rule `jump` không ăn bị từ chối.
- `leaves_tile`: Mason để lại đá ở ô thường nó rời (đầu cổng thì không), không đi lại lên đá đó; loại ô để lại phải có trong biến thể.
- Luật cờ đam (roadmap 12):
  - Bắt buộc ăn: thế `["k7","8","8","4c3","3C4","8","8","7K"]` chỉ còn `d4f6`, `d4c5` và `h1g1` bị từ chối với "capturing is forced"; Vua ăn cũng tính (thêm quân đam g2: `d4f6`, `h1g2`); hết quân để ăn thì mọi nước mở lại. Có nước ăn thì không có hành động mai phục. Ở `checkmate`, nước ăn không gỡ chiếu không được đi (chỉ `h1g2`, `h1h2`).
  - **Không rò rỉ**: dưới sương, quân Đen ở d5 trong sương (Blinker dịch chuyển tới được) hay không có quân nào cho view Trắng giống hệt, gồm cả `legal_moves`; quân trong tầm nhìn (b2) thì bắt ăn (`a1b2`). Bỏ mặt nạ sương thì test này fail (đã thử).
  - Ăn liên tiếp: `b2d4` rồi `pending` = d4, `chain = true`, chỉ còn `d4f6`; `d4c5`, `h1g1`, `d4d4*stop` bị từ chối; chỉ bên đi có `continuation`; nhảy xong thì hết lượt (Đen, ply 1). Đam vương nhảy xa liên tiếp `a1d4`, `d4g7`. Quân đam lên hàng cuối (`f6h8=checker_king`) thì hết lượt dù Đam vương còn ăn được. Bắt Vua giữa chuỗi thì hết ván. Validate: `chain_captures` cần quân `jump` và `capture_royal`.
  - `checkers-10`: 3 ván ngẫu nhiên, mỗi danh sách nước hoặc toàn nước ăn hoặc không có nước ăn nào; có chuỗi ăn, và giữa chuỗi chỉ có nước nhảy ăn của quân đó.
- Ván ngẫu nhiên trên các biến thể sương mới (`forest-fog`, `marsh-fog`, `builders-fog`, `necropolis-fog`, `legends-12`, `flag-fog`, `race-fog`, `hill-fog`): không view nào chứa quân bị che chưa bị dò ra; mọi biến thể mới chơi tới hết ván và cùng seed thì cùng ván.

## core: luật chuẩn (`tests/standard.rs`)
- **Perft trên `standard`** từ thế ban đầu: d1..d5 = 20, 400, 8902, **197281**, **4865609**.
- **Kiwipete** (`r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1`): d1..d4 = 48, 2039, 97862, 4085603.
- Thế 3 (`8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1`): d1..d5 = 14, 191, 2812, 43238, 674624. Thế 4 (`r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1`): d1..d4 = 6, 264, 9467, 422333. Thế 5 (`rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8`): d1..d3 = 44, 1486, 62379.
- Perft chậm (khoảng 0,5 triệu nút/giây ở release, chậm hơn nhiều ở bản debug của `cargo test`): đừng thêm độ sâu lớn hơn các con số trên. Roadmap 02 không làm movegen riêng (bot dùng thẳng `GameState`), nên tốc độ perft không đổi.
- FEN: đọc đủ 6 trường; quyền nhập thành vắng thì xe bị coi là đã đi; từ chối FEN sai số hàng, ký tự lạ, bên đi lạ.
- Nhập thành: xe đi theo vua (cả hai phía, cả hai màu); mất quyền khi vua hoặc xe đã đi; bị chặn khi có quân ở giữa; ở `checkmate` không qua ô bị tấn công, ở `capture_royal` thì được.
- Bắt tốt qua đường: chỉ trong một nước kế tiếp; con tốt bị bắt biến mất; dưới sương thấy cả ô đích lẫn con tốt.
- Chiếu: Fool's mate (`f2f3 e7e5 g2g4 d8h4`) là `Checkmate` cho Đen; đang bị chiếu thì chỉ còn nước gỡ chiếu; quân bị ghim không được rời đường ghim; stalemate là `NoMoves`.
- Hòa: 50 nước (`FiftyMoves` đúng ở nửa nước thứ 100, ăn quân hoặc đi tốt thì đếm lại); lặp thế lần thứ ba (`Repetition`).
- 12 ván random trên `standard` đều kết thúc bằng một lý do hợp lệ và không bao giờ để vua bị bắt.
- Sổ sách trong view (`the_view_carries_the_public_bookkeeping`): sau `e2e4 a7a6 e4e5 d7d5` cả hai view có **29** ô `unmoved` (có e1, h8; không có e5, d5), `en_passant` = (d6, d5), `halfmove_clock` = 0; thêm `g1f3 b8c6` thì hết `en_passant`, `halfmove_clock` = 2.

## core: mai phục (`tests/ambush.rs`)
- `ambush-fog` lúc bắt đầu: **33** nước = 18 nước đi + **15** hành động mai phục; hành động đứng cuối danh sách, bắt đầu bằng `a1a1*ambush`; không có `e1e1*ambush`; 32 ô sương.
- Mai phục tốn một lượt; đối thủ thấy ô trống, không có `opponent_last_move`, xe địch vẫn "trượt được" qua ô đó.
- Quân ẩn đi như chính nó và vẫn ẩn; đủ `max_hidden` thì không còn hành động mai phục.
- **Không rò rỉ**: quân ẩn đi tới a4, a3 hay c1 cho view của đối thủ giống hệt nhau (kể cả `legal_moves`); dưới sương, giấu quân nào cũng cho cùng view.
- Va chạm: trượt gặp quân ẩn thì dừng ở ô trước và làm lộ nó; đáp trúng quân ẩn bằng nước ăn được thì ăn; tốt đẩy 2 ô vào quân ẩn dừng ở ô thứ nhất và không để lại ô bắt tốt qua đường; quân có `detect = 0` bị chặn ngay bước đầu thì đứng yên và chưa bị tính là đã đi; nhập thành bị chặn thì không quân nào đi và quyền nhập thành còn. Lượt luôn chuyển sang bên kia, `collision` có trong view của người đi.
- Phát hiện: quân địch kề thì thấy quân ẩn (`hidden = true`), rời đi thì mất; Scout thấy ở khoảng cách 2.
- Dưới sương quân ẩn trong suốt: các ô sau nó được nhìn thấy.
- Ăn quân thì hết mai phục. Hết ván thì quân ẩn hiện ra.
- Từ chối: mai phục vua, mai phục quân địch hay ô trống, mai phục khi đã đủ số, hành động lạ, hành động có ô đến khác ô đi hoặc kèm phong cấp, hành động ở biến thể không có `[ambush]`.
- Validate: `max_hidden = 0`, field lạ trong `[ambush]`, `detect` lớn hơn 16.
- Cùng chiếu hết (roadmap 50, `tests/ambush_check.rs`, 10 test): quân ẩn chiếu thì view của bên bị chiếu y như khi không bị chiếu; Vua bị bỏ mặc thì bị bắt (`royal_captured`), kể cả khi bên bắt đang bị chiếu; đang bị chiếu thì không có hành động mai phục; quân ẩn chắn đường chiếu thì không phải chiếu hết và mọi nước đều được phép lượt đó; nhập thành qua ô bị quân ẩn nhắm; 24 ván ngẫu nhiên so view với bàn đã bỏ quân bị che (hơn 1 000 lần so); không giấu quân nào thì ván giống hệt cờ chiếu hết thường; `no_checks` cùng `[ambush]` bị từ chối.
- 40 ván random trên `ambush-fog`: không view nào chứa quân ẩn chưa bị phát hiện; mọi nước trong `legal_moves` đều được `apply` chấp nhận. Cùng seed thì ván giống hệt.

## core: bản đồ (`tests/map.rs`)
- Trên bàn 8x8 trống, quân đứng d4, một ô địa hình (tính tay): Xe với **đá d6: 11** nước (mất d6, d7, d8); **nước d6: 12** (vào được, không đi tiếp); **vực d6: 13** (chỉ mất d6); **tường d6: 11**. Dragon với đá d6: **35** (bay qua, đậu được); với tường d6: **32**; với nước d6: 35. Mage với đá f6: **20** (xuyên qua tới g7, h8, không dừng ở f6). Mã với đá d5: 8; với đá e6 (ô đích): 7. Scout với đá d5: **14** (không bay, không xuyên).
- Tốt d2 với đá d3: 0 nước; với đá d4: chỉ còn d3.
- Cổng a6–h3: Xe a1 có 8 ô đích (a2..a6, b1..d1) và đi `a1a6` thì đứng ở h3; đầu ra có quân mình thì không có nước đó; có quân địch thì ăn; tốt đẩy thẳng không ăn qua cổng, tốt ăn chéo vào cổng thì ăn ở đầu ra; ô cổng có quân địch đứng thì ăn tại chỗ; cổng a6–a3 không đưa Xe a3 về chính a3; tốt a5 vào cổng a6–h8 có đúng 4 nước phong cấp; không nhập thành qua ô cổng hay ô nước.
- Sương: thấy a6 và h3, không thấy a7 và h4; đá trong sương vẫn có trong `tiles` của cả hai bên; ba nước đáp khác nhau trên `rocks-fog` cho view giống hệt.
- Số nước ban đầu (tính tay): `rocks-fog` **20**, `river-10` **28**, `quake-fog` 20, `mega-16` **54** (30 nước tốt: 32 trừ hai nước đi 2 ô của tốt cột h và i bị tường h5, i5 chặn; cộng 24 nước của các quân nhảy ở hàng 2), `wild-12` **81** = 54 nước đi + **27** hành động mai phục.
- **Perft** (khớp với một chương trình đếm độc lập viết bằng JS): `rocks-fog` d1..d3 = 20, 399, 9984 (d4 = 248468); `river-10` d1..d3 = 28, 784, 25719 (d4 = 843025); `quake-fog` d1..d3 = 20, 400, 8902. Cũng chương trình đó khớp `open` d1..d4 và `fantasy-fog` d1..d4 = 22, 484, 13519, 375444.
- `quake-fog`, chuỗi `e2e4 e7e5 d2d4 d7d5 g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8`: trước ply 12 không có gì đổi; tại ply 12 bốn ô giữa thành đá và bốn tốt bị đẩy **d4→c3, e4→d3, d5→e6, e5→f6**, đều thành `moved`; `next_terrain_change` = 24; tại ply 24 đá biến mất. `tiles_at(35)` còn là ô thường, `tiles_at(36)` có 4 ô đá.
- FEN trên `quake-fog`: nước 7 (ply 12) có đá ở d4 và từ chối quân đặt trên d4; nước 13 (ply 24) thì không.
- `checkmate` + địa hình động: thế `["4r2k","8","8","8","8","8","8","4K3"]` có đá e4 biến mất ở ply 1 thì vua Trắng chỉ có **4** nước (không có `e1e2`).
- Mai phục + bản đồ: quân ẩn trên ô cổng bị ăn tại chỗ; quân ẩn ở đầu ra chặn tốt đẩy và bị Xe ăn; Xe trượt qua vực gặp quân ẩn thì lùi về ô cuối đứng được (b4, không phải c4/d4); Pháo có thêm quân ẩn trên đường bắn thì đứng yên; Tượng janggi bị quân ẩn cản chân thì đứng yên và chưa bị tính là đã đi.
- Ván random trên `rocks-fog`, `river-10`, `quake-fog`, `wild-12`, `mega-16`, `xiangqi-fog`, `mythic-fog`: lưới ô luôn bằng `tiles_at(ply)`, không quân nào đứng trên ô nó không đứng được, không lộ nước đối thủ, không lộ quân ẩn, `legal_moves` của view đúng bằng của host và đều được `apply` chấp nhận.
- Validate: mọi ca ở `docs/rules/map.md` (ô, bản đồ, cổng, vùng, sự kiện, file loại ô).

## core: quân nhập (`tests/pieces.rs`)
- Bảng 266 quân (mọi quân trừ 14 quân test ở chỗ khác: cờ vua, `dragon`, `mage`, `scout` trong `movegen.rs`, quân có vùng ở cuối file): số ô tới được trên bàn trống từ d4 và a1 (8x8) và f6 (10x10), đếm bằng chương trình độc lập. Ví dụ: `horse` 8/2/8, `cannon` 14/14/18, `lance` 4/7/4, `gold` 6/3/6, `amazon` 35/23/43, `nightrider` 12/6/16, `giraffe` 4/2/8, `grasshopper` 0/0/0, `griffon` 24/13/32, `manticore` 24/14/32, `chimera` 40/25/56, `archer` 19/18/27, `zurafa` 4/8/12, `unicorno` 20/12/28, `trebuchet` 11/9/13, `sentinel` 0/0/0, `shifter_rook` 14/14/18, `shifter_bishop` 13/7/17, `squire_errant` 12/4/12, `whirlwind` 16/5/16, `raider` 24/9/24, `marcher` 4/3/4, `blinker` 63/63/99, quân đi như Vua (`undying`, `plaguebearer`, `reaver`, `marauder`, `mimic`, `doppel` khi không có gì để bắt chước, `ember`, `heir`, `zealot`, `recruiter`, `standard_bearer`, `wraith`, `halberdier`) 8/3/8. Quân hầm ngục: `drake` 36/12/36, `wyrmling` 16/6/16, `skirmisher` 12/5/12, `prowler` 8/28/8 (chạy viền từ a1), `roc` 38/27/50, `sphinx` 37/21/49, `conjurer` 20/5/20, `brute_left` 18/0/18, `brute_right` 18/9/18, `arquebusier` 11/8/13, `firebird` 16/6/16, `basilisk`, `mirage`, `shifter_queen` 27/21/35, `shifter_knight` 8/2/8, `lure` và `egg` 0/0/0 (không có quân để đổi chỗ, không đi). Roadmap 20: `royal_knight` 8/2/8, `assassin` 16/5/16, `lurker` 8/3/8, `withdrawer`, `immobilizer`, `duelist`, `catapult` 27/21/35, `pincer` 14/14/18, `guardian`, `charmer` 8/3/8, `lancer` 9/8/9, `comet` 19/9/24, `centurion` 10/5/10. Quân ẩn thân (`needs_fog`) được đếm trong biến thể có sương. Hàm `solo` đi theo `becomes`, `promotes_on_capture`, `leaves` và `grants` khi đếm. Test `every_shipped_piece_has_a_movement_test` fail nếu thêm quân mà không thêm dòng. Bảng in ra bởi script đếm độc lập (không đọc code Rust): nước `bent` được đếm từ mô tả "đi tiếp theo hướng giữ dấu của chặng đầu".
- **Perft `xiangqi`** d1..d3 = 44, 1920, 79666 (d4 = 3290240, đo bằng CLI); **`shogi-lite`** d1..d3 = 30, 900, 25470 (d4 = 719731); **`capablanca`** d1..d3 = 28, 784, 25228 (d4 = 805128). Đây là các con số đã công bố của cờ tướng, shogi và cờ Capablanca.
- Cờ tướng: Mã b1 có 2 nước (chân c1 bị Tượng chặn); Pháo b3 ăn Mã b10 qua ngòi b8, không ăn được b8; Tượng không qua sông và bị chặn mắt; Tướng và Sĩ trong cung; Tốt qua sông mới đi ngang; quân chắn giữa hai Tướng bị ghim; Tướng không bước vào cột trống đối mặt; ở `capture_royal` Tướng ăn luôn Tướng đối mặt.
- Shogi: Bạc ở d6 có 8 nước (3 nước vào vùng, mỗi nước có và không phong cấp); vùng của Đen là ảnh lật; rời vùng cũng được phong cấp; Vàng không phong cấp.
- `hop`: Grasshopper cần ngòi và đáp ngay sau ngòi; Pháo janggi đi và ăn đều cần ngòi.
- `xiangqi-fog`: 44 nước; Pháo thấy quân sau ngòi, không thấy ngòi.

## core: quân đi gãy khúc, khoảng cách tối thiểu, quân `rogue` (`tests/bestiary.rs`)
- Griffon d4 có đúng 24 ô (liệt kê); rook ở e5 bị ăn và đóng góc đó; pawn mình ở c3 đóng góc đó; Mã ở g3 bị ăn, h3 không tới được. Manticore d4: 24 ô; pawn mình ở d5 còn 17 ô; Manticore Đen ở d4 cũng 24 ô.
- Unicorno b1: `a3 c3 d2 d4 e3 e5 f4 f6 g5 g7 h6 h8`. Osprey b2 nhảy qua tốt mình ở b3: `a5 b4 c5 d2 d6 e1 e3 e7 f4 f8 g5 h6`.
- Archer d4 không ăn được Xe kề bên (d5) và Xe đó chặn cột; ăn Mã ở f4 (2 ô). Zurafa d4 trên bàn trống chỉ có `c8 e8 h3 h5`; Mã ở g5 chặn đường tới h5 dù Zurafa không dừng được ở g5.
- Validate: `min` ở leap/hop, `min > max`, bent thiếu `turn`, `turn` ở rule khác bent và path ("only bent and path rules turn"), `turn` lạ đều bị từ chối.
- Trebuchet d4: `c4 d1 d2 d3 d6 d7 d8 e4 f4` (nhảy qua tốt mình ở d5). Sentinel không có nước nào trên bàn trống; trong sương chỉ thấy ô ăn được (Xe d7), không thấy ô trên đường.
- Marcher đi 2 ô cả khi đã đi, không bị bắt qua đường, đi chéo lên được cả khi không ăn; e7 trên bàn trống có đúng `e7e8=queen`, `e7f8=queen`, `e7d8=queen`. Warlord là royal, bị vây vẫn nhảy Mã ra (`a1b3 a1c2`), không bước vào chỗ bị chiếu, bị ăn thì thua.
- **Perft** (khớp với chương trình JS độc lập `ref-perft2`): `shatranj` d1..d3 = 16, 256, 4176; `makruk` = 23, 529, 12012; `courier` = 20, 400, 8500; `bestiary-12` = 85, 7145, 637659; `mythic-fog` không mai phục = **60, 3597, 223034** (tăng từ 42, 1763, 78968 khi Marcher được đi chéo lên không ăn; đếm lại bằng chương trình JS độc lập, chương trình đó cũng ra lại con số cũ với luật cũ); `mythic-fog` có mai phục mở đầu 84 nước (24 hành động).
- Baidaq chỉ đi 1 ô và phong thành `ferz` (`a7a8=ferz`); Bia vào hàng 6 được chọn phong cấp (`a5a6`, `a5a6=ferz`); `shatranj` không nhập thành.
- Mai phục: quân ẩn ở ô chặng đầu của Osprey làm nước đứng yên (chưa tính là đã đi); quân ẩn trên chặng trượt của Griffon dừng nó ở c5; nhắm đúng quân ẩn thì ăn. Zurafa gặp quân ẩn trước bước thứ 4 thì đứng yên, sau đó thì dừng ở c6. Archer gặp quân ẩn ở c4 thì đứng yên (b4 quá gần), ở e4 thì dừng ở d4.
- `mythic-fog`: view Trắng lúc đầu chỉ thấy đúng một quân Đen (Marcher a8, nhờ Trebuchet a1 nhìn cả cột a); 4 nước đáp khác nhau ngoài tầm nhìn (kể cả mai phục) cho view Trắng giống hệt nhau.

## core: quân hầm ngục (`tests/rogue.rs`, 15/12/2026)
- Drake d4 (Mã mình d5, Mã Đen e4) có đúng 19 nước: ăn e4 và 9 ô mỗi hướng trái, xuống (theo hình quạt qua ô trống); không lên, không qua Mã, không bao giờ tới ô chéo kề (c5, e3) hay a1.
- `path` gặp quân ẩn: Raider d1 nhắm d4, Mã ẩn ở d3 → dừng ở d2, Mã lộ ra (`revealed`, `collision`), lượt sang Đen.
- Prowler a1 (đá f1, Xe Đen a6): đúng `a2 a3 a4 a5 a6 b1 b2 c1 d1 e1 f1`; ở b2 thì 8 nước Vua. `a1f1` phá đá (ô thành 0 trong view của cả hai bên); Vua không đứng lên đá được.
- Lure d4 có đúng `e1 e5 h1` (Vua, Mã Đen ăn chéo, Xe); `d4h1` đổi chỗ, Xe sang d4 thành đã đi. Tượng ăn Lure thì chết theo (`destroyed` = `d4 bishop`); Vua ăn Lure thì chết, bên kia thắng. Đổi chỗ không dùng quân ẩn: Mã b1 ẩn thì Lure d4 chỉ đổi với e1; Lure ẩn thì không đổi được.
- Wraith d4 có đúng `a7 c3 c4 c5 d3 d5 e3 e4 e5`: ăn Mã a7 (ô tối như d4), không ăn Vua h8, Undying b2, Chimera f2 (`warded`), Xe h7 (ô sáng); bước Vua không ăn. Trong sương Mã ở a7 hay c7 cho view giống hệt và Wraith có đúng 8 nước Vua.
- Basilisk: quân kề nó (cả hai phe) không đi được, trừ Basilisk khác; đi như Hậu nhưng không ăn; quân bị đóng băng vẫn thấy. Trong sương Basilisk ở e5 hay h5 cho view giống hệt; `d4f3` của Mã kề nó bị chặn (`revealed` e5, `collision`), ở xa thì đi được.
- Heir che Vua trong 3 hàng/cột (Hậu a4 không ăn được e8), 4 ô thì không. Trong sương Heir ở h6 hay h3 cho view giống hệt, `a4e8` có trong danh sách: Heir gần thì nước bị chặn, Heir xa thì Trắng thắng.
- Standard Bearer d4: Mã c3 kề nó đi thêm như Hậu (c4, c5, ăn c6, a5, b1, e2); Reaver e3 dùng nước Hậu để đi (g3) nhưng không để ăn (h3); quân không kề thì không có.
- Ember bị ăn thì sống lại ở b1 (a1 có Xe mình); Firebird Đen sống lại ở g8 (quét từ h8 sang trái, h8 có Vua). Ember bị Tượng ăn trong sương, Mã Đen ở a1 hay a3 (Trắng không thấy) cho view Trắng giống hệt; Mã ở a1 bị đè chết (`destroyed` = `a1 knight`).
- Zealot d4 bị Xe ăn thì nổ: `destroyed` = `c3 pawn, d4 rook, e5 zealot, f6 knight` (Zealot e5 nổ tiếp tới f6); Zealot bước lên bom thì bom nổ quanh nó, nó còn sống.
- Mirage ăn Mã thì thành `knight` (`transformed`), ăn Vua thì thắng mà không đổi. Arquebusier ăn từ xa rồi về ô cũ. Recruiter đi thì để lại `marcher` ở ô cũ và tự thành `marcher`; Recruiter ẩn thì cả hai đều ẩn và Đen thấy hai ô trống. Undying không ăn Vua kề bên. Egg không có nước.
- Mở đầu (tính tay): `dungeon-12` **91** = 18 nước ăn của Wraith c2 + 6 + 6 (hai Brute) + 2 (Conjurer) + 48 (Marcher; hai con kề Standard Bearer đi như Hậu) + 11 (Basilisk; nó đóng băng Lure, Ember, Zealot và hai Marcher); `dungeon-fog` **118** = 24 (Marcher) + 7 (Basilisk) + 29 + 29 (đổi chỗ của hai Lure) + 29 hành động mai phục.
- **Không rò rỉ** (`random_dungeon_games_keep_the_secrets`): 6 seed, tới 500 bước trên `dungeon-fog`: lưới ô (cả đá bị phá) giống ván thật, không lộ quân ẩn chưa bị dò, `legal_moves` của view bằng của ván thật và đều được `apply` chấp nhận; 4 ván ngẫu nhiên `dungeon-12` kết thúc.
- Validate quân: `explodes`/`shields` lớn hơn 16, `leaves`/`grants` sai dạng id, `immobile` có rule (hay `becomes`, `steps`…), không rule mà không `immobile`, `returns` cùng `steps`/`moves_again`, `mirrors` cùng `promotes_on_capture`, `spares_royal` cùng `royal_only`, quân royal `respawns`, `path` thiếu `max` hay `max = 9`, vector dài hơn bước Vua, `fan` với vector chéo, `turn` khác `fan`, `bent` với `fan`, rule `swap` không ghi `mode = "move"` (mặc định `both`) hay ghi `capture`, `edge` có vector, `same_color` ở teleport đi hay ở slide. Validate biến thể: thiếu `marcher` của Recruiter, thiếu `queen` của Standard Bearer; `checkmate` cùng Ember, Lure, Zealot. Loại ô: `broken_by` sai dạng, lặp, cùng `explodes`.

## core: quân vừa bị ăn (`tests/losses.rs`, roadmap 03)
- `open`, `e2e4 d7d5 e4d5`: view Đen có `lost` = [d5], Trắng rỗng; `d8d5` thì Trắng [d5] và Đen hết; đi tiếp một nước thì cả hai rỗng.
- Bắt tốt qua đường (`standard`, `… e5d6`): `lost` là d5, ô con tốt bị bắt đứng.
- Lượt nhiều nước: Marauder Đen ăn d5 rồi d4 trong một lượt → Trắng thấy [d5] ngay khi lượt chưa xong, rồi [d5, d4]; giữa lượt của Reaver Trắng (ăn f7, phải đi tiếp) Trắng vẫn thấy [d5, d4], Đen thấy [f7]; Reaver đi nốt `f7f6` thì Trắng hết.
- Bom d4: Xe Trắng `d1d4` nổ, Đen mất e4 và c5; Trắng tự làm nổ Tượng và Xe của mình nên `lost` của Trắng rỗng.
- **Không rò rỉ** (`a_loss_does_not_tell_what_took_the_piece_in_the_fog`): Xe từ e8 hay Tượng từ b7 ăn Mã e4, cả hai ngoài tầm nhìn: view Trắng giống hệt, `lost` = [e4].

## core: kỹ năng (`tests/abilities.rs`, roadmap 04)
- Shifter: Xe đi `a1a5` thành Tượng (`MoveEvent.transformed`), đi tiếp `a5c7` thành Xe. Squire errant: đi thường không đổi, ăn quân thì thành Hậu.
- Undying: Xe a1 không ăn và không đi qua Undying a5 (10 nước: a2..a4, b1..h1), Vua ăn được. Trong sương tia của Xe thấy Undying (a5) nhưng không thấy a6, và không có `a1a5`. Undying đang ẩn: `a1a5` và `a1a8` đều dừng ở a4 và làm lộ nó (`revealed`), không ăn.
- Plaguebearer: Xe ăn nó thì thành Plaguebearer (vẫn màu Trắng); lây nhiễm thắng phong cấp khi ăn (Squire errant ăn nó thì thành Plaguebearer, không thành Hậu); Vua ăn nó thì không đổi.
- Reaver: ăn `d4d5` thì `pending` = (d5, 1, `may_stop` = false), `to_move` và `ply` không đổi; mọi nước hợp lệ đi từ d5, **không có** `d5d5*stop` (gửi thì bị từ chối); nước của quân khác và mai phục bị từ chối; view Trắng có `continuation` (`may_stop` = false) và cùng danh sách nước, view Đen không có. Ăn tiếp `d5d6` thì lượt hết (mỗi lượt một lần): sang Đen, ply = 1, `my_last_move` và `opponent_last_move` là `d5d6`. Không có lượt dở thì `stop` bị từ chối; nước không ăn kết thúc lượt ngay.
- Marauder: `d4d5`, `d5e5`, `e5e6` là một lượt (`moves_left` 2, 1, `may_stop` = true), ăn hai Mã trên đường; dừng được sau bất kỳ bước nào (`d4c4`, `c4c4*stop`). Ăn Vua ở bước giữa thì ván kết thúc và hết `pending`.
- Raider (`path`, một nước): từ d4 với Mã Đen d5 và c4: ăn được d5, c4; không tới d6, b4, c5, c6, h4; tới e6, e5, f5, c3, b3, d1, g4; đi `d4e6` thì lượt hết.
- Mimic: chưa có nước của địch thì đi như Vua (8 nước) và `copying` = (không có, [knight, bishop, king]); sau `b8c6` đi như Mã (8 ô liệt kê); sau `h1g2` của Tượng thì đi như Tượng. Bắt chước một Mimic thì đi bằng luật của chính nó.
- Mimic trong sương: Mã g3h1 và Vua a8b8 (cả hai ngoài tầm nhìn) cho view Trắng giống hệt, `last_enemy` trống, Mimic đi như Vua; Mã g3e2 (vào tầm nhìn) thì được bắt chước.
- Doppel: địch có Vua và Xe thì đi 18 nước (Vua và Xe). Trong sương, Mã, Tượng hay Xe ở h8 ngoài tầm nhìn cho view giống hệt và `enemy_kinds` rỗng; Xe ở e2 trong tầm nhìn thì được bắt chước.
- Blinker: d4 có 60 nước (59 ô trống và Mã kề bên; không có Tượng h8, Vua e8). Trong sương: Mã ở e5 hay f5 (trong sương) cho view giống hệt, Blinker b1 có 62 nước, thấy c2 (`sight = 1`) nhưng không thấy d3; `b1e5` ăn Mã nó gặp. Dịch chuyển vào Vua, Undying hay Doppel (`warded`) trong sương thì không xảy ra: quân đứng yên, lộ quân đó (`collision`), lượt chuyển sang Đen.
- Bom d4: Xe `d1d4` nổ, phá c3 Tượng, c5 tốt, d4 Xe, e3 Undying, e4 Mã (bán kính 1; bất tử chỉ chống bị ăn); ô d4 thành ô thường trong view của cả hai bên; đếm 50 nước về 0. Xe trượt qua bom không nổ. Nổ chết Vua địch thì thắng; chết Vua mình thì thua; chết cả hai thì người đi thắng.
- Số nước mở đầu (tính tay): `chaos-10` **104** (98 + 6 bước chéo của Marcher); `chaos-fog` **138** = 80 + 3 + 14 + 10 + 6 + 3 + 3 + 19 hành động mai phục.
- Validate quân: `becomes` trỏ về chính nó, quân royal có `only_royal_captures`, `steps` ngoài 1..=8, `steps` cùng `moves_again`, quân bắt chước có thêm `steps` hay `moves_again`, `sight` lớn hơn 16, `copies` lạ, rule `teleport` có `vectors`, `max` hay `royal_only`. Validate biến thể: thiếu quân mà `becomes` trỏ tới, `checkmate` cùng Marauder, Reaver, Mimic hay bom, quân đứng trên bom lúc đầu, sự kiện địa hình đặt bom. Loại ô bom: `explodes` lớn hơn 16, bom không quân nào vào được.
- **Không rò rỉ** (`random_chaos_games_keep_the_secrets`): 6 seed, tới 600 bước trên `chaos-fog`: lưới ô giống nhau, không có `opponent_last_move`, `continuation` chỉ có ở bên tới lượt, không lộ quân ẩn, `enemy_kinds` nằm trong các loại quân địch nhìn thấy, `last_enemy` (khi tới lượt mình và không có lượt dở) là quân nhìn thấy, `legal_moves` của view bằng của ván thật; có ít nhất một lượt nhiều bước.

## core: vì sao không đi được (`tests/explain.rs`, roadmap 28)
- Lỗi user báo về Wolf: `two_wolves_take_each_other_whoever_moves` (hai bên như nhau), rồi quân gây ra được gọi tên: quân canh, quân làm tê liệt, bùn, thánh địa, vua hở.
- **Không rò rỉ**: `in_the_fog_nothing_unseen_is_named`; `answers_follow_from_the_view` (hai ván khác nhau ở chỗ người hỏi không thấy thì câu trả lời như nhau, trên thế ngẫu nhiên).
- `legal_moves_have_no_obstacle`: nước hợp lệ không bao giờ có lý do cản.

## core: kỹ năng và luật của roadmap 20 (`tests/arcane.rs`)

20 test trên biến thể dựng từ thế FEN (21 quân, mỗi quân một chữ), cộng các biến thể của catalog:
- **Rút lui** (`withdraws`): Withdrawer đi ra xa thì ăn quân địch ở ô kề phía sau; quân được Guardian bảo vệ thì không bị ăn; ăn được vua (thắng); đếm 50 nước về 0 (test đặt `halfmove_clock = 7` trước).
- **Kẹp** (`pinches`): Pincer ăn quân địch nằm giữa nó và quân mình theo hàng hoặc cột; Jailer ăn như Xe rồi kẹp ở ô đáp.
- **Tê liệt** (`paralyzes`): Immobilizer làm quân địch kề nó không đi được, quân mình vẫn đi. Warden trong sương: nước bị chặn không báo trước, view chỉ có `collision`, ô của Warden vẫn là sương.
- **Bảo vệ** (`guards`): Guardian giữ quân mình trong tầm khỏi bị ăn, trừ chính nó và vua; Aegis tầm 2. Guardian trong sương chặn nước ăn và lộ ra.
- **Thu phục** (`converts`): Charmer ăn quân thì quân đó đổi màu đứng lại; ăn vua thì thắng như thường; ăn Zealot thì Zealot nổ thay vì theo phe, Charmer chết cùng.
- **Chết sau khi ăn** (`perishes`): Duelist và Harbinger ăn xong thì biến mất.
- **Ẩn thân** (`stealth`): Lurker, Mesmer không có trong view đối thủ tới khi một quân địch đứng kề; ẩn thân cần sương và quân không royal. **Không rò rỉ**: 4 ván ngẫu nhiên `shadows-fog` 300 bước, không bên nào thấy quân ẩn chưa bị dò ra, nước của đối thủ không lộ, `legal_moves` của view bằng của ván thật.
- `stalemate_loses`: thế hết nước (vua h8, Hậu g5-g6) là hòa `NoMoves` khi không có cờ, là thua (`WinReason::Stalemate`) khi có; `xiangqi`, `xiangqi-fog`, `shogi-lite`, `shatranj` bật cờ, `standard` không. `extinction`: mất hết một loại quân là thua (`WinReason::Extinction`).
- **Nhiều nước mỗi lượt** (`marseillais`): Trắng đi một nước ở lượt đầu, sau đó mỗi lượt 2 nước với quân bất kỳ (`Continuation.any_piece`); nước thứ hai ăn vua thì thắng; luật cần `capture_royal` và hai người.
- **Súng trường** (`rifle`): quân ăn đứng yên ở ô cũ; luật vẫn biết chiếu.

## core: kỹ năng và luật của roadmap 21 (`tests/legion.rs`)

21 test trên thế dựng với 19 quân (mỗi quân một chữ), cộng các biến thể của catalog:
- **Áp sát** (`approaches`): Advancer d4-d6 ăn Xe d7, d4-f6 ăn Mã g7, dừng sớm không ăn, không ăn bằng cách hạ xuống; Guardian và quân bất tử chặn; ăn được vua.
- **Phối hợp** (`coordinates`): Coordinator c3-c6 với Vua e1 ăn Tượng c1 và Mã e6 (`destroyed`); đi chỗ khác không ăn.
- **Đẩy lùi** (`pushes`): Behemoth ăn Xe a5 thì Xe sang a6 (`pushed`); sau lưng có quân hay mép bàn thì Xe chết; Titan ăn vua là thắng; Warhorse ăn bằng nước Mã thì quân bị ăn chết, bằng bước thẳng thì bị đẩy.
- **Nhảy dài** (`multi`): Long Leaper d1 tới d5, d7, d8 qua Mã d4 và Tốt d6 (d1-d8 ăn cả hai, d1-d5 chỉ ăn Mã); hai quân sát nhau, quân mình, quân được Guardian bảo vệ chặn.
- **Tắc kè** (`copies = "victims"`): ăn Mã như Mã, Xe như Xe, không ăn Xe ở ô Xe không tới; rút lui chỉ ăn Withdrawer; nhảy qua Long Leaper; phối hợp ăn Coordinator; Tắc kè và Immobilizer kề nhau thì cả hai không đi được.
- **Màn khói** (`cloaks`): **không rò rỉ**: Mã đứng cạnh Mistweaver ở ô Xe thấy cho view Trắng giống hệt khi Mã ở xa; Xe đụng phải thì dừng ở f5 và dò ra e5; hạ xuống ô đó thì ăn; Vua và quân của bên kia không được che; màn khói cần sương. 6 ván ngẫu nhiên `smoke-fog` 300 bước: không bên nào thấy quân bị che chưa bị dò, `legal_moves` của view bằng của ván thật, có hơn 100 lần quân bị che.
- Kỹ năng mới cần `capture_royal` (thông báo nêu tên kỹ năng); `multi` chỉ cho `jump` và cần `max = 0`; quân bất động không đẩy.
- **Andernach**: Xe a4 ăn Mã e4 thành Xe Đen; Vua ăn không đổi phe; nước ăn làm quân đổi phe chiếu vua mình bị loại khỏi danh sách (cờ vua chuẩn thì có).
- **Circe**: Tốt d7 bị ăn về d7; Mã bị ăn ở f6 về g8; g8 có Xe thì Mã chết hẳn; vua không tái sinh; circe cần `capture_royal`.
- **Quái vật** (`monster`): Trắng đi 2 nước từ lượt đầu, Đen 1; `moves_by_side` sai số và đi cùng `moves_per_turn` bị từ chối. **Lũy tiến** (`progressive`): số nước 1, 2, 3, 4, 5, 5…; `continuation.moves_left` giữa lượt; `progressive` 1 hay 9 bị từ chối.
- **Chiếu ba lần**: Hậu chiếu ba lần thì Trắng thắng (`WinReason::Checks`); `state.checks` và `view.checks` của cả hai bên là `[2, 0]` trước lần thứ ba; biến thể không đếm thì `view.checks` rỗng; đếm chiếu cùng sương hay trên 9 bị từ chối.
- Biến thể mới dựng đúng (`ultima` a1 là Coordinator, h8 là Immobilizer; luật của từng biến thể bật đúng; `legion-10` 10x10; `smoke-fog` có sương và quân che).

`tests/compose.rs` (roadmap 21): `the_legion_army_and_the_rules_of_roadmap_21_compose` (quân họ `legion`, quân tung khói chỉ khi có sương; `custom` không có quân `legion`; `andernach` giữ chiếu hết, `circe`+`progressive`, `checks` vào biến thể ghép; ván lũy tiến không bốc quân `steps > 1`, `moves_again`; `double`+`progressive`, `checks`+`fog`, `ambush`+`checks` bị từ chối kèm lý do, hai chiều; `checks` và `forest` không ghép được; ba cách chơi mới cần hai người); ghép "mọi cách chơi" bỏ cách chơi không ghép được với cái đã chọn (thứ tự xuôi và ngược); ván ngẫu nhiên `legion+fog`, `legion+fog+ambush+progressive+circe` không lộ quân bị che.

`tests/compose.rs` (roadmap 29): `losing_chess_goes_with_the_armies_but_not_with_what_hides_or_undoes_a_loss` (`classic`, `custom`, `legion` cùng `giveaway` thành `lose_all`, bắt buộc ăn, không quân royal, không nhập thành; xung đột hai chiều với `fog`, `forest`, `ambush`, `circe`, `drops`, `checks`, `extinction`, `stalemate`, `benedict`; ghép được với `atomic`, `forced`, `shuffle`, `terrain`, `double`, `andernach`).

`tests/compose.rs` (roadmap 22): `the_rules_of_roadmap_22_compose` (`drops` giữ chiếu hết, Tốt không thả ở hàng 1; ghép được với `custom` và `fog`; `benedict` là bắt vua, ghép được với `fog`, `double`; `circe`+`drops` và `benedict` với bảy cách chơi nói về ăn quân bị từ chối kèm lý do; hai luật mới cần hai người, `drops` cần bàn ô vuông).

## core: vật phẩm dùng trong ván (`tests/items.rs`, roadmap 51, 19 test)

- Cách viết nước `use` (`e4e4=lightning*use`), bên không mang gì có đúng các nước cũ, vật phẩm không ai mang bị từ chối.
- Từng hiệu ứng: `strike` (quân chết qua `settle`, mất lượt, hết một món), `summon` (cạnh quân royal), `tile` (ô trống, ô thường), `transform`, `charm`; ô `sanctuary` và quân quá giá trị không bị đụng tới.
- **Không rò rỉ**: trong sương chỉ dùng được ở ô đang thấy; thứ đứng trong sương không đổi view hay danh sách ô dùng được; túi của đối thủ không có trong view; dùng lên ô có quân ẩn chỉ làm nó lộ ra; chỗ quân ẩn đứng không đổi danh sách; 30 ván sương ngẫu nhiên có vật phẩm giữ bí mật ở mọi nước.
- `Variant::build`: chỉ vật phẩm biến thể khai mới được mang; vật phẩm chỉ đi với `capture_royal`, hai người, không thả quân, cờ úp, vịt, hai bàn, Cờ Tư Lệnh, xếp quân; vật phẩm đặt ô thì bản đồ "đổi được" (hash tính lưới ô).
- Roadmap 63, `tests/items_more.rs` (13 test): `haste` (dùng lên quân royal, lượt có thêm nước, không ăn quân royal đang thấy, thứ trong sương không đổi danh sách nước), `blast` (giết cả hai bên quanh ô, quân chết qua `settle`, không được mời khi không giết gì đang thấy, trong sương chỉ tính quân đang thấy và không làm lộ quân ẩn), `hex`, `swap` (từ chối khi một trong hai quân không đứng được ở ô kia), vật phẩm không dùng được bị `Variant::build` từ chối.
