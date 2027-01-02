# Test bắt buộc: luật của từng loại cờ

## core: nhiều người chơi, bàn nhiều hình (`tests/players.rs`, roadmap 15)

13 test, cộng test đơn vị của `crates/core/src/players.rs` (frame là phép đẳng cự, xoay 4 lần hay 6 lần về chỗ cũ, `on_hexagon`):
- Mọi chế độ chơi được trên mọi bàn chữ thập và lục giác (seed 0..=3): quân và bản đồ của mỗi người là ảnh quân và bản đồ của Trắng qua frame, mỗi người đúng một quân royal; chế độ không hợp bàn có lý do (trong các bàn này mai phục chỉ có `hex-11` trong `ModeInfo.boards`; quân trên bàn lục giác là quân của họ lục giác, mục `hex_custom.rs`).
- **Lục giác Gliński** (`hex-11`, 91 ô): Trắng có đúng **51 nước** đầu; vua ở g1 và e11. Tốt phong cấp ở mép đối diện (c10→c11, i7→i8, f10→f11, f10xe11), không phong cấp trước mép.
- **Không ai chạm nhau lúc đầu**: trên mọi bàn nhiều người và lục giác (chế độ sương), view lúc đầu của từng người không có quân của người khác.
- Bốn người trên `cross-14`: vua h1, a7, g14, n8; mỗi người 20 nước đầu, các nước đầu `e2e4`, `b5d5`, `e13e11`, `m5k5`.
- Bị loại: vua bị ăn thì quân rời bàn, lượt bỏ qua người đó; người cuối cùng thắng; phân xử theo vật chất.
- Ván ngẫu nhiên 4 và 6 người đi vòng đúng thứ tự, kết thúc với một người thắng hoặc hòa.
- **Không rò rỉ**: ván ngẫu nhiên 4 người trong sương: view mỗi người chỉ có quân nằm trong tầm nhìn của nó (cho phép ô tốt bị bắt qua đường khi tới lượt).
- FEN và các luật chỉ hai người từ chối kèm số người.

Roadmap 24 thêm hai test mai phục nhiều người ([ambush.md](../rules/ambush.md#chống-rò-rỉ)): quân ẩn chỉ hiện với người dò được nó; ván ngẫu nhiên 3 tới 6 người giữ bí mật.

## core: bàn lục giác (`tests/hexagons.rs`, roadmap 35)

10 test trên biến thể dựng tại chỗ:
- Một ô có sáu ô kề (ở giữa bàn), khoảng cách theo ba trục; vụ nổ giết đúng sáu ô quanh, hai ô ở "góc" của lưới vuông thì sống; quân tê liệt giữ sáu ô quanh nó.
- Rút lui, áp sát, đẩy lùi theo sáu đường cạnh và sáu đường chéo; kẹp theo ba trục cạnh; Mã cản chân có sáu chân, mỗi chân chặn hai đích.
- `coordinates` và nhảy cản chân không có đúng một chân bị từ chối kèm lý do.
- `check_and_mate_on_hexagons`: chiếu, đỡ chiếu, chiếu hết và hết nước.

## Cờ úp (roadmap 44)

- **core** (`crates/core/tests/facedown.rs`, 15 test): mỗi bên có đúng quân của mình, xáo trên ô của mình, hai bên khác nhau, cùng seed cùng cách xáo; ván khác không đổi; quân úp đi như quân bìa rồi thành chính nó; Sĩ đã lật ra khỏi cung còn Tướng thì không; ăn quân úp thì chỉ người ăn biết; hết ván lộ hết; lật rồi chiếu; nhập thành lật Xe, Tốt lật ở hàng cuối thành Hậu; vào tay khi có thả quân; không có FEN; Vua hở vì quân vừa lật thì bị ăn; tàu và xe tăng xáo riêng.
- **Không rò rỉ**: `what_lies_under_a_piece_shows_nowhere` đi cùng một ván trên hai cách xáo chỉ khác ở những quân chưa ai biết, trên mọi loại biến thể, và đòi view của từng người, của người xem và nước hợp lệ giống hệt nhau. `random_games_of_every_variant_play_on_face_down`: mọi biến thể đặt úp vẫn chơi được.
- **data** (`crates/data/tests/facedown.rs`): mọi bàn chơi được với `classic+facedown`; mọi cách chơi khác ghép được với cờ úp.
- **brain** (`crates/brain/tests/facedown.rs`, 7 test): mọi bot chơi hợp lệ; cùng view thì cùng nước dù quân thật khác nhau; quân úp có giá trị trung bình của những gì có thể nằm đó; đoán trong sương chia đúng quân còn lại; mỗi cặp ván một cách xáo mới; `alphabeta` thắng `greedy`.
- **host** (`crates/host/tests/facedown.rs`, 7 test): xáo theo seed và không ai được báo; danh sách nước nói quân nào vừa lật, không dùng cách ghi `P2-5` (roadmap 47); hai người một máy giữ riêng quân đã ăn; lưu, nạp, PGN; từ chối FEN và thế xếp tay; phòng xáo lại mỗi ván, khách không nhận số xáo; `Preview.facedown`.

## core: Đua Vua, Bầy Tốt, cờ vịt (`tests/races.rs`, roadmap 45)

12 test:

- Perft khớp số công bố: `racing-kings` 21, 421, 11 264; `horde` 8, 128, 1 274, 23 310.
- Đua Vua: không nước nào chiếu được; Trắng tới đích trước thì Đen còn một lượt, cũng tới thì hòa.
- Bầy Tốt: Trắng thua khi mất quân cuối; Tốt đi hai ô chỉ từ hai hàng đầu.
- Cờ vịt: một lượt là đi quân rồi dời vịt; ăn Vua thì không phải dời; hết nước là thắng; view nói đúng lúc phải dời; trăm nước ngẫu nhiên luôn còn đúng một con vịt. FEN viết con vịt bằng `*` và đọc lại đúng ô (roadmap 46).
- Tổ hợp vô nghĩa (vịt với sương, cấm chiếu mà không có chiếu hết…) bị từ chối kèm lý do.

## core: cờ nửa bàn (`tests/banqi.rs`, roadmap 46)

- Lúc đầu 32 quân úp, xáo chung hai phe, 32 nước đều là lật; quân lật đầu tiên luôn là của Trắng.
- Ăn theo bậc: đủ cặp quân, kể cả Tốt ăn Tướng và Tướng không ăn Tốt; Pháo nhảy qua đúng một quân, quân úp làm ngòi được mà không ăn được.
- Hết quân, hết nước là thua; còn quân úp thì chưa thua; 40 nước yên thì hòa, lật quân là đếm lại.
- **Không rò rỉ** (`what_is_covered_shows_nowhere`): đổi chỗ hai quân úp thì mọi view, kể cả của người xem, giống hệt nhau, trên hơn 200 thế.
- Luật nào phải biết quân úp là của ai thì bị từ chối kèm lý do.

## core: bốn người hai bàn (`tests/bughouse.rs`, roadmap 46)

- Chỗ ngồi, lượt đi, đồng đội; mỗi người chỉ có nước ở bàn của mình.
- Quân ăn được vào tay đồng đội, Tốt đã phong thì về lại Tốt; bắt tốt qua đường chờ được bàn kia đi xong.
- Bắt một Vua là hết ván cho cả hai đội; đầu hàng, hết giờ thì cả đội thua; người hết nước chờ đồng đội gửi quân.
- `every_table_plays_like_a_game_of_two`: ở mọi thế của ván ngẫu nhiên, nước của mỗi bàn đúng bằng nước của một ván `crazyhouse` kiểu bắt Vua cùng thế. Số quân của cả ván không đổi.
- FEN hai bàn (roadmap 48): đọc rồi viết ra y nguyên ở mọi thế của ván ngẫu nhiên; thiếu một nửa, bên đi lạ thì từ chối kèm lý do.

## core: Cờ Tam Quốc (`tests/kingdoms.rs`, roadmap 19)

17 test, cộng test đơn vị `the_three_kingdoms_meet_at_the_river` của `players.rs`:
- Ba nước giống nhau trong nửa bàn của mình (18 quân mỗi nước, ảnh của nhau qua đổi nửa bàn); Pháo b3 bắn qua sông tới h11.
- Xe qua sông sang nước bên trái hoặc bên phải theo cột; cột giữa rẽ hai đường; Xe c10 của Ngụy tới g5.
- Mã qua sông về phía nó rẽ (d10 và f15 từ e5), bị cản chân thì không tới.
- Tốt ở nước khác đi tới trước theo chiều nửa bàn đó và đi ngang (c5 → g15; g14 → f14, g13, h14; a11 → b11).
- Tượng, Sĩ, Chúa công không rời nhà (Tượng c5 → a3, e3); quân đi qua cột giữa tới 6 ô gồm d10 và f15.
- **Thu phục**: bắt Chúa công Ngụy thì Ngụy bị loại, quân còn lại thành của Thục và đi theo hướng mới, tới lượt Ngô, `out` = [Ngụy]; bắt nốt Ngô thì Thục thắng, mọi quân là của Thục.
- Bàn từ chối `checkmate`, số người khác 3, kiểu nước không đi được theo đường nối.
- Roadmap 39: `a_current_runs_the_way_the_owner_of_the_half_sees_it` (dòng chảy trôi theo hướng của chủ nửa bàn, qua bờ thì sang nước láng giềng, ở ngã ba thì đứng yên); `the_banks_of_red_cliffs_are_flooded_by_the_schedule` (ngập, cạn, đổi chiều đúng lịch); ván ngẫu nhiên đi qua con nước tới hết ván.
- Roadmap 35: `squares_are_measured_over_the_river` (khoảng cách từ bờ sông sang hai nước kia, đối xứng, ô xa nhất); `a_hidden_piece_is_run_into_over_the_river` (Xe dừng ở bờ sông trước quân ẩn bên kia, đường rẽ kia vẫn thông; Pháo gặp ngòi thứ hai không ngờ thì đứng yên).
- **Không rò rỉ** (`the_fog_of_three_kingdoms_keeps_its_secrets`): Mã Ngô dời chỗ trong sương không đổi view của Thục; 4 ván ngẫu nhiên 240 ply: không ai thấy quân người khác ngoài tầm nhìn, chỉ người tới lượt có nước.
- Ván ngẫu nhiên kết thúc với một nước thắng hoặc hòa ở `max_plies`.

## core: thả quân (`tests/drops.rs`, roadmap 22)

22 test:
- **Vào tay và thả ra**: Tốt ăn được vào tay bên ăn, `d5d5=pawn*drop` đặt nó xuống, đối thủ thấy nước đó; quân đã phong bị ăn thì về loại cũ (Hậu phong từ Tốt thành Tốt; dấu `~` của FEN), không có dấu thì giữ nguyên; Xe thả ở h1 không nhập thành được, Tốt thả ở a2 vẫn đi được hai ô.
- **Ô thả**: Mã thả được 62 ô trống, Tốt 48 ô (hàng 2..7); lỗi nêu lý do: hàng 1, không bao giờ đi được nữa, ô có quân, không có quân đó trong tay, viết sai ô; quân có vùng chỉ thả trong vùng; không thả lên ô bom, kho báu, đá, hay vào đích.
- **Chiếu**: thả che chiếu (đúng 3 nước), thả chiếu hết; đối thủ còn quân để che thì chưa hết.
- **Perft khớp Fairy-Stockfish**: `crazyhouse` d3 = 8902, ba thế có tay: 75353 (d2), 88634 (d3), 58057 (d3); `shogi` d3 = 25470, thế nổi tiếng có tay đủ loại d1 = 207, d2 = 28684; `minishogi` d4 = 35401.
- **Shogi**: nhị bộ (Tokin cùng cột không tính), không chiếu hết bằng Tốt thả (Vàng thì được), bắt buộc phong khi không đi được nữa; lặp thế không bị nước phong hay nước ăn xóa mất.
- **Không rò rỉ**: tay địch đổi thì view không đổi; ba nước khuất mắt khác nhau (thả Hậu, thả Mã, đi Tốt) cho cùng view; chỉ thả vào ô đang thấy; thả trúng quân mai phục thì quân ở lại trong tay, quân kia lộ ra, mất lượt; hết ván thì hiện cả hai tay. 8 ván ngẫu nhiên `crazyhouse-fog`: hơn 100 lần thả, hơn 50 lần khuất mắt.
- **Bảo toàn**: ván ngẫu nhiên `crazyhouse`, `shogi`, `minishogi`: mọi nước thả được mời đều được nhận, tổng quân trên bàn và trong tay luôn là 32, 40, 12.
- **Với luật khác**: thả là một nước của lượt nhiều nước; bắt buộc ăn đứng trước thả; `circe`, `no_mate` khi không có chiếu hết, quân lạ, key lạ, vua trong tay bị từ chối; FEN hỏng bị từ chối kèm lý do.

## core: cờ đam, Benedict, đếm nước, Circe (`tests/classics.rs`, roadmap 22)

15 test:
- **Số nước công bố của cờ đam** (cả chuỗi ăn tính là một nước): quốc tế `draughts-10` 9, 81, 658, 4265, 27117; Anh `checkers` 7, 49, 302, 1469, 7361, 36768.
- Phải ăn chuỗi nhiều quân nhất ("takes more pieces"); Vua bay ăn hai quân một lần được tính là hai; ô của quân vừa bị ăn (`struck`) không được nhảy qua lần hai tới hết chuỗi; quốc tế: đi ngang hàng cuối thì chưa phong; Anh: phong là dừng chuỗi; hết quân (`AllCaptured`), hết nước (`Stalemate`), lặp thế.
- **Benedict**: Xe tới cạnh Tốt làm Tốt đổi phe (`turned`, đối thủ thấy qua `lost`), không ăn được quân nào; làm vua đổi phe là thắng; quân mai phục chặn nước và lộ ra; 20 ván ngẫu nhiên (có và không sương) luôn đủ 32 quân; các luật về ăn quân bị từ chối.
- **Đếm nước của makruk**: còn Tốt thì không đếm; hết Tốt thì bên yếu đếm tới 64, chỉ nước của bên đó mới đếm; còn mỗi vua thì đếm từ số quân trên bàn tới giới hạn theo quân mạnh nhất (hai Rukh 8, một Rukh 16, hai Khon 22, hai Mã 32, một Khon 44, còn lại 64); nước thứ 17 hòa (`Counting`).
- **Circe**: Xe tái sinh nhập thành được, Tốt tái sinh đi hai ô được.

## core: quân có cách riêng trên bàn Cờ Tư Lệnh (`tests/guests.rs`, roadmap 40)

9 test, một biến thể có mọi quân khách tiêu biểu cạnh quân Cờ Tư Lệnh:
- Đi như ở cờ của nó (Pháo, Mã cờ tướng, Châu chấu…); phong cấp, biến thành quân khác, để lại quân.
- Ai ăn quân `kills_captor`, quân nổ thì mất gì, cả nhóm hay từng quân; bắn từ xa thì không sao; quân được khiên, được bảo vệ, đóng băng, tê liệt; đẩy và đổi chỗ với cả nhóm; điểm của Tổng lực.
- Ván ngẫu nhiên với mọi quân khách: nước nào liệt kê cũng đi được, không quân nào đứng sai chỗ hay biến mất, `is_attacked` và `threats` khớp với việc đi thử.
- **Không rò rỉ**: đổi loại quân địch ngoài tầm nhìn thì view không đổi (`the_fog_keeps_the_guests_to_itself`); quân ẩn đang tê liệt hay bảo vệ thì lộ ra và nước không xảy ra.

## core: Cờ Tư Lệnh (`tests/corps.rs`, roadmap 23)

48 test trên `commander-chess`, `commander-fog` và (roadmap 25) `commander-total`, `commander-total-fog`:
- Hai bên cùng 19 quân, đối xứng. **Perft** từ thế đầu: d1 = 116, d2 = 13 460, d3 = 1 579 700 (không có số công bố để so; đo bằng `chess-cli perft`).
- Địa hình và sông: tàu ở biển và bờ, quân bộ ở đất liền và bờ; Pháo, Cao xạ, Tên lửa chỉ qua sông ở cột d, f nhưng ăn qua sông ở đâu cũng được.
- Bàn lật trái–phải (roadmap 38, 2 test): biển ở cột j, k của cả bốn biến thể; `flipped` ra đúng từng hàng quân, hàng ô và ngầm của bàn cũ, lật hai lần thì về như trước; biến thể có cổng, sự kiện, cách xếp quân hay bàn khác ô vuông thì bị từ chối.
- Từng quân: Tư lệnh đi xa ăn gần, hai Tư lệnh nhìn nhau; Pháo bắn qua đầu, Xe tăng thì không; bắn không rời chỗ khi không đứng được ở ô đích; máy bay ném bom hay chiếm ô, gặp máy bay thì phải chiếm ô.
- Phòng không: đường bay bị chặn, đổi mạng khi mọi súng cùng che mục tiêu, anh hùng không bị bắn, súng được chở không bắn.
- Chở quân: lên, xuống, đi cả nhóm hay từng quân, quân chở tới đón, quân đã bắn không đi lại, không ai bị bỏ ở chỗ không đứng được, chở đúng loại và đúng số; Tư lệnh trên xe bị bắt cùng xe.
- Anh hùng: khi tấn công được Tư lệnh, khi là quân cuối cùng. Mất hết một binh chủng là thua.
- Dạng chữ của nước và nhóm quân (`@`, `*fire`, `(NTI)`); nước sai bị từ chối và ván không đổi; luật, kỹ năng khác bị từ chối kèm tên (roadmap 30: ví dụ là `rifle`, `circe`, vì `extinction`, `forced_capture` đã đi được).
- Hai trong ba quân (roadmap 25): cùng rời đi, cùng lên và xuống; chỉ khi quân thứ ba đứng lại được ở ô đó; phần còn lại đi cùng nhau hay từng quân.
- Tổng lực (roadmap 25): điểm của từng quân, của tàu cùng quân trên tàu, của máy bay đổi mạng và bị bắn rơi; mất hết tàu vẫn chơi tiếp; bắt Tư lệnh được 200; hết lượt thì nhiều điểm hơn thắng, bằng điểm thì hòa; `[points]` sai bị từ chối.
- Quân của cờ khác (roadmap 37, 7 test, `enlisted`): đi đâu theo binh chủng, bắn tàu mà không rời chỗ, quân bay bị phòng không bắn rơi, quân nhẹ lên tàu, xe, máy bay, không thành anh hùng, `enlisted` sai bị từ chối; ván ngẫu nhiên có quân khách không mất hay sinh quân.
- Không rò rỉ: 7 test, liệt kê ở [rules/fog.md](../rules/fog-leaks.md#chống-rò-rỉ). Ván ngẫu nhiên: không quân nào tự mất hay tự sinh.

`crates/brain/tests/corps.rs` (14 test; roadmap 40: bot nhớ quân khách có kỹ năng trong sương, kể cả khi chúng phong cấp hay biến thành quân khác, và chơi được với chúng): dựng thế từ view có nhóm và lượt dở, giá trị quân được chở, tàu hay máy bay cuối cùng đáng giá hơn (roadmap 27), bước đầu của một lượt nhiều bước được chấm kèm nước đối thủ trả lời (roadmap 27), `alphabeta` ném bom thay vì đáp xuống giữa các súng, thắng bằng đánh chìm tàu cuối cùng, nhớ cả nhóm, tìm khẩu súng vừa bắn, ở lượt cuối của Tổng lực thì chọn nước đủ điểm để thắng, ở lượt về của trận hai lượt thì chơi cho tổng điểm (roadmap 30: ăn Tư lệnh khi không mang điểm sang hay khi 200 điểm đủ thắng trận, không ăn khi vẫn thua trận). `crates/host/tests/corps.rs` (5 test): ký hiệu, nhập lại PGN, lưu ván giữa lúc đổ quân, phòng trong sương, `Preview.carried` (roadmap 27: biến thể tạm có quân chở nhau từ đầu).

- Roadmap 27, core: `is_shot_down` nói đúng như ván thật với mọi nước của các ván ngẫu nhiên (`random_games_account_for_every_piece`); `match_points` thêm giá Tư lệnh cho bên thắng khi đối thủ bỏ ván.
- Roadmap 27, trận hai lượt (`crates/host/tests/series.rs`, 7 test): đấu bot đủ hai lượt, đổi màu, cộng điểm; đầu hàng mất 200; chỉ biến thể tính điểm quân đã ăn mới có trận (`janggi` bị từ chối); hai người một máy, hết giờ, đồng hồ đặt lại; lưu giữa lượt về, đi lại, file ghi "ván 7" bị từ chối; phòng đánh hết trận rồi trận mới; **không rò rỉ**: trong sương `total` chỉ đổi theo `points` người nhận đã thấy. Roadmap 30: `view.earlier_points` rỗng ở lượt đi, ở lượt về bằng điểm lượt đi xếp theo màu mới.
- Roadmap 30, Cờ Tư Lệnh trên bản đồ (`crates/core/tests/corps_map.rs`, 27 test): cổng (đi qua, dừng ở cổng, phát bắn bay qua, không ra lại chỗ cũ, súng che đầu kia, tàu chở quân qua cổng trên biển); ô nằm trên đất liền giữ tàu ở ngoài, `over` sai bị từ chối; bùn giữ quân nhưng không giữ phát bắn; bẫy nuốt nhóm trừ Tư lệnh; bom nổ quanh nó; băng nứt khi cả nhóm rời đi, đất lún; thánh địa che nhóm trừ Tư lệnh; sự kiện địa hình đẩy nhóm; luật còn bị từ chối nói lý do; ván ngẫu nhiên trên bản đồ không mất hay sinh quân, không ai đứng nơi không được đứng; bắt buộc ăn, quân được chở giữ loại quân không tuyệt chủng, chiếu n lần; mai phục: nhóm vào mai phục trừ nhóm có Tư lệnh, view không đổi theo chỗ nhóm ẩn, quân rời nhóm ẩn vẫn ẩn và ăn thì lộ, nước dừng trước tàu ẩn, quân ẩn ở ô đích bị ăn, súng ẩn bắn thì lộ, rừng che nhóm trừ nhóm có Tư lệnh, ván ngẫu nhiên có mai phục (hơn 200 lần bị che, có va chạm) không lộ nhóm bị che.
- Roadmap 38, core: máy bay chở quân ném bom từ ô đá rồi bị bắn rơi thì quân nó chở mất theo và có trong `MoveEvent.destroyed` (trước đó biến mất không ghi lại); ván ngẫu nhiên có mai phục tăng lên 40 ván mỗi loại vì va chạm hiếm (khoảng 1 trong 20 ván).
- Roadmap 30, bàn `commander` (`crates/data/tests/commander_board.rs`, 7 test; roadmap 38: `Choices.legacy_sea` ra biển ở cột a, b với mọi loại cờ, cách chơi, và không đụng tới bàn khác): 4 loại cờ (`classic`; roadmap 37: `custom`, `arcane`, `eastern`), 12 cách chơi đi được và 10 cách chơi bị từ chối; ô của cách chơi nằm trên đất liền, quân và thế đầu giữ nguyên; "Vật thể" không có kho báu; ván ngẫu nhiên với từng cách chơi, cả khi có quân của cờ khác, giữ sương và không lộ nhóm bị che.
- Roadmap 30, `crates/host/tests/modes.rs`: bàn `commander` có trong danh sách bàn hai người.

## core: lặp thế, janggi, chu shogi, bản đồ động (roadmap 24, 26)

- `tests/asian_rules.rs` (roadmap 26): đi lại **97 hình của chương 4 luật Liên đoàn Cờ tướng châu Á** (nước đi, vòng lặp, phán quyết đúng như sách), test đòi mọi hình đúng phán quyết. Hình 61 bỏ ra vì nước trong sách không đi được từ thế in trong hình. Sửa `repetition.rs` mà hỏng một hình thì test nêu số hình.
- `tests/perpetual.rs` (15 test; 6 test của roadmap 26 nói về ván trong sương và ván không có chiếu hết): shogi đếm 4 lần, cờ vua 3 lần; chiếu mãi thua ở shogi và cờ tướng; có một nước yên giữa vòng lặp thì hòa; đuổi mãi thua ở cờ tướng, buông một lần thì hòa, Tốt đuổi thoải mái, mời đổi quân không phải đuổi; bảng `[perpetual]` sai thì có lý do. `tests/kingdoms.rs` có thêm test ba người: người chiếu mãi bị loại, hai người kia chơi tiếp.
- `tests/janggi.rs` (11 test; roadmap 26 thêm: điểm quân còn lại quyết định ván hòa, bốn cách xếp quân, `passed` chỉ công khai khi không che gì): **perft** từ thế đầu **32, 1 024, 33 000** và độ sâu 3 của hai thế khác (10 402; 227), **trùng với `janggi` có sẵn của Fairy-Stockfish 14**, kể cả nước bỏ lượt. Pháo không nhảy qua Pháo, không ăn Pháo; đường chéo trong cung; bỏ lượt; bikjang.
- `tests/lion.rs` (12 test, 3 test trong sương từ roadmap 26): Lion đi hai bước và ăn cả hai lần, ăn quân cạnh rồi về chỗ cũ; Falcon và Eagle chỉ trên đường của chúng; luật đổi Lion hai chiều; phong cấp khi đi vào vùng, một lần; Thái tử là vua thứ hai; đội hình chu shogi (36 nước đầu); ván ngẫu nhiên không vỡ; bảng `[trade]`, `[promotions]` sai thì có lý do.
- `tests/ground.rs` (11 test): bẫy nuốt quân đầu tiên rồi hết, vua không sập, quân `bomb_proof` thoát; băng nứt rồi tan; đất mềm thành bùn và có thể đẩy quân ra; mầm cây thành rừng che quân; cổng dời chỗ đúng lịch và không được mở đường chiếu vào vua mình; va chạm với quân ẩn vẫn theo mặt đất; ván ngẫu nhiên trên mặt đất đổi; dữ liệu sai thì có lý do.

## core: nhập thành Chess960 (`tests/fischer.rs`, roadmap 32)

7 test: perft độ sâu 3 của bốn thế Chess960 trùng số đã công bố; từ ô quen thuộc thì cùng số nước với nhập thành thường; Vua, Xe tới đúng ô từ mọi chỗ (kể cả Vua không đổi ô, hai quân đổi chỗ); quân cản hay ô bị tấn công trên đường của Vua thì không nhập thành; quyền nhập thành trong FEN đọc, ghi (`KQkq`, chữ cột); trong sương, quân địch khuất mắt trên đường nhập thành không đổi danh sách nước (`under_fog_a_piece_out_of_sight_does_not_show_in_the_list`); chỉ hai người trên bàn ô vuông.

Host (`crates/host/tests/review.rs`): `chess960_castles_and_is_saved` (nhập, `O-O`, lưu, nạp), `a_game_of_four_is_judged_player_by_player` (phân tích ván bốn người). FSF: `chess960_castling_is_the_same_for_the_engine` (tập nước và perft trùng engine với `UCI_Chess960`).

## core: ăn hết để thắng (`tests/antichess.rs`, roadmap 29)

7 test trên biến thể `antichess`: **perft 20, 400, 8 067, 153 299** (số của lichess và Fairy-Stockfish); Vua là quân thường, không nhập thành, đi vào ô bị tấn công được; có nước ăn thì chỉ được ăn, ăn quân nào cũng được (cả Vua), và `apply` từ chối nước không ăn; mất hết quân thì thắng (`gave_away`); hết nước thì thắng; hòa vì lặp thế vẫn còn; biến thể `lose_all` có sương, `[drops]`, `circe`, `extinction`, `checks_to_win` bị từ chối kèm lý do.
