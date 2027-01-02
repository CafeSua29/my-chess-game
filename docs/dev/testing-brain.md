# Test bắt buộc: bot và engine

## brain
- `greedy` không dùng được thứ sương che (`greedy_cannot_use_what_the_fog_hides`); `greedy`, `random` và `alphabeta` (giới hạn 3000 nút) chọn cùng một nước dù quân ẩn của đối thủ đứng ở đâu (`brains_cannot_tell_where_a_hidden_piece_stands`).
- `greedy` thắng `random` trên `fog` với ngưỡng trong test; ván arena tái hiện được theo seed.
- `greedy` ăn Hậu ở đầu ra của cổng thay vì tốt ở gần; cổng bị quân chắn thì tính như ăn quân đó.
- `greedy` đấu `random` kết thúc được và tái hiện được trên **mọi** biến thể (72) (Cờ Tam Quốc: một bot mỗi ghế); `random` đấu `alphabeta` (1000 nút) kết thúc được và `alphabeta` không đi nước sai trên mọi biến thể (test sau chạy tối đa 8 biến thể cùng lúc, vì lần lượt thì mất nhiều phút).
- Khai cuộc ngẫu nhiên (`a_match_can_start_from_random_openings`, roadmap 32): cùng seed cùng ván, `opening` 0 đúng như `play_match`. Bot ba người trong sương (`among_three_in_the_fog_alphabeta_does_not_give_its_chariot_away` trong `alphabeta.rs`): 20 seed đều không đổi Xe lấy Tốt có quân giữ, `greedy` thì có lúc đổi.
- Bot đấu bot ba người (`a_match_of_three_puts_a_in_every_seat`, roadmap 29): `greedy` đấu hai `random` 12 ván trên `three-kingdoms-fog`; A ngồi lần lượt cả ba ghế, thắng ít nhất 8 ván.
- Chiếu ba lần (`alphabeta_gives_the_winning_check_over_a_capture`, roadmap 21): view có `checks = [2, 0]`, `alphabeta` (2000 nút) chọn một nước chiếu thắng ngay thay vì ăn Hậu.

## brain: luật của roadmap 22 (`tests/new_rules.rs`)

12 test (roadmap 29: `in_losing_chess_the_bots_give_their_pieces_away`: ở `antichess` cả `greedy` và `alphabeta` đưa Hậu cho Xe đen ăn thay vì đẩy Tốt, và bot nhận hòa khi còn nhiều quân hơn, không nhận khi ít hơn; 3 test của roadmap 26: bot chọn cách xếp quân; bên hơn điểm bỏ lượt để kết thúc ván; bot trong sương không tự thua vì chiếu mãi, đuổi mãi), mỗi test là một thế mà bot không biết luật thì chọn nước khác: `greedy` và `alphabeta` bước vào đích thay vì ăn Hậu (`hill`); Hậu trong tay đáng giá như trên bàn, kể cả khi trả lời đề nghị hòa; `alphabeta` chiếu hết bằng quân thả; quiescence thấy nước bắt buộc ăn (không tặng quân ở `checkers`) và ăn phụ bằng rút lui; `greedy` ở `benedict` làm đổi phe quân đắt nhất; `Belief::hand` tính ra tay địch từ quân đã mất; **không rò rỉ**: thả Tốt khuất mắt hay đi Mã tới đó thì bot trả lời giống hệt.

## brain: cờ vịt, Đua Vua, Bầy Tốt (`tests/popular.rs`, roadmap 45)

Vịt chắn đúng cột có Xe nhìn vào Vua; hai bot chạy tới đích khi còn một bước; `alphabeta` được từ 75% điểm trước `random` ở cả ba.

## brain: cờ nửa bàn, hai bàn (`tests/tables.rs`, roadmap 46)

- **Bot không biết gì dưới quân úp** (`what_lies_under_a_cover_changes_no_move`): đổi quân nằm dưới thì nước bot chọn không đổi.
- Ăn quân ăn được, tránh quân ăn được mình; đề nghị hòa tính cả quân còn úp.
- Hai bàn: bot nghĩ trên bàn của nó, tính quân trong tay của cả đội, biết thả quân đồng đội gửi sang; `alphabeta` thắng `greedy` và `random` ở cả hai trò; trận hai đội chia đều chỗ ngồi.
- Phối hợp (roadmap 48): bot ăn đúng quân đồng đội cần, không đổi quân đồng đội xin giữ, và đổi lại khi lời nhờ được rút; thấy đòn thắng cần nước của cả hai người; `needs` chỉ nêu quân quyết định bàn của mình, ván không có đồng đội thì rỗng.
- `tests/mate.rs`: bộ giải cho ván hai đội so với cách thử hết mọi nước (`the_solver_for_teams_agrees_with_trying_everything`), đã tìm ra một lỗi thật khi viết.

## brain: đề nghị hòa (`tests/draw.rs`, roadmap 16)
- `accepts_draw` từ chối thế ban đầu `standard` và thế mình hơn; nhận khi kém một Xe, khi chỉ còn Vua; ván hai người không sương đã qua 80 ply và cân bằng thì nhận.
- Trong sương chỉ đếm quân địch trong tầm nhìn: sau `g1f3 g8f6` trên `fog` vật chất bằng nhau nhưng phần lớn quân Trắng nằm trong sương, Đen tưởng mình hơn nên từ chối, kể cả khi ván đã dài (luật "ván dài cân bằng" chỉ cho ván không sương).

## brain: nhiều người chơi (`tests/players.rs`, roadmap 15)

3 test: `alphabeta` (paranoid, 300 nút/nước) thắng ít nhất 3/4 ván 4 người trên `cross-12` trước ba bot `random`; sáu bot `alphabeta` (200 nút/nước) trong sương trên `hex-13-6` chỉ đi nước có trong view của mình; bot nhìn xuyên sương (200 nút/nước) chơi được ván 4 người trong sương trên `cross-12`.

Roadmap 35, 4 test nữa cho `alphabeta` trong sương với hơn hai người:
- Cùng seed, cùng số nút thì cùng ván trên `three-kingdoms-fog` (các bàn đoán được chấm trên nhiều thread); khác seed thì khác.
- **Không rò rỉ**: hai ván mà Ngụy và Ngô đi khác nhau ngoài tầm nhìn của Thục (view giống hệt): hai bot cùng seed đi cùng nước, ít nhất 12 lượt khác nhau như thế trong 8 seed.
- Bàn đoán (`Beliefs::draw`) trên `three-kingdoms-fog`, `cross-12`, `hex-11-3` không bao giờ trái với ô đang thấy (quân hay ô trống), và ở thế đầu là đúng bàn thật. Test này tìm ra lỗi: bóng quân hết chỗ đứng được đặt lại vào ô cũ dù bot đang thấy ô đó trống.
- 12 ván (mở đầu 6 nước ngẫu nhiên, 2000 nút) trước hai `greedy`: thắng ít nhất 5; phần công bằng là 4.

## brain: độ khó (`tests/levels.rs`, roadmap 06)
- `LEVELS = 5`, `DEFAULT_LEVEL = 4`; tỉ lệ nước bừa theo mức là 400, 200, 50, 0, 0 phần nghìn; mức 4 đúng bằng `PLAYER_TIME`; mức ngoài 1..5 bị kẹp; chỉ `alphabeta` có cấp.
- Mức 1 đấu mức 2 trên `open`, `fog`, `chaos-10`: kết thúc, cùng seed thì giống hệt.
- Mức 2 đấu mức 1, 12 ván trên `open`: tỉ lệ điểm **≥ 75%**.
- `observe`: bot chỉ được báo view và nước đã đi (ván `fantasy-fog` với `greedy`) có cùng trí nhớ về quân địch như bot đã chơi (để nạp ván lưu).

## brain: bot nhìn xuyên sương (`tests/seer.rs`, roadmap 14)
- `SeeingSearch` (300 nút) đấu `alphabeta` cùng số nút trên `ambush-fog` (cầm Trắng) và `chaos-fog` (cầm Đen): mọi nước nằm trong `legal_moves` của bên nó, ván kết thúc, cùng seed thì cùng kết quả và cùng số ply; `id()` là `alphabeta`.
- Trên `fog`, 8 ván đổi màu luân phiên, 2 000 nút mỗi nước cho cả hai: số ván `SeeingSearch` thắng **lớn hơn gấp đôi** số ván thua.

## brain: alpha-beta (`tests/alphabeta.rs`)
Mọi test dùng giới hạn số nút (`Limits::nodes`), không dùng thời gian, nên kết quả giống nhau trên mọi máy. Ngoại lệ: `by_the_clock_alphabeta_finds_a_mate_by_checks_and_drops` (roadmap 35), vì tìm chiếu hết chỉ chạy khi bot nghĩ theo thời gian; thời gian để rất dư (60 s, tìm ra trong chưa tới một giây): các câu đố `shogi` thắng bằng chiếu liên tục, từ 2 nước, được giải đúng nước đầu, điểm `MATE - (2n - 1)`, `chance()` = 100.
- Gợi ý nhiều nước (`a_few_moves_are_ranked_from_the_view_alone`, roadmap 39): nước bot sẽ đi đứng đầu, các nước sau hợp lệ, không trùng, thua không quá 20 phần trăm; hai thế khác nhau sau sương mà cùng view thì cùng câu trả lời; chỉ có một nước tốt thì chỉ nêu một nước.
- Quân mai phục tại chỗ (roadmap 39): `a_piece_that_vanishes_in_the_open_lies_in_ambush` (không sương: quân biến mất là nằm lại, bot không đi vào ô nó ăn được), `a_piece_that_vanishes_in_the_fog_may_lie_in_ambush` (có sương: có thể nằm lại, có thể đã đi; các lần đoán có cả hai).
- Người chấm ở ngoài (roadmap 41): `a_judge_from_outside_has_its_say_on_every_guess` (người chấm giả khen một nước thì bot đi nước đó, `judged` = `guesses`; người chấm hỏng thì `FogChoice` giống hệt bot thường), `a_judge_is_shown_guesses_and_never_the_game` (hai ván khác nhau ở chỗ khuất, cùng view: các bàn được đem hỏi giống hệt nhau, và bàn nào cũng cho đúng cảnh bot thấy). Bỏ sương (`Variant::without_fog`): `the_game_without_its_fog_is_the_same_game_in_the_open` trong `crates/core/tests/fog.rs`.
- Khả năng thắng (`the_chance_to_win_starts_out_even`, roadmap 35, 20 000 nút): 25–75% ở thế đầu của `open`, `fog`, `chaos-10`, `standard`; hơn một Hậu thì trên 80%, kém một Hậu thì dưới 20%.
- `Position::from_view` trên `standard` sau `e2e4 a7a6 g1f3 a6a5 f1e2 h7h6 e4e5 d7d5`: từ view của **cả hai bên**, tập nước hợp lệ đúng bằng của ván thật (có `e1g1` và `e5d6`), khóa thế cờ, ply và đếm 50 nước giống hệt.
- `fog` lúc đầu: `NoRoyalInSight(Black)`; bot vẫn đi một nước hợp lệ, `last_search()` là `None`, `last_fog()` có nước đã chọn, ít nhất một lần đoán và điểm cho đủ mọi nước hợp lệ.
- Chiếu hết 1 nước `6k1/5ppp/8/8/8/8/8/R5K1 w`: `a1a8`, điểm `MATE - 1`. Chiếu hết 2 nước `7k/8/8/8/8/8/R7/1R4K1 w`: điểm `MATE - 3`.
- Không ăn Xe được bảo vệ (`3rk3/8/8/8/8/8/8/3QK3 w`: khác `d1d8`); ăn Xe không được bảo vệ (`4k3/8/8/8/8/8/8/r2QK3 w`: `d1a1`). Trên `open` ăn vua khi được (`d1d8`, `MATE - 1`).
- Ván `alphabeta` (2000 nút) đấu `random` trên `standard`: kết thúc, cùng seed thì giống hệt, khác seed thì khác.
- `alphabeta` (2000 nút) đấu `greedy` 10 ván mỗi biến thể trên `open` và `standard`: tỉ lệ điểm **≥ 90%**. Mục tiêu 95% trong 200 ván ở 100 ms/nước đo bằng `selfplay`, ghi ở `docs/rules/bots.md`.
- Trên `fog`, `fantasy-fog`, `mythic-fog`: không ván nào kết thúc vì bot đi nước sai.
- Trong sương, vua Đen khuất ở h8 và bị Mã g8, tốt g7, h7 vây kín: `alphabeta` (5000 nút) ăn tốt c7 bằng Tượng a5 (nước an toàn) với **mọi** seed 0..19, không lấy Hậu ăn tốt d6 có tốt c7 bảo vệ; `greedy` có seed lấy Hậu ăn d6.
- Cùng thế đó nhưng không có Mã g8, tốt g7, h7: vua chưa từng đi nên vẫn ở h8, và với seed 0..9 bot chọn một trong bốn nước đánh vào h8 từ ô Đen không thấy (`a5c3 d1d4 d1h1 d1h5`), không lấy tốt c7.
- Ván `alphabeta` (4000 nút) đấu `greedy` trên `fog`: cùng seed thì giống hệt (các lần đoán chạy trên nhiều thread), khác seed thì khác.
- **Không rò rỉ** (`alphabeta_in_the_fog_only_knows_what_its_views_tell`): trên `fog`, Đen đáp `b7b6`/`a7a6` ở ván này và `g7g6`/`h7h6` ở ván kia, đều ngoài tầm nhìn: view Trắng giống hệt, và hai bot cùng seed đi cùng nước, cùng `last_fog()` (seed 0..2, hai lượt).
- Niềm tin: `b1a3 a7a6 a3b5 a6b5` trên `fog` (b5 ngoài tầm nhìn): view có `lost` = [b5] và ô b5 là sương; bot tin có một tốt Đen ở b5.
- Nước bị chặn từ trong sương (`a_move_stopped_by_a_basilisk_in_the_fog_is_not_tried_again`): Basilisk Đen đi h8–e5 ngoài tầm nhìn, đóng băng Mã d4; nước `d4f3` (ăn Hậu) bị chặn, view chỉ có `collision` (d4, e5) và e5 vẫn là sương. Bot tin có Basilisk ở e5 và không đi lại `d4f3`. Bỏ phần đặt bóng vào ô chặn thì test fail.
- Không đi vòng tròn (`in_the_fog_alphabeta_does_not_go_round_in_circles`): ở thế đầu của `fog`, bot đã được báo (`observe`) là đi một nước từ đúng view này 60 lần thì chọn nước khác; điểm các nước khác giống hệt bot mới cùng seed, điểm nước đã lặp thấp hơn. Đặt `REPEAT` = 0 thì test fail.
- Lượt nhiều bước: trên `chaos-10` thế `10/10/10/10/10/10/k9/10/10/Z3K5 w`, Marauder đi ba bước Vua từ a1 tới a4 trong một lượt (bước đầu không ăn gì, mỗi bước đi từ ô bước trước dừng; đường nào cũng được) và thắng. Lượt dở là một phần của thế cờ: cùng bàn, cùng bên đi, có và không có `pending` cho hai khóa khác nhau; `Position::from_view` giữ `pending` và cùng tập nước hợp lệ.
- Nước bị Warden (tê liệt) hay Guardian (bảo vệ) trong sương chặn (`a_move_stopped_by_a_warden_or_a_guardian_in_the_fog_is_not_tried_again`, roadmap 20): bot đặt bóng quân giải thích được lần chặn và không đi lại nước đó.
- Khóa thế của bot (`position_key`) trên `dungeon-12`: phá một ô đá thì khóa khác (`a_broken_rock_is_part_of_the_position`), vì biến thể có quân phá ô.

## brain: bot dùng vật phẩm (`tests/alchemist.rs`, roadmap 57, 63, 8 test)

`Alchemist` diệt quân đắt nhất nó thấy; không phí vật phẩm vào một Tốt và không dùng vật phẩm đặt ô; gọi quân và biến quân khi lợi đủ; roadmap 63: `blast` vào chỗ địch chết nhiều mà mình chết ít, `hex` vào quân đắt nhất, không dùng `haste` hay `swap`; đang ăn được quân royal hay đang bị chiếu thì đi nước thường; bot bên trong không bao giờ nhận nước `use` hay túi đồ; ván sương ngẫu nhiên: mọi nước nó chọn đều nằm trong `legal_moves`.

## brain: trợ giúp cho người chơi (`tests/lookout.rs`, roadmap 64, 5 test)

`lookout::threats` nêu đúng các ô quân địch đang thấy ăn tới; `reach` là các ô một quân địch đi tới trên bàn đang thấy; nước mở đường tới quân chủ thì `foresee.exposed` nêu quân ăn được nó, nước khác thì không; khi không gì chắn, `gains` và `losses` khớp với view thật sau nước đi; quân trong sương không đe dọa gì, hành động tại chỗ không xem trước gì.

## brain: bộ giải câu đố (`tests/mate.rs`, roadmap 28)
Chiếu hết hàng cuối, chiếu hết hai nước, hòa vì hết nước không phải là thắng, chiếu hết của cờ tướng, dừng khi hết nút, câu đố chiếu hết trong `data/puzzles` có đúng một lời giải. Cờ vịt (roadmap 46): tìm đúng ô đặt vịt làm thắng, thắng sau hai lượt mỗi lượt hai bước. Ván hai đội (roadmap 48): hai đồng đội cùng thắng, quân ăn được ở bàn kia cứu được Vua.

## fsf (`crates/fsf/tests/`, roadmap 05)

Không cần binary (`tests/config.rs`):
- 20 biến thể dịch được: `antichess, bughouse, capablanca, courier, crazyhouse, extinction, hill, horde, janggi, knightmate, makruk, minishogi, open, racing-kings, shatranj, shogi, shogi-lite, standard, three-check, xiangqi` (`SUPPORTED` trong `tests/common/mod.rs`; `janggi` là janggi có sẵn của engine, không có mục ini); 69 biến thể còn lại bị từ chối, lý do nêu "sương" (`fog`), "16x16" (`mega-16`), "12x12" (`bestiary-12`), "bản đồ" (`chaos-10`), `forced_capture` và `chain_captures` (`checkers-10`), "Mỗi lượt đi 2 nước" (`marseillais`), "tuyệt chủng" (`extinction` đổi sang thắng bằng chiếu hết), "rifle" (`rifle`), id các quân có kỹ năng mới (`arcana`: `withdrawer`, `pincer`, `immobilizer`, `enchanter`); roadmap 21: `andernach`, `circe`, Trắng 2 nước Đen 1 nước (`monster`), `progressive`, `coordinates`, `copies`, `jump` (`ultima`), `pushes`, `approaches` (`siege-10`), "sương" (`smoke-fog`); roadmap 22: `benedict`, `capture_all` và `max_capture` (`draughts-10`); roadmap 24: `chu-shogi` (đổi Lion, phong cấp khi vào vùng, ký hiệu có dấu).
- **Janggi có sẵn của engine** (`only_the_engines_own_janggi_passes_and_counts`, roadmap 29): `data/variants/janggi.toml` nguyên vẹn hay bỏ bảng xếp quân thì ra `janggi` có sẵn; bỏ `[points]` thì lý do nêu `(pass)`; điểm cộng của Đen 0,5 hay Pháo 8 điểm thì nêu `([points])`; đường chéo cung thiếu `e2` thì nêu `(bikjang)`.
- Roadmap 22: thả quân (`pieceDrops`, `capturesToHand`, `firstRankPawnDrops`, `dropNoDoubled`, `shogiPawnDropMateIllegal`), đích (`flagPiece`, `whiteFlag`, `blackFlag`), chiếu ba lần (`checkCounting`, `3+3` trong FEN), đếm nước (`countingRule = makruk`); FEN gửi đi có tay, dấu `~` và `+` của quân đã phong, số lần chiếu còn lại, số đếm tính bằng nửa nước.
- `having_no_move_left_is_translated_as_the_variant_says` (roadmap 20): dòng `stalemateValue = draw` ở `standard`, `= loss` ở `xiangqi`, `shatranj`, `shogi-lite` (có `stalemate_loses`).
- **Cờ tướng có sẵn của engine** (`only_the_engines_own_xiangqi_is_played_as_it`, 27/12/2026): `data/variants/xiangqi.toml` nguyên vẹn, thiếu vài loại quân hay xếp thế khác thì ra `xiangqi` có sẵn (được chấm bằng NNUE); đổi một luật (hết nước không thua, bỏ `[perpetual]`, lặp thế 5 lần) thì ra mục `fc-xiangqi`.
- Dòng ini của `standard` (cờ vua của engine), `open` (vua là `commoner`, `extinctionPieceTypes`, tắt luật 50 nước và lặp thế), `xiangqi` (đọc bằng `fsf_section`: `king = g:W`, không còn `kingType`, vùng cung, `soldierPromotionRank = 6`, `flyingGeneral`), `shogi-lite` (`promotionRank = 7`, `promotedPieceType` gồm `s:g n:g l:g p:t`, tokin đi như `WfF`).
- Betza: đọc giống FSF (Mã 8 bước, tốt, `R2B`, `nN`), và mọi chuỗi viết ra đọc lại đúng tập bước.
- **154 / 412 quân** biểu diễn được (biến thể thử 12×10, mỗi quân một biến thể, có thêm loại ô mà quân để lại, và sương khi ô đó là rừng hoặc quân ẩn thân; quân ẩn thân bị từ chối vì "sương"); quân không biểu diễn được có lý do nêu tên nó, riêng quân `leaves_tile` có lý do "bản đồ"; các quân cờ vua, cờ tướng, shogi, `shah`, `ferz`, `alfil`, `grasshopper` phải biểu diễn được; `quail_left` bị từ chối vì "đối xứng".
- Biến thể phủ quân (`coverage_variants`: 12 quân biểu diễn được mỗi biến thể, vua `shah`, luật bắt vua) dịch được hết.
- FEN từ view `standard` sau `e2e4 c7c5 e4e5 d7d5`: `rnbqkbnr/pp2pppp/8/2ppP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3`; nước `e5e6` viết thành UCI `e5e6`.

Cần binary (`tests/engine.rs`). Không có binary thì in "skipped" và pass, trừ khi đặt `FOG_CHESS_FSF_REQUIRED` (khi đó fail). File ini tạm ghi vào `CARGO_TARGET_TMPDIR/fsf`.
- Lệnh `check` của FSF nhận mọi mục (28 = 15 biến thể có mục ini + 13 biến thể phủ quân; `janggi` và `xiangqi` có sẵn trong engine nên không có mục), stderr chỉ có dòng "Parsing variant".
- **Tập nước đi của FSF (`go perft 1`) trùng với core** trên các thế của ván ngẫu nhiên: 300 thế mỗi biến thể của catalog, 120 thế mỗi biến thể phủ quân, 6 240 thế trong 28 biến thể (22/12/2026, có `janggi`, `antichess`, `extinction`; ván `janggi` đi bước xếp quân ngẫu nhiên trước, không so); test đòi **≥ 1 000**. Nước thả Tốt chiếu hết của shogi được để riêng (FSF vẫn liệt kê nó khi đếm nước, core thì không; 8 thế trong lần chạy 20/12/2026). (Đã chạy thử 1 000/400 thế: 11 600 thế, khớp hết.)
- Độ khó: mức 1 là 100 ms với `Skill Level` 0, mức 4 có `Skill Level` 20; mức 1 chơi trọn ván `standard` với `random` mà không phải nhờ `alphabeta` (`the_weakest_level_still_plays_legal_moves`).
- Bot `fsf` (`Budget::Nodes(2000)`) cầm Trắng thắng `random` trên `standard`, `xiangqi`, `shogi-lite`, `crazyhouse`, `shogi`, `hill`, `janggi`, `antichess`, `extinction`, không lần nào phải nhờ `alphabeta` (`!fell_back()`).
- **Janggi qua engine** (`janggi_passes_and_facing_generals_reach_the_engine`, roadmap 29): ở thế hai Tướng đối mặt tập nước của FSF bằng của core (chỉ bỏ lượt và nước tách hai Tướng); sau khi một bên bỏ lượt, `before_the_pass` ra thế trước đó cùng `e2e2`, và tập nước FSF thấy sau `e2e2` bằng của core; bot `fsf` (5 000 nút) bỏ lượt ngay khi đối thủ vừa bỏ lượt mà mình hơn điểm, không phải nhờ `alphabeta`.
- Luật ngoài chiếu hết (`the_engine_wins_by_the_goal_the_last_check_and_a_drop`, roadmap 22): `fsf` bước vua lên đồi, chiếu lần thứ ba, chiếu hết bằng Xe thả.
- `the_brain_does_not_repeat_itself_into_a_perpetual_loss` (roadmap 24): bot `fsf` không đi lại nước sẽ làm nó thua vì chiếu mãi.
- Biến thể không chơi được (`ambush-fog`) bị từ chối trước khi chạy engine (lỗi nêu "mai phục").
- **Trong sương** (roadmap 41, `in_the_fog_the_engine_judges_what_the_bot_guesses`): trên `fog`, `fantasy-fog`, `xiangqi-fog`, `crazyhouse-fog`, `hill-fog`, `race-fog`, mọi bàn đoán đều được engine chấm; bot thứ hai chỉ được kể lại (`observe`, như khi mở ván đã lưu) có cùng niềm tin; `with_rating` bị từ chối. `config.rs` ghim đúng sáu biến thể đó. `a_judge_whose_engine_stops_has_nothing_more_to_say` (trong `judge.rs`): engine chết thì trả `None` và không bị hỏi nữa.
- **Hai bàn** (`the_engine_plays_both_tables_of_bughouse`, roadmap 48): bot ngồi hai ghế của một đội, đội nào cũng thắng `random` mà không phải nhờ `alphabeta`; bắt Vua ở cả hai bàn, đi tiếp khi đã bị chiếu hết, ăn quân đồng đội cần, không đổi quân đồng đội xin giữ. Bài so tập nước cũng chạy trên `bughouse`, để riêng các nước bỏ Vua cho đối thủ bắt (luật ở đây cho đi).
- `a_position_is_always_judged_the_same` (roadmap 40): chấm một thế, chấm vài thế khác rồi chấm lại thì cùng nước, cùng điểm, trên mọi biến thể dịch được.
- **Không rò rỉ** (chạy cả khi không có binary): view có ô sương thì `view_fen` trả lỗi, nên không gì của nó tới được engine.

Host (`crates/host/tests/host.rs`, cũng tự bỏ qua khi không có binary): host không có engine thì không liệt kê `fsf` và không bot nào có `variants`; có engine thì `alphabeta` vẫn đứng đầu và `fsf` có trong `variants` 20 biến thể trên, 6 biến thể trong sương và id các ván ghép từ menu, không trùng nhau; ván có mai phục, địa hình, bàn lục giác hay hàng Tốt bốc theo seed thì không có; `fsf_plays_the_games_of_the_menu` (roadmap 50): mở ván `classic` bàn 8x8, `shuffle` bàn 10x10 và `drops` bàn 8x8 với bot `fsf` rồi nhận nước đầu của nó; `fsf_sits_at_both_tables` (roadmap 48): nó ngồi cả ba ghế còn lại của `bughouse`; `NewGame` `ambush-fog` với `fsf` trả `Error` và không có ván nào bắt đầu; ván `fog` với `fsf` (roadmap 41) bắt đầu được, người chơi không thấy nước của bot; người cầm Đen trên `standard` nhận view ply 1, đi một nước thì nhận ply 3. `fsf_judges_the_variants_it_plays` (roadmap 40): phân tích `standard` do `fsf` chấm, hỏi lại ra cùng kết quả; biến thể nó không chơi được, hay host không có engine, thì `alphabeta` chấm.

## pikafish (`crates/pikafish/tests/`, roadmap 47)

Cần binary (`npm run setup:pikafish`); thiếu thì in "skipped" và qua, trừ khi đặt `FOG_CHESS_PIKAFISH_REQUIRED`.
- `only_xiangqi_is_accepted`: trong cả catalog chỉ `xiangqi` được nhận; cờ tướng của menu cũng được; sương, nguyên tử, janggi, cờ vua bị từ chối. `a_position_with_few_pieces_is_xiangqi`: thế cờ chỉ có vài loại quân vẫn là cờ tướng (lỗi tìm ra bằng e2e: tàn cuộc theo chủ đề không mở được với Pikafish).
- `the_engine_and_the_core_agree_on_legal_moves`: 600 thế của ván ngẫu nhiên, hai bên cùng tập nước.
- `every_level_plays_whole_games`, `the_game_is_followed_move_by_move`, `a_position_is_always_judged_the_same`.
- Engine hỏng: `a_broken_engine_leaves_the_game_to_alphabeta`, `an_engine_that_stopped_is_started_again`, `a_position_no_game_leads_to_is_refused_and_the_engine_goes_on`.
- Lib: mức sau mạnh hơn mức trước, may rủi chỉ trộn các nước gần bằng nhau, nước thắng hẳn không bị bỏ, file không phải bản phát hành thì không cài gì.

## stockfish (`crates/stockfish/tests/`)

Cần binary (`npm run setup:stockfish`); thiếu thì in "skipped" và qua, trừ khi đặt `FOG_CHESS_STOCKFISH_REQUIRED`.
- `only_chess_is_accepted`: trong cả catalog chỉ `standard` được nhận; cờ vua của menu và Chess960 cũng được; sương, nguyên tử, cờ tướng, bàn 10x10 bị từ chối.
- `the_view_becomes_a_fen_of_chess`: FEN lúc đầu, sau vài nước (ô bắt tốt qua đường, đếm 50 nước), quyền nhập thành kiểu Shredder ở Chess960; thế mà cờ vua không có bị từ chối.
- `the_engine_and_the_core_agree_on_legal_moves`: 600 thế của ván ngẫu nhiên trên `standard` và 4×150 thế Chess960, hai bên cùng tập nước (`go perft 1`); phải gặp cả chiếu, nhập thành, bắt tốt qua đường, phong cấp.
- `every_level_plays_whole_games` (ba mức thấp thắng `random`; ván chấp, ván từ menu, Chess960 chơi tới hết), `the_game_is_followed_move_by_move`, `a_position_is_always_judged_the_same`.
- Engine hỏng: `a_broken_engine_leaves_the_game_to_alphabeta`, `an_engine_that_stopped_is_started_again`, `a_position_the_engine_cannot_take_is_refused_and_the_engine_goes_on`.
- Lib: `the_board_after_a_move_is_that_of_the_core` (240 ván ngẫu nhiên: bàn do `Placement::after` tính trùng bàn của core, kể cả nhập thành hai kiểu), mức sau mạnh hơn mức trước, file không phải bản phát hành thì không cài gì, gói zip và tar tự dựng chỉ cho ra đúng file cần và không ghi ra ngoài thư mục; `the_program_of_another_system_is_put_in_place_without_being_started` (gói của Linux giải nén được trên Windows và ngược lại, không chạy thử; macOS báo lỗi rõ).
- `crates/fsf/tests/config.rs`, `only_chess_is_chess` (không cần engine): `is_chess` nhận `standard`, cờ vua của menu, Chess960, thế cờ thiếu quân; từ chối hơn 12 chế độ khác, bàn 10x10, và `standard` bị đổi một luật (bí là thua, lặp 5 lần, ăn Vua, ba lần chiếu).

Host (`crates/host/tests/stockfish.rs`, 6 test, cũng tự bỏ qua khi không có binary): `stockfish` có trong danh sách với `variants` đúng ba id, `alphabeta` vẫn đứng đầu, bảy biến thể khác và ba ván ghép khác bị từ chối; host không có engine thì không mời nó và vẫn chạy; nó chơi `standard`, cờ vua của menu, bốn thế Chess960, ván chấp Xe và Mã; chấm ván cờ vua (`by = "stockfish"`, hai lần cùng kết quả) và không chấm cờ tướng, nguyên tử; phòng học: bốn nước tốt nhất xếp theo điểm, chiếu hết một nước được đếm.

Vitest: `pikafish.test.ts` (bộ cài dùng chung báo dung lượng trong mọi trạng thái, dọn file tải dở tên cũ và mới; `stockfish.json` có đúng hai gói `universal` của tác giả, máy khác không có gói; lệnh có `engine` lạ bị từ chối; bản kèm trong gói được báo `ready` + `bundled`, không tải thêm và không gỡ được; `engineStanding` là `idle` khi gói có engine mà host không mời bot), `logic.test.ts` (Elo trên thẻ của `stockfish`, `isChessForStockfish`).
