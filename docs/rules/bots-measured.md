# Bot: kết quả đo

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

User yêu cầu `alphabeta` mạnh nhất có thể. Tìm kiếm của ván thường (mục [Tìm kiếm](bots-search.md#tìm-kiếm)) được thêm từng phần, mỗi phần là một công tắc tạm trong cùng một file chạy, rồi bản bật đấu bản tắt: `selfplay --a alphabeta --b alphabeta --opening 6`, đổi màu, trên `standard` nếu không ghi khác. Máy đo bận suốt (chương trình khác và nhiều phép đo chạy cùng lúc, tải 50–100%), nên "100 ms" ở đây được ít nút hơn trên máy rảnh; hai bên chịu như nhau. 80 ván thì sai số chuẩn khoảng 5 điểm phần trăm, 40 ván khoảng 7. Công tắc và công cụ đo đã gỡ khỏi repo.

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

### Core nhanh hơn (roadmap 50)

Tìm kiếm không đổi; mỗi nút rẻ hơn, vì quân thường đi đường ngắn trong core ([architecture.md](../architecture.md), "Đường ngắn cho quân thường"). Cùng số nút thì bot chọn đúng nước cũ: 8 ván `standard`, 1 500 nút mỗi nước, bản cũ và bản mới ra kết quả và số ply giống hệt.

| Việc (thế giữa ván cờ vua) | Trước | Sau |
|---|---|---|
| `moves_to_try` | 19,0 µs | 3,3 µs |
| `legal_moves` | 160,6 µs | 14,7 µs |
| `in_check` | 4,7 µs | 0,29 µs |
| chép ván rồi `apply` | 32,8 µs | 5,7 µs |
| `captures_for` | 26,7 µs | 3,7 µs |

Cả ván (bốn lần chạy cùng seed, 1 500 nút mỗi nước): 27,6 / 32,7 / 35,8 / 33,7 giây trước, 9,9 / 21,2 / 12,4 / 10,8 giây sau, tức nhanh hơn 1,5 tới 3,1 lần (lần 1,5 trùng lúc máy bận việc khác).

**Đáng giá bao nhiêu**: `alphabeta` 11 000 nút mỗi nước đấu chính nó 4 000 nút (`selfplay --nodes 11000 --nodes-b 4000 --opening 6`, `standard`, seed 11–13), tức cùng một bot được nghĩ nhanh hơn 2,75 lần: 72 ván, **+52 −12 =8, 77,8%** (khoảng +220 Elo). Các mức nghĩ theo thời gian (3 tới 6) được lợi chừng đó ở cờ vua; mức 1 và 2 giới hạn theo nút nên sức không đổi, chỉ trả lời nhanh hơn. Biến thể có cổng, hào quang hay ô địa hình đặc biệt đi đường đầy đủ như trước, nên gần như không nhanh hơn.

**Trên thước Elo** ([bảng trên](bots.md#elo-của-các-mức)) mức 3 tới 5 tăng 138, 50 và 39 điểm, ít hơn +220 của trận tự đấu. Bot đấu chính nó thường phóng đại phần hơn do nghĩ sâu thêm; ngoài ra hai lần đo cách nhau một ngày, lúc máy tải khác nhau, mỗi số sai số khoảng 80 điểm.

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

`dungeon-fog` (thêm ngày 16/12/2026) lúc đầu chỉ được **70,0%** ở 100 ms/nước (+28 −12 =0, 40 ván, 750 s). Hai nguyên nhân: lần đoán quá chậm (mục "Tốc độ" của [bots-search.md](bots-search.md): 54% số nước rơi về bàn nhìn thấy) và vòng lặp tới hết 400 ply (mục "Không đi vòng tròn" và niềm tin về ô chặn nước). Sửa tốc độ xong, theo nút được +36 −0 =4 (95,0%; cả 4 ván hòa là vòng lặp); thêm hai luật trong sương thì được +39 −1 =0 như trong bảng. Ở 100 ms/nước, khi máy bận khoảng 85% vì chương trình khác: **+39 −1 =0, 97,5%**, 117,6 ply trung bình, 260 s; 15% số nước còn rơi về bàn nhìn thấy, trung bình 8,7 lần đoán mỗi nước (`fog` cùng lúc: 0% và 47,5).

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
- **Các dòng có `fsf` ở bảng trên đo với Fairy-Stockfish 14.** Từ 27/12/2026 bot `fsf` là bản 14.0.1 XQ, chấm cờ tướng bằng mạng NNUE ([fsf.md](fsf-variants.md#cờ-tướng-bản-1401-xq)). Đo lại cùng lệnh, seed 7, máy đang bận:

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
- Ba mức thấp đo bằng thước Elo ở [bảng trên](bots.md#elo-của-các-mức): mỗi mức mạnh hơn mức dưới rõ rệt. Mức 1 của `stockfish` (≈ 1500) gần bằng mức 3 của `alphabeta`: engine không cho giảm sức thấp hơn `UCI_Elo` 1320, nên người mới chơi nên chọn `alphabeta` mức 1–2.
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
