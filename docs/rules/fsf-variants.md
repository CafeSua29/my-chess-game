# Fairy-Stockfish: biến thể và quân dịch được

## Biến thể dịch được

Trong các biến thể có sẵn (ván ghép từ menu: mục [Bot chơi thế nào](fsf.md#bot-chơi-thế-nào)) hiện có **20 / 89** không sương: `antichess` (roadmap 29), `bughouse` (roadmap 48, mục "Bughouse"), `capablanca`, `courier`, `crazyhouse`, `extinction` (roadmap 29), `hill`, `horde` và `racing-kings` (roadmap 45, có sẵn của FSF: `horde`, `racingkings`; chỉ khi biến thể trùng hẳn, hàm `builtin_race_or_horde`), `janggi` (roadmap 29, janggi có sẵn của FSF), `knightmate` (Vua-Mã thành `king = k:N`), `makruk`, `minishogi`, `open`, `shatranj`, `shogi`, `shogi-lite`, `standard`, `three-check`, `xiangqi` (cờ tướng có sẵn của FSF, mục "Cờ tướng"). Xem bảng và lý do: `cargo run -p chess-cli -- fsf`; xem file `variants.ini` sinh ra: `chess-cli fsf --variant <id>`.

Biến thể bị từ chối kèm **mọi** lý do (tiếng Việt, hiện trong CLI và lỗi của host):

| Lý do | Biến thể |
|---|---|
| Có sương mù (6 biến thể vẫn chơi được bằng cách chấm bàn đoán, mục [Trong sương](fsf.md#trong-sương)) | mọi biến thể `*-fog`, `fog`, `river-10`, `wild-12`, `mega-16`, `legends-12` |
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
- **Đồng đội**: engine không biết có đồng đội. Có lời nhờ thì bot hỏi 6 nước tốt nhất (`MultiPV`, 65% thời gian), trừ `TO_KEEP` vào nước mà nước đáp ăn mất quân phải giữ, rồi hỏi riêng nước ăn quân đang cần (35%) và chọn nó nếu kém không quá `WANTED` ([bots.md](bots-fog.md#phối-hợp-ở-bughouse-roadmap-48)).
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
