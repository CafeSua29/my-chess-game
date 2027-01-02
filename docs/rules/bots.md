# Bot

Mọi bot cài `trait Brain` và chỉ nhận `PlayerView` của bên nó (quy tắc bất biến số 4), nên chơi trong sương như người. Danh sách ở `chess_brain::AVAILABLE`; host thêm `fsf` khi có Fairy-Stockfish, rồi `stockfish` và `pikafish` khi có engine của chúng (bản đóng gói có sẵn cả hai). Giao diện chọn sẵn bot **đứng đầu** danh sách.

| id | Cách chơi |
|---|---|
| `alphabeta` | Tính trước nhiều nước; ở độ khó 4 (mặc định) nghĩ 500 ms (`PLAYER_TIME`), các mức khác ở mục "Độ khó". Trong sương nó nhớ quân địch thấy lần cuối, đoán phần bị che nhiều lần rồi chọn nước có kỳ vọng thắng trung bình cao nhất (mục "Trong sương"). Cờ úp thì nó chia thử các quân chưa lật nhiều lần (mục "Cờ úp" của [bots-fog.md](bots-fog.md)). |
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
| 4 | xem mục "Kết quả đo" của [bots-measured.md](bots-measured.md) (100 ms đã thắng 99–100%) | 94,0% ở 96 000 nút/nước | |

`greedy` quá yếu để tách mức 2 và 3 ở bàn không sương; trong sương thì khác biệt rõ. Mức 1 thua `greedy` trong sương: dành cho người mới.

Mức 1 và 2 giới hạn theo số nút nên tất định với cùng seed (test `the_two_lowest_levels_play_legal_games_the_same_way_each_time`). Nước bừa là một nước bất kỳ trong `legal_moves` (kể cả mai phục hay dừng lượt). `fsf` dùng `Skill Level` của engine: [fsf.md](fsf.md), mục "Bot chơi thế nào".

Giao diện (roadmap 14) vẽ mỗi mức thành một thẻ có tên, Elo và một dòng mô tả. Elo trên thẻ là số đo ở mục dưới, làm tròn tới 50 và khác nhau theo bot (`levelElo` trong `app/src/renderer/src/shared/lib/logic.ts`); mức 6 ghi "???".

### Elo của các mức

Đo trên cờ vua thường (`standard`), bản release: `fsf` ngày 21/12/2026 (roadmap 24); `alphabeta` mức 1 và 2 ngày 27/12/2026, sau khi tìm kiếm của nó đổi ([Tìm kiếm chọn lọc](bots-measured.md#tìm-kiếm-chọn-lọc-27122026)); mức 3 tới 5 ngày 28/12/2026, sau khi core nhanh hơn ([Core nhanh hơn](bots-measured.md#core-nhanh-hơn-roadmap-50)). Mức 1 và 2 giới hạn theo nút nên không phải đo lại:

```
cargo run --release -p chess-cli -- elo --bot alphabeta --level 3 --games 100 --start 1500 --seed 24 --verbose
```

Đối thủ là Fairy-Stockfish bị giới hạn sức (`UCI_LimitStrength`, `UCI_Elo` từ 500 tới 2850), nghĩ 100 ms/nước. Mỗi ván, đối thủ nhận mức Elo gần nhất với số ước lượng từ các ván trước; hai bên đổi màu luân phiên. Kết quả là Elo giải thích các ván đó tốt nhất (`arena::performance`), kèm khoảng tin cậy 95%.

| Bot | Mức | Elo đo được | Ván | Kết quả | Ghi trên thẻ | Đo 27/12/2026 | Đo 21/12/2026 |
|---|---|---|---|---|---|---|---|
| `alphabeta` | 1 | 806 ± 63 | 100 | +47 −41 =12 | ≈ 800 | (số này) | 739 ± 65 |
| | 2 | 935 ± 66 | 100 | +48 −48 =4 | ≈ 950 | (số này) | 880 ± 66 |
| | 3 | 1616 ± 75 | 80 | +43 −33 =4 | ≈ 1600 | 1478 ± 69 | 1412 ± 64 |
| | 4 | 1854 ± 82 | 64 | +31 −28 =5 | ≈ 1850 | 1804 ± 72 | 1770 ± 72 |
| | 5 | 1963 ± 84 | 54 | +25 −21 =8 | ≈ 1950 | 1924 ± 83 | 1880 ± 85 |
| `fsf` | 1 | 1216 ± 76 | 80 | +35 −41 =4 | ≈ 1200 | |
| | 2 | 1808 ± 73 | 80 | +34 −40 =6 | ≈ 1800 | |
| | 3 | 2366 ± 78 | 60 | +27 −21 =12 | ≈ 2350 | |
| | 4 | trên 2850 | 30 | +30 −0 =0 | > 2850 | |
| | 5 | trên 2850 | 30 | +30 −0 =0 | > 2850 | |
| `stockfish` | 1 | 1475 ± 89 | 60 | +35 −25 =0 | ≈ 1500 | |
| | 2 | 1960 ± 86 | 60 | +33 −23 =4 | ≈ 1950 | |
| | 3 | 2290 ± 89 | 60 | +21 −35 =4 | ≈ 2300 | |
| | 4, 5 | không đo được bằng thước này | | | > 2850 | |

`stockfish` đo ngày 27/12/2026 (`elo --bot stockfish --level N --games 60 --start 1300|1700|2200 --seed 24`), máy đang bận (ba phép đo và một trận chạy cùng lúc, cùng các chương trình khác của người dùng). Số trên thẻ cao hơn `UCI_Elo` đặt cho engine (1320, 1700, 2200) vì hai thang khác nhau: thước ở đây là thang `UCI_Elo` của Fairy-Stockfish. Mức 4 và 5 chơi hết sức: thước dừng ở 2850, và Stockfish thắng `fsf` hết sức 95,8% ([dưới](bots-measured.md#stockfish-đấu-các-bot-khác)).

**Lần đo 28/12/2026** (mức 3 tới 5): sáu phép đo chạy cùng lúc, tải 100% (`--start 1600 --seed 31`; `--start 1950 --seed 41` và `42`, 32 ván mỗi seed; `--start 2050 --seed 51` tới `53`, 18 ván mỗi seed; các ván của một mức gộp lại rồi mới tính). Số tăng 138, 50 và 39 điểm so với hôm trước; chỉ mức 3 tăng rõ hơn sai số.

**Lần đo 27/12/2026 không so thẳng được với lần 21/12/2026.** Máy bận hơn nhiều (tải 100%: chương trình khác của người dùng, và nhiều phép đo chạy cùng lúc), nên các mức nghĩ theo thời gian (3 tới 5) được ít nút hơn. Để so cho đúng, tìm kiếm cũ (trên core mới) được đo lại ngay sau đó trong cùng điều kiện, cùng seed:

| Mức | Tìm kiếm cũ, máy bận | Tìm kiếm mới, máy bận | Hơn |
|---|---|---|---|
| 3 | 1295 ± 65 (+47 −46 =7, 100 ván) | 1478 ± 69 | +183 |
| 4 | 1671 ± 72 (+37 −36 =7, 80 ván) | 1804 ± 72 | +133 |

Mức 1 và 2 giới hạn theo nút nên không phụ thuộc tải của máy; ở đó phần lớn sức chơi do tỉ lệ nước bừa quyết định, nên chỉ lên khoảng 60 điểm (trong sai số). Số trên thẻ là số đo trực tiếp của bản mới, làm tròn tới 50; trên máy rảnh mức 3 tới 5 mạnh hơn số đó.

Đọc số này thế nào:

- **Đây là thang của Fairy-Stockfish, không phải Elo giữa người với người** (chess.com, FIDE). Theo tài liệu của Stockfish, thang được định ở 60 giây mỗi ván cộng 0,6 giây mỗi nước; ở đây đối thủ chỉ nghĩ 100 ms nên có thể yếu hơn con số của nó, và Elo thật của bot khi đó thấp hơn số đo.
- `fsf` đo bằng chính engine của nó, nên số của `fsf` cho biết khoảng cách giữa các mức nhiều hơn là sức tuyệt đối.
- `fsf` mức 4 và 5 thắng hết 30 ván trước đối thủ mạnh nhất của thang, nên không có số, và phép đo này không cho biết mức nào mạnh hơn.
- `alphabeta` mức 4 và 5 chênh 109 điểm, gần bằng sai số gộp của hai số. Mức 1 và 2 cách nhau 129 điểm, mức 2 và 3 cách nhau 681 điểm: bậc thang không đều. Claude giữ nguyên giới hạn của các mức vì đổi thì bot ở từng mức sẽ mạnh yếu khác bản cũ; muốn đều hơn thì sửa `alphabeta_level` rồi đo lại.
- Mức 3 tới 5 của `alphabeta` và mọi mức của `fsf` nghĩ theo thời gian. Máy đo là i5-11400F; lần đo 21/12/2026 chạy ba phép đo song song trong lúc người dùng vẫn dùng máy (tải khoảng 40–55%), lần 27 và 28/12/2026 tải 100%; máy khác cho số khác.
- Đối thủ của lần đo 27 và 28/12/2026 là Fairy-Stockfish 14.0.1 XQ (bản trước: 14). Ở cờ vua thường bản này không dùng mạng NNUE; thang `UCI_Elo` của hai bản được coi là một, chưa đo riêng.
- **So với người** (roadmap 41): trang Thống kê đo được, khi người chơi ghi điểm của mình ở FIDE, chess.com hay lichess rồi chơi ván tính hạng ([club.md](club.md#hạng-thống-kê-thành-tích)). Chưa có số nào: cần người chơi thật.
- Bảng trên và số trên thẻ mức chỉ đo ở cờ vua thường. Trong sương chưa đo, vì Fairy-Stockfish không chơi được luật sương.

**Ở loại cờ khác** (roadmap 39, 24/12/2026, **tìm kiếm cũ**; chưa đo lại: bản mới thắng bản cũ 61% ở cờ tướng, 88% ở shogi, 98% ở crazyhouse, ngang ở makruk, xem [Tìm kiếm chọn lọc](bots-measured.md#tìm-kiếm-chọn-lọc-27122026)), cùng cách đo, `alphabeta`, 40 ván mỗi ô:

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

## Bot dùng vật phẩm

Roadmap 57. Vật phẩm ([quest.md](quest.md), mục "Vật phẩm trong ván") không nằm trong tìm kiếm của bot nào: host bỏ nước `use` và túi đồ khỏi view trước khi đưa cho bot (`chess_brain::without_items`). `Brain::uses_items()` (mặc định `false`) là cách một bot xin view nguyên vẹn.

`Alchemist` (`alchemist.rs`) bọc một bot bất kỳ và là bot duy nhất trả `true`. Mỗi lượt nó chấm từng nước `use` có trong `legal_moves` bằng luật kinh nghiệm trên **view của nó**: `strike` được giá quân bị diệt, `charm` gấp đôi giá đó (mất của địch, thêm của mình), `transform` được phần chênh giữa quân mới và quân cũ, `summon` được 3 Tốt, `blast` được giá các quân địch chết trừ giá các quân mình chết trong tầm nổ nó thấy (`blast_gain`), `hex` được giá quân địch trừ giá loại nó biến thành; `tile`, `haste`, `swap` không chấm (roadmap 63: kẻ địch của hành trình không được khai ba loại đó). Món lợi nhất mà đạt 3 Tốt (`WORTH_AN_ITEM`) thì dùng; không thì bot bên trong đi trên view đã bỏ vật phẩm. Nó không dùng vật phẩm khi ăn được quân royal của địch hay khi quân royal của nó đang bị tấn công trên phần nó thấy, vì dùng vật phẩm tốn cả lượt. Nước `use` nó tự đi không được báo cho bot bên trong (`observe`), vì bot đó không biết nước ấy.

Chỉ trận của Phiêu lưu với kẻ địch mang thuốc dùng nó (`crates/host/src/quest.rs`). Chưa đo sức: nó không đổi nước nào của bot bên trong ngoài các lượt dùng thuốc.

## Nhiều người chơi

Roadmap 15. Ván hơn hai người: mỗi ghế không phải người là một bot riêng (Cờ Tam Quốc, roadmap 19, cũng vậy: tìm kiếm paranoid đi qua được đường nối của bàn vì nó chỉ dùng movegen của core), cùng loại và cùng cấp với bot đã chọn, trừ ghế có bot riêng (`NewGame.bots`, roadmap 24); mức 6 thì ghế đó là một bot "Bất công"; ván hai người giữ seed cũ, ván nhiều người mỗi ghế một seed rút từ seed của ván. Host (`Match::play_bots`) cho bot đi lần lượt tới khi tới lượt một người thật; khi không còn người thật nào trong ván (bị loại, đầu hàng) thì host phân xử (`GameState::adjudicate`, [game.md](players.md#nhiều-người-chơi-bàn-nhiều-hình)).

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
