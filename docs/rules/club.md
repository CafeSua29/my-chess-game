# Câu đố, luyện tập, thành tích, xem lại ván

Roadmap 28. Những thứ quanh ván cờ mà chess.com có và chạy được không cần server. Tất cả ở máy người chơi; không có gì gửi đi đâu.

## Câu đố: `data/puzzles/<biến thể>.toml`

Thế cờ có **đúng một** nước đúng. Trừ câu giành ưu thế (dưới), nước đó thắng trong 1 tới 3 nước dù đối thủ đỡ giỏi nhất. 621 câu: cờ vua 135, cờ tướng 202 (84 chiếu hết, 118 giành ưu thế), cờ vịt 40, bughouse 38, cờ nửa bàn 36, shogi 36, minishogi 36, Đua Vua 27, Capablanca 25, makruk 23, Bầy Tốt 23.

```toml
variant = "xiangqi"

[[puzzles]]
id = "xiangqi-1a2b3c4d"        # theo thế cờ, sinh lại file không đổi
fen = "…"                      # bên tới lượt là bên giải
moves = "e2e3 d8c8 e3e8"       # nước giải và nước đỡ, xen kẽ
rating = 1240
themes = ["sacrifice"]         # sacrifice | quiet | promotion | drop | check | capture | partner | tên thế chiếu hết
```

- Ba biến thể mà thắng không chỉ là chiếu hết: Đua Vua là tới đích hay chiếu hết, Bầy Tốt là chiếu hết (Trắng), cờ vịt là **bắt Vua**. Giao diện nêu việc phải làm theo biến thể (`puzzleStory` trong `logic.ts`).
- **Cờ vịt** (roadmap 46): một lượt là hai bước, đi quân rồi đặt vịt (`c5d3 e2e2*duck`), nên mỗi vòng của lời giải có bốn nước thay vì hai. Lượt cuối bắt Vua thì không đặt vịt nữa. Cả hai bước đều phải đúng. FEN viết con vịt bằng `*`.
- **Bughouse** (roadmap 48): người chơi đi cho **cả hai đồng đội**. Câu xong khi một Vua đối thủ không còn cứu được (`MateSolver::decided`), không phải chờ tới lúc bắt: đối thủ hết đường thì mọi nước sau đó đều như nhau, nên `Puzzle.mate` bớt đi hai lượt cuối đó (`left_out`). Chủ đề `partner`: một người ăn quân mà người kia cần để kết thúc. FEN viết cả hai bàn ([game.md](game.md)).
- **Cờ nửa bàn** (roadmap 48): chỉ lấy thế đã lật hết quân (còn quân úp thì không có một lời giải chắc chắn), nên là tàn cuộc: dồn quân cuối cùng của đối thủ vào chỗ hết chạy.

- **Câu giành ưu thế** (roadmap 47): `data/puzzles/xiangqi-gain.toml`, 118 thế trung cuộc cờ tướng, file có dòng `gain = true`. Chỉ một nước đem lại lợi thế lớn, mọi nước khác kém xa; không có chiếu hết ở cuối nên giao diện không nói còn mấy nước. Do `chess-cli finds --kind gains` sinh với Pikafish. Trang Câu đố lọc được theo kiểu (chiếu hết, giành ưu thế) và chủ đề (thí quân, nước ngầm, chiếu, ăn quân…); từ roadmap 48 lọc theo chủ đề được ở mọi trò có chủ đề.
- File do `chess-cli puzzles --variant <id> --count N --moves M --seed S` làm từ ván bot tự đấu; **không sửa tay**. Bộ giải `chess_brain::mate::MateSolver` duyệt hết, không đoán. Độ khó ước lượng từ số nước, số nước đi được và loại nước đầu.
- Test `every_puzzle_is_solved_by_its_line` chơi lại từng câu; `shipped_puzzles_have_one_solution` kiểm tính duy nhất của câu chiếu hết bằng bộ giải, `only_one_move_wins_what_a_puzzle_is_about` kiểm câu giành ưu thế bằng Pikafish (lấy mẫu; bỏ qua khi chưa cài).
- Host giữ câu đang giải bên cạnh ván đang chơi, không đụng vào ván (`crates/host/src/puzzles.rs`). Nước đúng được trả lời bằng nước đỡ tốt nhất; nước sai được rút lại và đi lại được. Từ nước thứ hai, nước nào vẫn thắng đúng hạn đều được nhận.
- Khách online không gọi được: câu đố chạy ở máy của mỗi người.
- Trang Câu đố có ba kiểu: tính hạng (chọn câu gần hạng người chơi), câu của ngày (seed là ngày), và Rush (3 phút, 5 phút, hay tới khi sai ba lần).
- **Vì sao sai** (roadmap 49, v42): sau nước sai có nút hỏi máy; `PuzzleTry` trả nước đáp của đối phương và điểm của thế đó. Câu đố đứng yên, và không cho biết nước đúng.

### Thế chiếu hết của cờ tướng

Roadmap 49, `crates/brain/src/patterns.rs`. Nhìn thế cuối của lời giải mà gọi tên: Mã Hậu Pháo, Trùng Pháo, Muộn Cung, Thiết Môn Thuyên, Ngọa Tào Mã, Lộ mặt Tướng… (14 thế, danh sách là `PATTERNS`). Một thế có thể mang nhiều tên hay không tên nào; không chắc thì không gọi tên.

- Tên nằm trong `themes` của câu, do `chess-cli puzzles` viết sẵn; `chess-cli retag data/puzzles/xiangqi.toml` viết lại cho file đã có khi luật nhận dạng đổi. Test `the_puzzles_carry_the_patterns_of_their_mates` báo khi file cũ hơn luật.
- Trang Câu đố lọc theo thế, và chỉ hiện tên **sau khi giải**: biết trước tên là biết lời giải. Chữ ở `PUZZLE_THEMES` (`studyStrings.ts`).

## Luyện tập

- 13 thế tàn cuộc (`drills.ts`): 10 của cờ vua, 3 của cờ tướng, chơi tiếp với bot mạnh nhất. Là `NewGame.prepare.position`, nên host kiểm như mọi thế khác; test `the_endings_of_the_app_can_be_played`.
- **Tàn cuộc cờ tướng theo chủ đề** (roadmap 47): 108 thế, 12 chủ đề × 9 (Đơn Tốt, Song Tốt, Đơn Mã, … Xe Pháo), trong `data/endgames/xiangqi.toml`. Do `chess-cli finds --kind endgames` sinh ra, Pikafish chấm rồi chơi thử tới cùng: **không sửa tay**. Mỗi bài đòi thắng, hoặc giữ hòa khi kém quân. Giữ được 30 nước của mình (`HOLD_MOVES`) là hòa, bài đạt. Đối thủ là Pikafish mức 5 khi đã cài, không thì bot mạnh nhất như các thế khác.
- **Hạng tàn cuộc** riêng (`Progress.endgames`), chỉ tính lần đầu làm mỗi bài; số bài đạt đếm theo tháng. Nút "Bài hợp sức tiếp theo" chọn bài chưa đạt gần hạng người chơi nhất (`nextDrill`).
- **Đường dài** (roadmap 49): giải các bài tàn cuộc liên tiếp, bắt đầu với 10 sức. Đạt +1, không đạt −4, xem gợi ý hay làm lại −1; hết sức thì hết lượt. Bài khó dần theo số bài đã đạt (`runDrill`), kỷ lục được giữ. Luật ở `progress.ts` (`EndgameRun`).
- **Bài có gợi ý hay đi lại không đổi hạng** (roadmap 49).
- Tọa độ: 30 giây tìm ô theo tên, nhìn từ phía Trắng hay Đen.

## Bài học

Roadmap 45 và 49. 25 bài cho người mới trong `data/lessons/*.toml`, năm nhóm: quân cờ (6), luật (5), chiếu hết (4), cờ tướng (7), sương mù và những thứ riêng của game này (3).

```toml
id = "rook"
group = "pieces"          # pieces | rules | mates | xiangqi | special
order = 1                 # thứ tự trong nhóm
title = "Xe"
title_en = "The rook"
piece = "rook"            # quân vẽ ở thẻ của bài
variant = "standard"

[[steps]]
text = "…"                # điều cần biết và việc cần làm
text_en = "…"
fen = "…"                 # bên tới lượt là học viên
goal = "reach"            # reach: tới mọi ô của targets | check: chiếu | win: thắng ván | play: đi nước của solution
targets = "a8 h8"
solution = "a1a8 a8h8"    # lời giải mẫu, tối đa 12 nước
```

- Host giữ bài đang học (`crates/host/src/lessons.rs`), chạy cạnh ván đang chơi như câu đố. Ở bước `reach` chỉ học viên đi, và phải tới đủ các ô trong số nước của lời giải mẫu. Nước không làm được việc thì bàn trở lại như đầu bước.
- Mọi bước được chơi thử bằng chính lời giải của nó trong test (`every_lesson_is_solved_by_its_solution`), nên bài viết sai thì `npm run check` báo.
- Bài đã xong nhớ trong `localStorage` (`progress.ts`); xong 10 bài thì được thành tích `lessons`. Trang: `LessonsPage.tsx`, mở từ menu chính hoặc thanh trái.

## Hạng, thống kê, thành tích

Trong `localStorage` của cửa sổ (`progress.ts`, khóa `fog-chess.progress`).

- Hạng bắt đầu 800, riêng cho từng loại cờ và cho câu đố, tính bằng công thức Elo (bước 60 trong 10 ván đầu, 32 tới ván 30, rồi 20).
- Ván được tính hạng: ván với bot có số Elo, không tự chọn quân hay thế cờ, không gợi ý, không đi lại. Bot mức 6 không có hạng, thắng nó chỉ được thành tích.
- Ván nhiều người cùng một máy không ghi: không biết ai là người chơi.
- **Danh hiệu** (roadmap 49, `ranks.ts`): tám bậc theo điểm câu đố và điểm tàn cuộc, chỉ là tên gọi của khoảng điểm.
- Giữ 300 ván gần nhất, PGN của 100 ván gần nhất. 22 thành tích.
- **Bot mạnh bao nhiêu so với người** (roadmap 41): người chơi ghi điểm của mình ở nơi khác (FIDE, chess.com hay lichess; 100 tới 3500) trong trang Thống kê. Từ lúc đó mỗi ván tính hạng nhớ thêm con số ấy (`GameRecord.human`); đổi điểm thì ván cũ giữ số lúc chơi. Với mỗi thang, loại cờ, bot và mức, trang này viết một dòng (`measuredLevels`): số Elo hợp với các kết quả nhất, kèm sai số 95% (`performance`; 10 ván còn sai tới khoảng 200 điểm, 30 ván khoảng 125). Khi bot mới chỉ có thắng hay chỉ có thua thì chỉ nói được một phía (`> 1850`, `< 1400`). Nút chép đưa các dòng đó vào clipboard; app không gửi chúng đi đâu.

## Xem lại ván

`GameReview` cộng dồn những gì `AnalyzeGame` nói: độ chính xác mỗi bên theo phần trăm cơ hội thắng bị mất (cùng đường cong như các trang cờ), đồ thị lợi thế, số nước theo loại, tên khai cuộc (cờ vua và cờ tướng, từ `data/openings/`), và ai đã chấm (roadmap 40: "Máy chấm: Fairy-Stockfish." ở biến thể engine đó chơi được). Cột lợi thế (`EvalBar`) cạnh bàn chỉ có ở bàn phân tích và ván đã xong: ván đang chơi mà hiện nó là mách nước. `GetFen` cùng điều kiện như `AnalyzeGame`.

- **Tự chạy** (roadmap 45): nút ở thanh xem lại đi từng lượt, 1,1 giây một lượt (`AUTOPLAY_MS`), tới hết ván.
- **Học từ nước sai** (roadmap 45, `RetryPanel.tsx`): sau khi phân tích, giao diện đưa lại từng thế mà người chơi đi sai (`?` và `??`, không tính `?!`) và để họ tìm nước tốt hơn. Nước thử được đi trên bàn phân tích: đúng nước máy chọn, hoặc kém không quá 60 phần trăm Tốt (`asGood` trong `retry.ts`), là đạt. Có nút xem lời giải và bỏ qua.

## Trợ giúp và cách nhìn bàn

Roadmap 49.

- **Máy giúp** (`HelperField.tsx`): trong ván với bot, chọn Không, Gợi ý mọi nước (mũi tên hiện mỗi lượt) hay Đi thay tôi. Dùng đúng `Hint` như nút Gợi ý, nên trong sương nó chỉ biết điều người chơi biết. Bật lên là ván thôi tính hạng.
- **Cờ mù** ba mức (setting `blindLevel`): chỉ giấu loại quân, giấu cả màu, hay không vẽ quân nào. Chỉ đổi cách vẽ.
- **Cỡ quân** 70–115%, **độ đậm của chữ trên quân**, **màu mũi tên gợi ý** (năm màu).
- **Nhạc nền** (`music.ts`): hai bản do máy tự tạo tiếng, âm lượng riêng, mặc định tắt. Không kèm file nhạc nào.

## Nhắn trong phòng online

`Say { text }` → mọi người trong phòng nhận sự kiện `Said`, kể cả người nói. Tối đa 200 ký tự, 6 câu mỗi 10 giây một người; bỏ ký tự điều khiển. Người xem (roadmap 39) nói trong lúc ván đang chơi thì chỉ những người xem khác nghe được. Host không giữ câu nào, giao diện giữ 100 câu cuối. Tắt được (setting `chat`).

## Không làm, vì cần server

Câu lạc bộ, giải đấu, danh sách phòng đang mở để vào xem. (Tài khoản, bảng xếp hạng chung và ghép trận với người lạ đã có từ roadmap 42, danh sách bạn và mời bạn vào phòng từ roadmap 46: [ladder.md](ladder.md#bạn-bè).) Giải đấu cần một nơi mọi người cùng tin để xếp cặp và công bố kết quả khi có người tắt máy. Xem ván của một phòng mà mình có mã thì được (roadmap 39, [protocol.md](../protocol.md#người-xem-v33)). Game không có server ([protocol.md](../protocol.md#chơi-online)); chơi với bạn bè qua mã phòng.
