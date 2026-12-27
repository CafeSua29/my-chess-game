# Bot

Mọi bot cài `trait Brain` và chỉ nhận `PlayerView` của bên nó (quy tắc bất biến số 4), nên chơi trong sương như người. Danh sách ở `chess_brain::AVAILABLE`; host thêm `fsf` khi có Fairy-Stockfish, rồi `stockfish` và `pikafish` khi có engine của chúng (bản đóng gói có sẵn cả hai). Giao diện chọn sẵn bot **đứng đầu** danh sách.

| id | Cách chơi |
|---|---|
| `alphabeta` | Tính trước nhiều nước; ở độ khó 4 (mặc định) nghĩ 500 ms (`PLAYER_TIME`), các mức khác ở mục "Độ khó". Trong sương nó nhớ quân địch thấy lần cuối, đoán phần bị che nhiều lần rồi chọn nước có kỳ vọng thắng trung bình cao nhất (mục "Trong sương"). Cờ úp thì nó chia thử các quân chưa lật nhiều lần (mục "Cờ úp"). |
| `greedy` | Ăn quân có giá trị cao nhất mà nó nhìn thấy (quân royal tính 1 000 000), cộng giá trị quân phong cấp; nước vào cổng tính theo quân ở đầu ra, nước `jump` theo quân bị nhảy qua; các nước bằng điểm thì chọn ngẫu nhiên theo seed. Nước vào đích (`[goal]`) tính như ăn vua; ở Benedict nó tính giá trị các quân nó thấy sẽ đổi phe. Nó không bước lên ô bẫy nếu quân đi đáng giá hơn thứ ăn được (roadmap 24). Nước thả quân và hành động không được cộng gì, nên chỉ được chọn khi bốc trúng giữa các nước bằng điểm. |
| `random` | Chọn ngẫu nhiên một nước hợp lệ. |
| `fsf` | Fairy-Stockfish (roadmap 05), chương trình riêng giấy phép GPL-3; ở độ khó 4 nghĩ 500 ms mỗi nước với sức mạnh tối đa. Chỉ có khi tìm thấy binary, và chỉ chơi các biến thể mà nó biểu diễn được (`BrainInfo.variants`): 17 biến thể không sương, và từ roadmap 41 thêm 6 biến thể trong sương, ở đó nó là `alphabeta` có FSF chấm thêm từng bàn đoán. Gặp lỗi giữa ván thì `alphabeta` chơi nốt. Xem [fsf.md](fsf.md). |
| `stockfish` | [Stockfish 19](stockfish.md) chính thức (27/12/2026), engine cờ vua mạnh nhất hiện nay, chương trình riêng giấy phép GPL-3. Có sẵn trong bản đóng gói từ 27/12/2026 (file chạy 103 MB). Chỉ chơi cờ vua không sương (`standard`, cờ vua ghép từ menu, Chess960). Ba mức thấp dùng mức Elo giới hạn của chính engine (`UCI_Elo` 1320, 1700, 2200); độ khó 4 nghĩ 0,5 giây, độ khó 5 nghĩ 1,5 giây mỗi nước với sức mạnh tối đa. |
| `pikafish` | [Pikafish](pikafish.md) (roadmap 47), engine cờ tướng mạnh nhất hiện nay, chương trình riêng. Có sẵn trong bản đóng gói từ 27/12/2026 (GPL-3, mạng chỉ dùng phi thương mại: bán game thì phải bỏ nó ra). Chỉ chơi `xiangqi` không sương; ở độ khó 4 nghĩ 0,5 giây, độ khó 5 nghĩ 1,5 giây mỗi nước với sức mạnh tối đa. |

Cùng seed thì `random` và `greedy` chơi giống hệt. `alphabeta` giới hạn theo thời gian nên có thể đi khác nhau giữa hai lần chạy; giới hạn theo số nút (`AlphaBetaBrain::with_limits(seed, Limits::nodes(n))`, `selfplay --nodes n`) thì tất định, test dùng cách này. Trong sương các lần đoán được chấm trên vài thread nhưng gộp theo thứ tự đoán, nên vẫn tất định.

## Độ khó

Roadmap 06. Giao diện cho chọn 5 mức (`chess_brain::LEVELS`), mặc định mức 4 (`DEFAULT_LEVEL`) là bot của các bản trước. Chỉ bot có `BrainInfo.levels = true` (`alphabeta`, `fsf`) đổi theo mức; `greedy` và `random` bỏ qua nó và giao diện ẩn ô chọn mức. Trên mức 5 còn mức 6 "Bất công" (`UNFAIR_LEVEL`, mục dưới). Mức nằm ngoài 1..6 → `Error` ở `NewGame`.

`alphabeta` (`alphabeta_level`): giới hạn tìm kiếm, và trong mỗi 1 000 nước bao nhiêu nước thay bằng một nước hợp lệ ngẫu nhiên (theo seed):

| Mức | Tên trên giao diện | Giới hạn | Nước bừa |
|---|---|---|---|
| 1 | Mới học | 400 nút | 40% |
| 2 | Dễ | 2 000 nút | 20% |
| 3 | Vừa | 150 ms | 5% |
| 4 | Khó | 500 ms | 0 |
| 5 | Rất khó | 1,5 s | 0 |

Đo bằng `selfplay --level-a <mức> --b greedy --seed 7` (15/12/2026, bản release):

| Mức | `open` đấu `greedy` | `fog` đấu `greedy` | đấu `random` |
|---|---|---|---|
| 1 | 77,0% (100 ván) | 42,0% (100 ván) | 99,0% `open`, 100% `fog` (100 ván) |
| 2 | 97,0% (100 ván) | 58,0% (100 ván) | |
| 3 | 96,0% (50 ván) | 96,0% (50 ván) | |
| 4 | xem mục "Kết quả đo" (100 ms đã thắng 99–100%) | 94,0% ở 96 000 nút/nước | |

`greedy` quá yếu để tách mức 2 và 3 ở bàn không sương; trong sương thì khác biệt rõ. Mức 1 thua `greedy` trong sương: dành cho người mới.

Mức 1 và 2 giới hạn theo số nút nên tất định với cùng seed (test `the_two_lowest_levels_play_legal_games_the_same_way_each_time`). Nước bừa là một nước bất kỳ trong `legal_moves` (kể cả mai phục hay dừng lượt). `fsf` dùng `Skill Level` của engine: [fsf.md](fsf.md), mục "Bot chơi thế nào".

Giao diện (roadmap 14) vẽ mỗi mức thành một thẻ có tên, Elo và một dòng mô tả. Elo trên thẻ là số đo ở mục dưới, làm tròn tới 50 và khác nhau theo bot (`levelElo` trong `app/src/renderer/src/logic.ts`); mức 6 ghi "???".

### Elo của các mức

Đo trên cờ vua thường (`standard`), bản release: `fsf` ngày 21/12/2026 (roadmap 24), `alphabeta` đo lại ngày 27/12/2026 sau khi tìm kiếm của nó đổi ([Tìm kiếm chọn lọc](#tìm-kiếm-chọn-lọc-27122026)):

```
cargo run --release -p chess-cli -- elo --bot alphabeta --level 3 --games 100 --start 1500 --seed 24 --verbose
```

Đối thủ là Fairy-Stockfish bị giới hạn sức (`UCI_LimitStrength`, `UCI_Elo` từ 500 tới 2850), nghĩ 100 ms/nước. Mỗi ván, đối thủ nhận mức Elo gần nhất với số ước lượng từ các ván trước; hai bên đổi màu luân phiên. Kết quả là Elo giải thích các ván đó tốt nhất (`arena::performance`), kèm khoảng tin cậy 95%.

| Bot | Mức | Elo đo được | Ván | Kết quả | Ghi trên thẻ | Bản trước (21/12/2026) |
|---|---|---|---|---|---|---|
| `alphabeta` | 1 | 806 ± 63 | 100 | +47 −41 =12 | ≈ 800 | 739 ± 65 |
| | 2 | 935 ± 66 | 100 | +48 −48 =4 | ≈ 950 | 880 ± 66 |
| | 3 | 1478 ± 69 | 100 | +56 −39 =5 | ≈ 1500 | 1412 ± 64 |
| | 4 | 1804 ± 72 | 80 | +27 −41 =12 | ≈ 1800 | 1770 ± 72 |
| | 5 | 1924 ± 83 | 60 | +21 −31 =8 | ≈ 1900 | 1880 ± 85 |
| `fsf` | 1 | 1216 ± 76 | 80 | +35 −41 =4 | ≈ 1200 | |
| | 2 | 1808 ± 73 | 80 | +34 −40 =6 | ≈ 1800 | |
| | 3 | 2366 ± 78 | 60 | +27 −21 =12 | ≈ 2350 | |
| | 4 | trên 2850 | 30 | +30 −0 =0 | > 2850 | |
| | 5 | trên 2850 | 30 | +30 −0 =0 | > 2850 | |
| `stockfish` | 1 | 1475 ± 89 | 60 | +35 −25 =0 | ≈ 1500 | |
| | 2 | 1960 ± 86 | 60 | +33 −23 =4 | ≈ 1950 | |
| | 3 | 2290 ± 89 | 60 | +21 −35 =4 | ≈ 2300 | |
| | 4, 5 | không đo được bằng thước này | | | > 2850 | |

`stockfish` đo ngày 27/12/2026 (`elo --bot stockfish --level N --games 60 --start 1300|1700|2200 --seed 24`), máy đang bận (ba phép đo và một trận chạy cùng lúc, cùng các chương trình khác của người dùng). Số trên thẻ cao hơn `UCI_Elo` đặt cho engine (1320, 1700, 2200) vì hai thang khác nhau: thước ở đây là thang `UCI_Elo` của Fairy-Stockfish. Mức 4 và 5 chơi hết sức: thước dừng ở 2850, và Stockfish thắng `fsf` hết sức 95,8% ([dưới](#stockfish-đấu-các-bot-khác)).

**Lần đo 27/12/2026 không so thẳng được với cột "Bản trước".** Máy bận hơn nhiều (tải 100%: chương trình khác của người dùng, và nhiều phép đo chạy cùng lúc), nên các mức nghĩ theo thời gian (3 tới 5) được ít nút hơn. Để so cho đúng, tìm kiếm cũ (trên core mới) được đo lại ngay sau đó trong cùng điều kiện, cùng seed:

| Mức | Tìm kiếm cũ, máy bận | Tìm kiếm mới, máy bận | Hơn |
|---|---|---|---|
| 3 | 1295 ± 65 (+47 −46 =7, 100 ván) | 1478 ± 69 | +183 |
| 4 | 1671 ± 72 (+37 −36 =7, 80 ván) | 1804 ± 72 | +133 |

Mức 1 và 2 giới hạn theo nút nên không phụ thuộc tải của máy; ở đó phần lớn sức chơi do tỉ lệ nước bừa quyết định, nên chỉ lên khoảng 60 điểm (trong sai số). Số trên thẻ là số đo trực tiếp của bản mới, làm tròn tới 50; trên máy rảnh mức 3 tới 5 mạnh hơn số đó.

Đọc số này thế nào:

- **Đây là thang của Fairy-Stockfish, không phải Elo giữa người với người** (chess.com, FIDE). Theo tài liệu của Stockfish, thang được định ở 60 giây mỗi ván cộng 0,6 giây mỗi nước; ở đây đối thủ chỉ nghĩ 100 ms nên có thể yếu hơn con số của nó, và Elo thật của bot khi đó thấp hơn số đo.
- `fsf` đo bằng chính engine của nó, nên số của `fsf` cho biết khoảng cách giữa các mức nhiều hơn là sức tuyệt đối.
- `fsf` mức 4 và 5 thắng hết 30 ván trước đối thủ mạnh nhất của thang, nên không có số, và phép đo này không cho biết mức nào mạnh hơn.
- `alphabeta` mức 4 và 5 chênh 120 điểm, gần bằng sai số gộp của hai số. Mức 1 và 2 cách nhau 129 điểm, mức 2 và 3 cách nhau 543 điểm: bậc thang không đều. Claude giữ nguyên giới hạn của các mức vì đổi thì bot ở từng mức sẽ mạnh yếu khác bản cũ; muốn đều hơn thì sửa `alphabeta_level` rồi đo lại.
- Mức 3 tới 5 của `alphabeta` và mọi mức của `fsf` nghĩ theo thời gian. Máy đo là i5-11400F; lần đo 21/12/2026 chạy ba phép đo song song trong lúc người dùng vẫn dùng máy (tải khoảng 40–55%), lần 27/12/2026 tải 100%; máy khác cho số khác.
- Đối thủ của lần đo 27/12/2026 là Fairy-Stockfish 14.0.1 XQ (bản trước: 14). Ở cờ vua thường bản này không dùng mạng NNUE; thang `UCI_Elo` của hai bản được coi là một, chưa đo riêng.
- **So với người** (roadmap 41): trang Thống kê đo được, khi người chơi ghi điểm của mình ở FIDE, chess.com hay lichess rồi chơi ván tính hạng ([club.md](club.md#hạng-thống-kê-thành-tích)). Chưa có số nào: cần người chơi thật.
- Bảng trên và số trên thẻ mức chỉ đo ở cờ vua thường. Trong sương chưa đo, vì Fairy-Stockfish không chơi được luật sương.

**Ở loại cờ khác** (roadmap 39, 24/12/2026, **tìm kiếm cũ**; chưa đo lại: bản mới thắng bản cũ 61% ở cờ tướng, 88% ở shogi, 98% ở crazyhouse, ngang ở makruk, xem [Tìm kiếm chọn lọc](#tìm-kiếm-chọn-lọc-27122026)), cùng cách đo, `alphabeta`, 40 ván mỗi ô:

| Loại cờ | Mức 2 | Mức 4 |
|---|---|---|
| Cờ vua (`standard`) | 883 ± 106 (đo lại để đối chứng) | 1770 ± 72 (bảng trên) |
| Cờ tướng (`xiangqi`) | 886 ± 105 (+20 −20 =0) | 1700 ± 104 (+19 −20 =1) |
| Shogi (`shogi`) | 792 ± 105 (+21 −19 =0) | 1507 ± 107 (+21 −19 =0) |
| Crazyhouse (`crazyhouse`) | 814 ± 104 (+20 −20 =0) | 1494 ± 106 (+19 −21 =0) |
| Makruk (`makruk`) | 1295 ± 82 (+15 −9 =16) | 2645 ± 85 (+18 −5 =17) |

- Cờ tướng ngang cờ vua. Hai loại cờ có thả quân (shogi, crazyhouse) thấp hơn cờ vua khoảng 260–280 điểm ở mức 4; ở mức 2 thì chênh lệch nằm trong sai số.
- **Số của Makruk không so được với các dòng khác.** Khoảng 40% số ván hòa, và mức 4 chỉ kém trần 2850 của thang khoảng 200 điểm, tức gần ngang đối thủ mạnh nhất với 100 ms/nước. Chưa rõ vì sao; có thể thang `UCI_Elo` không hợp với cờ này.
- Lúc đo, máy đang bận vì chương trình khác, nên tiến trình đo chạy ở độ ưu tiên cao. Phép đối chứng ở `standard` ra 883, lần đo lúc máy rảnh là 880.
- Lệnh: `chess-cli elo --variant <id> --bot alphabeta --level 2 --games 40 --start 850 --seed 24` (mức 4: `--start 1600`).

### Mức 6: Bất công

Roadmap 14, user yêu cầu: "dùng bot mạnh nhất mà game đang có, bot không bị sương mù che tầm nhìn (cái này giấu không cho user biết)". **Người chơi không được biết** bot ở mức này nhìn xuyên sương: giao diện chỉ ghi tên mức, Elo "???" và "Không nương tay, cũng chẳng công bằng"; thanh người chơi ghi `alphabeta` (hoặc `fsf`) cấp 6. Test vitest kiểm chữ trên thẻ mức 6 không nhắc tới sương hay tầm nhìn.

Host chọn bot (`Host::unfair_mind`), bỏ qua bot người chơi đã chọn:

| Biến thể | Bot |
|---|---|
| Có sương hoặc mai phục | `SeeingSearch` (dưới), 1,5 s/nước (`SEER_TIME`) |
| Cờ tướng không sương, đã cài Pikafish | `pikafish` ở mức 5 (roadmap 47) |
| Cờ vua không sương, đã cài Stockfish | `stockfish` ở mức 5 (27/12/2026) |
| Không sương, `fsf` chơi được | `fsf` ở mức 5 |
| Còn lại | `alphabeta` 3 s/nước (`UNFAIR_TIME`) |

**Bot nhìn xuyên sương** (`crates/brain/src/seer.rs`) là trait riêng `Seer`, **không phải `Brain`** (quy tắc bất biến 4 vẫn đúng: `Brain` chỉ nhận `PlayerView`). `Seer::choose_move(variant, &GameState)` thấy mọi quân, kể cả quân ẩn. `SeeingSearch` xáo trộn `state.legal_moves(variant)` theo seed (danh sách nước bên nó được phép, tính trên bàn bên đó tin, nên host nhận nước như của mọi bot) rồi chạy tìm kiếm alpha-beta (`search::search`) trên thế thật. Trong host nó nằm sau `game::Mind::Seer`; chỉ `solo_game` tạo nó, **phòng online không bao giờ có** (phòng không có bot). Ván nạp từ file lưu chơi lại nước của nó mà không cần `observe`.

Test `crates/brain/tests/seer.rs`: chỉ đi nước trong danh sách, cùng seed cùng ván (giới hạn nút) trên `ambush-fog` và `chaos-fog`; trên `fog`, cùng 2 000 nút mỗi nước, thắng `alphabeta` (chỉ thấy view) nhiều hơn gấp đôi số ván thua trong 8 ván. Test host `crates/host/tests/modes.rs`: mức 6 đi được trong sương, snapshot không có chữ `seer`, mức 7 bị từ chối.

Ván nạp từ file lưu chơi lại mọi nước với cùng bot, cấp và seed; bot `alphabeta` dựng lại trí nhớ trong sương bằng `Brain::observe` (view và nước nó đi), test `observing_its_own_moves_rebuilds_what_the_bot_remembers`.

## Đề nghị hòa

Roadmap 16 (`crates/brain/src/draw.rs`, `accepts_draw(variant, view)`). Bot `Brain` trả lời lời đề nghị hòa **chỉ từ view của nó**: đếm giá trị quân của mình và quân địch nó **thấy** (không tính quân royal).

- Nhận khi: nó không còn quân nào ngoài quân royal; hoặc nó kém ít nhất `ACCEPT_WHEN_BEHIND` = 150 (một quân nhẹ rưỡi); hoặc ván không sương đã qua `LONG_GAME` = 80 ply mà hai bên chênh nhau không quá `EVEN_MARGIN` = 50.
- Trong sương quân địch khuất không được đếm, nên bot dễ tưởng mình hơn và hay từ chối hơn (thà chơi tiếp còn hơn hòa nhầm). Ván đã kết thúc: không nhận.
- Ván hơn hai người (roadmap 17): mỗi bot trả lời riêng theo view của nó, đếm mọi người khác là địch; cần **mọi** bot còn trong ván nhận thì mới hòa (test `with_more_than_two_every_bot_answers_a_draw_at_once`).
- Mức 6 "Bất công" (`Seer`) và bot không phải `Brain` không bao giờ nhận hòa.
- Mỗi lượt người chơi chỉ đề nghị một lần (luật của host), nên không dò được bot bằng cách hỏi liên tục.

Test `crates/brain/tests/draw.rs` (từ chối thế ban đầu, nhận khi kém), `crates/host/tests/basics.rs` (bot từ chối thế cân bằng, nhận khi bị ăn nhiều quân, mức 6 không nhận).

## Phân tích sau ván

Roadmap 17 (`crates/host/src/analysis.rs`). Không phải bot `Brain`: host gọi thẳng tìm kiếm alpha-beta (`chess_brain::search::search`) trên `GameState` thật, vì chỉ chạy khi không còn gì để giấu ([fog.md](fog.md), mục "Phân tích"). Mỗi thế tốn `ANALYSIS_NODES` = 40 000 nút (giới hạn nút, không giới hạn giờ, nên cùng ván cùng kết quả trên mọi máy). Điểm theo bên đi, centipawn, kẹp trong ±10 000 (thắng/thua). Mức đánh giá: đúng nước tìm kiếm chọn là "hay nhất"; mất 0–50 tốt, 51–100 thiếu chính xác, 101–300 sai lầm, hơn 300 sai lầm nghiêm trọng (test `verdicts_follow_the_centipawns_lost`; cả quá trình: `the_analysis_judges_each_turn_and_the_board_tries_other_moves` trong `crates/host/tests/review.rs`). Ván dài 80 lượt tốn khoảng 81 lần tìm kiếm; giao diện hỏi 4 lượt một lần để hiện tiến độ.

Roadmap 40: biến thể mà Fairy-Stockfish chơi được thì engine đó chấm thay ([fsf.md](fsf.md#máy-phân-tích)), và giao diện nói máy nào đã chấm. Roadmap 47: cờ tướng do Pikafish chấm khi đã cài ([pikafish.md](pikafish.md#máy-chấm)). Từ 27/12/2026 cờ vua do Stockfish chấm khi đã cài ([stockfish.md](stockfish.md#máy-chấm)), trước Fairy-Stockfish.

Roadmap 32: ván hơn hai người cũng phân tích được. `chess_brain::search::weigh` tìm kiếm paranoid cho người đi, `eval::standing` tính phần hơn so với trung bình các đối thủ; điểm một thế = phần hơn đó + (điểm tìm kiếm − lượng giá tại chỗ). `weigh` tìm cả khi chỉ có một nước hợp lệ: `search` trả ngay nước đó với điểm 0, nên trước đây lượt chỉ có một nước bị chấm sai (cả ván hai người).

## Gợi ý

Roadmap 16 (`Match::hint`). Nút "Gợi ý" hỏi một bot `alphabeta` mới, 1 giây (`HINT_TIME`), seed = seed ván trộn với ply. Bot chỉ nhận view của người chơi: trước khi chọn nó `observe` lại mọi view người chơi đã nhận ở các lượt của họ (như khi nạp ván lưu), nên trong sương nó nhớ quân địch người chơi đã thấy, không hơn. Nước trả về luôn nằm trong `legal_moves` của người chơi.

Roadmap 35: response có thêm `chance`, khả năng thắng (0 tới 100) sau nước gợi ý theo chính bot đó (`AlphaBetaBrain::chance`): đổi từ điểm tìm kiếm ở ván không sương, trung bình các lần đoán ở ván sương, 100 khi tìm ra đường chiếu hết. Nó cũng chỉ dựa vào view của người chơi. Không có khi bot không tính trước (ván sương hơn hai người, chỉ có một nước).

Roadmap 39: response có thêm `others`, tối đa hai nước khác (`HINT_OTHERS`) gần tốt bằng nước đầu, mỗi nước kèm `chance` (`AlphaBetaBrain::ranked`). Thua nước tốt nhất quá 20 phần trăm (`NEARLY`) thì không nêu. Trong sương đó là kỳ vọng trung bình trên **cùng** các lần đoán, có sẵn sau khi chọn nước. Không sương thì tìm kiếm chỉ chấm đúng một nước, nên mỗi nước còn lại được tìm riêng, bằng một phần ba thời gian (`OTHERS_SHARE`): gợi ý mất khoảng 1,7 giây thay vì 1 giây. Ván hơn hai người không có, vì điểm của bot ở đó không phải khả năng thắng. Vẫn chỉ từ view: test `a_few_moves_are_ranked_from_the_view_alone` cho hai thế khác nhau trong sương mà cùng một view, câu trả lời giống hệt.

## Nhiều người chơi

Roadmap 15. Ván hơn hai người: mỗi ghế không phải người là một bot riêng (Cờ Tam Quốc, roadmap 19, cũng vậy: tìm kiếm paranoid đi qua được đường nối của bàn vì nó chỉ dùng movegen của core), cùng loại và cùng cấp với bot đã chọn, trừ ghế có bot riêng (`NewGame.bots`, roadmap 24); mức 6 thì ghế đó là một bot "Bất công"; ván hai người giữ seed cũ, ván nhiều người mỗi ghế một seed rút từ seed của ván. Host (`Match::play_bots`) cho bot đi lần lượt tới khi tới lượt một người thật; khi không còn người thật nào trong ván (bị loại, đầu hàng) thì host phân xử (`GameState::adjudicate`, [game.md](game.md#nhiều-người-chơi-bàn-nhiều-hình)).

- `random`, `greedy` chơi được ngay (chỉ đọc `legal_moves` và `cells`).
- `alphabeta` không sương: **tìm kiếm paranoid**: bên gốc (`Searcher.side`) chống lại mọi người khác như một liên minh. Điểm của một nút tính từ phía bên gốc rồi đổi dấu khi người đi không phải bên gốc (`allies()`); lượng giá `evaluate_for(variant, state, root)` = vật chất và vị trí của bên gốc trừ tổng của mọi đối thủ còn trong ván (không tính độ cơ động: đếm nước của mọi người quá đắt). Người bị loại không còn quân nên không tính.
- `alphabeta` trong sương với hơn hai người (roadmap 35): **đoán quân của từng đối thủ**. `Beliefs` (`belief.rs`) giữ một trí nhớ như mục "Trong sương" cho mỗi đối thủ; quân mình mất trong sương thì ghi cho bóng ma có khả năng nhất trong mọi đối thủ; ai bị loại thì quân của họ biến mất. Mỗi nước bot vẽ tối đa 48 bàn đoán (`MANY_GUESSES`; giới hạn nút thì 160 nút một bàn), mỗi bàn chấm mọi nước trên tối đa 4 thread. Điểm một nước (`among_many`) = lời của nước như `greedy` − giá trị quân đắt nhất của mình mà một địch ăn được sau nước đó (một nửa nếu mình ăn lại được; để Vua hở thì coi như thua) + một nửa giá trị quân đắt nhất mình dọa ăn (`THREAT_SHARE`; Vua tính 1 500). Hai số sau lấy trung bình trên các bàn đoán. Không chạy tìm kiếm nhiều tầng: roadmap 29 thử trên bàn nhìn thấy thì thắng ít hơn (bảng dưới). Mức 1 tới 3 cũng đi nước bừa ở đây.
- Phòng online nhiều người: các ghế không phải chủ phòng và khách (tới năm khách từ roadmap 24) là bot (`OpenRoom.bot`, `level`; mặc định `alphabeta` mức 3, không có mức 6 và `fsf`).

**Bot đấu bot với hơn hai người** (roadmap 29): `arena::play_match` (và `chess-cli selfplay`) cho A ngồi lần lượt từng ghế, B ngồi mọi ghế còn lại (mỗi ghế một bot riêng); ván thứ i thì A ngồi ghế `i % số người`. Phần công bằng của A là 1/số người: 33,3% với ba người. Ván hai người giữ nguyên seed và cách đổi màu cũ. Test `a_match_of_three_puts_a_in_every_seat` (`crates/brain/tests/brains.rs`): `greedy` đấu hai `random` ở `three-kingdoms-fog`, A ngồi đủ ba ghế, thắng ít nhất 8/12.

Đo ngày 22/12/2026 trên `three-kingdoms-fog`, A đấu hai `greedy`, 300 ván, seed 7, bản release, thời gian nghĩ mặc định (`selfplay --variant three-kingdoms-fog --a alphabeta --b greedy --games 300 --seed 7`):

| `alphabeta` trong sương, hơn hai người | Kết quả của A | Ply trung bình | Thời gian cả 300 ván |
|---|---|---|---|
| Chấm như `greedy` (dùng tới roadmap 31) | +83 −191 =26 | 121.3 | 4,2 s |
| Tìm kiếm paranoid trên bàn nhìn thấy (mọi bên khác là một liên minh) | +64 −198 =38 | 162.6 | 13 s |
| Tìm kiếm chỉ tính người đi kế tiếp | +75 −189 =36 | 154.6 | — |
| Đối chứng: `greedy` đấu hai `greedy` | +95 −181 =24 | — | — |

Phần công bằng là 100 ván thắng. Hai bản tìm kiếm thắng ít hơn và kéo ván dài hơn: trên bàn chỉ có những quân nhìn thấy, bot thấy đối thủ "an toàn" hơn thật nên chơi thủ, trong khi ba người thì ai ăn nhanh người đó lợi. Bản chấm như `greedy` cũng thua `greedy` thật (83 so với 95) trong sai số của 300 ván. Mạnh hơn nhiều ở đây cần các lần đoán cho từng đối thủ: xong ở roadmap 35, dưới.

Roadmap 32 (22/12/2026), cùng cách đo, các seed 20001, 30001, 40001, mỗi seed 2000 ván (6000 ván mỗi dòng):

| A đấu hai `greedy` | Kết quả của A | Tỉ lệ điểm |
|---|---|---|
| **Lời trừ phần bị ăn lại trên bàn nhìn thấy (`among_many`, dùng tới roadmap 34)** | +2040 −3511 =449 | 37,7% |
| Chấm như `greedy` (cách cũ) | +1904 −3663 =433 | 35,3% |
| Đối chứng: `greedy` | +1874 −3680 =446 | 34,9% |

Ba cách được thử trước đó trên 3000 ván khác (seed 1001): chỉ tránh để Vua hở (300 ván: không khác cách cũ), trừ cả quân bị ăn (37,0%), thêm phần ăn lại được (37,5%), cách cũ 35,1%. Cách thứ ba được chọn rồi mới đo 6000 ván trên. Phần hơn nhỏ (2,4 điểm phần trăm, sai số chuẩn khoảng 0,8) nhưng cả ba seed đều hơn.

Roadmap 35 (22/12/2026), `three-kingdoms-fog`, A đấu hai `greedy`, 2000 nút mỗi nước (12 bàn đoán). Ba seed 60 ván (20001, 30001, 40001), rồi ba seed 100 ván (50001, 60001, 70001):

| A | 180 ván đầu | 300 ván sau | Tỉ lệ điểm chung |
|---|---|---|---|
| Chỉ quân nhìn thấy (cách cũ) | +64 −103 =13 | — | 39,2% |
| Đoán quân từng đối thủ | +92 −83 =5 | +136 −155 =9 | 49,0% |
| Đoán, và một phần năm mối đe dọa | +106 −73 =1 | +186 −110 =4 | 61,4% |
| Đoán, và một phần ba mối đe dọa | — | +188 −103 =9 | 64,2% |
| **Đoán, và một nửa mối đe dọa (đang dùng)** | — | +194 −98 =8 | 66,0% |

Phần công bằng là 33,3%; sai số chuẩn khoảng 2,8 điểm với 300 ván. Có mối đe dọa thì hơn hẳn không có; ba mức của nó khác nhau trong sai số, chọn mức cao nhất. Bản đang dùng đo sau khi sửa lỗi bàn đoán đặt quân vào ô đang thấy là trống, các dòng khác đo trước đó. Bản đầu gọi `is_attacked` cho từng quân mình và từng đối thủ, chậm khoảng 13 lần; `movegen::takeable` đi mỗi quân địch một lần rồi trả mọi ô bị ăn được, chơi lại đúng các ván đó.

Test `crates/brain/tests/players.rs`: `alphabeta` (paranoid) thắng ít nhất 3/4 ván trước ba bot `random`; sáu bot trong sương chỉ đi nước hợp lệ; bot nhìn xuyên sương chơi ván bốn người. Trong sương với ba người (roadmap 35): cùng seed cùng ván dù chấm trên nhiều thread; hai ván mà đối thủ đi khác nhau ngoài tầm nhìn thì bot đi giống hệt; bàn đoán không bao giờ trái với những ô đang thấy, và ở thế đầu là đúng bàn thật; thắng ít nhất 5/12 ván trước hai `greedy`. Core: `what_can_be_taken_agrees_with_the_attack_tests` (`takeable` khớp `is_attacked` trên mọi biến thể).

## `alphabeta`

Code ở `crates/brain/src/`: `position.rs` (dựng thế), `search.rs` (tìm kiếm), `eval.rs` (lượng giá), `alphabeta.rs` (bot), `belief.rs` và `fog.rs` (trong sương, roadmap 03), `sight.rs` (dự phòng trong sương).

### Dựng thế từ view

`Position::from_view` dựng một `GameState` chỉ từ những gì view cho biết: quân trong `cells` (kể cả cờ `hidden` của quân mình đang mai phục), lưới ô `tiles`, `unmoved` thành cờ `moved`, `en_passant`, `halfmove_clock` (vắng thì coi là 0), `ply`, bên tới lượt. Sổ sách này chỉ đủ ở biến thể không sương, không mai phục (xem [fog.md](fog.md)); khi đó thế dựng lại **đúng bằng** thế thật: cùng nước hợp lệ, cùng khóa (test `a_view_without_fog_rebuilds_the_whole_position`).

Kỹ năng (roadmap 04, [pieces.md](pieces.md#kỹ-năng)): lượt đang dở (`view.continuation`) thành `GameState.pending`, nên thế dựng lại chỉ cho quân đó đi tiếp hoặc dừng. Quân bắt chước của mình lấy luật từ `view.copying` (`last_enemy` vắng thì coi là chưa thấy nước nào, đi bằng luật của chính nó); Mimic của địch được coi là đã thấy nước vừa đi của mình (quân đứng ở `my_last_landing`). Từ đó trở đi core tự cập nhật phần bắt chước sau mỗi nước trong cây tìm kiếm.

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
- **Cờ Tư Lệnh, nghĩ rất ngắn** (roadmap 30, dưới `HURRY`): các thread chia nhau các nước của lần đoán đầu theo thứ tự hứa hẹn trước (`hurry_order`): nước có máy bay bị bắn rơi ở ít lần đoán nhất, rồi nước `greedy` chấm cao nhất. Hết giờ thì giữ các nước đã chấm xong (`judge_until`), nước chưa tới lượt bị bỏ. Trước đó hết giờ là bỏ cả lần đoán: ở 100 ms trên máy bận, khoảng một nước trong năm rơi về bàn nhìn thấy. Số đo ở [mục roadmap 30](#cờ-tư-lệnh-roadmap-30).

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
- **Người chấm ở ngoài** (`trait Judge`, roadmap 41): một engine không biết sương là gì vẫn chấm được bàn đoán, vì trên đó không có gì bị che. Bot `fsf` cho mỗi thread một process Fairy-Stockfish; kỳ vọng thắng của mỗi nước trên mỗi bàn đoán là trung bình của điểm bot và điểm engine (`JUDGE_WEIGHT` = 50%). Nước engine không có điểm thì giữ điểm của bot; engine hỏng thì bot chơi như không có nó. `alphabeta` không dùng người chấm nào. Xem [fsf.md](fsf.md#trong-sương), số đo ở [mục dưới](#fairy-stockfish-chấm-các-bàn-đoán-roadmap-41).
- Không hiển thị "bot đang nghĩ X%" (user chốt 15/12/2026).

Giới hạn:

- Quân địch biến mất khỏi ô đang thấy: đã đi, hay nằm lại mai phục. Từ roadmap 39 bot tính cả hai khả năng (mục [Quân mai phục tại chỗ](#quân-mai-phục-tại-chỗ-roadmap-39)).
- `ROYAL_THREAT` coi việc tấn công quân royal của địch là gần như thắng, vì trong sương bên kia thường không thấy quân đang tấn công. Đúng với `greedy`; người chơi thấy quân đó thì sẽ tránh.
- Mỗi lần đoán chỉ nhìn một nước cộng các nước ăn quân; xa hơn chỉ có qua `DANGER` và `APPROACH`. Bot không suy luận về việc đối thủ đoán gì về mình (hướng Obscuro): roadmap 41 đã làm thử và đo, [bot yếu đi](#hướng-obscuro-roadmap-41-không-dùng) nên không dùng.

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

"Cờ vua úp trong sương" là `standard-facedown` thêm `fog = true`, thắng bằng ăn Vua, đo bằng một file biến thể tạm không để lại trong repo; luật giống `classic+facedown+fog`. 96 000 nút là mức đo của bảng [trong sương](#alphabeta-trong-sương-đấu-greedy-roadmap-03), ở đó `fog` được 94,0%.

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

Elo của mức 2 trên thang Fairy-Stockfish ([cách đo](#elo-của-các-mức)), 60 ván mỗi ô, seed 46, ba phép đo chạy cùng lúc trên một máy đang bận nên chỉ so được với nhau:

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

Fairy-Stockfish ở `bughouse`: thắng `alphabeta` (bản mới) 198–2 (99,0% ± 1,4; 200 ván, 100 ms một nước, `--opening 6`). Cách dịch luật và so với biến thể có sẵn của nó: [fsf.md](fsf.md#bughouse-roadmap-48).

### Tìm kiếm

`search(variant, root, moves, history, limits) -> SearchResult { best, score, depth, nodes }`:

- Negamax với alpha-beta, cửa sổ hẹp (PVS), đào sâu dần (iterative deepening). Thứ tự nước ở gốc trộn theo seed, nên các nước bằng điểm khác nhau giữa các ván; sau mỗi vòng, nước tốt nhất lên đầu.
- Quiescence ở lá: không bị chiếu thì "đứng yên" lấy điểm lượng giá rồi xét nước ăn quân và phong cấp (`movegen::captures_for`, trên bàn trần); bị chiếu thì xét mọi nước; sâu tối đa 8 nửa nước. Trong sương, nước ăn bằng dịch chuyển tới ô bên đi không thấy bị bỏ trước khi thử, vì engine sẽ từ chối nó (Wraith thấy trên bàn trần mọi quân địch cùng màu ô). Roadmap 22: khi **bắt buộc ăn** thì không có "đứng yên", chỉ xét các nước ăn; hai nửa nước đầu còn thử nước thường mà **ăn phụ** (rút lui, áp sát, kẹp, phối hợp; `ASIDE_DEPTH` = 2); ở Benedict không có nước ăn nào để xét.
- Bảng chuyển vị theo khóa Zobrist (`position_key`: quân, cờ `moved`, `hidden`, bên tới lượt, ô bắt qua đường; ở bản đồ có lịch địa hình, có bom, có quân phá ô hay để lại ô, có kho báu, cần gạt hay dòng chảy (`Variant::map_may_change`) thì thêm lưới ô, có lịch thì thêm số ply tới lần đổi kế tiếp; lượt đang dở (ô, số bước còn lại, có được dừng không, có đang ăn liên tiếp không); ở biến thể có quân bắt chước thì thêm phần bắt chước của hai bên). Mỗi mục ghi độ sâu, điểm, cận (đúng, cận dưới, cận trên) và nước tốt nhất; đầy 2^20 mục thì xóa hết.
- Sắp xếp nước: nước trong bảng chuyển vị, ăn quân theo MVV-LVA (quân royal là nạn nhân giá trị nhất; nước vào cổng tính theo quân ở đầu ra), phong cấp, hai nước killer của mỗi tầng, nước thường, cuối cùng là hành động mai phục. Nước **thả quân** (roadmap 22) cách vua địch tối đa 2 bước thì lên trước nước thường, còn lại xếp sau; từ nước thứ 7 của một nút (độ sâu ≥ 3) nước thả được thử nông hơn một tầng trước, hơn alpha mới tìm đủ sâu.
- **Ván thường** (`is_plain` trong `search.rs`, 27/12/2026): hai người, mỗi lượt một nước, không có gì bị che (sương, mai phục, quân úp), thắng bằng chiếu hết hay bắt quân royal, không bắt buộc ăn, không bỏ lượt, không vịt, không nổ (`atomic`), không hiệp đồng, không Benedict, hết nước không phải là thắng, bản đồ không đổi theo lịch và cổng không dời. Ở các ván đó tìm kiếm bớt xét những nhánh khó đổi kết quả; mọi ván khác tìm đủ như trước. Mỗi phần dưới đây được giữ vì bot thắng nhiều hơn khi có nó (mục [Tìm kiếm chọn lọc](#tìm-kiếm-chọn-lọc-27122026)):
  - **Bỏ lượt thử** (null move): ở nút cửa sổ hẹp, không bị chiếu, độ sâu ≥ 3 (`NULL_DEPTH`), lượng giá tại chỗ ≥ beta, và bên đi còn ít nhất 500 điểm (`NULL_ARMY`) quân không phải royal hay Tốt: cho đối thủ đi luôn và tìm nông hơn `2 + độ sâu / 4` tầng; vẫn ≥ beta thì cắt. Không bỏ lượt hai lần liền.
  - **Nước muộn tìm nông hơn** (LMR): từ độ sâu 3, nước thường (không ăn, không phong cấp, không thả quân, không chiếu, không đỡ chiếu) từ nước thứ 4 của nút được thử nông hơn 1 tầng, từ nước thứ 11 là 2 tầng, từ nước thứ 25 ở độ sâu ≥ 6 là 3 tầng (trên đường chính thì giảm ít hơn một tầng, nhưng ít nhất vẫn 1); hơn alpha thì tìm lại đủ sâu.
  - **Cắt khi đã hơn xa** (reverse futility): độ sâu ≤ 3, lượng giá tại chỗ trừ `120 × độ sâu` vẫn ≥ beta thì trả luôn lượng giá. **Razoring**: còn một tầng mà lượng giá cộng 300 vẫn ≤ alpha thì vào thẳng quiescence.
  - **Bị chiếu thì tìm thêm một tầng**, tới ply bằng hai lần độ sâu của vòng đang tìm (chuỗi chiếu có thể dài bằng cả ván).
  - **Quiescence kén nước ăn**: bỏ nước ăn mà giá trị quân bị ăn cộng 200 (`DELTA_MARGIN`) vẫn không đưa điểm lên tới alpha, và bỏ nước **ăn lỗ**: quân đi ăn đắt hơn quân bị ăn quá 50 điểm mà ô đó bị ăn lại được (`gives_more_than_it_takes`: đi thử nước trên bản sao bàn cờ rồi hỏi `movegen::is_attacked`). Trong cây chính, nước ăn lỗ xếp sau nước thường.
  - **Sinh nước không lọc chiếu** khi không bị chiếu (`GameState::moves_to_try`): hỏi từng nước xem có để quân royal bị chiếu không tốn hơn phần còn lại của nút; nước sai bị `apply` từ chối lúc thử.
  - **Lượng giá lười** (`evaluate_within`): khi điểm chưa tính độ cơ động đã cách cửa sổ quá 150 (`MOBILITY_MOST`, bằng chênh lệch 50 nước giữa hai bên, hiếm khi có) thì không đếm nước nữa. Điểm trả về khi đó chỉ dùng để biết nút nằm bên nào của cửa sổ.
- **Lượt nhiều bước**: nước mà sau đó vẫn là bên mình đi (`child.to_move == parent.to_move`) được tìm như mọi nước khác nhưng **không đảo dấu** điểm và cửa sổ; mỗi bước tốn một ply độ sâu. Hành động dừng lượt là một nước bình thường. Trong quiescence, khi đang có lượt dở mà được dừng thì "đứng yên" nghĩa là dừng lượt, và chỉ xét các bước ăn quân hoặc phong cấp của quân đang đi.
- **Nhiều nước mỗi lượt** (`moves_per_turn`, roadmap 20): lượt dở có `any_piece = true` (`Continuation.any_piece`, khóa bảng chuyển vị có cờ này), mọi quân của bên đó đi được nước tiếp và không có hành động dừng. Tìm kiếm dùng đúng cơ chế trên (không đảo dấu giữa hai nước của một lượt); trong quiescence "đứng yên" vẫn được tính như dừng lượt (một cận dưới: nước còn lại chỉ có lợi cho bên đi) và xét nước ăn, phong cấp của mọi quân. Roadmap 21 dùng cùng cơ chế cho `moves_by_side` (mỗi bên một số nước, như `monster`) và `progressive` (lượt thứ n có n nước, tối đa giới hạn của biến thể): số nước của lượt lấy từ `Variant::moves_in_turn(bên, ply)`.
- Hết ván trong cây: thắng là `MATE - ply` (thắng sớm hơn thì điểm cao hơn), thua là ngược lại, hòa là 0. **Lượt về của trận hai lượt** (roadmap 30): view có `earlier_points` (điểm hai bên mang từ lượt đi), `Limits::for_view` chép nó vào `Limits.earlier`, và hết ván hay lặp thế trong cây được chấm theo **tổng điểm cả trận** (điểm mang sang cộng `GameState::match_points`) thay cho kết quả ván này. Test `the_last_game_of_a_match_is_played_for_the_total`: bắt được Tư lệnh (200 điểm) mà vẫn thua trận thì bot không bắt, đánh tiếp để ăn thêm quân. `MATE = 1 000 000`. Thế lặp lại trong cây là 0, riêng ở biến thể có `[perpetual]` (roadmap 24) thì bên đang bị chiếu được 2 000 (`PERPETUAL_CHECK`): chiếu mãi là đường thua của bên chiếu, nhưng chuỗi chiếu còn có thể dừng nên chưa tính là thắng hẳn.
- Giới hạn: `Limits::nodes(n)` (tất định) hoặc `Limits::time(d)`. Theo thời gian thì không mở vòng mới khi đã dùng quá nửa thời gian. Vòng dở dang vẫn được dùng nếu nước tốt nhất của vòng trước đã tính xong ở vòng này.
- Không có bộ sinh nước riêng (bitboard): tìm kiếm gọi thẳng `GameState::legal_moves` (hay `moves_to_try`) và `apply` của core, nên luật của bot luôn khớp với luật của ván và với perft, kể cả bản đồ, cổng, vùng, mai phục và mọi kiểu nước.

### Lượng giá

`evaluate(variant, state)`, theo centipawn, từ phía bên tới lượt. Chỉ dùng dữ liệu của quân (`value`, `royal`, `promotes_to`) và hình học bàn cờ, không xét id quân:

- Vật chất: tổng `value` của các quân không phải royal.
- Vị trí: tối đa +12 cho quân đứng giữa bàn, giảm dần về mép.
- Quân có `promotes_to` được cộng theo bình phương số hàng đã tiến (`6 × tiến² / (cao − 1)`).
- Độ cơ động: `3 ×` (số nước thô của mình − của địch), đếm bằng `movegen::mobility`. Đây là phần đắt nhất của lượng giá, nên được tính sau cùng; ở ván thường tìm kiếm bỏ qua nó khi nó khó đổi được kết quả của nút (mục "Tìm kiếm", lượng giá lười).
- Dồn vua: khi hơn từ 250 điểm vật chất, bên hơn được cộng điểm khi quân royal của địch ở gần mép và quân royal của mình ở gần nó, để biến ưu thế thành chiếu hết.
- Chiếu n lần (`checks_to_win`, roadmap 21): mỗi bên được cộng `CHECK_GIVEN × n²` (`CHECK_GIVEN` = 120) với n là số lần bên đó đã chiếu, nên lần chiếu cuối đáng giá hơn một quân. Khóa bảng chuyển vị (`position_key`) gồm số lần chiếu khi biến thể có luật này, và thế dựng từ view lấy số đó từ `view.checks`. Test `alphabeta_gives_the_winning_check_over_a_capture`: còn một lần chiếu nữa là thắng thì bot chiếu thay vì ăn Hậu.
- Quân trong tay (`[drops]`, roadmap 22): tính đúng `value`, như quân trên bàn. Khóa bảng chuyển vị gồm cả tay và loại gốc của quân đã phong. Đề nghị hòa cũng tính quân trong tay.
- Đích (`[goal]`, roadmap 22): quân thắng bằng đích được cộng `GOAL_NEAR` (150) chia cho khoảng cách tới đích tính bằng bước vua. Với quân royal, phần cộng nhân với `(3 000 − vật chất địch) / 3 000` (tối thiểu 0): vua chỉ ra khỏi nhà khi quân địch đã vơi. Không có hệ số này thì bot thua nhiều hơn (mục "Luật của roadmap 22" trong kết quả đo). `evaluate_fog` cũng cộng hai khoản này.

- Cờ Tư Lệnh (roadmap 23): quân được chở tính đủ `value` như trên bàn (`Variant::piece_value`); khóa bảng chuyển vị gồm quân được chở, quân nào đã đi trong lượt đang dở. Thắng bằng diệt hết một binh chủng nằm trong cây tìm kiếm. Đổ quân là lượt nhiều bước: không đảo dấu điểm. Từ roadmap 27:
  - **Quân sắp hết**: còn một quân của một binh chủng không được để mất hết (`[[losses]]`: tàu, máy bay, lục quân) thì trừ 300, còn hai thì trừ 150 (`SCARCE`), ngoài giá trị quân. Trước đó bot tiêu con tàu hay máy bay thứ nhất như quân thường rồi thua ván cùng với quân thứ hai. Test `the_last_pieces_of_a_group_are_worth_more`.
  - **Không đếm nước** (`MOBILITY`) ở biến thể có luật hiệp đồng: đếm hơn trăm nước tốn phần lớn thời gian của một thế, và bot nhìn xa hơn thay vào đó thì thắng nhiều hơn.
  - **Nước thường đứng sau** 6 nước đầu được thử nông hơn một tầng trước (như nước thả quân), hơn alpha mới tìm đủ sâu.
  - **Tư lệnh hở** (roadmap 30): mỗi quân địch đứng gần Tư lệnh của mình trong tầm ăn xa nhất của nó cộng một ô (khoảng cách Chebyshev, xét mọi quân trong nhóm; nước trượt không giới hạn tính cả bàn) trừ 40 (`EXPOSED`); quân mình quanh Tư lệnh địch thì cộng như thế. Không sương thì mạnh hơn (57,7%); trong sương, nơi nó chạy trên các lần đoán, thì ngang (51,7%).

### Tốc độ

Bản release, 1 giây mỗi nước, thế ban đầu: `standard` khoảng 38 000 nút/giây (xong độ sâu 5), `open` 120 000 (độ sâu 6), `xiangqi` 33 000 (độ sâu 4), `bestiary-12` 51 000 (độ sâu 3). Phần lớn thời gian nằm ở việc sinh nước hợp lệ của core (lọc chiếu) và tính độ cơ động.

Các số trên đo trước 27/12/2026. Từ đó ở ván thường tìm kiếm không lọc chiếu khi sinh nước và ít khi đếm độ cơ động, nên phần lớn thời gian của một nút nằm ở `GameState::apply` (khoảng 13 µs ở thế giữa ván cờ vua; `evaluate` đủ 9 µs, `legal_moves` 143 µs, `in_check` 2 µs). Số nút mỗi giây không đổi nhiều (khoảng 40 000 trên máy rảnh), nhưng cùng số nút thì tới sâu hơn: độ sâu 6 cần ít nút hơn gần 12 lần ([Tìm kiếm chọn lọc](#tìm-kiếm-chọn-lọc-27122026)).

Trong sương, ở thế `fog` sau `e2e4 e7e5 g1f3 b8c6 f1c4 g8f6 d2d3` (lượt Đen, máy đo đang bận việc khác): 100 ms/nước cho khoảng 35–37 lần đoán và dùng khoảng 84 ms; 500 ms cho 137–193 lần đoán và dùng khoảng 410 ms. Phần tốn nhất của mỗi lần đoán là triển vọng (`DANGER`, `APPROACH`): trước khi có `movegen::threats` (đi thử từng nước của địch rồi gọi `is_attacked`), mỗi nước chỉ kịp 5–15 lần đoán và vượt giờ.

Trên `dungeon-fog` (10x10, quân hầm ngục), trước ngày 16/12/2026 một lần đoán tốn 130–210 ms, quá 80 ms của 4 thread khi chơi 100 ms/nước: 54% số nước không xong lần đoán nào và rơi về bàn nhìn thấy (`sight`, sức ngang `greedy`), các nước còn lại trung bình 3,4 lần đoán (`fog`: khoảng 41). Số nút mỗi lần đoán không lớn (100–1 500) nhưng mỗi nút đắt. Các chỗ đã sửa, không đổi nước nào bot chọn (đo theo nút cho ra từng ván giống hệt trước, xem [history/quan-game-khac.md](../history/quan-game-khac.md)):

- `apply` trong biến thể sương có quân dịch chuyển hoặc hào quang tính tầm nhìn đầy đủ hai lần mỗi nước để lấy mặt nạ ô không thấy; nay mặt nạ tính lười, chỉ khi cần (46 µs → 3–7 µs mỗi `apply`).
- Quiescence sinh nước ăn bằng `movegen::captures_for` (chỉ đi các luật ăn được) và bỏ trước nước ăn bằng dịch chuyển tới ô không thấy: Wraith thấy trên bàn trần mọi quân địch cùng màu ô, và mỗi nước như vậy từng bị một lần `apply` đắt từ chối.
- Cách nghĩ dự phòng trên bàn nhìn thấy (`sight`) không bị giới hạn nút hay giờ chặn. Khi nhiều quân ăn được nhau, nó mất tới vài giây mỗi nước. Từ 22/12/2026 nó xét nước ăn quân giá trị nhất trước và dừng khi nước đang xét không thể hơn nước tốt nhất: một ván 89 ply ở 1 000 nút/nước từ 81 s còn 6 s, và 268 ván trên 10 biến thể sương (800 nút/nước) có kết quả và số ply từng ván giống hệt trước.
- `is_attacked` bỏ qua quân ở xa hơn tầm ăn của nó (`Variant::capture_reach`), và `threats` chỉ tính lại khi quân vừa đi đứng trên đường của một quân đang tấn công (`threats` 336 µs → 50–95 µs ở thế giữa ván).

## Kết quả đo

Đo bằng `chess-cli selfplay --a <A> --b <B> --games <n> --variant <id> --seed 1`, bản release, đổi màu luân phiên. `--opening N` (roadmap 32) bốc ngẫu nhiên N nước đầu, mỗi khai cuộc chơi một lần ở mỗi ghế: hai bot giới hạn theo nút hầu như không đổi nước, nên nhiều ván từ cùng thế đầu nói ít hơn số ván của nó. Mục tiêu của roadmap 02: `alphabeta` thắng `greedy` ≥ 95% trong 200 ván ở 100 ms/nước.

### `alphabeta` (100 ms/nước) đấu `greedy`

Không sương (mục tiêu của roadmap 02):

| Biến thể | Kết quả | Tỉ lệ điểm | Ply trung bình |
|---|---|---|---|
| `standard` | +200 −0 =0 | 100% | 33.4 |
| `open` | +200 −0 =0 | 100% | 15.2 |
| `xiangqi` | +200 −0 =0 | 100% | 30.5 |
| `shogi-lite` | +200 −0 =0 | 100% | 64.6 |
| `capablanca` | +200 −0 =0 | 100% | 26.2 |
| `shatranj` | +200 −0 =0 | 100% | 63.4 |
| `makruk` | +197 −0 =3 | 99.2% | 65.5 |
| `courier` | +200 −0 =0 | 100% | 72.0 |
| `bestiary-12` | +200 −0 =0 | 100% | 9.8 |
| `chaos-10` | +200 −0 =0 | 100% | 26.0 |
| `dungeon-12` | +197 −2 =1 | 98.8% | 40.0 |

`chaos-10` và `dungeon-12` đo lại ngày 16/12/2026, sau khi thêm quân hầm ngục (trước đó `chaos-10` được +197 −3 =0, 98,5%, 26,7 ply). Mỗi biến thể chạy 3 tiến trình song song với seed 1, 2, 3 (68 + 66 + 66 ván), vì một tiến trình 200 ván mất gần một giờ. Trong `dungeon-12` có một ván `alphabeta` thua sau 8 ply; chạy thêm 60 ván với giới hạn 20 000 nút thì không ván nào thua trong 24 ply đầu, nên Claude coi đó là một lần tìm kiếm 100 ms trên bàn 12x12 không đủ sâu, không phải lỗi luật.

`checkers-10` sau khi bật bắt buộc ăn và ăn liên tiếp (roadmap 12, 16/12/2026): +10 −0 =0 (100%, 51,3 ply trung bình) trong 10 ván, 100 ms/nước. Số ván ít, chỉ để chắc bot chơi được luật mới: chuỗi ăn là lượt nhiều nước, tìm kiếm không đảo dấu khi vẫn tới lượt mình.

### Tìm kiếm chọn lọc (27/12/2026)

User yêu cầu `alphabeta` mạnh nhất có thể. Tìm kiếm của ván thường (mục [Tìm kiếm](#tìm-kiếm)) được thêm từng phần, mỗi phần là một công tắc tạm trong cùng một file chạy, rồi bản bật đấu bản tắt: `selfplay --a alphabeta --b alphabeta --opening 6`, đổi màu, trên `standard` nếu không ghi khác. Máy đo bận suốt (chương trình khác và nhiều phép đo chạy cùng lúc, tải 50–100%), nên "100 ms" ở đây được ít nút hơn trên máy rảnh; hai bên chịu như nhau. 80 ván thì sai số chuẩn khoảng 5 điểm phần trăm, 40 ván khoảng 7. Công tắc và công cụ đo đã gỡ khỏi repo.

**Bản đang dùng đấu bản trước đó** (cùng core):

| Biến thể | Nghĩ mỗi nước | Ván | Kết quả của bản mới | Tỉ lệ điểm |
|---|---|---|---|---|
| `standard` | 100 ms | 80 | +45 −25 =10 | **62,5%** |
| `standard` | 500 ms | 40 | +26 −11 =3 | **68,8%** |
| `xiangqi` | 100 ms | 40 | +22 −13 =5 | 61,3% |
| `shogi` | 100 ms | 40 | +35 −5 =0 | **87,5%** |
| `crazyhouse` | 100 ms | 40 | +39 −1 =0 | **97,5%** |
| `capablanca` | 100 ms | 40 | +34 −6 =0 | **85,0%** |
| `makruk` | 100 ms | 40 | +7 −7 =26 | 50,0% |
| `chaos-10` | 100 ms | 40 | +21 −18 =1 | 53,8% |

- Để xong độ sâu 6 trên 10 thế giữa ván của cờ vua, bản cũ duyệt 5 446 091 nút, bản mới 459 061 (ít hơn gần 12 lần).
- Cờ có thả quân và bàn rộng lợi nhiều nhất: ở đó mỗi nút có nhiều nước, nên bỏ được nhiều nhánh, và tìm thêm một tầng khi bị chiếu thấy được các đòn chiếu hết bằng quân thả.
- `makruk` phần lớn hòa (26 trên 40 ván), `chaos-10` (quân có kỹ năng, thắng bằng bắt Vua) hơn trong sai số: không yếu đi, chưa thấy mạnh lên.
- Bản có thêm LMP (đã bỏ, bảng dưới) cũng thắng bản cũ ở 500 ms: +24 −11 =5 và +22 −11 =7 (65,0% trong 80 ván).

**Từng phần**, bản có phần đó đấu bản không có (các phần khác giữ nguyên):

| Phần | Ván | Tỉ lệ điểm của bản có nó | Quyết định |
|---|---|---|---|
| Cả bộ đầu tiên (bỏ lượt thử, LMR, reverse futility, razoring, delta, nối dài khi bị chiếu, history, LMP), 5 000 nút mỗi nước | 200 | 56%, 68%, 61%, 70% (bốn seed) | — |
| Bỏ lượt thử | 60 | 53,3% | giữ |
| LMR | 60 | 53,3% | giữ |
| Nối dài khi bị chiếu | 60 | 59,2% | giữ |
| Reverse futility | 80 | 56,9% | giữ |
| Razoring | 80 | 53,8% | giữ |
| Delta trong quiescence | 80 | 55,6% | giữ |
| Bỏ nước ăn lỗ trong quiescence | 160; `xiangqi` 80 | 56,9% và 56,9%; `xiangqi` 58,8% | giữ |
| Nước ăn lỗ xếp sau nước thường | 80 | 52,5% (+37 −33 =10); bớt 11% số nút tới độ sâu 6 | giữ |
| Sinh nước không lọc chiếu | 60 | 49,2% | giữ: cây tìm kiếm y hệt, mỗi nút rẻ hơn |
| Lượng giá lười | 60 | 50,8% | giữ: mỗi nút rẻ hơn |
| History (xếp nước thường theo số lần nó cắt được nhánh) | 240 | 41,9%, 53,8%, 52,5% | **bỏ**: ngang, và cần thêm 25% số nút để xong độ sâu 6 |
| LMP (bỏ hẳn nước thường đứng cuối ở hai tầng cuối) | 240 | 45,6%, 45,6%, 41,9% | **bỏ**, dù bớt 30% số nút |
| Tìm nông hơn khi bảng chuyển vị không có nước (IIR), 5 000 nút | 100 | 55%, 41% | **bỏ** |
| Futility (bỏ nước thường khi đã kém xa ở hai tầng cuối) | 80 | 45,0% | **bỏ** |
| Luôn mở vòng tìm mới dù đã quá nửa giờ | 80 | 43,8% | **bỏ** |
| Bốn luồng chung một bảng chuyển vị (lazy SMP), 200 ms | 60 | 50,0% (+25 −25 =10) | **bỏ** |

Riêng từng phần thì ít phần vượt được sai số của 60–80 ván; cả bộ thì vượt xa. Hai bài học: số nút tới một độ sâu giảm không có nghĩa là thắng nhiều hơn (history, LMP), và bản bốn luồng không hơn khi máy đang bận, lại làm bot hết tất định, nên tìm kiếm vẫn một luồng.

**Tốc độ core** (đi kèm, không đổi luật): `GameState::has_legal_move` dừng ở nước hợp lệ đầu tiên thay vì dựng cả danh sách (mỗi `apply` ở cờ có chiếu hết nhanh hơn khoảng 17%).

### `alphabeta` trong sương đấu `greedy` (roadmap 03)

Đo bằng `--nodes 96000` (48 lần đoán mỗi nước, khoảng 100 ms trên máy rảnh), không theo thời gian: máy đo đang chạy việc khác (tới 100% CPU), nên đo theo thời gian thì số lần đoán mỗi nước đổi theo lúc và kết quả không tái hiện được. Mục tiêu của roadmap 03: ≥ 90% trên `fog` và `fantasy-fog`. Cột cuối là kết quả trước roadmap 03 (100 ms/nước, bàn nhìn thấy, 200 ván).

| Biến thể | Số ván | Kết quả | Tỉ lệ điểm | Ply trung bình | Trước roadmap 03 |
|---|---|---|---|---|---|
| `fog` | 200 | +188 −12 =0 | 94.0% | 27.4 | 69.5% |
| `fantasy-fog` | 200 | +191 −9 =0 | 95.5% | 24.9 | 51.5% |
| `ambush-fog` | 200 | +195 −5 =0 | 97.5% | 24.6 | 63.0% |
| `rocks-fog` | 200 | +191 −9 =0 | 95.5% | 28.8 | 55.5% |
| `quake-fog` | 200 | +171 −29 =0 | 85.5% | 35.1 | 55.5% |
| `xiangqi-fog` | 200 | +197 −3 =0 | 98.5% | 11.2 | 53.0% |
| `river-10` | 100 | +96 −4 =0 | 96.0% | 64.7 | 54.5% |
| `wild-12` | 100 | +96 −4 =0 | 96.0% | 41.9 | 48.0% |
| `mythic-fog` | 40 | +39 −1 =0 | 97.5% | 44.9 | 70.0% |
| `chaos-fog` | 40 | +40 −0 =0 | 100% | 30.4 | 61.5% |
| `dungeon-fog` | 40 | +39 −1 =0 | 97.5% | 95.4 | — |
| `mega-16` | 20 | +19 −0 =1 | 97.5% | 211.2 | 53.5% |

Cả bảng đo lại ngày 16/12/2026, sau khi sửa tốc độ lần đoán và thêm hai luật trong sương (tin có quân ở ô chặn nước, phạt nước đi lại từ cùng một cảnh). So với lần đo trước: cùng số thắng thua ở `fog`, `ambush-fog`, `quake-fog`, `xiangqi-fog`, `river-10`, `chaos-fog`; `fantasy-fog` kém 1 ván (+192 −8), `rocks-fog` hơn 1 ván (+190 −10), `wild-12` hơn 2 ván (+94 −6), `mega-16` hơn 1 ván (+18 −1 =1). Ván thường ngắn hơn (`chaos-fog` 37,0 → 30,4 ply, `wild-12` 48,5 → 41,9). Trên `fog` chỉ 8/200 ván khác trước, đều là ván thắng dài. `mythic-fog` trước đó +37 −3 =0 (92,5%), nhưng luật Marcher và Chimera đã đổi ngày 15/12/2026 nên không so thẳng được. Ván hòa của `mega-16` là hết 800 ply trên bàn 16x16; chưa xem kỹ.

`dungeon-fog` (thêm ngày 16/12/2026) lúc đầu chỉ được **70,0%** ở 100 ms/nước (+28 −12 =0, 40 ván, 750 s). Hai nguyên nhân: lần đoán quá chậm (mục "Tốc độ": 54% số nước rơi về bàn nhìn thấy) và vòng lặp tới hết 400 ply (mục "Không đi vòng tròn" và niềm tin về ô chặn nước). Sửa tốc độ xong, theo nút được +36 −0 =4 (95,0%; cả 4 ván hòa là vòng lặp); thêm hai luật trong sương thì được +39 −1 =0 như trong bảng. Ở 100 ms/nước, khi máy bận khoảng 85% vì chương trình khác: **+39 −1 =0, 97,5%**, 117,6 ply trung bình, 260 s; 15% số nước còn rơi về bàn nhìn thấy, trung bình 8,7 lần đoán mỗi nước (`fog` cùng lúc: 0% và 47,5).

Bàn lớn và `chaos-fog` chạy chậm nên đo ít ván hơn. `quake-fog` thấp nhất trong bảng; Claude chưa tìm hiểu nguyên nhân. Các bản thử trước khi chốt cách gộp điểm (gộp centipawn chỉ được 86–90,5% trên `fog`): [history/03-bot-trong-suong.md](../history/03-bot-trong-suong.md), mục "Số đo".

### `fsf` đấu `alphabeta` (roadmap 05)

`selfplay --a fsf --b alphabeta --games 20 --movetime 200 --seed 5` (200 ms/nước cho cả hai), 20 ván mỗi biến thể, đổi màu luân phiên. Máy đo đang chạy việc khác cùng lúc (build, test). Chỉ đo 8 biến thể `fsf` chơi được.

| Biến thể | Kết quả | Tỉ lệ điểm | Ply trung bình |
|---|---|---|---|
| `standard` | +20 −0 =0 | 100% | 50.0 |
| `open` | +20 −0 =0 | 100% | 61.2 |
| `capablanca` | +20 −0 =0 | 100% | 50.6 |
| `xiangqi` | +20 −0 =0 | 100% | 50.4 |
| `courier` | +19 −0 =1 | 97.5% | 118.7 |
| `shogi-lite` | +19 −0 =1 | 97.5% | 94.9 |
| `shatranj` | +17 −0 =3 | 92.5% | 95.6 |
| `makruk` | +14 −0 =6 | 85.0% | 164.3 |

`fsf` không thua ván nào (149 thắng, 11 hòa trong 160 ván). Hòa có ở `makruk`, `shatranj`, `courier`, `shogi-lite`; Claude chưa xem lý do hòa của từng ván. Hai nguyên nhân có thể: ba biến thể đầu có quân yếu (Ferz, Alfil, bia) nên khó dồn vua; FSF không biết lịch sử nước (không biết thế nào sắp lặp ba lần) và đếm 50 nước khác core (mục "Thông tin không gửi cho FSF" ở [fsf.md](fsf.md)).

### `pikafish` đấu các bot khác (roadmap 47)

Đo ngày 25–26/12/2026 trên `xiangqi`, `selfplay --opening 4` (bốn nước đầu ngẫu nhiên), đổi màu luân phiên, mỗi bot nghĩ như trong app.

| Trận | Điểm | Ván |
|---|---|---|
| `pikafish` 1 – `alphabeta` 1 | 68,8% | 24 |
| `pikafish` 1 – `alphabeta` 3 | 8,3% | 24 |
| `pikafish` 2 – `alphabeta` 3 | 52,5% | 20 |
| `pikafish` 2 – `alphabeta` 4 | 33,3% | 12 |
| `pikafish` 3 – `alphabeta` 4 | 100% | 12 |
| `pikafish` 3 – `fsf` 3 | 75% | 12 |
| `pikafish` 4 – `pikafish` 3 | 100% | 8 |
| `pikafish` 4 – `fsf` 4 | 100% | 6 |
| `pikafish` 5 – `pikafish` 4 | 75% (+3 −0 =3) | 6 |

- Mỗi mức mạnh hơn mức dưới. Số ván ít, đủ để xếp bậc, không đủ để biết chênh bao nhiêu.
- Số Elo ghi trên thẻ mức (≈ 900, ≈ 1450, ≈ 2500, rồi > 2850) **suy ra** từ các trận này và Elo của đối thủ ở bảng trên, không đo trực tiếp: thang `UCI_Elo` là của Fairy-Stockfish.
- Ở mức 4, Pikafish thắng cả 6 ván trước `fsf` mức 4, hai bên cùng 0,5 giây mỗi nước.
- **Các dòng có `fsf` ở bảng trên đo với Fairy-Stockfish 14.** Từ 27/12/2026 bot `fsf` là bản 14.0.1 XQ, chấm cờ tướng bằng mạng NNUE ([fsf.md](fsf.md#cờ-tướng-bản-1401-xq)). Đo lại cùng lệnh, seed 7, máy đang bận:

| Trận (FSF 14.0.1 XQ) | Điểm của `pikafish` | Ván |
|---|---|---|
| `pikafish` 3 – `fsf` 3 | 29,2% (+3 −8 =1) | 12 |
| `pikafish` 4 – `fsf` 4 | 91,7% (+5 −0 =1) | 6 |

- `fsf` mức 3 ở cờ tướng nay thắng `pikafish` mức 3 (trước thua 25–75): mức 3 của `fsf` chỉ giảm `Skill Level`, vẫn dùng mạng NNUE. Ở sức mạnh tối đa Pikafish vẫn hơn hẳn. Số Elo trên thẻ của hai bot không đổi: thẻ của `fsf` đo ở cờ vua thường, nơi bản mới không có mạng NNUE (chưa đo lại với bản mới), thẻ của `pikafish` suy ra từ các trận với bản cũ.

### `stockfish` đấu các bot khác

Đo ngày 27/12/2026 trên `standard`, bản release, máy đang bận.

| Trận | Điểm của `stockfish` | Ván | Lệnh |
|---|---|---|---|
| `stockfish` 4 – `fsf` 4 | **95,8%** (+11 −0 =1) | 12 | `selfplay --variant standard --a stockfish --b fsf --level-a 4 --level-b 4 --games 12 --opening 6 --seed 5` |

- Hai bên cùng nghĩ 0,5 giây mỗi nước, một luồng, sáu nước đầu ngẫu nhiên, đổi màu luân phiên. Stockfish 19 (mạng NNUE) không thua ván nào trước Fairy-Stockfish 14.0.1 XQ (ở cờ vua chấm bằng lượng giá cổ điển). 12 ván đủ để nói bên nào hơn hẳn, không đủ để nói hơn bao nhiêu Elo.
- Ba mức thấp đo bằng thước Elo ở [bảng trên](#elo-của-các-mức): mỗi mức mạnh hơn mức dưới rõ rệt. Mức 1 của `stockfish` (≈ 1500) ngang mức 3 của `alphabeta`: engine không cho giảm sức thấp hơn `UCI_Elo` 1320, nên người mới chơi nên chọn `alphabeta` mức 1–2.
- Test `every_level_plays_whole_games` (`crates/stockfish/tests/engine.rs`): mỗi mức thấp thắng `random` một ván từ đầu tới chiếu hết.

### Fairy-Stockfish chấm các bàn đoán (roadmap 41)

Hai bot cùng thời gian: 600 ms mỗi nước, một thread mỗi bên, đổi màu, mỗi khai cuộc 4 nước ngẫu nhiên chơi hai lần. Bên A là bot trong sương có FSF chấm thêm mỗi bàn đoán (một nửa điểm, 1 000 nút mỗi bàn), bên B là `alphabeta`. Đo ngày 24/12/2026 trong lúc máy chạy việc khác (việc đó làm chậm cả hai bên như nhau). Sai số là khoảng tin cậy 95%.

| Biến thể | Ván | Kết quả | Tỉ lệ điểm | Bàn đoán mỗi nước của A |
|---|---|---|---|---|
| `fog` | 500 (200 + 300) | +290 −210 =0 | **58,0% ± 4,3** | 28 |
| `fantasy-fog` | 200 | +117 −83 =0 | **58,5% ± 6,8** | 16 |
| `xiangqi-fog` | 200 | +113 −85 =2 | **57,0% ± 6,8** | 50 |
| `crazyhouse-fog` | 200 | +110 −90 =0 | 55,0% ± 6,9 | 10 |
| `hill-fog` | 120 | +88 −32 =0 | **73,3% ± 7,9** | 20 |
| `race-fog` | 120 | +98 −22 =0 | **81,7% ± 6,9** | 46 |

Mạnh hơn rõ ở `fog`, `fantasy-fog`, `xiangqi-fog`, và hơn hẳn ở các biến thể có đích, vì engine tính trước đường Vua lên đồi còn bot trong sương chỉ nhìn một nước. Ở `crazyhouse-fog` kết quả nghiêng về bot mới nhưng **chưa đủ để kết luận** (khoảng tin cậy còn chạm 50%); số bàn đoán ở đó ít nhất vì có rất nhiều nước thả quân.

Các cách khác đã thử trên `fog`:

| Cách | Ván | Kết quả | Tỉ lệ điểm |
|---|---|---|---|
| Chỉ tin FSF (100%, 2 000 nút mỗi bàn đoán), cùng số bàn đoán | 100 | +42 −58 =0 | 42,0% ± 9,7 |
| Chỉ tin FSF, 100 ms mỗi nước | 30 | +17 −13 =0 | chưa nói được gì |

Chỉ tin FSF thì yếu hơn vì nó coi bàn đoán là sự thật và cho rằng đối thủ cũng thấy hết; điểm của bot có tính nguy cơ từ những ô sương (`DANGER`, `APPROACH`). Trộn hai điểm giữ được cả hai.

Bot `fsf` như trong game (tối đa 4 thread, 4 engine), đấu `alphabeta` cùng mức trên `fog` (`selfplay --a fsf --b alphabeta --level-a 4 --level-b 4 --variant fog --opening 4`, seed 7 và 8):

| Mức | Ván | Kết quả | Tỉ lệ điểm |
|---|---|---|---|
| 4 (500 ms) | 160 (60 + 100) | +95 −65 =0 | **59,4% ± 7,6** |
| 1 (400 nút, 40% nước bừa) | 60 | +27 −33 =0 | 45,0% ± 12,6 |

Mức 1 không mạnh lên thấy được, nên vẫn hợp người mới. Mức 2, 3, 5 chưa đo riêng.

### Trong sương có bản đồ hay mai phục (roadmap 43, không dùng)

Fairy-Stockfish không biết ô địa hình, cổng, mai phục. Claude thử cho nó chấm bàn đoán như thể trên bàn trống, rồi thử thêm cách đặt một quân đứng yên ở mỗi ô đá để nó thấy đường bị chặn. Phần chấm của `alphabeta` (biết đủ luật) vẫn chiếm một nửa. `selfplay --a fsf --b alphabeta --movetime 100 --opening 4`, đổi màu, trong lúc máy chạy việc khác:

| Biến thể | Cách | Ván | Kết quả | Tỉ lệ điểm |
|---|---|---|---|---|
| `river-10` | bàn trống | 120 | +75 −45 | 62,5% ± 8,7 |
| `rocks-fog` | đá là quân đứng yên | 120 | +69 −51 | 57,5% ± 8,8 |
| `rocks-fog` | bàn trống | 120 | +65 −55 | 54,2% ± 8,9 |
| `scattered-fog` | đá là quân đứng yên | 120 | +66 −54 | 55,0% ± 8,9 |
| `scattered-fog` | bàn trống | 120 | +59 −61 | 49,2% ± 8,9 |
| `quake-fog` | đá là quân đứng yên | 120 | +61 −59 | 50,8% ± 8,9 |
| `ambush-fog` | quân ẩn coi như quân thường | 120 | +56 −64 | 46,7% ± 8,9 |

Thử bảy cách thì cách cao nhất dễ cao nhờ may, nên hai biến thể có vẻ hơn được **đo lại bằng ván khác**:

| Biến thể | Ván mới | Kết quả | Tỉ lệ điểm |
|---|---|---|---|
| `river-10` | 180 | +93 −87 | **51,7% ± 7,3** |
| `rocks-fog` | 180 | +88 −92 | **48,9% ± 7,3** |

Lợi thế ở vòng đầu biến mất, nên bot `fsf` không nhận biến thể nào trong số này và mã thử đã được bỏ. (Định đo lại 240 ván mỗi biến thể; dừng ở 180 vì khi đó gần như không còn khả năng vượt 50% rõ ràng.) `ambush-fog`, `quake-fog` và `scattered-fog` chỉ có vòng đầu: chưa chứng minh được là hơn, cũng chưa chứng minh được là kém. Muốn thử lại thì cần một engine hiểu được bản đồ, không phải thêm ván.

### Hướng Obscuro (roadmap 41, không dùng)

Obscuro là chương trình chơi cờ trong sương suy luận cả về việc **đối thủ biết gì về mình**. Bản thử của Claude làm phần cốt lõi ở cỡ nhỏ: sau khi chấm điểm như thường, bot lấy 8 nước tốt nhất, dựng một ván nhỏ trên các bàn đoán (đối thủ chọn câu trả lời theo cảnh **nó** thấy, không theo cả bàn), giải ván đó bằng cách học hối tiếc, rồi trộn kết quả với điểm cũ, mỗi bên một nửa. Đấu `alphabeta` trên `fog`, cùng thời gian:

| Thời gian mỗi nước | Ván | Kết quả | Tỉ lệ điểm | Bàn đoán mỗi nước |
|---|---|---|---|---|
| 600 ms | 200 | +86 −114 =0 | **43,0% ± 6,9** | 24 |
| 200 ms | 200 | +79 −121 =0 | 39,5% ± 6,8 | 5 |

Yếu hơn ở cả hai mức thời gian, nên không đưa vào game. Ván nhỏ đổi nước đi của bot 751 trong 2 841 lần. Lý do Claude nghĩ tới (chưa kiểm riêng từng cái): vài chục bàn đoán quá ít để biết đối thủ thấy cảnh nào, nên hầu như mỗi bàn đoán là một cảnh riêng và phần suy luận không có gì để dựa vào; và ván nhỏ chỉ nhìn tới câu trả lời đầu tiên. Muốn thử lại thì cần nhiều bàn đoán hơn nhiều lần, tức một bot nhanh hơn nhiều.

### Luật của roadmap 22: bot mới đấu bot cũ

Đo ngày 20/12/2026 bằng một chương trình tạm ngoài repo: bot `alphabeta` của roadmap 22 đấu bản trước đó, cùng luật, 2 000 nút mỗi nước, đổi màu luân phiên. Máy đang bận việc khác, nhưng giới hạn theo nút nên kết quả không phụ thuộc tốc độ.

| Biến thể | Ván | Kết quả của bot mới | Tỉ lệ điểm |
|---|---|---|---|
| `ultima` | 40 | +26 −9 =5 | 71.2% |
| `checkers-10` | 40 | +26 −13 =1 | 66.2% |
| `draughts-10` | 40 | +16 −10 =14 | 57.5% |
| `checkers` | 40 | +7 −8 =25 | 48.8% |

40 ván thì sai số khoảng ±15 điểm phần trăm: `ultima` và `checkers-10` mạnh lên quá mức sai số, `draughts-10` và `checkers` chưa kết luận được.

Thưởng tới gần đích, 64 ván mỗi ô (tỉ lệ điểm của bot mới):

| Bản | `hill` | `hill-fog` | `race-fog` |
|---|---|---|---|
| Thưởng đủ, không hệ số (40 ván) | 42.5% | 65.0% | 37.5% |
| **A: nhân hệ số theo vật chất địch (đang dùng)** | 64.1% | 57.8% | 45.3% |
| B: một phần ba mức thưởng | 56.2% | 65.6% | 35.9% |
| C: không thưởng | 59.4% | 54.7% | 46.9% |

Đo tiếp 96 ván: A được 59,4% ở `hill-fog` (+57 −39) và 47,9% ở `race-fog` (+46 −50). Bản D (trong sương vua chỉ đi khi mình còn dưới 2 500 điểm vật chất) được 60,4% và 40,6% nên bỏ. Trên `race-fog` chưa bản nào hơn bot cũ.

### Vua hở trước quân thả (roadmap 32, không dùng)

Thử thêm vào lượng giá của `crazyhouse`, `shogi`: số ô trống hay có quân địch quanh Vua × (giá trị quân trong tay địch + một phần giá trị quân địch cách Vua tối đa 3 ô) ÷ hệ số. Đo ngày 22/12/2026, bản có và không có thay đổi đấu nhau, 2000 nút mỗi nước, `--opening 6 --seed 11`:

| Hệ số chia, phần quân địch ở gần | `crazyhouse` (160 ván) | `shogi` (80 ván) |
|---|---|---|
| 20, 0% | 40,9% | 51,2% |
| 20, 50% | 49,4% | 55,0% |
| 20, 100% | 52,5% | — |
| 40, 0% | 50,3% | — |
| 40, 50% | 52,5% | 50,0% |
| 40, 100% | 48,1% | 55,0% |

Không bộ nào hơn ngoài sai số (sai số chuẩn khoảng 4 điểm ở `crazyhouse`, 5,6 ở `shogi`), nên lượng giá giữ nguyên. **Bài học đo**: cùng các hệ số đó, không có `--opening`, 120 ván cho ra 83%, 68%, 43% và 24%: các ván từ cùng thế đầu quá giống nhau nên con số không có nghĩa. Đo thay đổi của `alphabeta` với giới hạn nút thì dùng `--opening`.

Chưa đo trên `benedict`.

### Nước thả chiếu và tìm chiếu hết (roadmap 35)

Hướng còn lại của mục trên là tìm kiếm. Hai cách đã thử, bản có và không có thay đổi đấu nhau, `--opening 6`, 22/12/2026:

| Thay đổi | Giới hạn | `crazyhouse` | `shogi` |
|---|---|---|---|
| Quiescence xét cả nước thả chiếu, tầng đầu | 2000 nút | 28,3% (120 ván) | — |
| Quiescence xét cả nước thả chiếu, 3 tầng | 2000 nút | 8,3% (120 ván) | — |
| Tìm chiếu hết trước khi nghĩ, tính trong số nút | 4000 nút | 47,5% (160 ván) | 59,4% (48 ván) |
| **Tìm chiếu hết trước khi nghĩ, một phần năm thời gian** | 100 ms | **63,8%** (160 ván) | **64,1%** (96 ván) |

- **Nước thả chiếu ở tầng cuối** làm bot yếu đi rõ: mỗi nút thêm hàng chục nước, nên tìm kiếm chính nông hơn nhiều. Bỏ.
- **Tìm chiếu hết** (`forced_mate`, `alphabeta.rs`): khi biến thể có thả quân, bên đi có quân trong tay và bot nghĩ **theo thời gian**, bot dùng tối đa 20% thời gian cho `MateSolver` chỉ xét các nước chiếu, sâu dần tới 7 nước của mình. Thấy thì đi luôn, không thì tìm kiếm với thời gian còn lại. Bot giới hạn theo số nút (mức 1, 2) không dùng, vì ở đó mỗi nút mất đi là thật; theo thời gian thì phần này thường lấy từ lúc bot vốn không kịp mở vòng tìm mới.
- Vì vậy mức 3 tới 5, gợi ý và mức 6 không sương (khi không có `fsf`) mạnh hơn ở cờ thả quân. Trong sương không dùng: không biết chắc tay địch.
- Test `by_the_clock_alphabeta_finds_a_mate_by_checks_and_drops` (`crates/brain/tests/alphabeta.rs`): các câu đố `shogi` thắng bằng chiếu liên tục được giải đúng nước đầu, `chance` là 100.

### Cờ Tư Lệnh (roadmap 23)

Đo ngày 21/12/2026, bản release, seed 1; `alphabeta` 100 ms/nước.

| Biến thể | Cặp | Kết quả | Tỉ lệ điểm | Ply trung bình |
|---|---|---|---|---|
| `commander-chess` | `alphabeta` – `greedy` | +40 −0 =0 | 100% | 22.8 |
| `commander-chess` | `greedy` – `random` | +163 −37 =0 | 81.5% | 25.2 |
| `commander-fog` | `alphabeta` – `greedy` | +25 −15 =0 | 62.5% | 27.1 |
| `commander-fog` | `greedy` – `random` | +169 −31 =0 | 84.5% | 25.0 |

40 ván thì sai số khoảng ±15 điểm phần trăm. Trong sương `alphabeta` hơn `greedy` ít hơn ở các biến thể khác; nguyên nhân và cách sửa ở [mục roadmap 27](#cờ-tư-lệnh-roadmap-27). Ván rất ngắn vì Tư lệnh đi xa được nhưng không có luật chiếu: bot `greedy`, `random` để Tư lệnh hở thì thua ngay.

Tổng lực (roadmap 25, `max_plies = 180`), đo cùng ngày; `alphabeta` giới hạn 5 000 nút mỗi nước (không theo thời gian, vì máy đang chạy việc khác), seed 1 và 2, mỗi seed 10 ván:

| Biến thể | Cặp | Kết quả | Tỉ lệ điểm | Ply trung bình |
|---|---|---|---|---|
| `commander-total` | `alphabeta` – `greedy` | +20 −0 =0 | 100% | 30.6 |
| `commander-total` | `greedy` – `random` | +200 −0 =0 | 100% | 47.2 |
| `commander-total` | `greedy` – `greedy` | +52 −48 =0 | 52.0% | 69.0 |
| `commander-total-fog` | `alphabeta` – `greedy` | +14 −6 =0 | 70.0% | 75.6 |
| `commander-total-fog` | `greedy` – `random` | +197 −3 =0 | 98.5% | 47.6 |
| `commander-total-fog` | `greedy` – `greedy` | +50 −50 =0 | 50.0% | 70.7 |

20 ván thì sai số khoảng ±20 điểm phần trăm. `greedy` thắng `random` chắc hơn hẳn `commander-chess` (81,5%): hai biến thể chỉ khác nhau ở luật mất hết một binh chủng là thua (và giới hạn lượt). `alphabeta` thấy điểm số khi nhánh tìm kiếm chạm lượt cuối; trước đó nó vẫn tính theo giá trị quân, không theo bảng điểm.

### Cờ Tư Lệnh (roadmap 27)

**Vì sao bot yếu trong sương.** Một lần đoán ở `commander-fog` tốn 0,73 giây (hơn trăm nước, mỗi nước lại tìm các nước đe dọa Tư lệnh). Ở 500 ms/nước bot không xong lần đoán nào, rơi về cách chơi trên bàn nhìn thấy, bay vào súng khuất và thua vì mất hết máy bay hay tàu.

**Đã sửa:**

- Core tính nhanh hơn mà cùng luật: đi thử một nước nhanh gấp khoảng 7 lần, tìm nước đe dọa Tư lệnh nhanh gấp 3; một lần đoán còn khoảng 0,1 giây. Không sương thì số nút mỗi giây gấp 1,7 lần.
- **Lỗi cũ (từ roadmap 04)**: khi một quân rời nhóm mà lượt còn dở, bot chấm thế đó ngay, quên nước trả lời của đối thủ. Nó vì thế hay đổ quân vào chỗ bị ăn, kể cả máy bay cuối cùng. Nay mọi bước đều được chấm như thể lượt dừng ở đó và đối thủ đi tiếp (`stop_turn` trong `search.rs`, dùng cả cho phần nguy hiểm của Tư lệnh trong sương). Chỉ bật cho Cờ Tư Lệnh: ở `chaos-10`, cũng có lượt nhiều bước, bản sửa không hơn bản cũ (+40 −45 =6); roadmap 30 đo thêm `dungeon-12`, `chu-shogi`: cũng không hơn ([mục roadmap 30](#cờ-tư-lệnh-roadmap-30)).
- Bot: giá của quân sắp hết, không đếm nước, tìm nông hơn cho nước đứng sau, cân rủi ro bay, danh sách rút gọn 16 nước (hai mục trên).

**Đo từng thay đổi**, cùng core mới cho cả hai bên, máy đang chạy việc khác nên số ván nhỏ và sai số lớn; dùng để chọn, không phải để so tuyệt đối:

| Thay đổi | Biến thể, thời gian mỗi nước | Có – không có | Tỉ lệ điểm |
|---|---|---|---|
| Không đếm nước | `commander-chess`, 100 ms | +26 −11 | 70% |
| Nước thường đứng sau tìm nông hơn | `commander-chess`, 100 ms | +15 −5 | 75% |
| Giá của quân sắp hết | `commander-chess`, 100 ms | +33 −17 | 66% |
| Tính nước trả lời khi lượt còn dở | `commander-chess`, 100 ms | +36 −15 =1 | 70% |

| Bản, đấu `greedy` ở `commander-fog`, 250 ms | Kết quả | Tỉ lệ điểm |
|---|---|---|
| Core nhanh, bot cũ | +49 −42 | 54% |
| Thêm giá của quân sắp hết, cân rủi ro bay | +54 −35 | 61% |
| Thêm danh sách rút gọn 16 nước | +90 −50 | 64% |
| Thêm nước trả lời khi lượt còn dở (đang dùng) | +66 −29 | 69% |

**Bản cuối** (`chess-cli selfplay`, bản release, 22/12/2026, máy đang chạy việc khác):

| Biến thể | Cặp | Nghĩ | Kết quả | Tỉ lệ điểm | Ply trung bình |
|---|---|---|---|---|---|
| `commander-fog` | `alphabeta` – `greedy` | 500 ms (mức 4) | +71 −9 =0 | 88.8% | 30.8 |
| `commander-fog` | `alphabeta` – `greedy` | 100 ms | +87 −73 =0 | 54.4% | 29.8 |
| `commander-chess` | `alphabeta` – `greedy` | 100 ms | +40 −0 =0 | 100% | 18.9 |
| `commander-total` | `alphabeta` – `greedy` | 100 ms | +20 −0 =0 | 100% | 32.6 |
| `commander-total-fog` | `alphabeta` – `greedy` | 100 ms | +17 −3 =0 | 85.0% | 80.0 |

**So với bot trước roadmap 27** ở `commander-fog`: dựng lại đúng mã cũ (cả core), đấu `greedy` cùng seed, xen kẽ với bản mới trên cùng máy:

| Nghĩ | Bot cũ | Bot mới |
|---|---|---|
| 500 ms (mức 4) | +46 −34, 57.5% | +71 −9, 88.8% |
| 100 ms | +94 −66, 58.8% | +87 −73, 54.4% |

Trong sương thời gian nghĩ quyết định nhiều. Ở 500 ms, mức mặc định của người chơi, bản mới mạnh hơn hẳn. Ở 100 ms thì **không mạnh hơn** (chênh lệch nằm trong sai số): máy bận nên bot nhiều lúc không xong nổi lần đoán đầu tiên. Ván thua phần lớn vẫn là mất hết máy bay hay tàu vào tay quân khuất trong sương.

### Cờ Tư Lệnh (roadmap 30)

`chess-cli selfplay`, bản release, 22/12/2026. Mỗi dòng đấu bản có và không có thay đổi trên cùng core, cùng seed.

**Nghĩ rất ngắn trong sương** (`commander-fog`, `alphabeta` – `greedy`):

| Nghĩ, máy | Bản trước | Bản mới | Ván |
|---|---|---|---|
| 100 ms, máy rảnh | +111 −9, 92.5% | +115 −5, 95.8% | 120 |
| 100 ms, bốn trận chạy cùng lúc | +131 −29, 81.9% | +144 −16, 90.0% | 160 |
| 50 ms, máy rảnh | +105 −15, 87.5% | +106 −14, 88.3% | 120 |

Máy bận thì số ván thua gần như giảm một nửa (khoảng 2 lần sai số). Số của roadmap 27 ở 100 ms (54%) đo khi máy bận việc khác: tải của máy đổi kết quả trong sương nhiều hơn mọi thay đổi ở đây.

**Tư lệnh hở** (không sương, 100 ms, bản có – bản không có `EXPOSED`):

| Biến thể | Kết quả | Tỉ lệ điểm | Ván |
|---|---|---|---|
| `commander-chess` | +83 −65 =12 | 55.6% | 160 |
| `commander-total` | +43 −24 =13 | 61.9% | 80 |
| Gộp | +126 −89 =25 | 57.7% | 240 |
| `commander-fog` (trên các lần đoán) | +62 −58 =0 | 51.7% | 120 |

**Tính nước trả lời khi lượt còn dở** (`stop_turn`) ở biến thể khác có lượt nhiều bước, 100 ms, bản bật cho mọi biến thể – bản chỉ bật cho Cờ Tư Lệnh (đang dùng):

| Biến thể | Kết quả | Tỉ lệ điểm | Ván |
|---|---|---|---|
| `dungeon-12` | +35 −38 =7 | 48.1% | 80 |
| `chu-shogi` | +32 −48 =0 | 40.0% | 80 |
| `chaos-10` (roadmap 27) | +40 −45 =6 | 47.3% | 91 |

Không biến thể nào mạnh hơn, `chu-shogi` còn yếu đi (chưa tìm nguyên nhân; có thể vì chấm thêm nước trả lời làm cây nông đi). `stop_turn` giữ chỉ cho Cờ Tư Lệnh, nơi đổ quân dở dang là chuyện thường và quân đổ ra dễ bị ăn lại.

### Janggi và chu shogi (roadmap 24)

Đo ngày 21/12/2026, bản release, seed 7; `alphabeta` 100 ms/nước đấu `greedy`, hai phép đo chạy song song.

| Biến thể | Kết quả | Tỉ lệ điểm | Ply trung bình |
|---|---|---|---|
| `janggi` | +40 −0 =0 | 100% | 35.0 |
| `chu-shogi` | +40 −0 =0 | 100% | 56.6 |

Chưa đo `glacier-10`, `ruins-fog` và hai cách chơi `traps`, `wander`.

### Luật thi đấu (roadmap 26)

Đo ngày 22/12/2026, bản release, seed 7, theo số nút vì máy đang bận việc khác.

| Biến thể | Hai bot | Nút mỗi nước | Kết quả | Tỉ lệ điểm | Ply trung bình |
|---|---|---|---|---|---|
| `xiangqi-fog` | `alphabeta` đấu `greedy` | 16 000 | +19 −1 =0 | 95.0% | 12.3 |
| `chu-shogi-fog` | `alphabeta` đấu `greedy` | 16 000 | +5 −1 =0 | 83.3% | 234.3 |
| `janggi` | `alphabeta` đấu `greedy` | 5 000 | +4 −0 =0 | 100% | 22.2 |
| `janggi` | `alphabeta` đấu chính nó | 5 000 | 10 ván đều kết thúc bằng chiếu hết | — | 70.2 |

Số ván ít, nên các dòng này chỉ cho thấy bot chơi được và ván kết thúc được, chưa đo sức bot. Ván `janggi` bot tự chơi đều có chiếu hết, nên luật tính điểm mới chỉ được kiểm bằng test và e2e.

### Ăn hết để thắng (roadmap 29)

Luật `lose_all` (`antichess`, cách chơi `giveaway`): bên ít quân hơn là bên đang hơn, quân gì cũng vậy.

- `alphabeta` lượng giá bằng `giveaway` (`eval.rs`): 100 cho mỗi quân ít hơn đối thủ, cộng độ cơ động như mọi biến thể (bên ít nước hơn được điểm: ít đường thoát khỏi nước bắt buộc ăn, nhưng cũng ít cách ép đối thủ ăn). Không tính vị trí, giá trị quân, quân royal. Kết quả trong cây tìm kiếm (mất hết quân, hết nước) là thắng thua như mọi biến thể.
- `greedy` (`offered` trong `greedy.rs`): khi không phải ăn, chọn nước đặt quân vào ô một quân địch nhìn thấy ăn được (đối thủ sẽ bắt buộc ăn nó). Trước khi có luật này `greedy` chỉ thắng `random` 30%.
- Đề nghị hòa (`draw.rs`): đếm quân thay cho giá trị quân.

Đo ngày 22/12/2026, bản release, seed 1, `alphabeta` 3 000 nút mỗi nước:

| Hai bot | Số ván | Kết quả | Tỉ lệ điểm | Ply trung bình |
|---|---|---|---|---|
| `alphabeta` đấu `greedy` | 40 | +40 −0 =0 | 100% | 38.5 |
| `alphabeta` đấu `random` | 20 | +20 −0 =0 | 100% | 37.1 |
| `greedy` đấu `random` | 40 | +38 −2 =0 | 95.0% | 52.2 |

`fsf` chơi được `antichess` ([fsf.md](fsf.md)), nên mức 6 "Bất công" ở biến thể này là Fairy-Stockfish mức 5.

### `greedy` đấu `random`

200 ván; riêng `mega-16` và các biến thể chiếu hết trừ `standard` là 40 ván.

| Biến thể | Kết quả | Tỉ lệ điểm | Ply trung bình |
|---|---|---|---|
| `fog` | +198 −2 =0 | 99.0% | 23.1 |
| `fantasy-fog` | +200 −0 =0 | 100% | 14.2 |
| `ambush-fog` | +200 −0 =0 | 100% | 24.2 |
| `standard` | +55 −2 =143 | 63.2% | 187.3 |
| `rocks-fog` | +200 −0 =0 | 100% | 14.4 |
| `quake-fog` | +199 −1 =0 | 99.5% | 23.4 |
| `river-10` | +200 −0 =0 | 100% | 27.0 |
| `wild-12` | +200 −0 =0 | 100% | 49.0 |
| `xiangqi-fog` | +199 −1 =0 | 99.5% | 14.8 |
| `mega-16` | +40 −0 =0 | 100% | 62.6 |
| `mythic-fog` | +200 −0 =0 | 100% | 19.7 |
| `bestiary-12` | +200 −0 =0 | 100% | 9.0 |
| `chaos-10` | +200 −0 =0 | 100% | 19.9 |
| `chaos-fog` | +200 −0 =0 | 100% | 20.1 |
| `dungeon-12` | +199 −1 =0 | 99.5% | 49.6 |
| `dungeon-fog` | +194 −6 =0 | 97.0% | 87.4 |
| `capablanca` | +10 −0 =30 | 62.5% | 169.8 |
| `xiangqi` | +5 −0 =35 | 56.2% | 174.3 |
| `shogi-lite` | +4 −1 =35 | 53.8% | 399.7 |
| `shatranj` | +1 −0 =39 | 51.2% | 472.2 |
| `makruk` | +0 −0 =40 | 50.0% | 376.8 |
| `courier` | +3 −0 =37 | 53.8% | 662.1 |

Trên các biến thể chiếu hết phần lớn ván hòa: `greedy` chỉ biết ăn quân, không biết chiếu hết. Hai dòng `chaos-*` đo lại và hai dòng `dungeon-*` đo lần đầu ngày 15/12/2026, sau khi Raider, Reaver, Whirlwind được sửa theo game gốc và thêm quân hầm ngục.
