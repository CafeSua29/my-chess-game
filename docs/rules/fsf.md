# Fairy-Stockfish (bot `fsf`)

Fairy-Stockfish (FSF) là engine mạnh cho cờ vua và các biến thể (cờ tướng, shogi, makruk…), giấy phép **GPL-3**. Fog Chess chạy nó như **một chương trình riêng** nói chuyện qua UCI (stdin/stdout), không link vào code của mình. Bot `fsf` chỉ có khi tìm thấy binary của FSF, và chỉ chơi các biến thể mà nó biểu diễn được. Từ roadmap 40 nó cũng là máy phân tích của các biến thể không sương đó; từ roadmap 41 nó chơi được cả trong sương, bằng cách chấm những bàn mà `alphabeta` đoán (mục [Trong sương](#trong-sương)). Roadmap 05; lịch sử và số đo: [history/05-fairy-stockfish.md](../history/05-fairy-stockfish.md).

Code ở `crates/fsf` (`chess-fsf`): `config.rs` (biến thể → `variants.ini`), `betza.rs` (cách đi → Betza), `notation.rs` (view → FEN, nước → UCI), `engine.rs` (process UCI), `brain.rs` (`FsfBrain`), `judge.rs` (`FsfJudge`, trong sương).

Cờ tướng còn có một bot engine khác, mạnh hơn: [pikafish.md](pikafish.md) (roadmap 47). Cờ vua thường cũng vậy: [stockfish.md](stockfish.md), Stockfish chính thức (27/12/2026). Các bot đứng cạnh nhau, không thay nhau.

## Giấy phép và binary

- Bản dùng: **Fairy-Stockfish 14.0.1 XQ** (tag `fairy_sf_14_0_1_xq`, 11/2021), bản *largeboard* x86-64 chính thức (bàn tới 12 cột × 10 hàng), cho Windows và Linux. Đây là bản phát hành mới nhất của FSF (kiểm ngày 27/12/2026); nó có sẵn **mạng NNUE cho cờ tướng và janggi** ngay trong file chạy, nên file nặng khoảng 24 MB (bản 14 dùng tới 26/12/2026: 2 MB). Fog Chess không sửa, không build lại FSF. Trong tài liệu này "FSF 14" chỉ cả hai bản; chỗ nào hai bản khác nhau thì ghi rõ.
- `scripts/lib/fsf.mjs` tải binary từ trang release, kiểm SHA-256 đã ghim, rồi đặt vào `engines/fairy-stockfish/` (thư mục bị `.gitignore`) cùng `Copying.txt` (văn bản GPL-3, cũng kiểm SHA-256) và `SOURCE.txt` (tên tác giả, giấy phép, link mã nguồn đúng phiên bản, link và SHA-256 của binary). `setup`, `check`, `e2e` và `dist` gọi nó; tải hỏng thì `setup`, `check`, `e2e` chỉ cảnh báo, `dist` thì dừng.
- Bản đóng gói chứa nguyên thư mục đó ở `resources/engines/fairy-stockfish/` (cả ba file). Phát hành bản đóng gói nghĩa là phân phối lại FSF: giữ nguyên `Copying.txt` và `SOURCE.txt` cạnh binary là cách đáp ứng nghĩa vụ "kèm giấy phép, chỉ chỗ lấy mã nguồn" của GPL-3. Phần code của Fog Chess vẫn là chương trình riêng, chỉ trao đổi dòng chữ với FSF. (Đây là cách hiểu thông thường về GPL, không phải ý kiến pháp lý.)
- Máy không phải x86-64 (ví dụ ARM) không có bản chính thức: không có bot `fsf`, mọi thứ khác vẫn chạy.

## Tìm binary

| Ai | Thứ tự |
|---|---|
| `chess-host` | Tham số `--fsf <file>`; biến môi trường `FOG_CHESS_FSF`; `engines/fairy-stockfish/fairy-stockfish[.exe]` trong thư mục chứa exe hoặc thư mục hiện tại, hay một thư mục cha của chúng (`chess_fsf::find_binary`) |
| App đã đóng gói | `resources/engines/fairy-stockfish/fairy-stockfish[.exe]`, truyền cho host bằng `--fsf` |
| App khi dev | `FOG_CHESS_FSF`, rồi `<repo>/engines/fairy-stockfish/…` |
| `chess-cli` | Như `chess-host` (không có `--fsf`) |

Thư mục làm việc của engine là thư mục tạm của hệ điều hành. Không tìm thấy binary, hoặc binary không trả lời `uci` bằng dòng `id name Fairy-Stockfish…`, thì `ListBrains` không có `fsf`; host ghi lý do ra stderr và chạy bình thường.

## Bot chơi thế nào

1. **Lần đầu cần** (`ListBrains`), host chạy FSF một lần, thử mọi biến thể của catalog và nhớ những biến thể bot chơi được (`chess_fsf::plays`): đó là `BrainInfo.variants` ([protocol.md](../protocol.md)). Giao diện làm mờ `fsf` ở biến thể khác và không cho bắt đầu ván.
2. **`NewGame` với `fsf`** (`FsfBrain::prepare`): biến thể trùng hẳn janggi hay cờ tướng có sẵn của FSF (`FsfVariant.builtin`, mục "Janggi" và "Cờ tướng" dưới) thì chỉ chọn `UCI_Variant janggi` hay `xiangqi`; còn lại dịch biến thể thành một mục `[fc-<id>]` của `variants.ini`, ghi ra file tạm `fog-chess-fsf-<pid>-<n>.ini` trong thư mục làm việc (tên chỉ có ASCII, vì FSF mở đường dẫn bằng chuỗi hẹp), nạp bằng `setoption name VariantPath`, xóa file, rồi chọn `UCI_Variant`. Sau đó so **perft 1 của FSF ở thế ban đầu với tập nước của core** (biến thể có bước xếp quân thì so ở thế đã xếp, `GameState::lined_up`); lệch thì ván không bắt đầu (`Error` "fsf cannot play …").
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

- Lịch sử các thế: FSF chỉ thấy thế hiện tại (trừ nước bỏ lượt vừa đi, mục "Janggi"), nên không biết thế nào sắp lặp ba lần. Core vẫn xử hòa do lặp thế như thường. Ở biến thể có `[perpetual]` (roadmap 24) lặp thế có thể là **thua**, nên bot tự nhớ nước nó đã chọn ở mỗi thế (`FsfBrain::stale_moves`): thế sắp lặp đủ số lần thì nước cũ bị loại khỏi `searchmoves`, trừ khi không còn nước nào khác. FSF 14 không có luật đuổi mãi (`chasingRule` là của bản sau): cách trên chặn luôn trường hợp đó.
- Giới hạn số nước của biến thể (hòa vì `max_plies`).
- Cách đếm 50 nước: core đặt lại bộ đếm khi quân có `promotes_to` đi (tốt, quân shogi, bia của makruk); FSF chỉ đặt lại khi quân kiểu tốt của nó đi. Với quân dịch thành quân tùy biến (Bạc, Mã, Hương của shogi, bia), FSF có thể thấy hòa 50 nước gần hơn thực tế. Kết quả ván luôn do core quyết định.

## Trong sương

Roadmap 41. FSF không biết sương là gì và không được thấy ván thật, nên trong sương nó không tự chơi. `alphabeta` chơi như ở [bots.md](bots.md#trong-sương-roadmap-03): giữ niềm tin, đoán cả bàn nhiều lần, chấm mọi nước trên từng bàn đoán. FSF thêm ý kiến thứ hai trên mỗi bàn đoán đó (`trait Judge` của `chess-brain`, `FsfJudge` của `chess-fsf`).

- **Cách hỏi**: `MultiPV` = 500 rồi `go nodes 1000` trên mỗi bàn đoán, nên một lần hỏi có điểm của mọi nước (`Engine::score_moves`), mất khoảng 1 ms; phần tìm kiếm của chính bot mất khoảng 6 ms. Mỗi thread đoán bàn có một process FSF riêng, mở cùng lúc khi bắt đầu ván. Mỗi process dùng khoảng 100 MB bộ nhớ, nên một ván như vậy tốn khoảng 400 MB cho engine; ván xong thì trả lại. Mở ván mất 2,3–2,6 giây trên máy đang bận (cờ thường, một process: 2,0 giây).
- **Cách cộng**: điểm của FSF và của bot cùng được quy ra kỳ vọng thắng rồi lấy trung bình, mỗi bên một nửa (`JUDGE_WEIGHT` = 50). Chỉ tin FSF thì yếu hơn: nó không biết quân nào đang ẩn trong sương. Số đo: [bots.md](bots.md#fairy-stockfish-chấm-các-bàn-đoán-roadmap-41).
- **Luật của bàn đoán** (`in_the_open` trong `judge.rs`): biến thể đó bỏ sương. Nếu FSF không chơi được luật bắt vua kèm luật khác (cung của cờ tướng, thả quân, đích) thì bàn đoán được chấm theo luật chiếu hết; hai luật chỉ khác nhau ở nước cuối. Bàn đoán mà bên đi ăn được ngay quân royal của địch thì không hỏi FSF, vì luật chiếu hết không có thế như vậy, và bot đã tự thấy là thắng.
- **Mức độ khó** là mức của `alphabeta` (thời gian nghĩ, nước bừa), không dùng `Skill Level`. Elo ghi trên thẻ cũng là của `alphabeta`, vì "> 2850" chỉ đúng ở cờ không sương. `with_rating` (`UCI_Elo`) bị từ chối trong sương.
- **Chơi được 6 biến thể**: `fog`, `fantasy-fog`, `xiangqi-fog`, `crazyhouse-fog`, `hill-fog`, `race-fog`. Biến thể có sương khác vẫn bị từ chối vì lý do còn lại của nó (bản đồ, mai phục, bàn lớn, hơn hai người…). Roadmap 43 đã thử cho engine chấm như trên bàn trống ở biến thể có bản đồ hay mai phục: không mạnh hơn, nên không dùng ([số đo](bots.md#trong-sương-có-bản-đồ-hay-mai-phục-roadmap-43-không-dùng)).
- **Engine hỏng giữa ván**: thread đó báo một lần ra stderr rồi `alphabeta` tự chấm phần còn lại. Không ván nào dừng.
- **Không rò rỉ**: `Judge` chỉ nhận bàn đoán, dựng từ `PlayerView` và niềm tin của bot. Test `a_judge_is_shown_guesses_and_never_the_game` cho hai ván mà Trắng không phân biệt được: những bàn được đem hỏi giống hệt nhau.

## Máy phân tích

Roadmap 40. Phân tích sau ván và bàn phân tích ([game.md](game.md#phân-tích-sau-ván-bàn-phân-tích)) của biến thể dịch được dùng FSF thay cho tìm kiếm của mình (`crates/host/src/analysis.rs`, `Analyst`; `Session::judge`, `Engine::search`).

- Mỗi thế 80 000 nút (`FSF_NODES`), khoảng 0,2 giây. Giới hạn nút chứ không giới hạn giờ, nên cùng thế thì cùng điểm. Điểm là centipawn theo bên đi, đường tới chiếu hết là ±10 000 như trước, nên các mức "thiếu chính xác", "sai lầm" giữ nguyên ngưỡng.
- **Mỗi thế chấm lại từ đầu** (`Engine::forget`): `ucinewgame` chỉ xóa bảng băm; bảng Tốt và bảng quân của engine còn lại từ thế trước và làm lệch điểm (thấy ở `crazyhouse`). Đặt lại `Threads` dựng lại cả hai bảng đó. Test `a_position_is_always_judged_the_same`.
- FSF không biết lịch sử ván, nên điểm của nó không tính việc thế sắp lặp ba lần.
- Không có engine, biến thể nó không chơi được, hay engine hỏng: `alphabeta` chấm. Hỏng giữa chừng thì những gì đã chấm bị bỏ, cả ván chấm lại bằng một máy.
- Bàn phân tích gửi cho FSF **cả bàn thật**. Không vi phạm bất biến 1: phân tích chỉ mở khi không còn gì bị che, và biến thể có sương không dịch được.

## Biến thể dịch được

Hiện có **20 / 89** không sương: `antichess` (roadmap 29), `bughouse` (roadmap 48, mục "Bughouse"), `capablanca`, `courier`, `crazyhouse`, `extinction` (roadmap 29), `hill`, `horde` và `racing-kings` (roadmap 45, có sẵn của FSF: `horde`, `racingkings`; chỉ khi biến thể trùng hẳn, hàm `builtin_race_or_horde`), `janggi` (roadmap 29, janggi có sẵn của FSF), `knightmate` (Vua-Mã thành `king = k:N`), `makruk`, `minishogi`, `open`, `shatranj`, `shogi`, `shogi-lite`, `standard`, `three-check`, `xiangqi` (cờ tướng có sẵn của FSF, mục "Cờ tướng"). Xem bảng và lý do: `cargo run -p chess-cli -- fsf`; xem file `variants.ini` sinh ra: `chess-cli fsf --variant <id>`.

Biến thể bị từ chối kèm **mọi** lý do (tiếng Việt, hiện trong CLI và lỗi của host):

| Lý do | Biến thể |
|---|---|
| Có sương mù (6 biến thể vẫn chơi được bằng cách chấm bàn đoán, mục [Trong sương](#trong-sương)) | mọi biến thể `*-fog`, `fog`, `river-10`, `wild-12`, `mega-16`, `legends-12` |
| Có mai phục | `ambush-fog`, `mythic-fog`, `wild-12`, `chaos-fog`, `dungeon-fog` |
| Có bản đồ (ô địa hình, cổng, địa hình đổi) | `chaos-10`, `quake-fog`, `rocks-fog`, `river-10`, `wild-12`, `mega-16`, `chaos-fog`, `dungeon-12`, `dungeon-fog`, `beasts-10`, `builders-fog`, `forest-fog`, `glacier-10`, `labyrinth-12`, `legends-12`, `marsh-fog`, `necropolis-fog`, `ruins-fog`, `sanctum-10` |
| Đích (`[goal]`) mà không thắng bằng chiếu hết, hay tính nhiều loại quân (roadmap 22: `hill` đã dịch được) | `hill-fog`, `race-fog` (cùng với sương) |
| Ăn hết quân (`capture_all`), ăn nhiều nhất (`max_capture`), không ăn quân (`benedict`) (roadmap 22) | `checkers`, `draughts-10`; `benedict` |
| Thả quân mà không thắng bằng chiếu hết (roadmap 22) | `crazyhouse-fog` (cùng với sương) |
| Ăn quân gây nổ (`atomic`, roadmap 10): FSF cho Tốt sống sót trong vụ nổ, core thì không | `atomic` |
| Bắt buộc ăn (`forced_capture`, roadmap 12) mà không phải cờ ăn hết để thắng (`lose_all`, roadmap 29), ăn liên tiếp (`chain_captures`, roadmap 12) | `checkers-10`, `checkers`, `draughts-10` |
| Luật tuyệt chủng (`extinction`, roadmap 20) mà không thắng bằng ăn quân royal, hay hai bên lúc đầu có các loại quân khác nhau (roadmap 29: `extinction` đã dịch được) | (chưa có biến thể nào; cách chơi `extinction` ghép với loại cờ khác có thể dính) |
| Mỗi lượt nhiều nước (`moves_per_turn`, roadmap 20): FSF 14 không có luật này | `marseillais` |
| Ăn mà không di chuyển (`rifle`, roadmap 20): FSF 14 không có luật này | `rifle` |
| Quân ăn quân thì đổi phe (`andernach`, roadmap 21): FSF 14 không có luật này | `andernach` |
| Quân bị ăn sống lại ở ô xuất phát (`circe`, roadmap 21): FSF 14 không có luật này | `circe` |
| Mỗi bên một số nước mỗi lượt (`moves_by_side`, roadmap 21) | `monster` |
| Lũy tiến (`progressive`, roadmap 21) | `progressive` |
| Quân hai phe úp chung (`covered`, roadmap 46): FSF không có quân mà không ai biết là quân gì, cũng không có bậc quân (`prey`) | `banqi` |
| Hai bàn (`tables`, roadmap 46) mà khác `bughouse` | (chưa có biến thể nào) |
| Con vịt (`duck`, roadmap 45), hết nước là thắng (`stalemate_wins`): FSF 14 không có hai luật này | `duck` |
| Cấm chiếu (`no_checks`), một bên không có Vua (`kingless`), còn một lượt đáp (`[goal] reply`), Tốt chỉ bị bắt qua đường khi đi từ một vùng (`en_passant_from`) (roadmap 45), khi biến thể không trùng hẳn `racing-kings` hay `horde` | (chưa có biến thể nào) |
| Chiếu n lần (`checks_to_win`) mà không thắng bằng chiếu hết, hay hơn 9 lần | (chưa có biến thể nào; `three-check` dịch được từ roadmap 22) |
| Có hơn hai người chơi (roadmap 15) | mọi biến thể ghép trên bàn chữ thập và `hex-11-3`, `hex-13-6` |
| Bàn lục giác (roadmap 15) | mọi biến thể ghép trên bàn `hex-*` |
| Bàn tròn (roadmap 41) | `circular`, `byzantine`, mọi biến thể ghép trên bàn `round-*` |
| Bàn Tam Quốc (roadmap 19: ba nửa bàn nối ở bờ sông) | `three-kingdoms`, `three-kingdoms-fog` (cùng với "hơn hai người" và "thu phục quân") |
| Có luật thu phục quân (`annex`, roadmap 19) | `three-kingdoms`, `three-kingdoms-fog` |
| Cờ Tư Lệnh (roadmap 23: quân chở quân, bắn không rời chỗ, phòng không, anh hùng), mất một nhóm quân là thua (`[[losses]]`), tính điểm (`[points]`, roadmap 25) | `commander-chess`, `commander-fog`, `commander-total`, `commander-total-fog` |
| Được bỏ lượt (`pass`), hai Tướng đối mặt (`bikjang`) (roadmap 24), chọn cách xếp quân (`[[lineups]]`), tính điểm quân còn lại (roadmap 26), khi biến thể không trùng hẳn janggi có sẵn của FSF (roadmap 29, mục "Janggi") | (chưa có biến thể nào; `janggi` đi đường có sẵn) |
| Luật đổi quân (`[trade]`), chỉ phong cấp khi đi vào vùng (`[promotions] on_entry`), ký hiệu quân có dấu (`É`, `Â`, `Ŵ`) (roadmap 24) | `chu-shogi`, `chu-shogi-fog` |
| Bàn lớn hơn 12×10 | `bestiary-12`, `chu-shogi` (12×12), `wild-12`, `mega-16`, `dungeon-12`, `labyrinth-12`, `legends-12` |

Các lý do trong bảng trên được xét trước; dính một trong số đó thì không xét tiếp. Sau đó mới tới: số loại quân royal khác 1, luật chiếu hết mà một bên không có đúng một quân royal, từng quân (mục "Quân") và các ràng buộc dưới đây.

Dịch ở mức biến thể:

| Fog Chess | FSF |
|---|---|
| Cỡ bàn | `maxFile`, `maxRank` |
| Quân royal ở luật `checkmate` | `king`; cách đi khác Vua thì viết kèm chuỗi Betza của nó (`king = g:W` cho Tướng cờ tướng, `king = k:N` cho Vua-Mã). Bản 14 viết bằng khóa `kingType`, bản 14.0.1 XQ không còn khóa đó |
| Luật `capture_royal` | quân royal là quân thường; `extinctionValue = loss`, `extinctionPieceTypes = <chữ>`; tắt luật 50 nước và lặp thế (`nMoveRule = 0`, `nFoldRule = 0`). Có `extinction` (roadmap 29) thì `extinctionPieceTypes` gồm chữ của quân royal và của mọi loại quân lúc đầu (`kpnbrq` ở biến thể `extinction`) |
| Luật `lose_all` (roadmap 29) | antichess của FSF: không quân royal, `extinctionValue = win`, `extinctionPieceTypes = *` (mất hết quân là thắng), `stalemateValue = win` (hết nước là thắng), `mustCapture = true` khi có `forced_capture`; `nMoveRule = 50`, `nFoldRule` = `repetition` |
| Luật `checkmate` | `nMoveRule = 50`, `nFoldRule` = `repetition` của biến thể (mặc định 3, shogi 4); có `[perpetual]` thì thêm `perpetualCheckIllegal = true` (roadmap 24) |
| Hết nước | `stalemateValue = draw`; `stalemateValue = loss` khi biến thể có `stalemate_loses` (roadmap 20: `xiangqi`, `shogi-lite`, `shatranj`) |
| Vùng giới hạn nước đi (`to_zone`, cung, sông) | `mobilityRegionWhite…`, `mobilityRegionBlack…` (ô tuyệt đối) |
| Tướng không được đối mặt (rule trượt dọc cột chỉ ăn quân royal của Tướng cờ tướng) | `flyingGeneral = true` |
| Tốt cờ tướng (đi ngang khi đứng trong vùng) | `soldier`, `soldierPromotionRank` (hàng tương đối) |
| Tốt cờ vua (đi 2 ô, bắt qua đường) | `pawn`, `doubleStep`, `doubleStepRank`, `doubleStepRankMin` |
| Phong cấp nhiều lựa chọn (tốt) | `promotionRank`, `promotionPieceTypes`, `mandatoryPawnPromotion` |
| Phong cấp một quân (shogi, makruk) | `promotedPieceType = x:y …` (UCI có hậu tố `+`), `mandatoryPiecePromotion` |
| Nhập thành | `castlingKingPiece`, `castlingRookPiece`, `castlingKingFile`, `castlingKingsideFile`, `castlingQueensideFile`, `castlingRank` |
| Thế ban đầu | `startFen` |
| Thả quân (`[drops]`, roadmap 22) | `pieceDrops`, `capturesToHand`, `immobilityIllegal = true` (không thả, không đi không phong cấp vào ô không bao giờ đi được nữa); `firstRankPawnDrops` (`not_first_rank`, chỉ Tốt cờ vua); `dropNoDoubled` (`one_per_file`, chỉ một loại quân); `shogiPawnDropMateIllegal` (`no_mate`, chỉ Tốt shogi). Luật hạn chế khác → từ chối |
| Đích (`[goal]`, roadmap 22) | `flagPiece`, `whiteFlag`, `blackFlag`: một loại quân, chỉ ở `checkmate` |
| Chiếu n lần (`checks_to_win`, roadmap 22) | `checkCounting = true`, số lần còn lại trong FEN |
| Đếm nước (`[counting]`, roadmap 22) | `countingRule = makruk`, chỉ khi bảng giống hệt của makruk |

Ràng buộc kèm theo (vi phạm thì từ chối, kèm lý do): mọi quân phong cấp phải chung **một** hàng phong cấp (FSF chỉ có một `promotionRank`); quân royal không phong cấp; tốt cờ tướng không phong cấp; không lẫn phong cấp bắt buộc với tùy chọn; nhập thành chỉ một loại vua và một loại xe, vua đứng cùng cột ở hai bên, hàng đối xứng, đủ 2 ô mỗi phía; chỉ một loại tốt đi 2 ô, xuất phát cùng một hàng; ô bắt qua đường phải ở hàng 1–9 (trường FEN của FSF chỉ đọc một chữ số).

### Cờ tướng (bản 14.0.1 XQ)

Mạng NNUE của FSF chỉ dùng cho biến thể mang đúng tên `xiangqi` hay `janggi` của nó: một mục `[fc-xiangqi]` trong `variants.ini`, dù luật giống hệt, vẫn được chấm bằng hàm lượng giá cũ (file chạy không có khóa `nnueAlias` của các bản phát triển sau). Vì vậy biến thể **có đúng luật cờ tướng** được chơi bằng `xiangqi` có sẵn (`builtin_xiangqi` trong `config.rs`): không có `variants.ini`, `FsfVariant.builtin = true`, chữ cái là của FSF (`r n b a k c p`). Theo ghi chú phát hành của FSF, mạng này mạnh hơn lượng giá cũ khoảng 540 Elo ở cờ tướng và 300–350 Elo ở janggi; `janggi` vốn đã đi đường có sẵn nên tự được hưởng.

- **Thế nào là đúng luật cờ tướng** (`written_as_xiangqi`): bàn 9×10, chỉ gồm các quân `general`, `advisor`, `elephant`, `horse`, `chariot`, `cannon`, `soldier`, và bản dịch thường (`fsf_section`) của biến thể ra **đúng** các dòng của hằng `XIANGQI_RULES` (cung, sông, Tướng không đối mặt, Tốt qua sông, 50 nước, lặp 3 lần, cấm chiếu mãi, hết nước là thua). Quân đứng đâu cũng được (chấp quân, thế cờ), loại quân không có trên bàn thì được thiếu. Khác một dòng (ví dụ hết nước là hòa) thì biến thể đi đường dịch thường, tên `fc-<id>`, không có NNUE. Test `only_the_engines_own_xiangqi_is_played_as_it`.
- `chess_fsf::is_xiangqi` trả lời câu hỏi đó cho cả [Pikafish](pikafish.md) (`plays` của nó).
- Cùng cách đó, `chess_fsf::is_chess` so bản dịch với hằng `CHESS_RULES` cho [Stockfish](stockfish.md). Nó dịch bằng `section(variant, placed = false)`: hai lý do từ chối phụ thuộc chỗ quân đứng (nhập thành lệch chỗ, Tốt đi hai ô từ nhiều hàng) được bỏ qua, và các dòng `castling*`, `doubleStepRank*` không được so, vì Chess960 và ván mở từ thế cờ vẫn là cờ vua; Stockfish xét hai điều đó theo từng thế. Bot `fsf` không dùng hàm này: với nó cờ vua vẫn là một mục ini thường.
- Tập nước của `xiangqi` có sẵn và của core được so trên 300 thế ngẫu nhiên như mọi biến thể (`the_engine_and_the_core_agree_on_legal_moves`), và perft 1 lúc bắt đầu ván.
- `xiangqi-fog`: bàn đoán được chấm theo cờ tướng không sương, nên cũng dùng mạng này.

### Janggi (roadmap 29)

Cách đi theo đường chéo trong cung và Pháo tránh Pháo không viết được bằng Betza, nên `janggi` không dịch quân như mọi biến thể khác mà dùng **janggi có sẵn của FSF** (`is_janggi`, `builtin_janggi` trong `config.rs`). Chỉ khi biến thể trùng hẳn: bàn 9×10, hai người, chiếu hết, được bỏ lượt, có `bikjang`, tính điểm kiểu janggi (giữ quân, Đen cộng 1,5, không thưởng thêm, giá trị Xe 13, Pháo 7, Mã 5, Tượng 3, Sĩ 3, Tốt 2), đúng 7 loại quân `palace_*`/`janggi_elephant`/`horse`, cung và đường chéo trong cung đúng chỗ. Biến thể khác những thứ đó vẫn bị từ chối kèm lý do như cũ. Khi đó không có `variants.ini`: `FsfVariant.ini` rỗng, `FsfVariant.builtin = true`, chữ cái là của FSF (`r n b a k c p`); `chess-cli fsf --variant janggi` in dòng `setoption name UCI_Variant value janggi`.

- **Bỏ lượt**: FSF viết là Tướng đi tới chính ô nó đứng (`e2e2`); `uci_move` viết hành động `*pass` như vậy, `find_move` nhận lại.
- **Hai Tướng đối mặt**: luật của FSF giống hệt core (chỉ được bỏ lượt hay đi nước tách hai Tướng; bỏ lượt khi đang đối mặt thì ván kết thúc). Test so tập nước ở thế đối mặt.
- **Bỏ lượt liên tiếp** (test dùng thế chỉ thắng được bằng bỏ lượt: hơn một Tốt; ở thế hơn một Xe, bản 14.0.1 XQ chọn đường chiếu hết 3 nước thay vì bỏ lượt, vẫn thắng): FSF biết hai lần bỏ lượt liền kết thúc ván chỉ khi thấy lần trước trong lịch sử. Khi đối thủ vừa bỏ lượt (`view.passed`), bot gửi thế **trước** lần bỏ lượt đó cùng nước bỏ lượt (`position fen <thế trước> moves e2e2`, `before_the_pass` trong `notation.rs`, `Engine::best_move_after`): quân trên bàn không đổi, chỉ bên đi và số nước lùi lại một. Chỉ lần bỏ lượt vừa đi được gửi; lịch sử khác thì không.
- **Tính điểm**: FSF tính điểm janggi (13/7/5/3/3/2, Đen thêm 1,5) giống `[points]` của core.
- Thế ban đầu: FSF chỉ có một cách xếp; core gửi FEN của thế đã xếp, nên cách xếp nào cũng chơi được.

### Bughouse (roadmap 48)

FSF chỉ chơi cờ hai người, nên bot `fsf` cho nó xem **một bàn**: bàn của người tới lượt, người ngồi dưới là Trắng của engine. `is_bughouse` trong `config.rs` nhận ra biến thể; `notation.rs` đổi ô giữa bàn 18 cột và bàn 8 cột (`Variant::on_its_table`, `square_at_table`), lấy hai tay từ `PlayerView.hands`.

- **Luật**: `[fc-bughouse:crazyhouse]` với `capturesToHand = false`, tức là crazyhouse mà quân ăn được không về tay mình. FSF có sẵn biến thể `bughouse`, nhưng bản đó cho cả hai bên chiếu bằng những quân **không có trong tay** (nó đợi đồng đội gửi sang bất cứ lúc nào, vì bughouse ngoài đời hai bàn đi cùng lúc). Ở đây lượt đi theo vòng nên giả định đó sai: đấu với `alphabeta` ở 100 ms một nước, bản có sẵn thắng 177–23 (88,5% ± 4,4), bản khai riêng thắng **198–2** (99,0% ± 1,4), cùng các seed.
- **Vua**: engine chơi theo chiếu hết, core cho bắt Vua. Bot tự bắt Vua khi bắt được mà không hỏi engine. Khi engine nói đã bị chiếu hết, `alphabeta` chọn nước đó rồi engine chơi tiếp, vì quân đồng đội gửi sang vẫn có thể cứu. Test so tập nước: của engine là của core trừ các nước để Vua bị ăn và nhập thành khi đang bị chiếu hay qua ô bị chiếu.
- **Đồng đội**: engine không biết có đồng đội. Có lời nhờ thì bot hỏi 6 nước tốt nhất (`MultiPV`, 65% thời gian), trừ `TO_KEEP` vào nước mà nước đáp ăn mất quân phải giữ, rồi hỏi riêng nước ăn quân đang cần (35%) và chọn nó nếu kém không quá `WANTED` ([bots.md](bots.md#phối-hợp-ở-bughouse-roadmap-48)).
- **Phân tích sau ván** của `bughouse` vẫn do `alphabeta` chấm: engine chỉ thấy một bàn.

## Quân

Mỗi quân dịch thành một kiểu có sẵn của FSF khi cách đi khớp hoàn toàn (`knight`, `bishop`, `rook`, `queen`, `fers`, `alfil`, `silver`, `gold`, `lance`, `cannon`, `horse`, `elephant`, `wazir`, `commoner`, `centaur`, `archbishop`, `chancellor`, `amazon`…), nếu không thì thành `customPiece1..25` với chuỗi **Betza** sinh từ `[[moves]]`. Chữ cái lấy từ `symbol` của biến thể.

Hiện **154 / 412** quân biểu diễn được (đếm bằng cách dựng một biến thể thử 12×10 cho từng quân; trong 45 quân `original` của roadmap 11 có 13 quân dịch được; trong hai quân Cờ Tam Quốc, Chúa công dịch được; roadmap 20: Vua-Mã `royal_knight` và 15 trong 45 quân `arcane` dịch được; roadmap 21: không quân `legion` nào, vì quân nào cũng có kỹ năng mới hoặc nhảy dài; roadmap 22: bốn quân cờ đam mới không dịch được vì `jump`; roadmap 24: trong 9 quân mới chỉ `crown_prince` dịch được; roadmap 33, 35, 36: không quân lục giác nào; roadmap 41: không Tốt vòng nào; roadmap 46: không quân `banqi` nào, vì `prey`). 258 quân còn lại và lý do:

| Lý do | Quân |
|---|---|
| Ăn kiểu cờ đam, nhảy qua quân bị ăn (`jump`, roadmap 11) | `checker`, `checker_king`, `draughts_man`, `flying_king`, `english_man`, `english_king`, `locust`, `panther` |
| Để lại ô địa hình (`leaves_tile`): quân này chỉ chơi được trên biến thể có bản đồ, nên lý do hiện ra là "Có bản đồ" (và "Có sương mù" với Druid, vì rừng cần sương) | `mason`, `druid`, `swamp_witch` |
| Có kỹ năng FSF không có (roadmap 11) | `barricade`, `beacon`, `flag`, `scarecrow`, `totem` (không đi), `berserker` (đi thêm), `hunter` (nhiều bước), `bombardier`, `kamikaze` (nổ), `bowman`, `sniper` (quay về), `drummer`, `sage`, `totem` (ban nước), `frost_giant`, `scarecrow` (đóng băng), `golem`, `barricade` (bất tử), `hydra` (hồi sinh), `jester` (bắt chước), `martyr` (chết theo), `necromancer` (để lại quân), `paladin`, `shieldbearer` (che chắn), `thief` (thành quân bị ăn), `vampire` (lây); `shade` (dịch chuyển), `trickster` (đổi chỗ) |
| Có kỹ năng FSF không có | `doppel`, `mimic` (bắt chước), `marauder` (nhiều bước), `reaver`, `whirlwind` (đi thêm), `plaguebearer` (lây), `shifter_bishop`, `shifter_rook`, `shifter_queen`, `shifter_knight`, `brute_left`, `brute_right` (đổi dạng), `squire_errant` (phong cấp khi ăn), `undying` (bất tử, tha quân royal), `wraith` (tha quân royal), `egg` (không đi), `ember`, `firebird` (hồi sinh), `mirage` (thành quân bị ăn), `arquebusier` (quay về), `recruiter` (để lại quân), `lure` (chết theo), `zealot` (nổ), `standard_bearer` (ban nước), `basilisk` (đóng băng), `heir` (che chắn), `blinker` (dịch chuyển) |
| Có kỹ năng FSF không có (roadmap 20) | `withdrawer`, `harrier`, `fugitive` (rút lui), `pincer`, `jailer`, `vise` (kẹp), `immobilizer`, `warden`, `gorgon` (tê liệt), `guardian`, `templar`, `aegis` (hộ vệ), `enchanter`, `siren`, `charmer` (thu phục), `duelist`, `wasp`, `harbinger` (liều thân), `inquisitor` (rút lui, thu phục); `djinn` (dịch chuyển) |
| Ẩn thân (`stealth`, roadmap 20): quân này chỉ chơi được trong sương, nên lý do hiện ra là "Có sương mù" | `assassin`, `phantom`, `nightblade`, `lurker`, `umbra`, `stalker`, `mesmer` |
| Đi hai bước một lượt (`again`, roadmap 24) | `lion`, `soaring_eagle`, `horned_falcon` |
| Đường chéo trong cung (`from_zone` chỉ cho một phần nước), Pháo tránh Pháo (`shuns`) (roadmap 24) | `palace_general`, `palace_guard`, `palace_chariot`, `palace_soldier`; `palace_cannon` |
| Có kỹ năng FSF không có (roadmap 21) | `advancer`, `pikeman`, `charger`, `harpooner`, `phalanx`, `vanguard`, `typhoon` (áp sát), `coordinator`, `marshal`, `strategist`, `regent`, `tactician`, `sapper` (phối hợp), `behemoth`, `titan`, `battering_ram`, `siege_ram`, `shield_wall`, `wrestler`, `tusker`, `aurochs`, `warhorse` (đẩy lùi), `chameleon`, `gecko`, `changeling`, `skinwalker` (tắc kè, `copies`) |
| Nhảy dài (`jump` có `multi`, roadmap 21): lý do là `jump` | `long_leaper`, `kangaroo`, `cricket`, `heron`, `springbok`, `grand_leaper` |
| Màn khói (`cloaks`, roadmap 21): quân này chỉ chơi được trong sương, nên lý do hiện ra là "Có sương mù" | `mistweaver`, `veil`, `smoke_rider`, `shroud`, `soothsayer`, `wisp` |
| Luật của Cờ Tư Lệnh (roadmap 23: `carries`, `flak`, `airborne`, `hero`, `remote`, `targets`, `blocked_by`) | cả 21 quân họ `commander` |
| Đi từng ô qua ô trống (`path`), chạy viền (`edge`) | `drake`, `raider`, `skirmisher`, `wyrmling`, `wolf`; `prowler` |
| Đi gấp khúc (`bent`) | `chimera`, `griffon`, `manticore`, `osprey`, `roc`, `sphinx`, `unicorno`, `serpent` |
| Trượt tối thiểu nhiều ô (`min`) | `archer`, `picket`, `zurafa`, `comet` |
| Bước xa hơn mọi nguyên tử Betza | `antelope`, `fiveleaper`, `flamingo`, `giraffe`, `skyrider`, `trebuchet` |
| Trượt hay nhảy qua ngòi theo bước không phải W/F/N (FSF chỉ có rider của Xe, Tượng, Mã và hopper của Xe, Tượng) | `alfil_rider`, `camel_rider`, `dabbaba_rider`, `zebra_rider`, `knight_hopper`, `nao` |
| Cách đi không đối xứng trái–phải (FSF xoay bàn 180° cho Đen) | `quail_left`, `quail_right`; `circular_pawn_left`, `circular_pawn_right` (roadmap 41); 6 quân họ `hex` (roadmap 15), 12 quân họ `hex_fairy` (roadmap 33), 32 quân họ `hex_arcane`, `hex_legion`, `hex_eastern` (roadmap 35): vector theo tọa độ trục; bàn lục giác cũng bị từ chối cả biến thể |
| Nước chỉ đi được khi chưa đi lần nào (không phải bước 2 ô của tốt) | `berolina_pawn` |
| Nhảy cản chân không phải Mã, Tượng, Tượng janggi (FSF chỉ cản chân `nN`, `nA`, `nZ`) | `kingdom_banner` |
| Phong thành nhiều loại quân mà không đi như tốt | `sergeant` |

`warded` (không bị dịch chuyển ăn) và `bomb_proof` (chịu bom) không làm quân bị từ chối: biến thể FSF chơi được không có quân dịch chuyển hay bản đồ (cả hai đều bị từ chối), nên ở đó hai kỹ năng này không đổi gì (`amazon` vẫn dịch được). Nước đổi chỗ (`swap`) và dịch chuyển để ăn cũng bị từ chối kèm lý do.

Các lý do khác có trong code nhưng chưa quân nào dính: nước chỉ dùng để ăn quân royal; nước chỉ đi được trong một vùng (trừ tốt cờ tướng); chỉ một phần nước bị giới hạn trong vùng; nhảy qua ngòi rồi đi tối đa N ô; tổ hợp FSF sinh sai (dưới).

### Betza

`betza::from_betza` là bản chép **đúng từng chi tiết** bộ đọc Betza của FSF 14, kể cả các điểm lạ; `to_betza` viết chuỗi rồi đọc lại bằng `from_betza`, phải ra đúng tập bước, không thì từ chối. Những điểm lạ đã gặp:

- Khoảng cách (`R4`) và cản chân (`n`) **được giữ sang nguyên tử sau** trong cùng chuỗi: `R4F` hỏng (F mang khoảng cách 4), phải viết `FR4`. `to_betza` vì thế xếp nhóm theo thứ tự: nhảy thường, trượt không giới hạn, pháo, trượt có giới hạn, châu chấu, cản chân.
- Hai chữ bổ nghĩa liền nhau ghép thành một hướng (`fs` = trước-ngang); khi chữ cuối của chuỗi trước trùng chữ đầu của nhóm sau thì chèn `mc` để không bị ghép nhầm.
- Rider chỉ có cho W, F, N; hopper chỉ có `p` (pháo) và `g` (châu chấu) trên đường Xe, Tượng; cản chân chỉ cho N, A, Z. Nhảy cản chân hình khác (Cờ hiệu (1, 3) của Cờ Tam Quốc) bị từ chối ngay khi dịch ("nhảy bị cản chân"): trước 18/12/2026 nó được viết thành Betza mà FSF bỏ qua im lặng, nên quân đó không có nước nào bên FSF (test `cover-5` của `crates/fsf/tests/engine.rs` bắt được).

### Tổ hợp FSF sinh sai (từ chối)

FSF gộp các nước theo kiểu (`leaper | rider & ...`) nên vài tổ hợp ra sai; `check_engine_limits` từ chối chúng: trượt và nhảy qua ngòi trên cùng một nhóm đường; nhảy cản chân theo đường chéo cùng nhảy qua ngòi theo đường chéo; Mã cản chân cùng Nightrider.

## Lỗi của FSF 14 đã gặp

- **Tốt phong cấp tùy chọn trên bàn dưới 10 hàng** (`mandatoryPawnPromotion = false`): tốt đứng ở hàng cuối vẫn được đi thẳng ra khỏi bàn (`g8g9` ở makruk). Vì vậy quân kiểu tốt chỉ dịch thành `pawn` của FSF khi cần (đi 2 ô, nhiều lựa chọn phong cấp, hay phong cấp bắt buộc); quân phong cấp tùy chọn một lựa chọn (bia) thành quân tùy biến phong cấp kiểu shogi. Tốt FSF phong cấp tùy chọn chỉ được dùng trên bàn đủ 10 hàng.
- **Lệnh `check` (kiểm `variants.ini`) bị crash** khi một bên có số Xe nhập thành khác 2 (`check_standard_castling`). Chỉ lệnh kiểm bị, nạp biến thể qua UCI thì không. Biến thể thử trong test dùng `shah` (không nhập thành) làm quân royal.
- **Chiếu hết bằng Tốt thả vẫn có trong danh sách nước** (`shogiPawnDropMateIllegal`): FSF chỉ coi nó là thua khi tìm kiếm, `go perft 1` vẫn đếm nó. Vì vậy bot gửi `searchmoves`, và test so tập nước bỏ riêng các nước này ra (8 nước trong 5 640 thế, in trong thông báo lỗi nếu có nước lệch khác).
- Tên biến thể không có thì `UCI_Variant` **im lặng bỏ qua**; tên đã có thì định nghĩa đầu được giữ. Vì vậy mỗi ván kiểm perft 1 ngay sau khi nạp.
- **Khóa ini lạ bị bỏ qua** (lệnh `check` thì báo `Invalid option`): bản 14.0.1 XQ không còn `kingType`, nên mục viết kiểu cũ nạp được nhưng Vua đi như Vua thường. Test `the_engine_accepts_every_section` chạy lệnh `check` trên mọi mục và không chấp nhận lời báo nào.

## Không làm được

- `marseillais`, `rifle`, `circe`, `andernach` (roadmap 32): file chạy Fairy-Stockfish 14 đang kèm không có khóa ini nào cho bốn luật này (tìm trong chính file chạy, không có tên khóa nào nói tới nhiều nước một lượt, ăn tại chỗ, sống lại hay đổi phe). Muốn có phải sửa mã nguồn engine. Bốn biến thể vẫn chơi được với `alphabeta`.

- Cờ úp (roadmap 44): FSF không có quân mà không ai biết là quân gì, nên mọi ván `facedown` bị từ chối ("Có quân úp…"), cả trong sương. Bot chơi được: `alphabeta`, `greedy`, `random`.

## Chưa làm

- Gửi lịch sử nước cho FSF (để nó biết lặp thế; hiện chỉ có cách tự tránh nước cũ ở trên, và nước bỏ lượt vừa đi của janggi).
- Dịch `atomic` sang `blastOnCapture`: luật khác nhau. Ở `atomic` của core Tốt cũng chết trong vụ nổ; FSF 14 cho Tốt sống sót và điều đó viết cứng trong engine, không có khóa ini nào đổi được (roadmap 29 xem lại, giữ từ chối).
- Dịch `forced_capture` sang `mustCapture` ở biến thể không phải `lose_all`: roadmap 29 chỉ dịch nó cho cờ ăn hết để thắng (`antichess`), nơi luật hai bên giống hệt và test so tập nước kiểm được. Biến thể còn lại có luật này (`checkers-10`…) còn vướng quân `jump`, bàn 10×10 và ăn liên tiếp, thứ FSF không có.
