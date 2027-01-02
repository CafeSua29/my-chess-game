# Fairy-Stockfish (bot `fsf`)

Fairy-Stockfish (FSF) là engine mạnh cho cờ vua và các biến thể (cờ tướng, shogi, makruk…), giấy phép **GPL-3**. Fog Chess chạy nó như **một chương trình riêng** nói chuyện qua UCI (stdin/stdout), không link vào code của mình. Bot `fsf` chỉ có khi tìm thấy binary của FSF, và chỉ chơi các biến thể mà nó biểu diễn được. Từ roadmap 40 nó cũng là máy phân tích của các biến thể không sương đó; từ roadmap 41 nó chơi được cả trong sương, bằng cách chấm những bàn mà `alphabeta` đoán (mục [Trong sương](#trong-sương)). Roadmap 05; lịch sử và số đo: [history/05-fairy-stockfish.md](../history/05-fairy-stockfish.md).

Code ở `crates/fsf` (`chess-fsf`): `config.rs` (biến thể → `variants.ini`), `betza.rs` (cách đi → Betza), `notation.rs` (view → FEN, nước → UCI), `engine.rs` (process UCI), `brain.rs` (`FsfBrain`), `judge.rs` (`FsfJudge`, trong sương).

Cờ tướng còn có một bot engine khác, mạnh hơn: [pikafish.md](pikafish.md) (roadmap 47). Cờ vua thường cũng vậy: [stockfish.md](stockfish.md), Stockfish chính thức (27/12/2026). Các bot đứng cạnh nhau, không thay nhau.

## Giấy phép và binary

- Bản dùng: **Fairy-Stockfish 14.0.1 XQ** (tag `fairy_sf_14_0_1_xq`, 11/2021), bản *largeboard* x86-64 chính thức (bàn tới 12 cột × 10 hàng), cho Windows và Linux. Đây là bản phát hành mới nhất của FSF (kiểm ngày 27/12/2026); nó có sẵn **mạng NNUE cho cờ tướng và janggi** ngay trong file chạy, nên file nặng khoảng 24 MB (bản 14 dùng tới 26/12/2026: 2 MB). Fog Chess không sửa FSF. Windows và Linux dùng bản chính thức; macOS và Android không có bản chính thức nên project tự biên dịch **đúng commit đó** (roadmap 59, [dev/packaging.md](../dev/packaging.md)), `SOURCE.txt` trong gói nói rõ. Trong tài liệu này "FSF 14" chỉ cả hai bản; chỗ nào hai bản khác nhau thì ghi rõ.
- `scripts/lib/fsf.mjs` tải binary từ trang release, kiểm SHA-256 đã ghim, rồi đặt vào `engines/fairy-stockfish/` (thư mục bị `.gitignore`) cùng `Copying.txt` (văn bản GPL-3, cũng kiểm SHA-256) và `SOURCE.txt` (tên tác giả, giấy phép, link mã nguồn đúng phiên bản, link và SHA-256 của binary). `setup`, `check`, `e2e` và `dist` gọi nó; tải hỏng thì `setup`, `check`, `e2e` chỉ cảnh báo, `dist` thì dừng.
- Bản đóng gói chứa nguyên thư mục đó ở `resources/engines/fairy-stockfish/` (cả ba file). Phát hành bản đóng gói nghĩa là phân phối lại FSF: giữ nguyên `Copying.txt` và `SOURCE.txt` cạnh binary là cách đáp ứng nghĩa vụ "kèm giấy phép, chỉ chỗ lấy mã nguồn" của GPL-3. Phần code của Fog Chess vẫn là chương trình riêng, chỉ trao đổi dòng chữ với FSF. (Đây là cách hiểu thông thường về GPL, không phải ý kiến pháp lý.)
- Linux ARM, Windows ARM và iOS không có bot `fsf`, mọi thứ khác vẫn chạy. iOS không cho app mở chương trình khác ([app-mobile.md](../app-mobile.md)).

## Tìm binary

| Ai | Thứ tự |
|---|---|
| `chess-host` | Tham số `--fsf <file>`; biến môi trường `FOG_CHESS_FSF`; `engines/fairy-stockfish/fairy-stockfish[.exe]` trong thư mục chứa exe hoặc thư mục hiện tại, hay một thư mục cha của chúng (`chess_fsf::find_binary`) |
| App đã đóng gói | `resources/engines/fairy-stockfish/fairy-stockfish[.exe]`, truyền cho host bằng `--fsf` |
| App khi dev | `FOG_CHESS_FSF`, rồi `<repo>/engines/fairy-stockfish/…` |
| `chess-cli` | Như `chess-host` (không có `--fsf`) |

Thư mục làm việc của engine là thư mục tạm của hệ điều hành. Không tìm thấy binary, hoặc binary không trả lời `uci` bằng dòng `id name Fairy-Stockfish…`, thì `ListBrains` không có `fsf`; host ghi lý do ra stderr và chạy bình thường.

## Bot chơi thế nào

1. **Lần đầu cần** (`ListBrains`), host chạy FSF một lần, thử mọi biến thể của catalog và nhớ những biến thể bot chơi được (`chess_fsf::plays`): đó là `BrainInfo.variants` ([protocol.md](../protocol.md)). Giao diện làm mờ `fsf` ở biến thể khác và không cho bắt đầu ván. Lần chạy đầu quá 10 giây (máy rất chậm, trình diệt virus đọc cả file) thì danh sách lần đó không có `fsf`, nhưng host vẫn đợi ở thread riêng tới 180 giây; giao diện hỏi lại mỗi khi mở trang Chơi hay Online (roadmap 50; trước đó bot vắng tới khi mở lại app). `stockfish` và `pikafish` cũng vậy.
   - **Ván ghép từ menu** (roadmap 50, `crates/host/src/offers.rs`): host ghép thử loại cờ `classic` với mọi tổ hợp cách chơi trên mọi bàn rồi hỏi `plays`, nên danh sách có cả id như `classic-square-8`, `classic_checks_drops-shogi`, `classic_fog-square-10`: 354 ván (28/12/2026; 124 trong đó có sương) trên 10 bàn, với các cách chơi thả quân, ba lần chiếu, tuyệt chủng, hết nước là thua, ăn hết để thắng, xáo hàng sau, sương mù, 3 hay 4 hàng quân. Chỉ xét cách chơi không bốc gì từ seed (trừ `shuffle`): với cách chơi khác, engine hiểu quân của ván này mà có thể không hiểu quân của ván sau. Một tổ hợp chỉ được thử khi bớt cách chơi cuối ra thì engine chơi được, và các bàn chia cho mọi nhân CPU. Khi mở ván, host vẫn kiểm lại trên biến thể thật.
2. **`NewGame` với `fsf`** (`FsfBrain::prepare`): biến thể trùng hẳn janggi hay cờ tướng có sẵn của FSF (`FsfVariant.builtin`, mục "Janggi" của [fsf-variants.md](fsf-variants.md) và "Cờ tướng" dưới) thì chỉ chọn `UCI_Variant janggi` hay `xiangqi`; còn lại dịch biến thể thành một mục `[fc-<id>]` của `variants.ini`, ghi ra file tạm `fog-chess-fsf-<pid>-<n>.ini` trong thư mục làm việc (tên chỉ có ASCII, vì FSF mở đường dẫn bằng chuỗi hẹp), nạp bằng `setoption name VariantPath`, xóa file, rồi chọn `UCI_Variant`. Sau đó so **perft 1 của FSF ở thế ban đầu với tập nước của core** (biến thể có bước xếp quân thì so ở thế đã xếp, `GameState::lined_up`); lệch thì ván không bắt đầu (`Error` "fsf cannot play …").
3. **Mỗi nước**: dựng FEN từ `PlayerView` (`view_fen`), gửi `position fen …`, `go movetime <ms>` (kèm `searchmoves` là mọi nước hợp lệ của core khi biến thể cấm chiếu hết bằng Tốt thả, xem mục "Lỗi của FSF 14 đã gặp"), rồi tìm `bestmove` trong `view.legal_moves` (`find_move`). Nước không có trong `legal_moves` là lỗi.
4. **Độ khó** (roadmap 06, `fsf_level`): thời gian nghĩ và `setoption name Skill Level` (0..20, 20 = mạnh nhất) theo 5 mức của giao diện:

   | Mức | 1 | 2 | 3 | 4 (mặc định) | 5 |
   |---|---|---|---|---|---|
   | Thời gian | 100 ms | 200 ms | 300 ms | 500 ms (`PLAYER_TIME`) | 1,5 s |
   | `Skill Level` | 0 | 4 | 10 | 20 | 20 |

   Mức 4 và 5 không gửi lệnh `Skill Level` (mặc định của FSF đã là 20). Ở `Skill Level` thấp FSF tự chọn nước kém hơn nước tốt nhất (ngẫu nhiên bên trong engine), nên cùng seed vẫn có thể đi khác nhau. Test `the_weakest_level_still_plays_legal_moves` chơi mức 1 trọn ván với `random` mà không phải nhờ `alphabeta` chơi nốt.
5. **Bước xếp quân** (`view.arranging`, janggi): FSF không chọn cách xếp, nên `alphabeta` chọn (ngẫu nhiên theo seed như mọi bot) mà không tính là lỗi; từ nước đầu FSF chơi.
6. **Lỗi giữa ván** (engine chết, quá giờ, nước lạ): bot ghi lỗi ra stderr và **`alphabeta` chơi nốt ván** (`FsfBrain::fell_back()`). Ván không bao giờ dừng vì FSF.

Mỗi ván không sương có một process FSF, ván trong sương có tối đa bốn. Ván mới hay đóng app thì process cũ nhận `quit`, đợi 2 giây, rồi bị kill.

**Không rò rỉ**: bot chỉ nhận `PlayerView` (bất biến 4). `view_fen` từ chối view có ô `Fog` hoặc quân `hidden`; `fsf_variant` không dịch biến thể có sương hay mai phục. Vì vậy FEN gửi cho FSF là thứ bên đó đã thấy hết, hoặc trong sương là một bàn bot tự đoán.

FEN dựng từ view: quân trong `cells`; quyền nhập thành từ `unmoved` (xe chưa đi gần nhất, cách vua ít nhất 3 cột; là quân ngoài cùng thì viết `K`/`Q`, không thì viết chữ cột kiểu Shredder); ô bắt qua đường từ `en_passant.target`; đếm 50 nước từ `halfmove_clock`; với `fischer_castling` (roadmap 32) quyền nhập thành luôn viết bằng chữ cột và engine được bật `UCI_Chess960`, nên hai bên cùng viết nước nhập thành là Vua vào ô Xe; số nước = `ply / 2 + 1`. Roadmap 22: tay hai bên trong `[…]` ngay sau bàn cờ, quân đã phong cấp viết `+S` (shogi) hay `Q~` (Tốt cờ vua), số lần chiếu **còn lại** của `three-check` (`3+3`) đứng trước hai bộ đếm; ở `makruk` đang đếm, hai bộ đếm đó thành giới hạn và số đã đếm, tính theo nửa nước (`giới hạn × 2`). Nước thả viết kiểu UCI `P@e5`.

**Thông tin không gửi cho FSF**:

- Lịch sử các thế: FSF chỉ thấy thế hiện tại (trừ nước bỏ lượt vừa đi, mục "Janggi" của [fsf-variants.md](fsf-variants.md)), nên không biết thế nào sắp lặp ba lần. Core vẫn xử hòa do lặp thế như thường. Ở biến thể có `[perpetual]` (roadmap 24) lặp thế có thể là **thua**, nên bot tự nhớ nước nó đã chọn ở mỗi thế (`FsfBrain::stale_moves`): thế sắp lặp đủ số lần thì nước cũ bị loại khỏi `searchmoves`, trừ khi không còn nước nào khác. FSF 14 không có luật đuổi mãi (`chasingRule` là của bản sau): cách trên chặn luôn trường hợp đó.
- Giới hạn số nước của biến thể (hòa vì `max_plies`).
- Cách đếm 50 nước: core đặt lại bộ đếm khi quân có `promotes_to` đi (tốt, quân shogi, bia của makruk); FSF chỉ đặt lại khi quân kiểu tốt của nó đi. Với quân dịch thành quân tùy biến (Bạc, Mã, Hương của shogi, bia), FSF có thể thấy hòa 50 nước gần hơn thực tế. Kết quả ván luôn do core quyết định.

## Trong sương

Roadmap 41. FSF không biết sương là gì và không được thấy ván thật, nên trong sương nó không tự chơi. `alphabeta` chơi như ở [bots.md](bots-fog.md#trong-sương-roadmap-03): giữ niềm tin, đoán cả bàn nhiều lần, chấm mọi nước trên từng bàn đoán. FSF thêm ý kiến thứ hai trên mỗi bàn đoán đó (`trait Judge` của `chess-brain`, `FsfJudge` của `chess-fsf`).

- **Cách hỏi**: `MultiPV` = 500 rồi `go nodes 1000` trên mỗi bàn đoán, nên một lần hỏi có điểm của mọi nước (`Engine::score_moves`), mất khoảng 1 ms; phần tìm kiếm của chính bot mất khoảng 6 ms. Mỗi thread đoán bàn có một process FSF riêng, mở cùng lúc khi bắt đầu ván. Mỗi process dùng khoảng 100 MB bộ nhớ, nên một ván như vậy tốn khoảng 400 MB cho engine; ván xong thì trả lại. Mở ván mất 2,3–2,6 giây trên máy đang bận (cờ thường, một process: 2,0 giây).
- **Cách cộng**: điểm của FSF và của bot cùng được quy ra kỳ vọng thắng rồi lấy trung bình, mỗi bên một nửa (`JUDGE_WEIGHT` = 50). Chỉ tin FSF thì yếu hơn: nó không biết quân nào đang ẩn trong sương. Số đo: [bots.md](bots-measured.md#fairy-stockfish-chấm-các-bàn-đoán-roadmap-41).
- **Luật của bàn đoán** (`in_the_open` trong `judge.rs`): biến thể đó bỏ sương. Nếu FSF không chơi được luật bắt vua kèm luật khác (cung của cờ tướng, thả quân, đích) thì bàn đoán được chấm theo luật chiếu hết; hai luật chỉ khác nhau ở nước cuối. Bàn đoán mà bên đi ăn được ngay quân royal của địch thì không hỏi FSF, vì luật chiếu hết không có thế như vậy, và bot đã tự thấy là thắng.
- **Mức độ khó** là mức của `alphabeta` (thời gian nghĩ, nước bừa), không dùng `Skill Level`. Elo ghi trên thẻ cũng là của `alphabeta`, vì "> 2850" chỉ đúng ở cờ không sương. `with_rating` (`UCI_Elo`) bị từ chối trong sương.
- **Chơi được 6 biến thể**: `fog`, `fantasy-fog`, `xiangqi-fog`, `crazyhouse-fog`, `hill-fog`, `race-fog`. Biến thể có sương khác vẫn bị từ chối vì lý do còn lại của nó (bản đồ, mai phục, bàn lớn, hơn hai người…). Roadmap 43 đã thử cho engine chấm như trên bàn trống ở biến thể có bản đồ hay mai phục: không mạnh hơn, nên không dùng ([số đo](bots-measured.md#trong-sương-có-bản-đồ-hay-mai-phục-roadmap-43-không-dùng)).
- **Engine hỏng giữa ván**: thread đó báo một lần ra stderr rồi `alphabeta` tự chấm phần còn lại. Không ván nào dừng.
- **Không rò rỉ**: `Judge` chỉ nhận bàn đoán, dựng từ `PlayerView` và niềm tin của bot. Test `a_judge_is_shown_guesses_and_never_the_game` cho hai ván mà Trắng không phân biệt được: những bàn được đem hỏi giống hệt nhau.

## Máy phân tích

Roadmap 40. Phân tích sau ván và bàn phân tích ([game.md](match.md#phân-tích-sau-ván-bàn-phân-tích)) của biến thể dịch được dùng FSF thay cho tìm kiếm của mình (`crates/host/src/analysis.rs`, `Analyst`; `Session::judge`, `Engine::search`).

- Mỗi thế 80 000 nút (`FSF_NODES`), khoảng 0,2 giây. Giới hạn nút chứ không giới hạn giờ, nên cùng thế thì cùng điểm. Điểm là centipawn theo bên đi, đường tới chiếu hết là ±10 000 như trước, nên các mức "thiếu chính xác", "sai lầm" giữ nguyên ngưỡng.
- **Mỗi thế chấm lại từ đầu** (`Engine::forget`): `ucinewgame` chỉ xóa bảng băm; bảng Tốt và bảng quân của engine còn lại từ thế trước và làm lệch điểm (thấy ở `crazyhouse`). Đặt lại `Threads` dựng lại cả hai bảng đó. Test `a_position_is_always_judged_the_same`.
- FSF không biết lịch sử ván, nên điểm của nó không tính việc thế sắp lặp ba lần.
- Không có engine, biến thể nó không chơi được, hay engine hỏng: `alphabeta` chấm. Hỏng giữa chừng thì những gì đã chấm bị bỏ, cả ván chấm lại bằng một máy.
- Bàn phân tích gửi cho FSF **cả bàn thật**. Không vi phạm bất biến 1: phân tích chỉ mở khi không còn gì bị che, và biến thể có sương không dịch được.

## Lỗi của FSF 14 đã gặp

- **Tốt phong cấp tùy chọn trên bàn dưới 10 hàng** (`mandatoryPawnPromotion = false`): tốt đứng ở hàng cuối vẫn được đi thẳng ra khỏi bàn (`g8g9` ở makruk). Vì vậy quân kiểu tốt chỉ dịch thành `pawn` của FSF khi cần (đi 2 ô, nhiều lựa chọn phong cấp, hay phong cấp bắt buộc); quân phong cấp tùy chọn một lựa chọn (bia) thành quân tùy biến phong cấp kiểu shogi. Tốt FSF phong cấp tùy chọn chỉ được dùng trên bàn đủ 10 hàng.
- **Lệnh `check` (kiểm `variants.ini`) bị crash** khi một bên có số Xe nhập thành khác 2 (`check_standard_castling`). Chỉ lệnh kiểm bị, nạp biến thể qua UCI thì không. Biến thể thử trong test dùng `shah` (không nhập thành) làm quân royal.
- **Chiếu hết bằng Tốt thả vẫn có trong danh sách nước** (`shogiPawnDropMateIllegal`): FSF chỉ coi nó là thua khi tìm kiếm, `go perft 1` vẫn đếm nó. Vì vậy bot gửi `searchmoves`, và test so tập nước bỏ riêng các nước này ra (8 nước trong 5 640 thế, in trong thông báo lỗi nếu có nước lệch khác).
- Tên biến thể không có thì `UCI_Variant` **im lặng bỏ qua**; tên đã có thì định nghĩa đầu được giữ. Vì vậy mỗi ván kiểm perft 1 ngay sau khi nạp.
- **Khóa ini lạ bị bỏ qua** (lệnh `check` thì báo `Invalid option`): bản 14.0.1 XQ không còn `kingType`, nên mục viết kiểu cũ nạp được nhưng Vua đi như Vua thường. Test `the_engine_accepts_every_section` chạy lệnh `check` trên mọi mục và không chấp nhận lời báo nào.

## Không làm được

- `marseillais`, `rifle`, `circe`, `andernach` (roadmap 32): file chạy Fairy-Stockfish 14 đang kèm không có khóa ini nào cho bốn luật này (tìm trong chính file chạy, không có tên khóa nào nói tới nhiều nước một lượt, ăn tại chỗ, sống lại hay đổi phe). Muốn có phải sửa mã nguồn engine. Bốn biến thể vẫn chơi được với `alphabeta`.

- Cờ úp (roadmap 44): FSF không có quân mà không ai biết là quân gì, nên mọi ván `facedown` bị từ chối ("Có quân úp…"), cả trong sương. Bot chơi được: `alphabeta`, `greedy`, `random`.

- Vật phẩm (roadmap 51): FSF không có hành động "dùng một món lên một ô", nên biến thể có `[[items]]` và mọi trận của hành trình bị từ chối ("Mỗi bên mang vật phẩm…"). Trận của hành trình đấu với `greedy` hay `alphabeta`.

## Chưa làm

- Gửi lịch sử nước cho FSF (để nó biết lặp thế; hiện chỉ có cách tự tránh nước cũ ở trên, và nước bỏ lượt vừa đi của janggi).
- Dịch `atomic` sang `blastOnCapture`: luật khác nhau. Ở `atomic` của core Tốt cũng chết trong vụ nổ; FSF 14 cho Tốt sống sót và điều đó viết cứng trong engine, không có khóa ini nào đổi được (roadmap 29 xem lại, giữ từ chối).
- Dịch `forced_capture` sang `mustCapture` ở biến thể không phải `lose_all`: roadmap 29 chỉ dịch nó cho cờ ăn hết để thắng (`antichess`), nơi luật hai bên giống hệt và test so tập nước kiểm được. Biến thể còn lại có luật này (`checkers-10`…) còn vướng quân `jump`, bàn 10×10 và ăn liên tiếp, thứ FSF không có.
