# Tiến độ — Fog Chess

File này chỉ giữ việc đang làm, để phiên nào đọc cũng nhanh. Luôn có 4 mục: Trạng thái, Nhật ký, Quyết định, Đang chờ user. Xong một roadmap thì chuyển nhật ký và quyết định của nó sang `docs/history/<roadmap>.md`, để lại một dòng tóm tắt ở đây.

## Trạng thái

Đã xong bootstrap, 01 (luật chuẩn), 02 (bot alpha-beta), 03 (bot trong sương), 04 (kỹ năng), 05 (Fairy-Stockfish), 06 (UI kiểu chess.com) và 07 (online không server) (15/12/2026), 08 (bản đồ), 09 (mai phục), quân từ game khác, đủ 57/57 quân của game roguelike (15/12/2026), 10 (cơ chế mới), 11 (quân mới), 12 (luật cờ đam) (16/12/2026), 13 (thư viện quân, hướng dẫn), 14 (chế độ chơi × bàn × độ khó, mức "Bất công"), 15 (nhiều người chơi, bàn chữ thập và lục giác) (16–17/12/2026), 16 (những tính năng một game cờ thường có) (17/12/2026) và 17 (đi lại online, phân tích sau ván, hòa nhiều người, nhập PGN/FEN), 18 (chọn ván nhiều lớp, menu chính, thông tin quân trong trận), 19 (Cờ Tam Quốc) (17–18/12/2026), 20 (quân và luật mới), 21 (quân và luật mới, đợt 2) (18/12/2026), 22 (thả quân, cờ đam không Vua, Benedict và các việc để lại), 23 (Cờ Tư Lệnh), 24 (trộn loại cờ, nhiều người trong một ván, các việc để lại) 25 (Cờ Tư Lệnh: hai quân cùng rời nhóm, Tổng lực) (21/12/2026), 26 (luật thi đấu: đuổi mãi theo luật châu Á, xếp quân và tính điểm của janggi, luật lặp trong sương), 27 (Cờ Tư Lệnh: trận hai lượt đi – về, bot giữ quân sắp hết), 28 (chuẩn bị ván, mọi loại cờ một lần bấm, câu đố và những gì quanh ván cờ), 29 (các việc còn lại: cờ ăn hết để thắng, Fairy-Stockfish cho janggi, nhập ván của chương trình khác), 30 (Cờ Tư Lệnh ghép với cách chơi khác, bot biết điểm lượt đi) 31 (khách trong phòng online mang bộ quân riêng, cấm quân theo lượt trong phòng) và 32 (nhập thành Chess960, phân tích ván mấy người, đo bot) và 33 (sông, cửa và cần gạt; bản đồ theo seed; cách chơi trên bàn Tam Quốc; quân lục giác; janggi trong sương; bàn Cờ Tư Lệnh có bộ quân, cấm quân, thế cờ) và 34 (bản đồ ngẫu nhiên trên cả bàn, luật không đụng nhau, giải thích ô và vật thể, số hàng quân, hàng Tốt ngẫu nhiên) (22/12/2026) và 35 (bàn Tam Quốc và bàn lục giác ghép được mọi loại cờ, lưu ván của phòng online, hòa vì không đủ quân, bot đoán quân của từng đối thủ) (22/12/2026), 36 (số hàng quân và hàng Tốt ngẫu nhiên trên mọi loại bàn, chỉnh lượng địa hình) và 37 (quân của cờ khác trên bàn Cờ Tư Lệnh, bản đồ theo seed cho nhiều người và mọi hình bàn) (23/12/2026), 38 (biển của Cờ Tư Lệnh ở bên phải) (23/12/2026), 39 (thế cờ trên mọi bàn, người xem phòng online, sông trên bàn Tam Quốc, gợi ý nhiều nước, bot nhớ quân mai phục), 40 (lịch dời cổng, `[scatter]` rải cổng và ô biến đổi, sông trên bàn 9 hàng, bàn bát giác, kim cương, vành khuyên, quân có kỹ năng trên bàn Cờ Tư Lệnh, Fairy-Stockfish phân tích sau ván), 41 (bàn tròn thật, cờ tròn thời xưa, bot `fsf` chơi trong sương, đo Elo của bot với người), 42 (tài khoản, xếp hạng, tự ghép trận online) (24/12/2026), 43 (hai luật cờ Byzantine, mọi kiểu nước trên bàn tròn, thách đấu, mùa giải; đã thử Fairy-Stockfish trong sương có bản đồ, không dùng) (25/12/2026), 44 (cờ úp cho mọi loại cờ), 45 (những gì một game cờ cần mà game chưa có: ba biến thể phổ biến, ván dở tự lưu, đồng hồ đủ kiểu, chấp quân, xem máy đấu máy, bài học…) (25/12/2026), 46 (các việc để lại của 45: cờ úp nửa bàn, bốn người hai bàn, chấp trong phòng online, bạn bè, câu đố cho ba biến thể mới) (26/12/2026), 47 (những gì app Kỳ Viện có: bot Pikafish, phòng học cờ tướng, tàn cuộc và trung cuộc theo chủ đề), 48 (các việc để lại của 46: phối hợp giữa đồng đội ở cờ hai bàn, câu đố cho hai trò mới, Fairy-Stockfish chơi cờ hai bàn), 49 (việc để lại của 47, và những gì app Kỳ Viện thật có: phòng học cờ vua, ôn theo lịch, đọc file XQF và CBL, chấp nước, máy giúp…) (26/12/2026). Hiện có **412 quân, 29 loại ô, 89 biến thể, 37 phần chế độ (5 loại cờ, 32 cách chơi), 36 bàn** (5 bàn vuông hai người, 5 bàn chữ thập 3/4 người, 5 bàn lục giác 2/3/5/6 người, 6 bàn bát giác, kim cương, vành khuyên 2/4 người, 4 bàn tròn 2/3/4 người, 11 bàn của cờ khác, trong đó bàn Tam Quốc 3 người), **621 câu đố**, **108 thế tàn cuộc theo chủ đề**, **25 khai cuộc cờ tướng và 121 khai cuộc cờ vua có tên**, **25 bài học** và bàn Tam Quốc 3 người, 6 bot, trong đó 4 bot có 5 mức độ khó (đã đo Elo; `pikafish` thì suy ra) và mức 6 "Bất công" (`fsf` chơi 20 biến thể không sương, 6 biến thể trong sương), **giao thức v42**, file lưu phiên bản 14 (roadmap 46), PGN `Edition` 43 (roadmap 43). **Bản đóng gói** (làm lại 27/12/2026, có bot `stockfish` và thẻ tải nó): `app/dist/FogChess-0.1.0-portable.exe` và `app/dist/FogChess-0.1.0.AppImage`, cả hai làm từ máy Windows bằng `npm run dist -- --win --linux`. **Engine và bot** (27/12/2026): `fsf` chạy Fairy-Stockfish 14.0.1 XQ (bản mới nhất; cờ tướng và janggi chấm bằng NNUE), Pikafish vẫn là bản mới nhất, `alphabeta` có tìm kiếm chọn lọc ở ván thường (hơn bản trước khoảng 130–180 Elo ở cờ vua). **Stockfish 19** (27/12/2026): bot `stockfish` cho cờ vua và Chess960. **Stockfish và Pikafish có sẵn trong bản đóng gói** (27/12/2026, user yêu cầu); mạng của Pikafish chỉ dùng phi thương mại. **Bản Windows là bản cài đặt** (27/12/2026, user yêu cầu, thay bản portable): `FogChess-0.1.0-setup.exe` 235,2 MB, chọn được thư mục cài; bản AppImage 248,0 MB.

## Nhật ký

Mọi mục dưới đây đã XONG; chi tiết nằm ở file lịch sử tương ứng.

- **Bootstrap** (14/12/2026): bản chơi được với `capture_royal`, sương mù, 8 quân, 3 biến thể, bot `random` và `greedy`, host, CLI, app Electron, bản portable Windows. → `docs/history/bootstrap.md`
- **Tách tài liệu** (14/12/2026): `CLAUDE.md` ngắn; quy tắc theo vùng code ở `.claude/rules/`; thêm `docs/dev/`, `docs/history/`, roadmap 08 và 09.
- **Roadmap 01 — luật chuẩn** (14/12/2026): nhập thành, bắt tốt qua đường, `win = "checkmate"`, luật 50 nước, lặp thế, FEN, biến thể `standard`, `perft --fen`. → `docs/history/01-luat-chuan.md`
- **Roadmap 09 — mai phục** (14/12/2026): hành động `*ambush` tốn một nước, quân `scout` dò 2 ô, biến thể `ambush-fog`, va chạm với quân ẩn. → `docs/history/09-mai-phuc.md`
- **Roadmap 08 — bản đồ và quân nhập** (14/12/2026): 4 loại ô (đá, nước, tường, vực), cổng hai chiều, vùng, địa hình đổi theo lịch và đẩy quân; kiểu nước `hop`, `lame`, `royal_only`, phong cấp tùy chọn; 71 quân mới từ cờ tướng, janggi, shogi, fairy chess (tổng 80); 9 biến thể mới (tổng 14) trên bàn 8x8 tới 16x16; giao thức v4; giao diện vẽ bản đồ và chọn bàn theo cỡ. → `docs/history/08-ban-do.md`
- **Roadmap 02 — bot alpha-beta** (15/12/2026): bot `alphabeta` (mặc định của giao diện) thắng `greedy` 99,2–100% trên 9 biến thể không sương, 48–70% trong sương; view có sổ sách công khai (giao thức v5); `GameState::from_board`, `movegen::mobility`, `movegen::play`. → `docs/history/02-bot-alpha-beta.md`, `docs/rules/bots.md`
- **Roadmap 04 — kỹ năng của quân** (15/12/2026): 12 quân có kỹ năng thụ động (đổi dạng, phong cấp khi ăn, bất tử, lây, đi thêm sau khi ăn, nhiều bước một lượt, bắt chước, dịch chuyển, tầm nhìn thêm), ô bom, biến thể `chaos-10` và `chaos-fog`; lượt nhiều nước với hành động `*stop`; giao thức v6 (`continuation`, `copying`); bot `alphabeta` hiểu lượt nhiều nước, thắng `greedy` 98,5% trên `chaos-10`, 61,5% trên `chaos-fog`. → `docs/history/04-ky-nang.md`
- **Roadmap 03 — bot trong sương** (15/12/2026): view có `lost` (ô quân mình vừa bị ăn, giao thức v7), giao diện tô đỏ ô đó; bot `alphabeta` nhớ quân địch (`belief.rs`), đoán bàn nhiều lần, chấm mọi nước trên mỗi lần đoán trên tối đa 4 thread rồi gộp kỳ vọng thắng theo thứ tự (tất định với giới hạn nút); `movegen::threats`. Thắng `greedy` **94,0% trên `fog`, 96,0% trên `fantasy-fog`** (200 ván, 96 000 nút/nước; mục tiêu ≥ 90%), các biến thể sương khác 85,5% (`quake-fog`) tới 98,5% (`xiangqi-fog`); trước đó là 48–70%. Không hiển thị "bot đang nghĩ X%". → `docs/history/03-bot-trong-suong.md`
- **Roadmap 05 — Fairy-Stockfish** (15/12/2026): crate `chess-fsf` dịch biến thể sang `variants.ini` (Betza) và chạy Fairy-Stockfish 14 (GPL-3) như process UCI riêng; bot `fsf` chơi **8 biến thể** không sương (`capablanca`, `courier`, `makruk`, `open`, `shatranj`, `shogi-lite`, `standard`, `xiangqi`), 121/157 quân biểu diễn được, phần còn lại bị từ chối kèm lý do; tập nước khớp với core trên khoảng 3 480 thế mỗi lần test (thử 11 600 thế); `BrainInfo.variants` (field tùy chọn, giao thức vẫn v7), giao diện làm mờ `fsf` ở biến thể nó không chơi; script tự tải binary chính thức kèm giấy phép, bản đóng gói chứa nó. Chưa dùng FSF bên trong các lần đoán của bot trong sương. → `docs/history/05-fairy-stockfish.md`, `docs/rules/fsf.md`
- **Roadmap 06 — UI** (15/12/2026): giao diện kiểu chess.com (thanh trái, bàn kem–xanh giữa hai thanh người chơi có đồng hồ, cột phải có tab), 6 quân cờ vua SVG tự vẽ và token theo họ cho quân khác, kéo thả, cột phong cấp trên bàn, sương tan dần, danh sách nước do host viết theo những gì mỗi bên được biết, 5 mức độ khó (`alphabeta`, `fsf`), đồng hồ do host giữ (lý do thắng `timeout`), lưu/tải ván ở host (JSON `version` 1, nạp bằng cách chơi lại), tiếng Việt/tiếng Anh; giao thức v8 (`Snapshot`). → `docs/history/06-ui.md`
- **Roadmap 07 — online** (15/12/2026): không server, không tài khoản; máy tạo phòng chạy ván trong chess-host của nó (phòng hai ghế, sự kiện, đấu lại, kết nối lại), máy khách nối thẳng bằng **WebRTC**; mã phòng 6 ký tự sinh topic và khóa AES-GCM, tín hiệu qua hai broker MQTT công khai (EMQX, HiveMQ); mạng chạy trong cửa sổ ẩn riêng, `peer` do main đặt. e2e hai app thật; đã thử cả qua broker công khai thật. → `docs/history/07-online.md`
- **Online: relay qua broker, hướng dẫn Radmin VPN** (15/12/2026, user yêu cầu): khách không nối thẳng được trong 15 giây thì ván tự đi qua hai broker MQTT, mã hóa bằng khóa ECDH riêng của khách (mỗi chiều một khóa), có số thứ tự, xác nhận, gửi lại; offer/answer thêm field tùy chọn `k` (giao thức host vẫn v9); giao diện khách ghi chú khi đi qua relay; hướng dẫn Radmin VPN 4 bước trong app (vi/en) và `README.md`. e2e: khách mất UDP thì tự chuyển sang relay sau khoảng 16 giây; đã thử qua EMQX, HiveMQ thật. `npm run check` pass (352 test Rust, 84 vitest), `npm run e2e` pass (smoke và online, 6 ảnh online). → `docs/history/07-online.md` (phần bổ sung), `docs/protocol.md` ("Relay qua broker")
- **Quân từ game khác** (14/12/2026): kiểu nước `bent` (Griffon, Manticore…) và `min` (Archer…); 65 quân mới (họ `rogue` lấy cảm hứng từ game cờ roguelike, `historic`, `makruk`, thêm shogi và fairy; tổng 145); 5 biến thể mới `shatranj`, `makruk`, `courier`, `mythic-fog`, `bestiary-12` (tổng 19); giao thức không đổi. Quân cần kỹ năng chờ roadmap 04. → `docs/history/quan-game-khac.md`
- **Đủ quân của game roguelike** (15/12/2026): đọc bảng 57 quân trong log của game và mã game (dịch ngược) theo cho phép của user; kiểu nước `path`, `edge`, `swap`, dịch chuyển để ăn; 13 kỹ năng mới (hồi sinh, nổ, chết theo, đóng băng, che chắn, ban nước, đổi thành quân bị ăn, quay về, để lại quân…), ô đá bị phá; `moves_again` bắt buộc, một lần mỗi lượt; 24 quân mới (tổng 181), 7 quân sửa cho đúng gốc; biến thể `dungeon-12`, `dungeon-fog` (tổng 23); giao thức v9. → `docs/history/quan-game-khac.md` (phần 15/12/2026)
- **Roadmap 10 — cơ chế mới, roadmap 11 — quân mới** (16/12/2026, user yêu cầu "thật nhiều cơ chế/lối chơi" và "thật nhiều quân cờ mới"): 13 loại ô mới (rừng che quân, tháp canh, thánh địa, bùn, 4 dòng chảy, kho báu, đền thiêng, cần gạt, cửa đóng/mở), cổng một chiều, luật thắng bằng đích (`[goal]`: vua đồi, đua), `atomic`; kiểu nước `jump` (ăn kiểu cờ đam), kỹ năng `leaves_tile`; 45 quân mới họ `original` (tổng 226); 14 biến thể mới (tổng 37): `atomic`, `hill`, `hill-fog`, `race-fog`, `flag-fog`, `builders-fog`, `checkers-10`, `forest-fog`, `sanctum-10`, `marsh-fog`, `necropolis-fog`, `beasts-10`, `labyrinth-12`, `legends-12`; giao thức v10; giao diện vẽ các ô mới, mũi tên dòng chảy, đích, cổng một chiều; FSF từ chối đích, atomic, `jump` kèm lý do (vẫn 8 biến thể, 136 / 226 quân). `alphabeta` thắng `greedy` 67–100% trên từng biến thể mới (6 ván mỗi biến thể, 8 000 nút/nước; số ít, chỉ để chắc bot chơi được). Test mới `crates/core/tests/mechanics.rs` (32). → `docs/roadmap/10-co-che-moi.md`, `docs/roadmap/11-quan-moi.md`
- **Roadmap 12 — luật cờ đam** (16/12/2026, user yêu cầu "luật cờ đam đúng: bắt buộc ăn, ăn liên tiếp"): field biến thể `forced_capture` (có nước ăn thì chỉ còn nước ăn, chỉ tính quân bên đi thấy) và `chain_captures` (quân vừa nhảy ăn bằng `jump` còn ăn được thì phải ăn tiếp; dựng trên lượt nhiều nước, `Pending.chain`); `checkers-10` bật cả hai. Giao thức vẫn v10 (thêm `VariantInfo.forced_capture`, `chain_captures`, `Continuation.chain`). Giao diện: chú giải và dòng trạng thái "phải nhảy ăn tiếp". FSF từ chối kèm lý do. `alphabeta` thắng `greedy` 10–0 trên `checkers-10`. 10 test core mới (gồm test không rò rỉ), 1 test host. → `docs/roadmap/12-luat-co-dam.md`
- **Bot yếu ở `dungeon-fog`** (16/12/2026, user yêu cầu tìm hiểu và sửa): hai nguyên nhân. (1) Mỗi lần đoán quá chậm (130–210 ms), nên ở 100 ms/nước 54% số nước rơi về bàn nhìn thấy. Sửa trong core, không đổi nước nào bot chọn: mặt nạ sương tính lười (`movegen::Unseen`), `movegen::captures_for` cho quiescence, `is_attacked` bỏ quân ngoài tầm ăn (`Variant::capture_reach`), đường tắt cho `threats`; thêm lỗi phụ: khóa thế của bot nay tính lưới ô khi có quân phá ô. (2) Bot lặp vòng tới hết 400 ply (quân hồi sinh ăn qua ăn lại; nước bị Basilisk trong sương chặn mà bot cứ đi lại): bot nay tin có quân ở ô chặn nước, và phạt nước đã đi từ cùng một cảnh. `dungeon-fog` **70,0% → 97,5%** (40 ván, 100 ms/nước; theo nút cũng 97,5%); đo lại cả bảng sương, không biến thể nào kém quá 1 ván. 5 test mới. → `docs/history/quan-game-khac.md` (phần 16/12/2026)

- **Roadmap 13 — thư viện quân, hướng dẫn** (16/12/2026, user yêu cầu): nút "Thư viện quân" (lưới 226 quân có tìm kiếm, lọc họ; trang quân có hình, sơ đồ nước đi do movegen tính, cách đi bằng chữ, kỹ năng, biến thể có quân), hình quân kiểu Staunton tự vẽ theo `icon` (cờ tướng, janggi, shogi giữ hình gốc), nút "Hướng dẫn" (luật chung, 18 loại ô có mẹo, từng bản đồ với bàn thu nhỏ và nút "Chơi bản đồ này"); giao thức v11 (`ListPieces`, `PieceSheet`, `ListTiles`, `PreviewVariant`). → `docs/roadmap/13-thu-vien-va-huong-dan.md`
- **Roadmap 14 — chế độ chơi, bàn, độ khó** (17/12/2026, user yêu cầu): 7 chế độ (`data/modes/`: cổ điển, quân tùy biến, sương mù, địa hình, vật thể, mai phục, hỗn loạn) × 5 bàn vuông (`data/boards/`: 8 tới 16), ghép thành biến thể theo seed bằng hàm thuần `chess_core::compose`; tab "Ván mới" thành 3 bước Chế độ → Bàn → Độ khó (thẻ mức có Elo ước lượng); mức 6 "Bất công" dùng bot mạnh nhất, trong sương là bot nhìn xuyên sương (`chess_brain::seer::Seer`, trait riêng, chỉ ván offline, giao diện không nói ra); phòng online chọn được chế độ và bàn; giao thức v11 (`ListModes`, `mode`/`board` trong `NewGame`, `OpenRoom`, file lưu). → `docs/roadmap/14-che-do-choi.md`
- **Roadmap 15 — nhiều người chơi, bàn nhiều hình** (17/12/2026, user yêu cầu, không cần chốt): `Color` 6 màu, hướng của từng người là một frame (`crates/core/src/players.rs`; hai người không đổi gì: perft, test, ván lưu cũ giữ nguyên), ô `void` cho góc chữ thập và ngoài hình lục giác, bàn lục giác lưu bằng tọa độ trục, setup và vùng chỉ viết cho Trắng; luật hơn hai người: chỉ bắt vua, mất vua hay hết nước thì bị loại, người cuối cùng thắng, phân xử khi không còn người thật (`adjudicated`); 6 quân `hex_*`, 5 bàn mới (`hex-11`, `hex-11-3`, `hex-13-6`, `cross-12`, `cross-14`), mọi chế độ ghép được trên đó trừ mai phục hơn hai người và quân tùy biến trên lục giác; bot `alphabeta` tìm kiếm paranoid, trong sương hơn hai người thì chơi như `greedy`; host N ghế (người + bot), phòng online một khách cộng bot; giao diện xoay bàn, vẽ ô lục giác, hàng thanh đối thủ, danh sách nước theo vòng, chọn màu theo số người; giao thức v12. → `docs/roadmap/15-nhieu-nguoi-choi.md`
- **Roadmap 16 — tính năng cơ bản của game cờ** (17/12/2026, user yêu cầu "game cờ bình thường có/nên có thì làm luôn"): host có đi lại (với bot), đề nghị hòa (bot quyết định từ view của nó, trong phòng người kia nhận hoặc từ chối; lý do hòa mới `agreement`), xem lại ván (`GetPosition`: đúng view người đó đã nhận ở lượt ấy; hết ván thì lộ cả bàn bằng `revealed_view`), gợi ý (bot `alphabeta` 1 giây trên view người chơi), `MakeMove hold_bots` + `PlayBots` (nước của mình hiện trước khi bot nghĩ); giao diện có âm thanh (Web Audio, không file), quân trượt, xoay bàn, mũi tên và vòng tròn chuột phải, premove, chênh lệch quân trên thanh người chơi, hộp thoại hết ván, chép PGN, phím tắt, danh sách nước bấm được và thanh xem lại, trang Cài đặt (5 màu bàn, bật/tắt âm thanh, hiệu ứng, ô đi được, tọa độ, premove, tự phong Hậu), nút đề nghị hòa, đi lại, gợi ý; giao thức v13. Sửa thêm lỗi cũ: rê chuột lên ô làm ô xám đi (luật `button:hover` chung đè màu ô). → `docs/roadmap/16-tinh-nang-co-ban.md`
- **Ô ăn quân tô đỏ, chuột phải và premove kiểu chess.com** (17/12/2026, user hỏi "khi nước đi ăn được quân thì ô của quân đó thành màu đỏ" và "tính toán trước nước đi, plan move bằng chuột phải như chess.com"; premove một nước và mũi tên/vòng tròn chuột phải đã có từ roadmap 16, còn ô ăn quân chỉ có vòng tròn tối): chỉ giao diện, không đổi giao thức. (1) Chọn quân thì ô của quân địch nó ăn được tô đỏ (`<span class="capture-tint">`, vẫn giữ vòng tròn; ẩn khi tắt "Hiện ô đi được"). (2) Chuột phải như chess.com: bấm một ô thì tô cả ô (đỏ; Shift xanh lá, Alt xanh dương, Ctrl cam) thay cho vòng tròn kiểu lichess; kéo thì mũi tên cam (Ctrl đỏ). (3) Premove **xếp hàng nhiều nước**: bàn vẽ quân ở chỗ các nước đi trước đặt nó (`premoveView`), mỗi lượt đi một nước, nước không còn hợp lệ thì bỏ cả hàng; chuột phải khi đang có premove thì hủy cả hàng (không vẽ). 2 test vitest mới, e2e thêm bước. Kiểm tra: `npm run check` pass (135 test vitest); `npm run e2e` pass cả `smoke.mjs` và `online.mjs`, đã xem ảnh `37-premove.png` (Mã vẽ sẵn ở f3, tốt ở d3, 4 ô xanh), `39-arrows.png` (mũi tên cam, h5 đỏ, a3 xanh), `09-xiangqi.png` (ô b10 Pháo ăn được tô đỏ; lần đầu đỏ 55% phủ lên ô xanh đậm ra màu nâu, đã tăng lên 72% và chụp lại). → `docs/roadmap/16-tinh-nang-co-ban.md`, `docs/architecture.md`
- **Roadmap 17, 18, 19** (17–18/12/2026, user yêu cầu, không cần chốt), giao thức v14:
  - **17**: xin đi lại trong phòng online (`Takeback`/`DeclineTakeback`, `Snapshot.takeback_offer`); đề nghị hòa với mọi số người (`draw_offer = { by, agreed }`); phân tích sau ván (`AnalyzeGame`, alpha-beta 40 000 nút trên bàn thật, 5 mức nhận xét, giao diện tô màu nước và tổng kết) và bàn phân tích (`Analysis*`), chỉ mở khi không còn gì bị che; nhập PGN/FEN (`ImportGame`, header của Fog Chess để mở lại đúng ván ghép). → `docs/roadmap/17-van-dau-nang-cao.md`
  - **18**: chế độ thành hai lớp (`layer`: loại cờ `classic`, `custom`; cách chơi `fog`, `terrain`, `forest`, `objects`, `ambush`), chuỗi `army+rule+…` (quân tùy biến + sương mù chơi được), `chaos` cũ vẫn đọc được với đúng bản đồ cũ; tab "Ván mới" 4 lớp; **menu chính** thay bàn trống lúc mở app; thông tin quân khi rê chuột, thẻ quân (phím `i`). → `docs/roadmap/18-chon-van-nhieu-lop.md`
  - **19**: Cờ Tam Quốc (`Geometry::Kingdoms`, ba nửa bàn cờ tướng nối ở bờ sông, ngã ba ở cột giữa), quân `kingdom_general` và `kingdom_banner`, luật thu phục (`annex`), biến thể `three-kingdoms`, `three-kingdoms-fog`; bàn vẽ ba nửa quanh tâm, tên Thục/Ngụy/Ngô. Sửa thêm: FSF không cản chân được nhảy (1, 3) mà trước đó bị dịch im lặng, nay từ chối kèm lý do. → `docs/roadmap/19-co-tam-quoc.md`
  - Lỗi tìm ra khi chạy e2e: cột phải vẫn render bản ẩn của form khi trang rộng (hai bản của mọi ô nhập), nay chỉ render một bản.
- **Roadmap 20 — quân và luật mới** (18/12/2026, user yêu cầu "game vẫn quá ít các quân cờ custom và luật đặc biệt, làm thêm nhiều nhất có thể", không cần chốt), giao thức v15:
  - 7 kỹ năng mới của quân: ẩn thân (`stealth`, cần sương), rút lui (`withdraws`), kẹp (`pinches`), tê liệt (`paralyzes`), hộ vệ (`guards = n`), thu phục (`converts`), liều thân (`perishes`). Tê liệt và hộ vệ từ trong sương chặn nước khi gửi, như Basilisk; bot trong sương giải thích được lần chặn.
  - 4 luật biến thể: hết nước là thua (`stalemate_loses`, bật cho `xiangqi`, `xiangqi-fog`, `shogi-lite`, `shatranj`), tuyệt chủng (`extinction`), nhiều nước mỗi lượt (`moves_per_turn`, tối đa 3, quân nào cũng được: `Pending.any_piece`), súng trường (`rifle`). Lý do thắng mới `stalemate`, `extinction`.
  - 46 quân mới: họ `arcane` 45 quân (Assassin, Withdrawer, Pincer, Immobilizer, Guardian, Charmer, Duelist…) và `royal_knight`. 7 biến thể mới: `marseillais`, `extinction`, `rifle`, `knightmate`, `arcana`, `shadows-fog`, `conclave-10`.
  - Chế độ: loại cờ `arcane` (bốc quân họ `arcane`) và 7 cách chơi `shuffle` (Chess960), `atomic`, `forced`, `extinction`, `double`, `rifle`, `stalemate`; ghép được với nhau và với các phần cũ.
  - FSF: thêm `knightmate` (9 biến thể), `stalemateValue`; từ chối kỹ năng và luật mới kèm lý do (153 / 280 quân).
  - Giao diện: chữ cho kỹ năng, luật (chú giải và hướng dẫn), kết quả, họ quân; lượt nhiều nước không tự chọn quân, dòng trạng thái "còn N nước".
  - → `docs/roadmap/20-quan-va-luat-moi.md`
- **Roadmap 21 — quân và luật mới, đợt 2** (18/12/2026, user yêu cầu lại "game vẫn quá ít các quân cờ custom và luật đặc biệt, làm thêm nhiều nhất có thể", không cần chốt), giao thức v16:
  - 5 kỹ năng mới: áp sát (`approaches`), phối hợp (`coordinates`), đẩy lùi (`pushes`), màn khói (`cloaks`, cần sương), tắc kè (`copies = "victims"`); rule `jump` có `multi = true` (nhảy dài, ăn nhiều quân một lần).
  - 5 luật biến thể: đổi phe khi ăn (`andernach`), tái sinh (`circe`), mỗi bên một số nước (`moves_by_side`, cờ Quái vật), lũy tiến (`progressive`), chiếu n lần (`checks_to_win`, lý do thắng mới `checks`, `PlayerView.checks` công khai).
  - 38 quân mới họ `legion`; 9 biến thể mới: `ultima`, `andernach`, `circe`, `monster`, `progressive`, `three-check`, `legion-10`, `smoke-fog`, `siege-10`.
  - Chế độ: loại cờ `legion` và 4 cách chơi `andernach`, `circe`, `progressive`, `checks`; cách chơi đụng nhau (`double` với `progressive`; `checks` với `fog`, `forest`, `ambush`) nằm trong `ModeInfo.clashes`, giao diện khóa thẻ kèm lý do.
  - Bot `alphabeta` thưởng số lần chiếu ở biến thể chiếu n lần; FSF từ chối kỹ năng và luật mới kèm lý do (153 / 318 quân).
  - Giao diện: chữ cho kỹ năng, luật, kết quả, họ quân; huy hiệu số lần chiếu trên thanh người chơi.
  - → `docs/roadmap/21-quan-va-luat-moi-2.md`
- **Roadmap 22 — thả quân và các việc để lại** (20–21/12/2026, user yêu cầu "làm nốt các việc chưa làm đi", không cần chốt), giao thức v17:
  - Thả quân (`[drops]`): quân bị ăn vào tay bên ăn và thả lại được; tay đối thủ bị giấu khi có gì bị che, thả trong sương chỉ vào ô đang thấy. Biến thể `crazyhouse`, `crazyhouse-fog`, `shogi` (đủ luật thả), `minishogi`; cách chơi `drops`.
  - Cờ đam không Vua (`win = "capture_all"`, `max_capture`): `draughts-10`, `checkers`, 4 quân họ `draughts`; số nước khớp số công bố. Benedict (`benedict`, cũng là cách chơi). Đếm nước của makruk (`[counting]`, lý do hòa `counting`). Circe theo luật gốc (quân tái sinh coi như chưa đi).
  - Bot: hiểu đích, quân trong tay, bắt buộc ăn, ăn phụ, Benedict; trong sương tự tính tay địch. Bot mới thắng bản cũ 71,2% ở `ultima`, 66,2% ở `checkers-10` (40 ván mỗi biến thể); `race-fog` chưa hơn.
  - FSF: thêm `crazyhouse`, `shogi`, `minishogi`, `hill`, `three-check` (14 biến thể), đếm nước của makruk; so tập nước 5 640 thế, khớp hết.
  - Giao diện: khung tay quân trên thanh người chơi (bấm hoặc kéo), số đếm nước, chữ cho các luật, mục "Thả quân" trong Hướng dẫn.
  - → `docs/roadmap/22-tha-quan-va-viec-de-lai.md`
- **Roadmap 23 — Cờ Tư Lệnh** (21/12/2026, user yêu cầu "thêm các quân cờ và 1 luật chơi nữa từ Cờ Tư Lệnh Việt Nam", không cần chốt), giao thức v18:
  - 21 quân họ `commander` (11 quân, 10 anh hùng), ô `sea`, `ground`, biến thể `commander-chess` và `commander-fog` (bàn 11x12).
  - Luật mới đều là dữ liệu: quân chở quân và đổ từng quân trong một lượt (`carries`, `Move.unit`), bắn không rời chỗ (`remote`, `*fire`), phòng không (`flak`, `airborne`), anh hùng (`hero`), mất một binh chủng là thua (`[[losses]]`). Code ở `crates/core/src/corps.rs`; luật khác bị từ chối khi ghép cùng.
  - Bot chơi được cả hai biến thể (`alphabeta` thắng `greedy` 100% không sương, 62,5% trong sương); FSF từ chối kèm lý do.
  - Giao diện: hình binh chủng, quân được chở, dấu ngắm, hộp chọn quân đi, biển và sông, chữ cho mọi luật, mục trong Hướng dẫn.
  - Sửa kèm: vạch sông mất ở ô tô sáng (cả cờ tướng); e2e "mất quân trong sương" hỏng ngẫu nhiên 14/400 seed (bot không đổi: bản trước cho kết quả y hệt trên 400 seed), nay đặt seed; họ quân `hex` trong thư viện có tên ("Cờ lục giác").
  - → `docs/roadmap/23-co-tu-lenh.md`
- **Roadmap 24 — trộn loại cờ, nhiều người trong một ván** (21/12/2026, user yêu cầu, không cần chốt), giao thức v19 (A–D) và v21 (E–K):
  - **A**: chọn nhiều loại cờ cùng lúc (ô đánh dấu thay nút tròn; `classic+eastern+fog`), hàng sau chia từng ô cho các loại (`deal_armies`); loại cờ mới `eastern` (quân cờ tướng, janggi, shogi); bàn `cross-14-3` (3 người), `hex-13-5` (5 người).
  - **B**: bước "Người chơi" khi tạo ván: số bên 2–6, số người ở máy này, còn lại là bot, bot và mức riêng từng ghế. Nhiều người một máy: ván không che gì thì bàn tự chuyển sang người tới lượt; ván có gì bị che thì có màn che, host chỉ cho người tới lượt ngồi vào (`TakeSeat`).
  - **C**: đồng hồ cho mọi số người (hết giờ là bị loại). **D**: phòng online tới 5 khách, bắt đầu sớm, cho khách ra, đấu lại và xin đi lại với mọi số người.
  - File lưu `version` 2 (nhiều người, bot từng ghế, chỗ rời ván giữa chừng); bản 1 vẫn nạp được.
  - **E**: mai phục cho 3–6 người. **F**: chiếu mãi và đuổi mãi thì thua (`[perpetual]`). **G**: Lion đi hai bước, luật đổi Lion, biến thể `chu-shogi`. **H**: Pháo, cung và bỏ lượt của janggi, biến thể `janggi`.
  - **I**: ô bẫy, băng mỏng, đất mềm, mầm cây; cổng dời chỗ theo lịch; biến thể `glacier-10`, `ruins-fog`; cách chơi `traps`, `wander`. **J**: máy chủ TURN tự khai trong Cài đặt.
  - **K**: lệnh `chess-cli elo`; đo 10 mức bằng Fairy-Stockfish giới hạn sức, thẻ mức độ khó ghi số đo theo từng bot (`alphabeta` 750–1900, `fsf` 1200 tới trên 2850). Số đầy đủ ở `docs/rules/bots.md`.
  - → `docs/roadmap/24-nhieu-nguoi-va-viec-de-lai.md`
- **Roadmap 25 — Cờ Tư Lệnh: hai quân cùng rời nhóm, Tổng lực** (21/12/2026, user yêu cầu "thêm tất cả những j trong mục chưa có", không cần chốt), giao thức v20:
  - Hai trong ba quân của một nhóm đi bằng một nước (`c4g4@air_force+tank`), phần còn lại đi cùng nhau hay từng quân.
  - Luật `[points]` và hai biến thể `commander-total`, `commander-total-fog`: chỉ thắng khi bắt Tư lệnh; hết 90 lượt mỗi bên thì nhiều điểm hơn thắng.
  - Trong sương mỗi bên chỉ thấy phần điểm mình biết. Giao diện có huy hiệu điểm và số lượt còn lại.
  - → `docs/roadmap/25-tong-luc.md`
- **Roadmap 26 — luật thi đấu** (22/12/2026, user yêu cầu "làm nốt các việc trong mục còn thiếu đi", không cần chốt), giao thức v22:
  - **Đuổi mãi** theo chương 4 luật Liên đoàn Cờ tướng châu Á: đuổi một quân bằng một hay nhiều quân đều thua; test đi lại 97 hình trong sách, đúng cả 97.
  - **Janggi**: mỗi bên chọn một trong bốn cách xếp Mã, Tượng (`[[lineups]]`, hành động `*arrange`); ván đáng lẽ hòa thì tính điểm quân còn lại, bên đi sau cộng 1,5 (`[points] counts = "kept"`).
  - **Trong sương và ba người**: `xiangqi-fog`, `three-kingdoms`, `three-kingdoms-fog` có chiếu mãi, đuổi mãi; biến thể mới `chu-shogi-fog`. Mỗi người chỉ bị xét theo những gì mình thấy, nên không lộ gì.
  - Bot chọn cách xếp quân, biết thắng điểm, tránh thua vì lặp; cách nghĩ dự phòng trong sương (`sight.rs`) nhanh hơn 7–14 lần ở `dungeon-fog` mà không đổi nước nào; giao diện có bảng chọn cách xếp và điểm trên thanh người chơi.
  - → `docs/roadmap/26-luat-thi-dau.md`
- **Roadmap 27 — Cờ Tư Lệnh, các việc để lại** (22/12/2026, user yêu cầu "làm nốt các việc trong mục còn thiếu/Còn lại đi", không cần chốt), giao thức v23:
  - **Trận hai lượt đi – về** cho Tổng lực: đổi màu ở lượt về, cộng điểm hai lượt; đấu bot, hai người một máy, phòng online; ván lưu (`version` 3) nhớ trận.
  - **Bot**: thắng `greedy` 88,8% ở `commander-fog` (80 ván, 500 ms/nước; bot cũ đo cùng điều kiện: 57,5%), 100% ở `commander-chess`; nghĩ 100 ms/nước thì chưa mạnh hơn trước.
  - **Bàn xem trước** ở Hướng dẫn vẽ quân được chở (`Preview.carried`).
  - → `docs/roadmap/27-co-tu-lenh-viec-de-lai.md`
- **Roadmap 28 — chuẩn bị ván, mọi loại cờ, những gì quanh ván cờ** (22/12/2026, user yêu cầu 10 việc sau khi chơi thử, không cần chốt), giao thức v24:
  - **Bộ quân theo điểm**, **cấm quân** lần lượt với bot, **xếp thế cờ** rồi chơi tiếp, cách chơi **hai bên khác quân** (`uneven`); cổng ở chỗ ngẫu nhiên; thẻ chọn luật không còn ô đánh dấu.
  - **Lỗi Wolf** user báo: luật đúng cho cả hai bên, quân đứng cạnh (canh hay làm tê liệt) gây ra mà bàn cờ không nói. Nay bấm vào thì có câu giải thích (`Explain`) và quân gây ra được tô đỏ.
  - **Mọi loại cờ một lần bấm**: 9 bàn của cờ khác (cờ tướng, janggi, 3 loại shogi, makruk, shatranj, courier, Capablanca) ghép được các cách chơi hợp với cờ đó; bàn đường kẻ cho cờ tướng, bàn gỗ cho shogi. Bot cờ tướng mạnh nhất là Fairy-Stockfish; Pikafish không kèm vì giấy phép của file mạng.
  - **Như chess.com**: 339 câu đố (tính hạng, câu của ngày, Rush), luyện tập, xem lại ván có độ chính xác, hạng, thống kê, thành tích, nhân vật của bot, tên khai cuộc, nhắn tin trong phòng, đồng hồ tự đặt, 10 màu bàn, cờ mù.
  - Giá của 13 quân sửa theo số đo (`cost`, `chess-cli appraise`).
  - → `docs/roadmap/28-chuan-bi-van-va-cau-lac-bo.md`, `docs/rules/prepare.md`, `docs/rules/club.md`
- **Roadmap 29 — các việc còn lại** (22/12/2026, user yêu cầu "làm nốt các việc còn lại/chưa làm đi", không cần chốt), giao thức v25:
  - **Cờ ăn hết để thắng**: luật `lose_all`, biến thể `antichess` (perft trùng số công bố, tập nước trùng Fairy-Stockfish), cách chơi `giveaway` ghép với mọi loại cờ; bot hiểu luật (`alphabeta` thắng `greedy` 40/40).
  - **Fairy-Stockfish** chơi `janggi` bằng janggi có sẵn của nó (bỏ lượt, hai Tướng đối mặt, tính điểm), `antichess`, `extinction`: 17 biến thể.
  - **Bot đấu bot ba người trở lên** (`selfplay`); `alphabeta` trong sương với ba người: hai cách tìm kiếm thử đều thắng ít hơn cách cũ, giữ cách cũ.
  - **Nhập ván của chương trình khác**: tên biến thể của họ, FEN chữ lạ và kiểu Shredder, nước viết bằng ô, WXF của cờ tướng.
  - **Giao diện**: thanh âm lượng, bỏ khe 1 pixel ở bàn 9×10, chạm giữ quân để xem thẻ quân.
  - → `docs/roadmap/29-viec-con-lai.md`
- **Roadmap 30 — Cờ Tư Lệnh ghép với cách chơi khác** (22/12/2026, user yêu cầu "làm nốt các việc còn thiếu/còn lại/chưa làm đi", không cần chốt; làm trên bản sao trong lúc roadmap 29 chạy, gộp sau), giao thức v26:
  - **Bàn `commander`** trong "Bàn của cờ khác": Cờ Tư Lệnh với sương, mai phục, rừng, địa hình, vật thể (không kho báu), bẫy, cổng dời chỗ, hết nước là thua, tuyệt chủng, bắt buộc ăn, chiếu n lần. Quân giữ nguyên (chỉ loại cờ cổ điển); ô của cách chơi nằm trên đất liền (`over`).
  - **Core**: quân hiệp đồng đi qua cổng, bùn, bẫy, bom, băng, thánh địa, dòng chảy, sự kiện địa hình; nhóm quân mai phục và trốn trong rừng (trừ nhóm có Tư lệnh), va chạm với quân ẩn, súng ẩn bắn thì lộ.
  - **Bot**: lượt về của trận hai lượt chơi cho tổng điểm (`PlayerView.earlier_points`); nghĩ rất ngắn trong sương giữ các nước đã chấm (máy bận: 90,0% so với 81,9% trước `greedy`); lượng giá Tư lệnh hở (57,7% so với bản không có khi không sương, ngang trong sương). Tính nước trả lời khi lượt còn dở ở `dungeon-12`, `chu-shogi`: không mạnh hơn, giữ chỉ cho Cờ Tư Lệnh.
  - → `docs/roadmap/30-co-tu-lenh-ghep-luat.md`
- **Roadmap 31 — khách trong phòng online mang bộ quân riêng và cấm quân** (22/12/2026, user yêu cầu "cho khách trong phòng online mang bộ quân riêng và cấm quân", không cần chốt; làm trên bản sao trong lúc roadmap 29, 30 chạy, gộp sau), giao thức v27:
  - **Mở phòng**: chủ phòng chọn "Đội hình của khách" ("Dùng đội hình của bạn" hoặc "Mỗi người tự mang") và số lượt cấm mỗi người (0–5, không quá số quân cấm được của bàn).
  - **Trước ván**: khi đủ người, phòng cấm quân theo lượt (theo thứ tự màu của ván, Trắng trước; bot cấm thay ghế bot), rồi ai cũng dựng đội hình theo điểm và bấm "Sẵn sàng với đội hình này" (hoặc "Dùng đội hình của chủ phòng"). Đủ người sẵn sàng thì ván bắt đầu. Bộ quân phạm lệnh cấm, hay hai bộ đụng nhau lúc đầu ván, thì phòng báo lý do và mọi người chọn lại.
  - **Không rò rỉ**: trước ván, mỗi người chỉ thấy bộ quân của mình (`RoomPrepare.army`), biến thể gửi khi vào phòng là bộ thường; người rời phòng giữa chừng thì cấm và xếp lại từ đầu. Lượt về của trận hai lượt dùng lại bộ quân và lệnh cấm; trận mới thì cấm lại.
  - **Host**: `room_draft.rs`, yêu cầu `BringArmy`, `RoomBan`, `OpenRoom.own_armies` / `ban_turns`, `RoomView.prepare`, `RoomPerson.ready`. **App**: `RoomDraft.tsx`, lựa chọn mới ở bước chuẩn bị của phòng, huy hiệu "sẵn sàng".
  - → `docs/roadmap/31-phong-mang-quan-va-cam-quan.md`
- **Roadmap 32 — các việc còn lại** (22/12/2026, user yêu cầu "làm nốt các việc chưa làm đi", không cần chốt), giao thức v28, file lưu phiên bản 5:
  - **Nhập thành Chess960** cho cách chơi "Xáo hàng sau" và ván nhập từ thế Chess960: bấm Vua rồi bấm Xe của mình. Perft trùng số công bố, tập nước trùng Fairy-Stockfish.
  - **Cờ tướng WXF** có từ ba Tốt cùng cột; **phân tích ván** mấy người (biểu đồ một đường mỗi người); sửa lỗi chấm 0 điểm ở lượt chỉ có một nước.
  - **Bot**: trong sương với hơn hai người, tính quân sẽ bị ăn lại (37,7% so với 35,3%). Lượng giá "Vua hở" cho `crazyhouse`, `shogi` đo không hơn nên không dùng; `selfplay --opening N` để đo không bị lặp ván.
  - **Fairy-Stockfish** không có luật của `marseillais`, `rifle`, `circe`, `andernach`: giữ từ chối.
  - → `docs/roadmap/32-viec-con-lai-2.md`
- **Roadmap 33 — sông, bản đồ theo seed, bàn Tam Quốc, quân lục giác, janggi trong sương, bàn Cờ Tư Lệnh** (22/12/2026, user yêu cầu "làm nốt các việc còn lại/chưa làm đi", không cần chốt; làm trên bản sao trong lúc roadmap 32 chạy, rồi gộp vào), giao thức v29, file lưu phiên bản 6:
  - Cách chơi **Sông** (`river`: hai hàng sông chảy giữa bàn, chừa chỗ cạn; bàn vuông từ 10 hàng) và **Cửa và cần gạt** (`gates`); 2 loại ô `river_east`, `river_west`.
  - **Bản đồ theo seed** trong biến thể viết tay (`[scatter]`): biến thể `scattered`, `scattered-fog`.
  - **Bàn Tam Quốc** (`kingdoms`) ghép được 8 cách chơi; ô giống nhau trong ba nửa; ba nước giữ quân.
  - **Quân tùy biến trên bàn lục giác**: 12 quân họ `hex_fairy`.
  - **Janggi với sương, mai phục**: cách xếp công khai (`PlayerView.lineups`), điểm chỉ hiện khi hết ván; bot đặt quân ma theo cách xếp.
  - **Bàn Cờ Tư Lệnh** có bộ quân, cấm quân, thế cờ, chỉ với quân của Cờ Tư Lệnh (cả trong phòng online).
  - → `docs/roadmap/33-ban-do-va-ban-cua-co-khac.md`
- **Lỗi vitest "reading 'config'" tìm ra nguyên nhân** (17/12/2026): không phải cache mà là chữ hoa/thường của ổ đĩa trong đường dẫn tới `vitest.mjs` (`g:\` từ shell, `G:\` thật); `repoRoot` nay qua `fs.realpathSync.native`. → `.claude/rules/app.md`
- **Roadmap 34 — bản đồ ngẫu nhiên, luật không đụng nhau, giải thích ô, số hàng quân, hàng Tốt ngẫu nhiên** (22/12/2026, user chơi thử rồi yêu cầu, không cần chốt), giao thức v30, file lưu `version` 7:
  - **Bản đồ**: địa hình, vật thể, cổng, sông của ván ghép (mọi bàn) và của `[scatter]` rơi vào chỗ ngẫu nhiên trên cả bàn, không có ảnh gương (`crates/core/src/lay.rs`); mỗi bên vẫn đủ số ô như nhau; không ai ăn được quân qua cổng ở nước đầu (không đạt thì vẽ lại). Ván lưu và PGN cũ giữ bản đồ đối xứng (`legacy_maps`, header PGN `Edition`).
  - **Luật đụng nhau**: rà mọi cặp, mỗi cặp có lý do; "Hai bên khác quân" với "Xáo hàng sau" (chỗ user gặp), nguyên tử với đổi phe, Benedict với `arcane`/`legion`; phần đã có sẵn trong phần khác thì tự đánh dấu; cách chơi bốc quân khóa bộ quân tự xếp và ngược lại; ván mới bị host từ chối (`check_offered`), ván lưu cũ vẫn nạp.
  - **Giải thích**: rê chuột hay chạm giữ một ô, khung "Trên bàn có gì" cạnh bàn, chú giải và thẻ cách chơi kể từng loại ô.
  - **Cách chơi mới**: `ranks3` … `ranks7` (3 tới 7 hàng quân, hàng đầu là Tốt), `front` (hàng Tốt bốc quân yếu).
  - Nạp dữ liệu: thêm cách chơi làm số lần ghép thử tăng gần gấp đôi, nên `chess-data` nay kiểm trên mọi nhân CPU và mỗi ván chỉ dựng một lần: khoảng 0,6 giây (trước roadmap 34 là 0,47 giây).
  - Lỗi tìm ra khi chạy e2e: số ô địa hình lẻ làm một bên hơn một ô (bàn 10×10), nay làm tròn cho hai bên bằng nhau.
  - → `docs/roadmap/34-ban-do-ngau-nhien-va-luat-khong-dung-nhau.md`
- **Roadmap 35 — các việc còn lại** (22/12/2026, user yêu cầu "làm nốt các việc còn lại đi", không cần chốt), giao thức v31, file lưu `version` 8:
  - **Khoảng cách đúng theo hình bàn** (`Variant::apart`): "quanh nó" là sáu ô trên bàn lục giác và qua sông trên bàn Tam Quốc. Trước đó bàn lục giác đo như bàn vuông (lỗi cũ: vụ nổ, tháp canh, hào quang lan tới tám ô).
  - **Bàn Tam Quốc** ghép thêm mai phục, rừng, tháp canh, bom, nguyên tử, cổng, mọi loại cờ; bộ quân và cấm quân cho ba nước.
  - **Bàn lục giác** ghép được mọi loại cờ, trộn loại cờ, "Hai bên khác quân"; 32 quân mới (396 quân); hai người thì là chiếu hết.
  - **Hòa vì không đủ quân** ở cờ vua thuần; hết giờ mà đối thủ chỉ còn Vua thì hòa.
  - **Phòng online**: người mở phòng lưu được ván và mở phòng mới chơi tiếp; đồng hồ chờ người mất kết nối tối đa 2 phút mỗi người.
  - **Bot**: trong sương với hơn hai người, đoán quân của từng đối thủ và tính mối đe dọa: 66,0% điểm trước hai `greedy` (phần công bằng 33,3%), cách cũ 39,2%. Ở `crazyhouse`, `shogi`, tìm chiếu hết trước khi nghĩ: 63,8% và 64,1% so với bản không có. Gợi ý kèm khả năng thắng.
  - Ván lưu và PGN cũ chơi lại theo luật cũ (`legacy_rules`).
  - Lỗi cũ tìm ra khi xem ảnh, đã sửa: quân vẽ hình trên bàn Tam Quốc mặc sai màu nước; ván ghép trong "Ván đã lưu" hiện mã thay cho tên.
  - → `docs/roadmap/35-luc-giac-tam-quoc-va-phong.md`
- **Roadmap 37 — quân khách trên bàn Cờ Tư Lệnh, `[scatter]` cho mọi bàn** (23/12/2026, user yêu cầu "ok tiếp tục đi", không cần chốt; roadmap 36 do phiên khác làm sau). Không đổi giao thức và file lưu:
  - **Bàn Cờ Tư Lệnh** ghép được loại cờ `custom`, `arcane`, `eastern`, trộn chúng và `uneven`; bộ quân, cấm quân, thế cờ nhận thêm quân của cờ khác chỉ nhảy và trượt. Chúng đánh như quân bộ, máy bay hay tàu tùy quân (`VariantDef.enlisted`), thế chỗ Bộ binh, Dân quân, Xe tăng, Pháo binh.
  - **`[scatter]`** rải được cho mọi số người, bàn chữ thập, lục giác, Tam Quốc, cùng sự kiện địa hình và cổng dời chỗ; ba biến thể mới `scattered-cross` (4 người), `scattered-hex` (3 người), `scattered-quake`.
  - Lỗi cũ tìm ra khi xem ảnh, đã sửa: trên bàn lục giác, ô địa hình nằm ở ô "màu giữa" không có màu của nó, chỉ có họa tiết.
  - → `docs/roadmap/37-quan-khach-va-ban-do-theo-seed.md`
- **Roadmap 36 — số hàng quân, hàng Tốt ngẫu nhiên trên mọi bàn, chỉnh lượng địa hình** (23/12/2026, user yêu cầu "làm nốt các việc để lại của roadmap 34 đi", không cần chốt), giao thức v32, file lưu vẫn `version` 8:
  - **Số hàng quân** (3–7) có thêm trên bàn chữ thập, lục giác và bàn của cờ khác khi bàn đủ sâu; bàn không đủ sâu thì từ chối kèm lý do. Ba bàn mới: `cross-16`, `cross-16-3`, `hex-15`.
  - **Hàng Tốt ngẫu nhiên** có thêm trên bàn lục giác (họ mới `hex_light`, 5 quân) và bàn của cờ khác, trừ `minishogi`, `commander`.
  - **Lượng địa hình**: từng loại địa hình không/ít/vừa/nhiều, từng vật thể và cổng 0–3 mỗi bên (`crates/core/src/amounts.rs`, `app/src/renderer/src/mapAmounts.ts`); dùng được khi đấu bot, nhiều người một máy, phòng online; có trong file lưu và PGN.
  - Ván cũ không đổi: 14 490 tổ hợp chế độ, bàn, seed cũ ra giống hệt bản trước.
  - Lỗi cũ tìm ra khi chạy test, đã sửa: một test của phòng online nạp lại dữ liệu 40 lần, làm bộ test host mất nhiều phút.
  - → `docs/roadmap/36-so-hang-quan-moi-ban-va-luong-dia-hinh.md`
- **Ô màu của người chơi thành hình tròn** (23/12/2026, user yêu cầu): sửa một chỗ, `.color-chip` trong `styles.css`, nên phòng online, cấm quân, danh sách nước, chỗ chọn màu, xếp thế cờ và màn che chuyển lượt cùng đổi; thêm `flex: none` để tên dài không ép nó thành bầu dục. Chỉ CSS. `npm run check` qua 7 bước (484 giây: 993 test Rust, 266 test vitest), `npm run e2e` qua cả ba file; đã xem `28c-setup-players.png`, `34-cross-four.png`, `62-curtain.png`, `online-11-room-ban.png`. Chưa đóng gói lại.
- **Roadmap 49 — việc để lại của roadmap 47, và những gì app Kỳ Viện thật có** (26/12/2026, user yêu cầu "sao lại ko có quân cờ custom nào, tôi thấy có quân cờ tên là "vệ" là quân cờ custom mà ? đừng chỉ đọc guide/docs/quảng cáo, nếu bạn ko chắc bạn có thể tải trực tiếp game về để đọc. làm nốt các việc để lại của roadmap 47 đi", không cần chốt), giao thức v42, file lưu và PGN không đổi:
  - Quân "Vệ": đã đọc app Android 1.53 và bản web, không có quân nào tên đó, cũng không có quân nào ngoài bảy loại của cờ tướng. Đang hỏi user thấy nó ở đâu.
  - Bốn việc để lại: phòng học cho cờ vua (121 khai cuộc), video có tiếng, 5 bài học cờ tướng nữa, bên đi trước của cờ tướng gọi là "Đỏ" ở mọi màn.
  - Học: ôn sách theo lịch, "Vì sao sai", đọc file XQF, CBR, CBL, lọc và thống kê kỳ phổ, câu đố theo tên thế chiếu hết, sách từ một thế cờ, "Đường dài" ở tàn cuộc, danh hiệu theo điểm.
  - Chơi: chấp 1 tới 3 nước đi trước, máy gợi ý mọi nước hay đi thay, cờ mù ba mức, cỡ quân, độ đậm chữ, màu mũi tên, nhạc nền.
  - → `docs/roadmap/49-viec-de-lai-cua-47.md`, luật ở `docs/rules/study.md`, `docs/rules/club.md`, `docs/rules/prepare.md`
- **Roadmap 48 — các việc để lại của roadmap 46** (26/12/2026, user yêu cầu "làm nốt các việc để lại của roadmap 46 đi", không cần chốt), giao thức v41, file lưu và PGN không đổi:
  - Ở `bughouse`, đồng đội nhờ nhau được: cần quân nào, đừng để mất quân nào. Đối thủ không thấy. Bot nghe theo và tự nói nó cần gì.
  - Bot `alphabeta` tìm được đòn thắng cần nước của cả hai đồng đội: 59,2% ± 4,8 trước bản cũ (400 ván).
  - Câu đố cho `bughouse` (38, người chơi đi cho cả hai đồng đội) và `banqi` (36). Trang Câu đố lọc theo chủ đề ở mọi trò có chủ đề.
  - Bot `fsf` chơi `bughouse`, thắng `alphabeta` 198–2. Nó không chơi được `banqi`: không có quân úp và luật ăn theo bậc.
  - FEN cho hai bàn, nên chép và nhập được thế cờ của `bughouse`.
  - → `docs/roadmap/48-viec-de-lai-cua-46.md`
- **Roadmap 47 — những gì Kỳ Viện có mà game chưa có, và bot Pikafish** (25–26/12/2026, user yêu cầu "thêm toàn bộ các quân cờ custom và tính năng/cơ chế mà game mình chưa có từ game này… (kyvien.net) (thêm bot pikafish là 1 option riêng, đừng bỏ bot stockfish cũ)", không cần chốt), giao thức v40, file lưu và PGN không đổi:
  - Kỳ Viện là app học cờ tướng, **không có quân cờ custom** (chỉ đổi hình quân), nên roadmap này không thêm quân. Roadmap 49 đã đọc chính app và xác nhận.
  - Bot thứ năm `pikafish`, chỉ cờ tướng, 5 mức; `fsf` giữ nguyên. Lúc đó không nằm trong bản đóng gói: người chơi tự bấm tải (54 MB) sau khi đọc giấy phép (từ 27/12/2026 có sẵn trong gói). Có nó thì nó chấm cờ tướng.
  - Trang "Phòng học": 25 khai cuộc có tên, sách khai cuộc của tôi, luyện khai cuộc, thẻ "Tinh luyện", kho kỳ phổ (PGN, JSON, chữ Hán), đoán nước.
  - 108 thế tàn cuộc theo 12 chủ đề có hạng; 118 câu đố "giành ưu thế" ở cờ tướng.
  - Nước cờ tướng ghi kiểu `P2-5` (tắt được), đảo bàn trái phải, xuất video MP4 của mọi ván.
  - → `docs/roadmap/47-ky-vien-va-pikafish.md`, luật ở `docs/rules/study.md`, `docs/rules/pikafish.md`
- **Roadmap 46 — các việc để lại của roadmap 45** (26/12/2026, user yêu cầu "làm nốt các việc để lại của roadmap 45 đi", không cần chốt), giao thức v39, file lưu `version` 14, PGN `Edition` 43:
  - Hai trò mới: cờ úp nửa bàn (`banqi`) và cờ bốn người hai bàn (`bughouse`), chơi được với bot, một máy và trong phòng.
  - Phòng online có chấp quân, chấp giờ, đi theo người khi đổi màu. Danh sách bạn trên máy mình, mời bạn vào phòng một lần bấm, không cần server.
  - Câu đố cho `racing-kings`, `horde`, `duck` (câu cờ vịt đòi cả ô đặt vịt). Bot đo ở ba biến thể đó: không kém cờ vua.
  - → `docs/roadmap/46-viec-de-lai-cua-45.md`
- **Roadmap 45 — những gì một game cờ cần mà game chưa có** (25/12/2026, user yêu cầu "xem 1 game cờ cần thêm các cơ chế/tính năng j mà game chưa có thì bổ sung", không cần chốt), giao thức v38, file lưu `version` 13, PGN `Edition` 43:
  - Ba biến thể: Đua Vua (`racing-kings`), Bầy Tốt (`horde`), Cờ vịt (`duck`, cũng là cách chơi ghép được).
  - Ván dở tự lưu và mở lại từ menu; byoyomi, trễ, chấp giờ, tạm dừng; chấp quân; xem hai bot đấu nhau.
  - Gõ nước đi, đọc nước đi, xác nhận trước khi đi; ván tự chạy khi xem lại; học từ nước sai; 20 bài học; năm kiểu quân; chép ảnh bàn cờ.
  - → `docs/roadmap/45-nhung-gi-con-thieu.md`
- **Roadmap 44 — cờ úp cho mọi loại cờ** (25/12/2026, user yêu cầu "game hiện tại chưa có luật cờ úp (cho tất cả các loại cờ…), làm luôn cho tôi", không cần chốt), giao thức v37, file lưu `version` 12, PGN `Edition` 43:
  - Quân của mỗi bên (trừ Vua, Tướng) xáo rồi đặt úp, đi như quân vốn đứng ở ô đó, đi xong nước đầu thì lật. Cách chơi `facedown` ghép với mọi loại cờ, mọi bàn, mọi cách chơi khác; hai biến thể `xiangqi-facedown`, `standard-facedown`; thẻ "Cờ úp" ở màn hình chọn ván.
  - Không ai biết quân úp là gì, kể cả chủ của nó; chỉ người ăn biết mình đã ăn gì. Phòng online xáo lại mỗi ván và không gửi số xáo.
  - Bot `alphabeta` chia những quân còn lại xuống dưới các quân úp nhiều lần rồi lấy trung bình (`docs/rules/bots.md`, mục "Cờ úp").
  - → `docs/roadmap/44-co-up.md`, luật ở `docs/rules/facedown.md`
- **Roadmap 43 — các việc còn lại, đợt 6** (24–25/12/2026, user yêu cầu "làm nốt các việc để lại của roadmap 41, 42 đi", không cần chốt), giao thức v36, file lưu `version` 12, PGN `Edition` 43:
  - Cờ Byzantine đủ luật: chỉ còn Vua là thua; hai Tốt của đối thủ chặn đầu nhau thì nhấc được cả hai mà không mất lượt.
  - Bàn tròn nhận mọi kiểu nước và mọi kỹ năng, nên quân nào cũng ghép được vào đó.
  - Đã thử cho Fairy-Stockfish chấm bàn đoán ở biến thể có sương kèm bản đồ hay mai phục: đo lại bằng ván mới thì không hơn `alphabeta` (`river-10` 51,7%, `rocks-fog` 48,9%, 180 ván mỗi cái), nên không dùng. Bot `fsf` vẫn chơi 6 biến thể trong sương.
  - Thách đấu một người trên bảng xếp hạng; mùa giải theo quý (điểm không đặt lại).
  - Lỗi cũ tìm ra: test sao lưu tài khoản có lúc quá hạn khi máy bận; đã tách làm hai, hạn giờ giữ nguyên.
  - → `docs/roadmap/43-viec-con-lai-6.md`
- **Roadmap 42 — tài khoản, xếp hạng, tự ghép trận online** (24/12/2026, user yêu cầu "làm luôn Tài khoản, xếp hạng và tự ghép trận online", không cần chốt), giao thức vẫn v35, file lưu và PGN không đổi, không sửa `crates/`, `data/`:
  - Tài khoản là một cặp khóa trên máy người chơi, có sao lưu bằng mật khẩu và danh sách chặn. Không có server, email hay mật khẩu đăng nhập.
  - Trang "Xếp hạng": chọn nhiều loại cờ (8 loại) và mức thời gian, app tự tìm người lạ đang tìm cùng lúc, mở ván và tính điểm Glicko. Bảng xếp hạng theo loại cờ.
  - Hai app cùng ký thỏa thuận trước ván và kết quả sau ván, nên không tự sửa điểm được. Rời ván hay đóng app là thua; đối thủ một phút không đi nước đầu thì hủy ván được.
  - Ván đi qua relay để hai người lạ không thấy địa chỉ IP của nhau, trừ khi cả hai cho nối thẳng.
  - Giao diện gặp lỗi khi vẽ thì hiện trang báo lỗi có nút mở lại, thay vì cửa sổ trống.
  - → `docs/roadmap/42-tai-khoan-xep-hang.md`, đặc tả `docs/rules/ladder.md`
- **Roadmap 41 — các việc còn lại, đợt 5** (24/12/2026, user yêu cầu "làm nốt các việc để lại của roadmap 40 đi", không cần chốt), giao thức v35, file lưu `version` 11, PGN `Edition` 40:
  - Bàn tròn thật: hình học `Geometry::Round`, bốn bàn `round-18`, `round-22`, `round-18-3`, `round-20-4` cho 2, 3, 4 người, ghép được với các cách chơi. Biến thể mới `circular`, `byzantine` (cờ tròn thời xưa) với hai quân Tốt vòng.
  - Trang Thống kê đo được Elo của từng mức bot theo thang FIDE, chess.com hay lichess, khi người chơi ghi điểm của mình.
  - Bot `fsf` chơi được 6 biến thể trong sương (`fog`, `fantasy-fog`, `xiangqi-fog`, `crazyhouse-fog`, `hill-fog`, `race-fog`): `alphabeta` đoán bàn, engine chấm thêm từng bàn đoán. Cùng thời gian nghĩ, thắng `alphabeta` 58,0% (`fog`, 500 ván), 58,5% (`fantasy-fog`), 57,0% (`xiangqi-fog`), 73,3% (`hill-fog`), 81,7% (`race-fog`); `crazyhouse-fog` 55,0% ± 6,9, chưa kết luận được.
  - Hướng Obscuro đã làm thử: yếu hơn (43,0% trên `fog`, 200 ván), không dùng.
  - Trang Hướng dẫn vẽ bàn lục giác, Tam Quốc, bàn tròn đúng hình (trước đây thành lưới chữ nhật); danh sách bản đồ cuộn riêng.
  - → `docs/roadmap/41-viec-con-lai-5.md`
- **Roadmap 40 — các việc còn lại, đợt 4** (24/12/2026, user yêu cầu "làm nốt các việc còn thiếu/còn lại/chưa làm đi", không cần chốt), giao thức v34, file lưu `version` 11, PGN `Edition` 40:
  - Cách chơi "Cổng dời chỗ" chỉnh được số chỗ và nhịp dời. `[scatter]` rải cả cổng, chỗ cổng dời tới và ô sẽ biến đổi; biến thể mới `scattered-gates`, `scattered-gates-hex`. Bàn shogi có Sông.
  - 6 bàn mới: `octagon-10`, `octagon-14`, `diamond-12`, `diamond-16`, `ring-12`, `ring-14`.
  - Bàn Cờ Tư Lệnh nhận quân có cách riêng của cờ khác (Pháo, Mã cờ tướng, Tốt phong cấp, quân có kỹ năng) và loại cờ `legion`; bot nhớ được chúng trong sương.
  - Fairy-Stockfish chấm ván sau trận ở biến thể nó chơi được; giao diện nói máy nào chấm.
  - Ván cũ không đổi: 24 336 tổ hợp chế độ, bàn cũ, biến thể, seed ra giống hệt bản trước; khác duy nhất là Sông trên bàn shogi, trước đây bị từ chối.
  - Lỗi cũ tìm ra, đã sửa: danh sách nước viết quân ăn mà đứng yên như chưa ăn gì (`Nd3` thay vì `Nxe5`); tọa độ quanh bàn bị cắt góc thiếu tên hàng, cột, và sai với người ngồi hai bên của bàn bốn người.
  - → `docs/roadmap/40-viec-con-lai-4.md`
- **Roadmap 39 — các việc còn lại, đợt 3** (24/12/2026, user yêu cầu "làm nốt các việc còn thiếu/còn lại/chưa làm đi", không cần chốt), giao thức v33, file lưu `version` 10, PGN `Edition` 39:
  - Thế cờ xếp tay trên mọi bàn và mọi số người; bộ quân riêng và cấm quân trên bàn lục giác.
  - Người xem phòng online (tối đa 8), không thấy gì hơn người chơi khi ván còn che, trừ khi một người chơi cho xem.
  - Bàn Tam Quốc: cách chơi Sông, dòng chảy, sự kiện địa hình; biến thể mới `red-cliffs` (Trận Xích Bích).
  - Gợi ý nêu tới ba nước kèm khả năng thắng. Bot `alphabeta` nhớ quân biến mất trước mắt nó: thắng bản cũ 65% khi hai bên hay giấu quân (không sương), 59% trong sương, thời gian như cũ.
  - Đo Elo `alphabeta` mức 2 và 4 ở bốn loại cờ khác: cờ tướng 886 và 1700 (ngang cờ vua), shogi 792 và 1507, crazyhouse 814 và 1494; số của makruk (1295 và 2645) không so được, xem `docs/rules/bots.md`.
  - Lỗi cũ sửa luôn: bộ quân bốc theo seed có lúc ăn được Vua ngay nước đầu; ô địa hình trên bàn Tam Quốc không có màu.
  - → `docs/roadmap/39-viec-con-lai-3.md`
- **Roadmap 38 — biển của Cờ Tư Lệnh ở bên phải** (23/12/2026, user yêu cầu "chuyển biển sang phải cho tôi", không cần chốt), giao thức vẫn v32, file lưu `version` 9, PGN `Edition` 38:
  - Bốn biến thể `commander-*` và bàn `commander` lật trái–phải cả bàn lẫn quân: biển ở cột j, k (bên phải Trắng), ngầm ở cột d, f. Cách chơi không đổi.
  - Ván lưu và PGN cũ mở với biển bên trái như lúc chơi (`Choices.legacy_sea`, `chess_core::flipped`, `Catalog::for_choices`).
  - Lỗi cũ tìm ra khi chạy test, đã sửa: máy bay chở quân ném bom từ ô đá rồi bị bắn rơi thì quân nó chở mất mà sự kiện không ghi.
  - → `docs/roadmap/38-bien-co-tu-lenh-ben-phai.md`

- **Soát bản đóng gói, build cả hai bản từ Windows** (26/12/2026, user yêu cầu "xem game hiện tại còn vấn đề j có thể xảy ra khi build thành bản chạy exe thì sửa luôn, sau đó build cho tôi, tôi cần 2 bản… window… linux ubuntu"). Không đổi giao thức, luật, file lưu:
  - **Lỗi thật của bản Windows, đã sửa**: `chess-host.exe` cần `VCRUNTIME140.dll`, máy chưa cài Visual C++ Redistributable thì app mở ra mà không có host. Nay C runtime nằm trong file (`.cargo/config.toml`, `+crt-static`); file chỉ còn gọi DLL có sẵn của Windows.
  - **Bản đóng gói nay được mở thử**: `npm run dist` chạy `app/e2e/packaged.mjs` trên thư mục `win-unpacked` (trước đây mọi lần đóng gói đều ghi "chưa mở thử").
  - **Bản Linux làm được trên Windows**: `npm run dist -- --linux` (hay `--win --linux`). Máy này không bật được WSL và Docker (thiếu tính năng máy ảo của Windows, cần quyền admin), nên host được biên dịch chéo bằng cargo-zigbuild (glibc 2.17) và file AppImage do `scripts/lib/appimage.mjs` ghép.
  - **Hai chỗ bản AppImage sẽ vấp trên Ubuntu, đã sửa**: runtime mặc định cần `libfuse2` (Ubuntu 22.04 trở lên không cài sẵn), nay dùng runtime tĩnh; `engines/fairy-stockfish/SOURCE.txt` chỉ nêu bản của máy build, nay nêu cả hai.
  - **Lỗi nhỏ của CLI trên Linux, đã sửa**: `--fsf ./fairy-stockfish` (đường dẫn tương đối) bị tìm trong thư mục làm việc của engine vì engine được mở sau khi đổi thư mục; `Engine::start_as` nay đổi sang đường dẫn tuyệt đối trước. App luôn truyền đường dẫn tuyệt đối nên không bị.
  - **Đã tải và cài gì** (tất cả nằm trong project hoặc cache của công cụ, không cần admin): Zig 0.17.1 (file zip từ `ziglang.org`, giải nén vào `target/tools/`), cargo-zigbuild 0.25.1 (`cargo install cargo-zigbuild --locked --version 0.25.1 --root target/tools/cargo-zigbuild-0.25.1`), squashfs-tools-ng 1.3.2 (file zip từ `infraroot.at`, vào `target/tools/`), `rustup target add x86_64-unknown-linux-gnu`, bản Linux của Fairy-Stockfish 14 (vào `engines/fairy-stockfish/`), Electron 45.7.0 cho Linux và bộ `appimage@1.0.3` (cache của electron-builder). `winget install zig.zig` đã thử trước, treo hơn 10 phút rồi bị dừng, không cài gì.
  - **Cách thử bản AppImage** (không nằm trong repo): QEMU 11.2 chạy giả lập phần mềm (không cần admin) với ảnh Ubuntu 24.04.5 cloud, cloud-init qua HTTP trong máy, SSH qua cổng chuyển tiếp; app chạy dưới `xvfb-run` với `--remote-debugging-port`, Playwright nối qua đường hầm SSH và hỏi đúng những câu của `packaged.mjs`. File tạm nằm ngoài project, trong thư mục tạm của phiên.
  - → `docs/dev/environment.md`, mục "Đóng gói"
- **Engine bản mới nhất, `alphabeta` mạnh hơn** (27/12/2026, user yêu cầu "bot của game (stockfish và pikafish) đã là bản thông minh/tốt/mới nhất chưa ? nếu chưa thì lấy bản thông minh/tốt/mới nhất cho tôi, ngoài ra tôi muốn bot alphabeta của game cx tốt/thông minh nhất có thể"). Không đổi giao thức, luật, file lưu:
  - **Pikafish**: bản đang ghim (`Pikafish-2026-09-06`) đã là bản phát hành mới nhất; không đổi gì.
  - **Fairy-Stockfish 14 → 14.0.1 XQ**, bản phát hành mới nhất của nó (`scripts/lib/fsf.mjs`: tag và SHA-256 mới cho Windows và Linux; đã tải lại vào `engines/fairy-stockfish/`). Bản này có sẵn mạng NNUE cho cờ tướng và janggi, nên mỗi file chạy nặng 24 MB thay vì 2 MB. Để mạng đó được dùng, `xiangqi` nay chạy bằng biến thể có sẵn của engine khi luật trùng hẳn (`chess_fsf::is_xiangqi`; Pikafish cũng hỏi hàm này), như `janggi` trước đây. Bản mới bỏ khóa `kingType`: Vua đi khác thường viết `king = k:W`. Trên cờ tướng `fsf` mức 3 nay thắng `pikafish` mức 3 (+8 −3 =1; trước đây thua 25–75); ở sức mạnh tối đa Pikafish vẫn hơn hẳn (+5 −0 =1).
  - **`alphabeta`**: ở ván thường (hai người, mỗi lượt một nước, không che gì, thắng bằng chiếu hết hay bắt Vua, bản đồ không đổi) tìm kiếm bớt xét nhánh khó có ích: bỏ lượt thử, tìm nông nước muộn, cắt theo lượng giá, tìm thêm khi bị chiếu, bỏ nước ăn lỗ. Core có `GameState::moves_to_try` (nước chưa lọc chiếu, cho tìm kiếm) và `has_legal_move` dừng ở nước đầu tiên. Bản mới thắng bản cũ 62,5% (100 ms mỗi nước) và 68,8% (500 ms) ở cờ vua, 61% ở cờ tướng, 85% ở capablanca, 87,5% ở shogi, 97,5% ở crazyhouse; ngang ở makruk và `chaos-10`. Elo đo trong cùng điều kiện: mức 3 từ 1295 lên 1478, mức 4 từ 1671 lên 1804. Thẻ mức nay ghi ≈ 800, 950, 1500, 1800, 1900.
  - **Đã thử và bỏ** vì không thắng thêm: history, LMP, IIR, futility, luôn mở vòng tìm mới, tìm kiếm bốn luồng. Sương, mai phục, cờ úp, nhiều người, Cờ Tư Lệnh, cờ vịt, nguyên tử, bắt buộc ăn: tìm như cũ.
  - Công tắc thử nghiệm, công cụ đo tốc độ và mã nhiều luồng đã gỡ khỏi repo.
  - → `docs/rules/bots.md` (mục "Tìm kiếm", "Tìm kiếm chọn lọc", "Elo của các mức"), `docs/rules/fsf.md` (mục "Cờ tướng (bản 14.0.1 XQ)"), `docs/dev/environment.md`
- **Stockfish 19 chính thức** (27/12/2026, user yêu cầu "Thêm Stockfish 19 chính thức mới"). Không đổi type nào của giao thức (vẫn v42), luật, file lưu:
  - **Bot `stockfish`** (crate mới `crates/stockfish`, `chess-stockfish`): chạy Stockfish 19 (tag `sf_19`, bản mới nhất, 05/09/2026) như chương trình riêng qua UCI, dùng lại lớp `Engine` của `chess-fsf`. Chỉ chơi **cờ vua không sương**: `standard`, cờ vua ghép từ menu, **Chess960**, ván chấp quân, ván mở từ thế cờ. `chess_fsf::is_chess` nhận ra cờ vua bằng cách so bản dịch FSF của biến thể với hằng `CHESS_RULES` (cùng cách với `is_xiangqi`); quyền nhập thành và Tốt đi hai ô xét theo từng thế khi viết FEN. Engine chết thì mở lại một lần, hỏng nữa thì `alphabeta` chơi nốt.
  - **Năm mức**: `UCI_Elo` 1320, 1700, 2200 (100, 200, 300 ms) rồi hết sức 0,5 giây và 1,5 giây. Elo đo bằng thước của game: 1475 ± 89, 1960 ± 86, 2290 ± 89 (thẻ ghi ≈ 1500, 1950, 2300, rồi > 2850). Mức 4 thắng `fsf` mức 4 **95,8%** (+11 −0 =1). Mức 6 "Bất công" ở cờ vua không sương dùng nó khi đã cài.
  - **Máy chấm**: phân tích ván và phòng học của cờ vua do Stockfish chấm khi đã cài (`by = "stockfish"`), trước Fairy-Stockfish.
  - **Người chơi tự tải** (xem "Quyết định"; cùng ngày user yêu cầu kèm trong gói, xem mục dưới): thẻ Stockfish ở Cài đặt và ở bước Đối thủ khi chơi cờ vua; app tải gói `x86-64-universal` của hệ điều hành đang chạy từ GitHub của tác giả (81 MB), kiểm SHA-256, rồi `chess-host --install-stockfish` giải nén (bộ đọc zip và tar viết tay, nén bằng crate `flate2`). Bộ cài của Pikafish (`EngineInstaller`) nay dùng chung cho hai engine; lệnh và sự kiện `engine` có thêm `engine: 'pikafish' | 'stockfish'`. Máy không có gói chính thức (ARM) thì thẻ không hiện.
  - **Host, CLI, script**: `chess-host --stockfish <file>` (nhiều lần), `--install-stockfish`; `engines.rs` có `Installed` dùng chung cho Pikafish và Stockfish; CLI nhận `stockfish` ở `list`, `play`, `selfplay`, `elo`; `npm run setup:stockfish` cài cho repo (đã cài vào `engines/stockfish/`, gitignore); `check` bắt buộc chạy test của nó khi đã cài; `doctor`, `host:smoke`, e2e `study.mjs` và `packaged.mjs` biết nó.
  - **Đã tải gì** (trong project và thư mục tạm của phiên, không cần admin): hai gói `stockfish-windows-x86-64-universal.zip` và `stockfish-linux-x86-64-universal.tar.gz` từ trang phát hành `sf_19`, SHA-256 khớp với số GitHub công bố. Crate mới qua cargo: `flate2` 1.1.11 (kèm `miniz_oxide`, `adler2`, `crc32fast`).
  - → `docs/rules/stockfish.md`, `docs/rules/bots.md` (bảng Elo, mục "`stockfish` đấu các bot khác"), `docs/dev/environment.md` (mục "Stockfish"), `docs/dev/testing.md`

- **Stockfish và Pikafish kèm sẵn trong bản đóng gói** (27/12/2026, user yêu cầu "kèm sẵn Stockfish và Pikafish trong gói cho tôi"). Không đổi giao thức (vẫn v42), luật, file lưu:
  - **Trong gói**: `resources/engines/stockfish/` (chương trình 103 MB, `Copying.txt`, `AUTHORS`, `SOURCE.txt`) và `resources/engines/pikafish/` (chương trình, `pikafish.nnue` 51 MB, `Copying.txt`, `NNUE-License.md`, `AUTHORS`, `SOURCE.txt`), ở cả bản Windows và bản Linux. Mở app là có bot `stockfish` và `pikafish`, không cần mạng.
  - **Đóng gói**: `scripts/dist.mjs` gọi `stageStockfish`, `stagePikafish` (`scripts/lib/*.mjs`): gói phát hành tải một lần vào `target/downloads/` (kiểm SHA-256 mỗi lần), `chess-host --install-… --for <win32|linux>` lấy chương trình **của hệ điều hành đích** (mới: `chess_fsf::System`, `install_for` ở hai crate engine; chương trình của hệ điều hành khác không được chạy thử), electron-builder chép vào gói; `lib/appimage.mjs` kiểm file và quyền trong bản AppImage. Không tải được thì `dist` dừng.
  - **App**: `paths.ts` tìm bản kèm trong gói trước bản người chơi tự tải; `EngineStatus.bundled`; thẻ engine ghi "Có sẵn trong app" và không có nút tải hay gỡ. Đường tự tải giữ nguyên cho bản app không có sẵn engine (chạy từ repo, hay gói đã bỏ engine ra).
  - **`packaged.mjs`** nay kiểm: đủ file của hai engine, hai bot có trong danh sách, Stockfish trả lời 1. e4, Pikafish trả lời pháo đầu, hai thẻ ở Cài đặt ghi có sẵn.
  - → `docs/rules/pikafish.md`, `docs/rules/stockfish.md` (mục "Giấy phép, và việc kèm theo app"), `docs/dev/environment.md`, `README.md`

- **Bản Windows thành bản cài đặt, chọn được thư mục cài** (27/12/2026, user yêu cầu "đổi bản portable sang bản cài đặt cho mở nhanh hơn", rồi "cho chọn được thư mục cài"): `app/electron-builder.yml` đổi target `portable` thành `nsis` với `oneClick: false`, `allowToChangeInstallationDirectory: true`. File `FogChess-0.1.0-setup.exe` hỏi cài cho ai ("chỉ mình tôi" là mặc định, không cần admin), hỏi thư mục cài (mặc định `%LOCALAPPDATA%\Programs\Fog Chess`), tạo lối tắt trên màn hình và trong Start, trang cuối có ô mở game; gỡ ở Settings → Apps, ván đã lưu và cài đặt được giữ. Bản portable giải nén khoảng 570 MB vào `%TEMP%` mỗi lần mở; bản cài đặt chỉ giải nén một lần. Không đổi code của app, host hay giao thức. → `docs/dev/environment.md`, `README.md`

Kiểm tra sau khi đổi sang bản cài đặt (27/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run dist -- --win --linux` | qua, hai lần (bản một lần bấm, rồi bản có chọn thư mục; mỗi lần khoảng 6 phút): `app/dist/FogChess-0.1.0-setup.exe` **235,2 MB** và `app/dist/FogChess-0.1.0.AppImage` 248,0 MB. `packaged.mjs` trên `win-unpacked`: qua như trước (bốn bot đi được, hai thẻ engine ghi có sẵn) |
| Nội dung file cài đặt | lấy gói 7z nằm trong `-setup.exe` ra, giải nén vào `target/` rồi so SHA-256 từng file với `win-unpacked` (thư mục đã mở thử), ở cả hai lần build: 730 file, trùng hết, 570 MB sau khi giải nén. Thư mục giải nén đã xóa |
| Chạy file cài đặt | **chưa chạy**: nó ghi ra ngoài thư mục project (thư mục cài, registry của người dùng, lối tắt) và mở game khi xong. Các trang hỏi (cài cho ai, thư mục cài), lối tắt và gỡ cài đặt do electron-builder làm theo mẫu NSIS chuẩn của nó, chưa được thử trên máy này |
| `npm run check` | qua cả 7 bước hai lần, lần cuối trên cây mã cuối cùng (bản có chọn thư mục) trong 997 giây, lần trước (bản một lần bấm) trong 1 040 giây: 1 352 test Rust gồm test sinh type, không test nào bị bỏ qua, 517 test vitest |

Kiểm tra sau khi kèm Stockfish và Pikafish vào gói (27/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước, hai lần; lần cuối trên cây mã cuối cùng trong 895 giây: 1 352 test Rust gồm test sinh type (thêm 1: gói của hệ điều hành khác giải nén được mà không chạy thử; ba engine đều bắt buộc chạy), không test nào bị bỏ qua, type đồng bộ (115 file), 517 test vitest (thêm 1: bản kèm trong gói) |
| `npm run host:smoke` | qua (giao thức 42; `stockfish` chỉ cờ vua, `pikafish` chỉ cờ tướng) |
| `npm run e2e` | qua cả tám file trong một lần chạy; sau lần sửa cuối (thẻ báo engine trong gói không chạy được) chạy lại `study`: qua |
| `npm run dist -- --win --linux` | qua, hai lần (lần cuối trên cây mã cuối cùng, khoảng 6 phút, không tải gì thêm vì ba gói phát hành đã nằm ở `target/downloads/`): `app/dist/FogChess-0.1.0-portable.exe` **234,9 MB** (trước 114,0) và `app/dist/FogChess-0.1.0.AppImage` **248,0 MB** (trước 121,6; 784 mục) |
| Bản Windows | `packaged.mjs` trên `win-unpacked`: đủ file của hai engine (`stockfish.exe` 103 046 300 byte; `pikafish.exe`, `pikafish.nnue` 50 706 378 byte; `Copying.txt`, `AUTHORS`, `NNUE-License.md`, `SOURCE.txt`), menu hiện, host trả lời, `alphabeta` đi một nước trong sương, Fairy-Stockfish và Stockfish trả lời 1. e4 bằng e5, Pikafish trả lời pháo đầu bằng Mã (Hg8), hai thẻ ở Cài đặt ghi "Có sẵn trong app" và không có nút tải hay gỡ (đã xem ảnh `app/e2e/out/packaged/engines.png`). File `.exe` portable tự nó **chưa mở** |
| Bản Linux | không mở được trên Windows. `lib/appimage.mjs` kiểm trong ảnh squashfs: `engines/stockfish/stockfish` và `engines/pikafish/pikafish` có quyền 0755, mạng và giấy phép có mặt. Ba file engine Linux là ELF x86-64, liên kết động với glibc (đọc từ file): Fairy-Stockfish cần 2.29, Stockfish 2.35, Pikafish 2.38. **Chưa chạy trên Linux thật** |

Kiểm tra sau khi thêm Stockfish 19 (27/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 280 giây: 1 237 test Rust (thêm 25: 18 của `chess-stockfish`, 6 của host, 1 của `chess-fsf`; Stockfish, Pikafish và Fairy-Stockfish đều bắt buộc chạy), 114 test sinh type, không test nào bị bỏ qua, type đồng bộ (115 file), 516 test vitest (thêm 2) |
| `npm run host:smoke` | qua (giao thức 42; sáu bot `alphabeta`, `greedy`, `random`, `fsf`, `stockfish`, `pikafish`; `stockfish` có đúng ba id cờ vua, mở ván `standard`, từ chối cờ tướng; ván `standard` do `stockfish` chấm) |
| `npm run e2e` | qua cả tám file (`smoke`, `club`, `boards`, `play`, `study`, `learn`, `online`, `ladder`) trong khoảng 9 phút, một lần chạy. `study` đấu một nước với bot `stockfish` ở cờ vua của menu, và mở app không có engine để xem thẻ mời tải; `club` cho Stockfish chấm lại một ván cờ vua. Đã xem hai ảnh mới (`app/e2e/out/study/11b-stockfish.png`, `13-offer-stockfish.png`) |
| `npm run dist -- --win --linux` | qua (khoảng 12 phút): `app/dist/FogChess-0.1.0-portable.exe` 114,0 MB và `app/dist/FogChess-0.1.0.AppImage` 121,6 MB (772 mục), cỡ như trước vì Stockfish **không nằm trong gói**. `packaged.mjs` trên `win-unpacked`: menu hiện, host trả lời (giao thức 42, 89 biến thể), `alphabeta` đi một nước trong sương, Fairy-Stockfish trả lời 1. e4 bằng e5, không có thư mục `engines/pikafish` hay `engines/stockfish`. Bản AppImage không mở được trên Windows: chưa chạy thử |
| Tải thật trong app (một lần, script ngoài repo) | mở app với thư mục cài trống, bấm "Đồng ý và tải về": 81,4 MB từ GitHub trong 5 giây, SHA-256 khớp, giải nén ra `stockfish.exe` (103 046 300 byte), `Copying.txt`, `AUTHORS`, `SOURCE.txt`; bot có ngay không cần mở lại app, đấu 1. e4 e5 ở mức 4; bấm "Gỡ Stockfish" thì thẻ về trạng thái chưa cài (file đang chạy được đổi tên `.old` và xóa ở lần mở app sau, như Pikafish) |
| Engine thật | `stockfish.exe` giải nén bằng code của mình trùng SHA-256 với bản giải nén bằng Python `zipfile`; file Linux trùng với bản giải nén bằng GNU tar. Tập nước của engine và core trùng nhau trên 1 200 thế (cờ vua và Chess960) |
| Đo sức bot | `docs/rules/bots.md`: Elo ba mức thấp (60 ván mỗi mức), mức 4 đấu `fsf` mức 4 (12 ván); máy đang bận |

Kiểm tra sau khi đổi engine và tìm kiếm (27/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước hai lần: 2 436 giây lúc máy bận vì phép đo Elo chạy cùng lúc, rồi 1 531 giây trên cây mã cuối cùng (sau khi đóng gói): 1 212 test Rust (thêm 2; FSF 14.0.1 XQ bắt buộc chạy), không test nào bị bỏ qua, type đồng bộ, 514 test vitest. Một lần `cargo test --workspace` trước đó, lúc CPU 100%, hỏng đúng một test (`fsf_judges_the_variants_it_plays`: engine không trả lời trong 10 giây); trong `check` nó qua, không đổi hạn nào |
| `npm run host:smoke` | qua (giao thức 42; `fsf` 26 biến thể, mở ván trong sương và ván `standard`; `pikafish` chỉ cờ tướng) |
| `npm run e2e` | qua cả tám file (`smoke`, `club`, `boards`, `play`, `study`, `learn`, `online`, `ladder`) trong khoảng 10 phút; `smoke` mở ván `standard` với `fsf` bản mới, `club` cho nó chấm lại một ván |
| `npm run dist -- --win --linux` | qua (khoảng 15 phút): `app/dist/FogChess-0.1.0-portable.exe` 114,0 MB (trước 108,2) và `app/dist/FogChess-0.1.0.AppImage` 121,5 MB (trước 114,7; 772 mục). `packaged.mjs` trên `win-unpacked`: menu hiện, host trả lời (giao thức 42, 89 biến thể), `alphabeta` đi một nước trong sương, Fairy-Stockfish 14.0.1 XQ trả lời 1. e4 bằng e5. Bản AppImage không mở được trên Windows: **chưa chạy thử với engine mới** |
| Đo sức bot | `docs/rules/bots.md`: trận bản mới đấu bản cũ trên 7 biến thể, từng phần của tìm kiếm, Elo năm mức của `alphabeta`, Pikafish đấu FSF mới |

Kiểm tra sau khi soát bản đóng gói (26/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 979 giây (máy rất bận vì phiên khác; cờ `crt-static` buộc build lại hết): 1 210 test Rust, 114 test sinh type, không test nào bị bỏ qua, 514 test vitest. Lần chạy trước đó hỏng ở vitest: 6 test đầu file quá hạn 5 giây khi CPU 100%; chạy lại với ưu tiên `AboveNormal` cho tiến trình của project thì qua, không đổi hạn nào |
| `npm run host:smoke` | qua trong 32 giây (giao thức 42) |
| `npm run dist -- --win --linux` | qua, chạy hai lần (lần cuối sau lần sửa cuối, khoảng 15 phút): `app/dist/FogChess-0.1.0-portable.exe` 108,2 MB và `app/dist/FogChess-0.1.0.AppImage` 114,7 MB (772 mục trong ảnh squashfs). Mỗi gói chỉ có engine của hệ điều hành nó, không gói nào có Pikafish |
| Bản Windows | `packaged.mjs` trên `win-unpacked`: menu hiện, host trả lời (giao thức 42, 89 biến thể), `alphabeta` đi một nước trong sương, Fairy-Stockfish trả lời 1. e4, không có Pikafish trong gói. `chess-host.exe` chỉ còn gọi `KERNEL32`, `ntdll`, `bcryptprimitives` và `api-ms-win-core-synch`. Chính file portable cũng đã mở một lần bằng tay qua CDP: tự giải nén, đủ năm bước trên, đóng lại thì tự dọn thư mục tạm |
| Bản Linux | máy ảo Ubuntu 24.04.5 (glibc 2.39, không có `libfuse2`, AppArmor chặn user namespace): `chmod +x` rồi mở dưới `xvfb-run` thì file tự mount, `AppRun` tự thêm `--no-sandbox`, menu hiện (đã xem ảnh), host trả lời (giao thức 42, 89 biến thể), `alphabeta` đi một nước trong sương; `--appimage-extract` ra đúng quyền file. Mở bằng `--appimage-extract-and-run` (không dùng FUSE) thì qua đủ năm bước như bản Windows, kể cả Fairy-Stockfish trả lời 1. e4. **Ở hai lần mở bằng FUSE, Fairy-Stockfish không lên**: CPU giả lập chậm khoảng 10 lần, engine cần 8–12 giây để khởi động đúng lúc app đang mở, trong khi host chờ 10 giây; gọi thẳng `chess-host` và engine lấy từ gói lúc máy ảo rảnh thì bot `fsf` trả lời cả 3 lần. Host cần glibc 2.17, engine 2.29 (Ubuntu 20.04 trở lên). **Chưa chạy trên máy Ubuntu thật, chưa thử Ubuntu 20.04, 22.04** |
| e2e | `npm run e2e -- smoke` qua (66 bước), vì `smoke.mjs` có sửa một dòng (thêm thư mục `packaged` vào danh sách không xóa; thư mục đó còn nguyên sau khi chạy). Bảy file còn lại không chạy lại: không file nào trong `app/src` đổi |

Kiểm tra khi xong roadmap 49 (26/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 867 giây: 1 210 test Rust, 114 test sinh type, không test nào bị bỏ qua, 514 test vitest |
| `npm run host:smoke` | qua (giao thức 42) |
| e2e | qua cả tám file (thêm `learn.mjs`), chạy hai file một lúc, sau lần sửa cuối. Đã xem các ảnh mới |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 108,2 MB, có dữ liệu khai cuộc và bài học mới, không có Pikafish (chưa mở thử bản đóng gói) |
| File XQF, CBR, CBL | 25 file mẫu của nhiều phần mềm (154 ván, không nằm trong repo): đọc được cả 25. App báo lý do ở năm chỗ do chính file: hai trang ghi chú có bàn trống, hai nước sai luật, một ván quá 20 000 nước |

Kiểm tra khi xong roadmap 48 (26/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 137 giây: 1 205 test Rust, 114 test sinh type, không test nào bị bỏ qua, 482 test vitest |
| `npm run host:smoke` | qua trong 12 giây (giao thức 41, `fsf` 26 biến thể) |
| e2e | qua cả bảy file trong 5 phút 16 giây, một lần chạy. Đã xem ba ảnh mới: bảng nhờ đồng đội, câu đố hai bàn, câu cờ nửa bàn |
| Bot ở `bughouse` | `alphabeta` mới thắng bản cũ 59,2% ± 4,8 (400 ván); `fsf` thắng `alphabeta` mới 198–2 (200 ván); 100 ms một nước |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 108,1 MB, có hai file câu đố mới (chưa mở thử bản đóng gói) |

Tìm ra trong lúc làm, đã sửa:

- Biến thể `bughouse` có sẵn của Fairy-Stockfish tính cả những quân không có trong tay, nên đánh giá sai. Nay dùng bản khai riêng.
- Bộ giải chiếu hết cho ván hai đội có một lỗi, tìm ra nhờ test so nó với cách thử hết mọi nước.

Kiểm tra khi xong roadmap 47 (26/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 032 giây: 1 300 test Rust gồm test sinh type (Pikafish và Fairy-Stockfish đều chạy thật), không test nào bị bỏ qua, 479 test vitest |
| `npm run host:smoke` | qua trong 10 giây (giao thức 40; thêm bước `pikafish`: chỉ nhận cờ tướng, từ chối `standard`) |
| e2e | qua cả bảy file: `smoke.mjs` (63 bước), `club.mjs`, `boards.mjs`, `play.mjs`, `study.mjs` (mới), `online.mjs`, `ladder.mjs`. Ảnh của `study.mjs` đã xem |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 108,1 MB, không có file nào của Pikafish (chưa mở thử bản đóng gói) |

Tìm ra trong lúc kiểm, đã sửa:

- Pikafish từ chối ván mở từ một thế cờ, nên tàn cuộc theo chủ đề không chơi được với nó.
- Cờ tướng úp: danh sách nước ghi `P2-5` thì mất chữ nói quân nào vừa lật. Nay cờ úp luôn dùng ký hiệu thường.
- Lớp CSS `mark` trùng tên làm một nút phủ cả cửa sổ; trang Câu đố tràn ngang sau khi thêm hai ô chọn.
- `shipped_puzzles_have_one_solution` tìm chiếu hết ở cả câu giành ưu thế. Nay nó chỉ xét câu chiếu hết; câu giành ưu thế có test riêng, chấm lại bằng Pikafish (`only_one_move_wins_what_a_puzzle_is_about`).
- `smoke.mjs` xóa ảnh và hồ sơ của `study.mjs` khi dọn thư mục; nay chừa lại, hai file chạy cạnh nhau được.

Kiểm tra khi xong roadmap 46 (26/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 2 129 giây (máy đang chạy việc khác): 1 150 test Rust, 101 test sinh type, không test nào bị bỏ qua, 438 test vitest |
| `npm run host:smoke` | qua (giao thức 39, 89 biến thể). Có lúc quá hạn 30 giây khi chạy cạnh test Rust; chạy lại thì qua |
| e2e | qua cả sáu file. `smoke.mjs` mất 238 giây, **sát hạn 240**: ba lần chạy, một lần quá hạn vì chương trình khác chiếm hết CPU, một lần chờ mãi lời giải thích của ô bom `i9` (chạy lại thì qua; dò riêng 45 lần rê chuột lúc máy bận, lần nào cũng hiện, nên nhiều khả năng do chuột thật của máy lướt qua cửa sổ). `club.mjs` quá hạn một lần khi chạy cạnh test Rust, chạy riêng mất 85 giây. Ảnh mới đã xem |
| Chấp trong phòng | hỏi host thật về 1 979 mức mà giao diện mời, ở 89 biến thể và các ván ghép: nhận hết |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,9 MB (chưa mở thử bản đóng gói) |

Tìm ra trong lúc kiểm, đã sửa:

- Quân cờ nửa bàn lật ra hiện hình trang trí chung với một chữ cái. Nay hiện chữ của bộ cờ tướng, hai bên viết khác nhau; quân úp để trơn.
- Bước giải câu đố trong `club.mjs` chờ bằng một chuỗi mã mà CSP của trang chặn, nên qua hay hỏng tùy máy nhanh chậm. Nay chờ bằng hàm.

Chạy lại cả sáu file e2e sau roadmap 46 (26/12/2026, user yêu cầu): qua hết, `smoke.mjs` 63 bước trong 174–181 giây khi tiến trình của bài test được tăng ưu tiên (hạn 240). Đã xem cả 232 ảnh. Tìm ra và đã sửa:

- Trang Xếp hạng, mục "Ván đã tính điểm": hàng có nút "Thách đấu" hay "Kết bạn" bị vỡ thành hai dòng, vì lưới chỉ có 3 cột. Nay các nút và điểm nằm chung một ô; `ladder.mjs` kiểm mỗi ván nằm trên một dòng (đã thử: bước này hỏng trên bản cũ).
- Ván từ ba người: tên bot dài bị cắt cụt, nay kết thúc bằng dấu "…".
- `smoke.mjs`, bước gỡ nước đi trước, hỏng một lần khi chạy cạnh bài khác: bot trả lời (sau 1,4–2 giây) trước khi bài test kịp bấm chuột phải. Nay bấm bằng tọa độ tính sẵn, từ 160–810 mili giây còn 84–210; điều kiện kiểm giữ nguyên, thêm một câu nói rõ khi bot nhanh hơn.

Sau khi sửa: `npm run check` qua cả 7 bước trong 1 343 giây (1 251 test Rust, gồm 101 test sinh type; 438 test vitest; không bỏ qua test nào), `npm run dist` qua (107,9 MB, chưa mở thử bản đóng gói).

Kiểm tra khi xong roadmap 45 (25/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 553 giây (máy đang chạy việc khác): 1 106 test Rust, 99 test sinh type, không test nào bị bỏ qua, 410 test vitest |
| `npm run host:smoke` | qua (giao thức 38, 87 biến thể, 20 bài học) |
| e2e | qua cả sáu file: `smoke.mjs`, `club.mjs`, `boards.mjs`, `play.mjs` (mới, 9 bước), `online.mjs`, `ladder.mjs`. Ảnh đã xem |
| Chấp quân | hỏi host thật về 3 977 mức mà giao diện mời ở 87 biến thể và các ván ghép: nhận hết |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,8 MB (chưa mở thử bản đóng gói) |

Lỗi tìm ra trong lúc kiểm, đã sửa:

- Minishogi mời chấp con Tốt duy nhất, nhưng khi đó Vua bị Xe ăn ngay: không mời Tốt nữa.
- Khách của ván xếp hạng chỉ so thời gian chính và giây cộng thêm, nên không thấy chủ phòng thêm trễ, byoyomi hay chấp giờ: nay đồng hồ phải đúng y như đã hẹn.
- Thẻ quân nói một quân "đang đứng trên" con vịt sau khi quân đó đã đi và vịt tới chỗ của nó.
- `ladder.mjs` đòi hộp thách đấu biến mất **cùng lúc** với bàn; app chỉ biết ván bắt đầu vài mili giây sau (lúc ký và ghi xong), nên bước này nay chờ tối đa 5 giây.

Kiểm tra khi xong roadmap 44 (25/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 662 giây (máy đang chạy việc khác): 1 070 test Rust, 95 test sinh type, không test nào bị bỏ qua, 383 test vitest |
| `npm run host:smoke` | qua (giao thức 37, 84 biến thể). Một lần quá hạn 30 giây khi chạy cạnh phép đo bot; chạy lại ba lần đều qua |
| e2e | qua `smoke.mjs` (70 bước, 238 giây, vẫn **sát hạn 240**), `club.mjs` (18), `boards.mjs`, `online.mjs` (28), `ladder.mjs` (19). Bước mới: ván úp ở cờ tướng, cờ vua và shogi trong sương. Ảnh đã xem: `boards/36` tới `42`, `28b`, `50` |
| Bot | `alphabeta` thắng `greedy` 40/40 ở cả cờ vua úp và cờ tướng úp, 36/40 ở cờ vua úp trong sương; số lần chia đổi từ 16 xuống 8 theo số đo (`docs/rules/bots.md`, mục "Cờ úp") |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,7 MB (chưa mở thử bản đóng gói) |

Lỗi cũ tìm ra khi xem ảnh, đã sửa: con số trên quân trong tay (`.hand-count`) nằm dưới hình quân, nên ở shogi bị che mất.

Kiểm tra khi xong roadmap 43 (25/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 2 131 giây (máy đang chạy nhiều việc khác): 1 040 test Rust, 93 test sinh type, không test nào bị bỏ qua, 377 test vitest |
| `npm run host:smoke` | qua (giao thức 36, 82 biến thể) |
| e2e | qua `smoke.mjs` (63 bước), `club.mjs` (11), `boards.mjs` (14), `online.mjs` (21), `ladder.mjs` (12). Ảnh đã xem: `ladder-04`, `07`, `08`, `09`, `10`, `boards/33`, `34`, `35`. Lần chạy đầu `smoke` quá hạn 240 giây khi chạy cạnh bài khác; chạy riêng thì qua nhưng cũng mất khoảng 240 giây, tức **sát hạn**. `ladder` hỏng một lần vì test đọc bảng xếp hạng trước khi thẻ mới tới; đã cho test chờ |
| Fairy-Stockfish trong sương có bản đồ hay mai phục | 840 ván vòng đầu, 360 ván đo lại: không hơn (`docs/rules/bots.md`) |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,7 MB (chưa mở thử bản đóng gói) |

Kiểm tra khi xong roadmap 42 (24/12/2026, sau khi gộp vào repo đã có roadmap 41):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 884 giây (máy đang chạy việc khác): 1 019 test Rust, 93 test sinh type, không test nào bị bỏ qua, 351 test vitest |
| `npm run host:smoke` | qua (giao thức 35) |
| e2e | qua `smoke.mjs` (63 bước), `club.mjs` (11), `boards.mjs` (13), `online.mjs` (21), `ladder.mjs` (9). Ảnh đã xem: `00-menu`, `ladder-03-won`, `ladder-04-page` |
| `node app/e2e/ladder.mjs --public` | qua 8 bước, ba app trên một máy qua broker công khai thật |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,7 MB (chưa mở thử bản đóng gói) |

Kiểm tra khi xong roadmap 41 (24/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 879 giây (máy đang chạy nhiều việc khác): 1 019 test Rust, 93 test sinh type, không test nào bị bỏ qua, 291 test vitest |
| `npm run host:smoke` | qua (giao thức 35, 82 biến thể, `fsf` chơi 23 biến thể và mở được ván `fog`) |
| e2e | qua `smoke.mjs`, `boards.mjs`, `club.mjs`, `online.mjs`: 108 bước. Ảnh đã xem: `20-fsf`, `boards/30`, `33`, `club/18a` |
| Bot mới đấu `alphabeta`, cùng 600 ms mỗi nước | `fog` 58,0% (500 ván), `fantasy-fog` 58,5% (200), `xiangqi-fog` 57,0% (200), `crazyhouse-fog` 55,0% (200, chưa kết luận được), `hill-fog` 73,3% (120), `race-fog` 81,7% (120) |
| Bot `fsf` trong game đấu `alphabeta` trên `fog` | mức 4: +95 −65 (59,4% ± 7,6); mức 1: +27 −33 (ngang nhau trong sai số); mức 2, 3, 5 chưa đo |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,6 MB (chưa mở thử bản đóng gói) |

Kiểm tra khi xong roadmap 40 (24/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 527 giây: 996 test Rust, 93 test sinh type, không test nào bị bỏ qua, 277 test vitest |
| `npm run host:smoke` | qua (giao thức 34, file lưu phiên bản 11) |
| e2e | qua `smoke.mjs`, `boards.mjs`, `club.mjs`, `online.mjs`: 104 bước. Ảnh đã xem: `boards/09`, `11`, `12`, `13`, `15`, `16`, `17`, `19`, `20`, `22`, `23`, `24`, `club/18`, `65-four-two-people`, `online-09` |
| So với bản trước | 24 336 tổ hợp chế độ, bàn cũ, biến thể, seed ra giống hệt; khác duy nhất là 24 tổ hợp có Sông trên bàn shogi, trước đây bị từ chối |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,6 MB (chưa mở thử bản đóng gói) |

Kiểm tra khi xong roadmap 39 (24/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1552 giây (máy đang bận, đo Elo chạy cạnh): 1057 test Rust, không test nào bị bỏ qua, 274 test vitest |
| `npm run host:smoke` | qua (giao thức 33, file lưu phiên bản 10) |
| e2e | qua `smoke.mjs`, `boards.mjs`, `club.mjs`, `online.mjs`: 100 bước. Ảnh đã xem: `boards/03`, `06`, `07`, `08`, `online-09a`, `online-09b` |
| So sức bot | `alphabeta` mới với bản cũ và Elo ở loại cờ khác: `docs/rules/bots.md` |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,6 MB (chưa mở thử bản đóng gói) |

Kiểm tra khi xong roadmap 38 (23/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 472 giây: 1027 test Rust, gồm các test sinh type (không test nào bị bỏ qua), 273 test vitest |
| `npm run host:smoke` | qua (giao thức 32) |
| `npm run e2e` | qua `smoke.mjs`, `club.mjs`, `online.mjs`: 96 bước. Ảnh đã xem: `55` (Trắng, biển bên phải), `65` (Đen, biển bên trái), `67b` (quân của cờ khác) |
| So với bàn cũ | bốn biến thể và 456 ván ghép với `legacy_sea` ra giống hệt dữ liệu trước khi lật |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,5 MB (chưa mở thử bản đóng gói) |

Kiểm tra khi xong roadmap 36 (23/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 706 giây (máy đang bận): 1019 test Rust, gồm các test sinh type (Fairy-Stockfish bắt buộc, không test nào bị bỏ qua), 273 test vitest, type giao thức đồng bộ |
| `npm run host:smoke` | qua (giao thức 32, 77 biến thể) |
| e2e | qua `smoke.mjs`, `club.mjs`, `online.mjs`, chạy song song sau một lần build: 93 bước, 148 ảnh. Ảnh mới đã xem: `71` (số hàng quân), `76`, `76b`, `77` (chỉnh lượng), `78`, `79`, `80` (đội quân dày trên `cross-16`, `hex-15`, bàn cờ tướng), `online-10a-room-map.png` |
| So với bản trước | 14 490 tổ hợp chế độ, bàn, seed: ván nào trước đây ghép được thì ra giống hệt |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,5 MB. Lần đầu bị dừng giữa chừng vì hết thời gian chờ của lệnh (máy đang bận), lần chạy lại xong |

Kiểm tra khi xong roadmap 37 (23/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 17 phút (máy đang bận): 905 test Rust (Fairy-Stockfish bắt buộc, không test nào bị bỏ qua) và 88 test sinh type (bảng của roadmap 35 cộng hai số này thành 983, nay là 993), 266 test vitest, type giao thức đồng bộ |
| `npm run host:smoke` | qua (giao thức 31, 77 biến thể) |
| `npm run e2e` | qua `smoke.mjs`, `club.mjs`, `online.mjs`: 91 bước, 141 ảnh. Ảnh mới đã xem: `67b-commander-guests.png`, `67c-scattered-cross.png`, `67d-scattered-hex.png`. Sau khi sửa màu ô lục giác (chỉ CSS và e2e) đã chạy lại `smoke.mjs` và vitest: qua |
| `npm run dist` | chưa chạy lại sau roadmap 35 |

Kiểm tra khi xong roadmap 35 (23/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 716 giây: 983 test Rust (Fairy-Stockfish bắt buộc, không test nào bị bỏ qua), 266 test vitest, type giao thức đồng bộ |
| `npm run host:smoke` | qua (giao thức 31, 74 biến thể); bước mới: lưu ván của phòng, mở lại, người cũ nhận đúng ghế. Có lần quá hạn 30 giây khi cargo đang biên dịch song song; chạy lại lúc máy rảnh thì qua |
| `npm run e2e` | qua `smoke.mjs`, `club.mjs`, `online.mjs` (96 bước). Ảnh mới đã xem: `36b-hex-arcane.png`, `38` (gợi ý có %), `48c-kingdoms-custom.png`, `online-14` tới `online-16`. Có lần bước premove quá hạn lúc CPU 100%, chạy lại thì qua |
| `npm run dist` | `app/dist/FogChess-0.1.0-portable.exe`, 107,5 MB (chưa mở thử bản đóng gói) |
| Bot | số đo ở `docs/rules/bots.md` |

Kiểm tra khi xong roadmap 34 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (581 s): 946 test Rust (FSF bắt buộc chạy), 265 test vitest, type giao thức đồng bộ |
| `npm run host:smoke` | pass; giao thức 30, 35 phần chế độ, xung đột kèm lý do, `custom+shuffle+uneven` bị từ chối |
| `npm run e2e` | pass: `smoke.mjs` (thêm ảnh `70`–`75`, đã xem: thẻ bị khóa kèm lý do, thẻ số hàng quân, bàn 12×12 ba hàng quân với hàng đầu bốc thăm, khung "Trên bàn có gì", lời giải thích của bom và cổng, chú giải), `club.mjs`, `online.mjs` |
| `npm run dist` | `app/dist/FogChess-0.1.0-portable.exe`, 107,4 MB (chưa mở thử bản đóng gói) |

Kiểm tra khi xong roadmap 33 (22/12/2026, sau khi gộp vào repo đã có roadmap 32):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 286 giây: 929 test Rust (gồm cả test sinh type), không test nào bị bỏ qua, 87 file sinh tự động khớp, `tsc` sạch, 254 test vitest. Fairy-Stockfish bắt buộc. Lúc máy bận, vài test FSF quá hạn ("engine did not answer in time"); chạy lại với `--test-threads=1` thì qua, hạn giữ nguyên |
| `npm run host:smoke` | qua (giao thức 29, 74 biến thể, 364 quân, 28 loại ô, `fsf` 17 biến thể); lần đầu hỏng vì script còn đợi file lưu phiên bản 5, sửa thành 6 |
| `npm run e2e` | qua `smoke.mjs`, `club.mjs`, `online.mjs` (92 bước, 109 ảnh). Trước đó hỏng ba chỗ: (1) bước mới Cờ Tam Quốc với "Cửa và cần gạt" không có ô seed, vì form coi ván Tam Quốc ghép là chưa chọn gì (lỗi thật: ván đó không bắt đầu được; sửa bằng `kingdomsComposed` trong `logic.ts`, có test) và `finishSetup` bấm nhầm mục ghế bot của ván ba người (sửa selector); (2) bước `classic-cross-12` của roadmap 15 không đặt seed: 5 trong 40 seed bot Đen ăn Vua Đỏ ngay sau e11-e9, ván hết trước khi Đỏ đầu hàng (đặt seed 3); (3) hướng dẫn còn đếm 26 thẻ ô, nay 28. Đã xem `48b-kingdoms-gates.png`, `66-commander-board-prepare.png`, `34b-analysis-four.png` |
| Đếm quân FSF dịch được (test tạm, đã xóa) | 154 / 364: cả 12 quân `hex_fairy` bị từ chối vì không đối xứng trái–phải |
| Gộp | làm trên bản sao, gộp ba chiều vào repo đã có roadmap 32: 53 file chép, 26 file gộp; phiên bản file lưu 5 đã là của roadmap 32 nên roadmap 33 dùng 6. Script Python sửa file trên Windows đã ghi CRLF vào 16 file, đổi lại LF trước khi gộp |

Kiểm tra khi xong roadmap 32 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 452 giây: 904 test Rust (gồm cả test sinh type), không test nào bị bỏ qua, `tsc` sạch, 254 test vitest. Fairy-Stockfish bắt buộc (`FOG_CHESS_FSF_REQUIRED=1`). Sau đó chỉ sửa chữ trên thẻ quân Vua: chạy lại `tsc`, vitest: qua |
| `npm run host:smoke` | qua (giao thức 28, file lưu 5) |
| `npm run e2e` | qua `smoke.mjs`, `club.mjs`, `online.mjs` (91 bước); bước mới: nhập thành Chess960 bằng chuột, phân tích ván bốn người. Đã xem ảnh `49-chess960.png`, `34b-analysis-four.png` |
| Bot | số đo ở `docs/rules/bots.md` |

Kiểm tra khi xong roadmap 31 (22/12/2026, sau khi gộp vào repo đã có roadmap 29 và 30):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 422 giây: 892 test Rust (gồm 86 test sinh type; thêm 9 test `room_prepare.rs`, trong đó `a_board_that_keeps_its_pieces_has_no_draft` cho bàn `commander` của roadmap 30), không test nào bị bỏ qua, `tsc` sạch, 253 test vitest |
| `npm run host:smoke` | qua (giao thức 27) |
| `npm run e2e` | qua `smoke.mjs` (54 bước) và `club.mjs` (10 bước); `online.mjs` lần đầu hỏng ở bước mới vì test so hai bộ quân bằng `JSON.stringify` mà bàn của khách quay ngược nên các ô ra theo thứ tự khác (bộ quân vẫn đúng); sửa test cho so sau khi sắp xếp, chạy lại `npm run e2e -- online`: qua 19 bước. Đã xem ảnh `online-10-room-armies.png` tới `online-13-room-armies-game.png` |

Kiểm tra khi xong roadmap 30 (22/12/2026, sau khi gộp vào repo đã có roadmap 29):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước (lần cuối, sau khi sửa e2e: 274 giây): 882 test Rust (gồm 85 test sinh type; thêm 26 test `corps_map.rs`, 5 test `commander_board.rs`, 1 test bot), không test nào bị bỏ qua, `tsc` sạch, 252 test vitest |
| `npm run host:smoke` | qua (giao thức 26) |
| `npm run e2e` | qua cả `smoke.mjs`, `club.mjs` và `online.mjs` (84 bước, 120 ảnh); bước mới: Cờ Tư Lệnh với Rừng trên bàn `commander` (thẻ bộ quân, thế cờ bị khóa; 24 ô biển; một cặp ô rừng trên đất liền). Lần đầu hỏng vì test đòi ít nhất 4 ô rừng, mà Rừng phủ 10% đất liền trống ở giữa, luôn ra 2 ô trên bàn này (đếm 40 seed): sửa ngưỡng của test. Đã xem `66-commander-board-prepare.png`, `67-commander-forest.png` (rừng ở i5, i8) |
| Bot | `commander-fog` nghĩ ngắn: 90,0% so với 81,9% trước `greedy` khi máy bận (160 ván); Tư lệnh hở: 57,7% không sương (240 ván), 51,7% trong sương (120 ván); `stop_turn` ở `dungeon-12` 48,1%, `chu-shogi` 40,0% (không bật). Số đầy đủ ở `docs/rules/bots.md` |
| `npm run dist` | sau khi roadmap 31 gộp xong (22/12/2026, 10:38): `app/dist/FogChess-0.1.0-portable.exe`, 107,3 MB, host release giao thức 27, có Fairy-Stockfish |

Kiểm tra khi xong roadmap 29 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 349 giây: 765 test Rust (và 85 test sinh type), không test nào bị bỏ qua, 86 file sinh tự động khớp, `tsc` sạch, 252 test vitest. Fairy-Stockfish bắt buộc (`FOG_CHESS_FSF_REQUIRED=1`): so tập nước 6 240 thế trong 28 biến thể, khớp hết |
| `npm run host:smoke` | qua ở mức ưu tiên thường (giao thức 25, 72 biến thể, `ListModes` 27 phần, `fsf` 17 biến thể có `janggi`, `antichess`, `extinction`); bước mới: `giveaway` xung đột với `fog`, `drops` |
| `npm run e2e` | qua cả `smoke.mjs`, `club.mjs` và `online.mjs` (83 bước) ở mức ưu tiên thường; bước mới: không có khe giữa các hàng ô ở `xiangqi`, chạm giữ Xe mở thẻ quân, 21 thẻ cách chơi. Đã xem ảnh `09-xiangqi.png` (bàn liền, không vạch tối) và `42-settings.png` (thanh âm lượng) |
| Bot | `antichess`: `alphabeta` đấu `greedy` 40/40, `greedy` đấu `random` 95%; `three-kingdoms-fog` ba người, 300 ván: cách cũ 83 ván thắng, hai cách tìm kiếm 64 và 75 (giữ cách cũ). Số đầy đủ ở `docs/rules/bots.md` |

Kiểm tra khi xong roadmap 28 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 1071 giây (chương trình khác chiếm phần lớn CPU): 751 test Rust (và 85 test sinh type), không test nào bị bỏ qua, 86 file sinh tự động khớp, `tsc` sạch, 251 test vitest |
| `npm run host:smoke` | qua (giao thức 24, 71 biến thể, 26 phần chế độ, 21 bàn); bước mới: 197 quân để chọn, cấm Hậu và Banshee, Wolf được Guardian canh, 6 bộ câu đố. Lần đầu quá hạn 30 giây ở `AnalyzeGame` vì máy bận; chạy lại với tiến trình của bài test được tăng độ ưu tiên thì qua, hạn giữ nguyên. Chạy với `chess-host.exe` và `data` trong gói cũng qua |
| `npm run e2e` | qua cả `smoke.mjs`, `club.mjs` (mới: 10 bước, 18 ảnh) và `online.mjs` (17 bước, có nhắn tin) trong khoảng 8 phút, tiến trình của bài test được tăng độ ưu tiên; đã xem ảnh club 01–18, `online-03c-chat.png`, `42-settings.png` |
| `npm run dist` | `app/dist/FogChess-0.1.0-portable.exe`, 107,3 MB, 22/12/2026 05:33 (giao thức 24). Chưa mở cửa sổ app đã đóng gói |
| Ván cũ | 5 233 biến thể ghép (chế độ × bàn × seed) với `legacy_portals` giống hệt trước từng byte; ván lưu `version` 3 nạp ra đúng bản đồ cũ |
| Giá quân | `chess-cli appraise`, 42 quân, 24 ván mỗi quân; bảng ở `docs/rules/pieces.md` |

Kiểm tra khi xong roadmap 27 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 739 giây (chương trình khác chiếm gần hết CPU): 700 test Rust (và 71 test sinh type), không test nào bị bỏ qua, 72 file sinh tự động khớp, `tsc` sạch, 206 test vitest |
| `npm run host:smoke` | qua (giao thức 23, 71 biến thể); bước mới: trận hai lượt ở `commander-total`, đổi màu, 200 điểm khi bỏ ván. Tăng độ ưu tiên cho tiến trình của bài test, hạn 30 giây giữ nguyên |
| `npm run e2e` | qua cả `smoke.mjs` và `online.mjs` (75 bước) trong 222 giây; đã xem ảnh 63-match-setup, 64-match-half, 65-match-over |
| `npm run dist` | `app/dist/FogChess-0.1.0-portable.exe`, 107,1 MB, 22/12/2026 03:03 (bản trước từ 15/12); `host:smoke` chạy với `chess-host.exe` và `data` trong gói cũng qua. Chưa mở cửa sổ app đã đóng gói |
| Bot | `commander-fog` đấu `greedy`, 500 ms: 71–9 (bản cũ 46–34); 100 ms: 87–73 (bản cũ 94–66); số đầy đủ ở `docs/rules/bots.md`, mục "Cờ Tư Lệnh (roadmap 27)" |

Kiểm tra khi xong roadmap 26 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 800 giây (chương trình khác chiếm gần hết CPU): 689 test Rust (và 70 test sinh type), không test nào bị bỏ qua, 71 file sinh tự động khớp, `tsc` sạch, 202 test vitest |
| `npm run host:smoke` | qua trong 22 giây khi các tiến trình của bài test được tăng độ ưu tiên (giao thức 22, 71 biến thể); bước mới: xếp quân, điểm và bỏ lượt ở `janggi`. Chạy ở mức ưu tiên thường thì quá hạn 30 giây: `AnalyzeGame` mất 44 giây trong khi chỉ dùng khoảng 11 giây CPU. Tốc độ tìm nước bằng bản 21/12 (cùng một ván: 31,1 so với 31,4 giây CPU), nên không phải do code chậm đi; hạn 30 giây giữ nguyên |
| `npm run e2e` | qua cả `smoke.mjs` và `online.mjs` (67 bước, 95 ảnh) trong 261 giây, các tiến trình của bài test được tăng nhẹ độ ưu tiên; ở mức thường `smoke.mjs` quá hạn 240 giây vì máy bận; đã xem hai ảnh 60 |
| Bot | số ở `docs/rules/bots.md`, mục "Luật thi đấu"; sau khi sửa `sight.rs`, 268 ván trên 10 biến thể sương giống hệt trước |

Kiểm tra khi xong roadmap 24 (21/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 322 giây: 662 test Rust (và 68 test sinh type), không test nào bị bỏ qua, 69 file sinh tự động khớp, `tsc` sạch, 199 test vitest |
| `npm run host:smoke` | qua (giao thức 21, 70 biến thể, 352 quân, 26 loại ô, `ListModes` 25 phần và 12 bàn, `fsf` 14 biến thể); bước mới: bỏ lượt ở `janggi`, Lion ở `chu-shogi`, bẫy và cổng dời chỗ |
| `npm run e2e` | qua cả `smoke.mjs` và `online.mjs` (74 bước, 94 ảnh); đã xem ảnh 20, 28, 28c, 30, 60 (hai ảnh), 61-chu-shogi, 62-curtain, 62-traps-legend, 64, online 05a, 07. Sửa ô chọn bot riêng bị cắt chữ rồi chạy lại |
| Elo và bot | `chess-cli elo` 10 mức (720 ván), `selfplay` 40 ván `janggi` và 40 ván `chu-shogi`, đều thắng `greedy` 100%; số ở `docs/rules/bots.md` |
| Đếm quân FSF dịch được (test tạm, đã xóa) | 154 / 352 |

Kiểm tra khi xong roadmap 25, trên repo đã gộp với phần A–D của roadmap 24 (21/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 539 giây: 617 test Rust (và 64 test sinh type), type sinh tự động khớp, `tsc` sạch, 185 test vitest |
| `npm run host:smoke` | qua (giao thức 20, 66 biến thể) |
| `npm run e2e` | qua cả `smoke.mjs` và `online.mjs`; đã xem ảnh 56, 60, 61, 62 |
| Bot | `chess-cli selfplay` bản release; số ở `docs/rules/bots.md`, mục "Cờ Tư Lệnh" |

Kiểm tra khi xong roadmap 23 (21/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 597 giây: 656 test Rust, 63 file type sinh tự động khớp, `tsc` sạch, 178 test vitest |
| `npm run host:smoke` | qua (giao thức 18, 64 biến thể, 343 quân) |
| `npm run e2e` | qua cả `smoke.mjs` và `online.mjs`, 162 giây kể cả build; đã xem ảnh 55–59 và ảnh thư viện |
| Bot và perft | `chess-cli selfplay`, `perft` bản release; số ở `docs/rules/bots.md`. Perft `commander-chess`: 116, 13 460, 1 579 700 |

Kiểm tra khi xong roadmap 22 (21/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass, 7 bước trong 647,0 s (máy bận việc khác): fmt, clippy, 553 test Rust (FSF bắt buộc chạy; mới: 22 trong `drops.rs`, 15 trong `classics.rs`, 8 trong `new_rules.rs`), 61 file type sinh khớp, tsc hai phía, 157 test vitest. 553 không tính 60 test sinh type ở bước 4; số 556 của roadmap 21 có lẽ đã tính cả chúng |
| `npm run host:smoke` | pass khi chạy một mình; giao thức 17, 62 biến thể, 322 quân, `ListModes` 22 phần, thả `N@e4`, sương không gửi tay đối thủ, `fsf` 14 biến thể. Chạy cùng lúc việc nặng khác thì có lần quá giới hạn 30 giây ở bước cuối (không đổi giới hạn) |
| `npm run e2e` | pass: `smoke.mjs` 64 ảnh (mới `50-hand-held.png` tới `54-draughts.png`), `online.mjs` 8 ảnh. Đã xem ảnh 25, 28b, 50–54; sửa hình quân đam quá nhỏ và câu chữ chú giải mâu thuẫn rồi chạy lại |

Kiểm tra khi xong roadmap 21 (18/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass, 7 bước trong 379,8 s (lần chạy cuối, sau mọi thay đổi): fmt, clippy, 556 test Rust (FSF bắt buộc chạy; mới: 21 trong `legion.rs`, 1 compose, 1 bot), 57 file type sinh khớp, tsc hai phía, 149 test vitest |
| `npm run host:smoke` | pass; giao thức 16, 55 biến thể, 318 quân, `ListModes` 20 phần (4 loại cờ, 16 cách chơi) có `clashes`, `legion+circe` trên `square-8`, `three-check` đếm chiếu `[0, 0]` |
| `npm run e2e` | pass: `smoke.mjs` 59 ảnh (6 thẻ loại cờ, 16 thẻ cách chơi; bước mới: thẻ `checks` bị khóa khi có rừng, chọn `checks` thì Sương mù, Rừng, Mai phục bị khóa kèm lý do, `31d-checks-lock-fog.png`), `online.mjs` 8 ảnh. Đã xem ảnh 28, 31d |
| Số nước mở đầu (`perft --depth 1`) | `ultima` 32, `monster` 10, `legion-10` 14, `siege-10` 14, `smoke-fog` 20 |

Kiểm tra khi xong roadmap 20 (18/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass, 7 bước trong 287,8 s: fmt, clippy, 533 test Rust (FSF bắt buộc chạy; mới: 20 trong `arcane.rs`, 3 compose, 1 bot, 1 FSF, 1 host), 57 file type sinh khớp, tsc hai phía, 146 test vitest |
| `npm run host:smoke` | pass; giao thức 15, 46 biến thể, 280 quân, `ListModes` 15 phần (3 loại cờ, 12 cách chơi), `fsf` 9 biến thể |
| `npm run e2e` | pass: `smoke.mjs` 58 ảnh (bước mới `marseillais`: chú giải có luật hai nước, nước thứ hai bằng quân khác, `14a-marseillais.png`; bước loại cờ có 5 thẻ, 12 cách chơi), `online.mjs` 8 ảnh. Đã xem ảnh 00b, 14a, 28b |
| Đếm quân FSF dịch được (crate tạm trong thư mục scratchpad, ngoài repo) | 153 / 280 |

Kiểm tra khi xong roadmap 17, 18, 19 (18/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass, 7 bước trong 376,2 s: fmt, clippy, 507 test Rust, 57 file type sinh khớp, tsc hai phía, 144 test vitest |
| `npm run host:smoke` | pass; giao thức 14, 39 biến thể, 234 quân, `AnalyzeGame` và bàn phân tích (d4, nước hay nhất d5), `ImportGame` FEN và nước PGN sai, `ListModes` 2 loại cờ + 5 cách chơi, `custom+fog` trên `square-10`, `chaos` cũ ra `chaos-square-10`, `three-kingdoms` 39 nước đầu, phòng sương: xin đi lại rồi từ chối, khách không phân tích được khi đang chơi |
| `npm run e2e` | pass: `smoke.mjs` 57 ảnh (menu chính, thiết lập theo lớp, `custom+fog`, rừng kéo theo sương, phân tích sau ván, bàn phân tích, nhập FEN, Tam Quốc, thẻ quân), `online.mjs` 8 ảnh (xin đi lại trong phòng: chủ phòng từ chối khách, rồi khách cho chủ phòng đi lại e4). Đã xem ảnh 00, 00b, 28b, 31b, 43, 44, 46, 47, 49, online-03a |
| Đếm quân FSF dịch được (test tạm, đã xóa) | 137 / 234 (`kingdom_general` được, `kingdom_banner` bị từ chối) |

Kiểm tra khi xong roadmap 16 (17/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (180 s): 479 test Rust (FSF bắt buộc chạy; 17 test mới: 12 host, 2 bot hòa, 3 core), 133 test vitest, 52 file type đồng bộ |
| `npm run host:smoke` | pass; giao thức 13, `hold_bots` + `PlayBots`, `GetPosition`, `Hint`, `Takeback` về ply 2, bot từ chối hòa, đề nghị lần hai trong cùng lượt bị từ chối |
| `npm run e2e` | pass: `smoke.mjs` 46 ảnh (đã xem `37`–`42`: premove, gợi ý mũi tên tím, mũi tên và vòng tròn, xem lại thế đầu, hộp thoại hết ván, cài đặt màu bàn nâu), `online.mjs` 7 ảnh (thêm `online-03b-draw-offer.png`: khách từ chối hòa, rồi hòa thỏa thuận qua relay); chạy lại sau khi sửa lỗi rê chuột làm ô xám, vẫn pass |

Kiểm tra khi xong roadmap 15 (17/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (323 s): 462 test Rust (FSF bắt buộc chạy), 115 test vitest, type giao thức đồng bộ |
| `npm run host:smoke` | pass; giao thức 12, thư viện (232 quân, 19 ô), `ListModes` 7 chế độ 10 bàn, 4 người trên `cross-12` cầm Đỏ (ply 2), 6 người trong sương trên `hex-13-6` (169 ô lưới, không thấy quân người khác), đồng hồ với 4 người bị từ chối |
| `npm run e2e` | pass: `smoke.mjs` 40 ảnh (đã xem `33`–`36`: bàn mờ theo chế độ, chữ thập 4 người xoay cho Đỏ, lục giác Gliński, lục giác 6 người trong sương), `online.mjs` 6 ảnh |
| Tìm cách xếp quân (chương trình tạm, không nằm trong repo) | bán kính 5 cho 6 người: không có cách xếp bộ quân nhỏ nào mà các bên không chạm nhau lúc đầu → bàn 6 người lên bán kính 6 (`hex-13-6`); 3 người bán kính 5 và 6 người bán kính 6 đều có cách xếp, đã dùng cho `hex-11-3` và `hex-13-6`; được giữ bằng test `on_every_board_of_more_players_nobody_starts_within_reach_of_another` |

Kiểm tra khi xong roadmap 13 + 14 (17/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (328 s): 387 test Rust (FSF bắt buộc chạy), 107 test vitest, 49 file type đồng bộ |
| `npm run host:smoke` | pass; giao thức 11, thư viện (226 quân, 18 ô), `ListModes` 7 chế độ 5 bàn, `fog` trên `square-10`, mức 6 đi trước |
| `npm run e2e` | pass: `smoke.mjs` 36 ảnh (đã xem `21`–`32`: thư viện, hướng dẫn, wizard chế độ/bàn/độ khó, ván địa hình 10x10), `online.mjs` |

Kiểm tra khi xong roadmap 12 (16/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (276 s): 364 test Rust (FSF bắt buộc chạy), 88 test vitest, 40 file type đồng bộ |
| `npm run host:smoke` | pass; giao thức 10, `checkers-10` có `forced_capture` và `chain_captures`, `atomic` không có |
| `npm run e2e` | pass: `smoke.mjs` (thêm bước chú giải `checkers-10`), `online.mjs` |
| `selfplay --variant checkers-10 --a alphabeta --b greedy --games 10` | +10 −0 =0, 51,3 ply trung bình |

Kiểm tra khi xong roadmap 10 + 11 (16/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (185 s): 353 test Rust (FSF bắt buộc chạy), 88 test vitest, 40 file type đồng bộ |
| `npm run host:smoke` | pass; giao thức 10, 37 biến thể, cổng một chiều và cần gạt (`labyrinth-12`), đích (`hill`), `atomic` |
| `npm run e2e` | pass: `smoke.mjs` 24 ảnh (thêm `14c-labyrinth.png`, `14d-marsh.png`, đã xem: tường, cửa, cần gạt, kho báu, đầu ra cổng một chiều nét đứt, mũi tên dòng chảy, sông, bùn dưới sương), `online.mjs` 6 ảnh |

Kiểm tra khi xong roadmap 06 + 07 (15/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (61 s): 322 test Rust (FSF bắt buộc chạy), 74 test vitest, 39 file type đồng bộ |
| `npm run host:smoke` | pass; giao thức 8, danh sách nước, lưu/nạp/xóa ván, độ khó và đồng hồ, luồng phòng với khách `peer` 1, `fsf` |
| `npm run e2e` | pass: `smoke.mjs` 21 ảnh, `online.mjs` 4 ảnh (hai app, broker giả); đã xem ảnh (bố cục, sương, kéo thả, phong cấp, cờ tướng, shogi, ván lưu, đồng hồ, tiếng Anh, phòng online hai phía) |
| `node app/e2e/online.mjs --public` | pass: cả luồng qua broker công khai thật (EMQX, HiveMQ); từ 15/12/2026 cả phần relay |
| `selfplay --level-a 1..3 --b greedy` | `open` 77 / 97 / 96%, `fog` 42 / 58 / 96%; mức 1 thắng `random` 99–100% (`docs/rules/bots.md`) |
| `npm run dist` | `app/dist/FogChess-0.1.0-portable.exe`, 106,5 MB; `app.asar` có `net.html` và `preload/net.js` |

## Quyết định

Quyết định của từng roadmap nằm trong file lịch sử của nó. Phiên bản đang dùng và ghi chú `npm audit`: `docs/dev/environment.md`. Những điều còn ảnh hưởng tới việc sắp làm:

- **Bản Windows là bản cài đặt có chọn thư mục, không còn bản portable** (27/12/2026, **user quyết định**: "đổi bản portable sang bản cài đặt cho mở nhanh hơn", rồi "cho chọn được thư mục cài"); mục tiêu sản phẩm số 1 trong `CLAUDE.md` đã sửa theo. Claude chọn phần còn lại: `perMachine: false`, nên trình cài hỏi "chỉ mình tôi / mọi người dùng máy" trước trang thư mục và "chỉ mình tôi" (không cần admin) là mặc định; electron-builder không có cách bỏ trang đó mà vẫn giữ trang thư mục, trừ khi luôn cài cho mọi người (luôn cần admin), nên giữ. Lối tắt màn hình và Start, trang cuối có ô mở game, gỡ thì giữ ván đã lưu; không làm file blockmap vì app không tự cập nhật; chỉ ra một file (không build thêm bản portable, để khỏi có hai file 235 MB).
- **Stockfish và Pikafish kèm trong gói** (27/12/2026, **user quyết định**: "kèm sẵn Stockfish và Pikafish trong gói cho tôi"), thay hai quyết định cũ "Stockfish: người chơi tự tải" và "Pikafish không được kèm". Stockfish là GPL-3 cả chương trình lẫn mạng: kèm được, miễn giữ `Copying.txt`, `AUTHORS`, `SOURCE.txt` trong gói. **Pikafish**: chương trình GPL-3, nhưng mạng `pikafish.nnue` theo `NNUE-License.md`: "No commercial use without permission". Fog Chess phát miễn phí nên kèm được (hai file giấy phép đi cùng, thẻ trong app ghi rõ); **nếu bán, thu phí hay kiếm tiền từ game thì phải bỏ Pikafish khỏi gói hoặc xin phép nhóm Pikafish trước** (cách bỏ: `docs/rules/pikafish.md`). Claude chọn thêm: lấy gói `universal` của tác giả, đúng phiên bản đã ghim, kiểm SHA-256 như khi tự tải; gói phát hành lưu ở `target/downloads/` để lần `dist` sau không tải lại; bản kèm trong gói được dùng trước bản người chơi đã tự tải và không gỡ được trong app; không tải được engine thì `dist` dừng chứ không ra gói thiếu; giữ đường tự tải cho bản app không có sẵn engine. Mục tiêu sản phẩm số 1 ("cài nhanh và nhẹ") nay đổi lấy việc có đủ bot khi không có mạng: mỗi gói nặng thêm khoảng 120–126 MB (bản portable 114,0 → 234,9 MB, bản AppImage 121,6 → 248,0 MB).
- **Stockfish 19** (27/12/2026): user yêu cầu thêm nhưng không chọn "kèm trong gói" hay "người chơi tự tải". Claude chọn **người chơi tự tải**, như Pikafish (**user đổi cùng ngày: kèm trong gói**, xem dòng trên): file chạy 103 MB (gói tải 81 MB) trong khi cả bản đóng gói khoảng 115 MB, và mục tiêu sản phẩm số 1 là cài nhanh, nhẹ. Đổi được (mục "Đang chờ user"); app đã tìm sẵn ở `resources/engines/stockfish/`. Các lựa chọn khác: gói `x86-64-universal` (một file cho mọi CPU x86-64, không phải dò CPU); chỉ nhận đúng cờ vua (so từng dòng luật, không nhận biến thể "gần giống"); ba mức thấp dùng `UCI_Elo` của engine thay vì trộn ngẫu nhiên như Pikafish, vì Stockfish có sẵn và đã được nhóm tác giả hiệu chỉnh; mức 1 không yếu hơn được (sàn 1320), người mới dùng `alphabeta`; một luồng, `Hash` 64 MB như hai engine kia; bộ đọc zip viết tay (khoảng 150 dòng) với `flate2` thay vì thêm crate `zip` kéo theo nhiều phụ thuộc; bot `fsf` giữ nguyên ở cờ vua, hai bot đứng cạnh nhau; máy chấm cờ vua ưu tiên Stockfish khi đã cài. `PROTOCOL_VERSION` không tăng: không type nào đổi, chỉ thêm một id bot và hai tham số dòng lệnh của host.
- **Engine và bot** (27/12/2026): `fsf` dùng bản phát hành mới nhất của Fairy-Stockfish (14.0.1 XQ) dù mỗi gói nặng thêm khoảng 6–7 MB (file engine 24 MB thay vì 2 MB, nén lại), vì user muốn bản mạnh và mới nhất, và mạng NNUE làm nó mạnh hẳn ở cờ tướng, janggi. Stockfish chính thức (cờ vua, có NNUE) **không** thêm: đó là một bot mới, cần user chọn (mục "Đang chờ user"). `Threads` và `Hash` của hai engine giữ nguyên (một luồng): ở mức 4–5 chúng đã vượt xa mọi thước đo trong game, thêm luồng chỉ tốn CPU. `alphabeta`: thay đổi tìm kiếm chỉ được giữ khi thắng bản cũ trong trận đấu, không theo số nút; chỉ áp dụng ở ván thường (`search::is_plain`), một luồng (bốn luồng không hơn và làm bot hết tất định). Giới hạn của năm mức (nút, thời gian, nước bừa) giữ nguyên, nên mức 1 và 2 vẫn dễ (≈ 800, ≈ 950).
- **Đóng gói, cách làm** (26/12/2026): C runtime nằm trong binary Windows (`+crt-static`) để bản portable không cần cài gì. Bản Linux build chéo từ Windows vì máy này không bật được WSL hay Docker; công cụ tải vào `target/tools/` có ghim SHA-256, không cài vào hệ thống. File AppImage tự ghép dùng đúng script `AppRun` và runtime của electron-builder, để bản build trên Windows và bản build trên Linux giống nhau. Hạn 10 giây chờ engine trả lời (`ANSWER_TIME`) không đổi dù máy ảo giả lập chạm hạn đó: trên máy thật engine khởi động mất khoảng một giây (đo trên máy này: 0,8 giây CPU), trong máy ảo giả lập là 8–12 giây. Biểu tượng app vẫn là biểu tượng mặc định của Electron (chưa có hình riêng).

- **`PROTOCOL_VERSION = 42`** (26/12/2026, roadmap 49): `PuzzleTry`, `TriedMove.reply`. v41 (roadmap 48): `CallPartner`, `Snapshot.calls`, FEN hai bàn. v40 (roadmap 47): `Study*`, tàn cuộc, khai cuộc, cài Pikafish. v39 (roadmap 46): hành động `flip`, `VariantInfo.covered`, `quiet_limit`, `partners`, `PieceInfo.prey`, `PlayerView.hands`, `OpenRoom.odds`, `RoomView.odds`; FEN viết con vịt bằng `*`. v38 (roadmap 45): bài học, `Pause`, ván chỉ có bot, `Preparation.handicap`, `TimeControl` có trễ, byoyomi, chấp giờ, `Saves.current`, `SaveInfo.origin`, luật mới trong `VariantInfo`. v37 (roadmap 44): `PlayerView.facedown`, `Preview.facedown`, `VariantInfo.facedown`, `VariantSummary.facedown`; danh sách nước viết quân vừa lật trong ngoặc. v36 (roadmap 43): hành động `lift`, `VariantInfo.bare_king`, `blocked_pair`, lý do `bare_king`, `bare_kings`. v35 (roadmap 41): `Geometry` và `BoardInfo.shape` thêm `round`. v34 (roadmap 40): `Analysis.by`; `MapChoices.portal_stops`, `portal_every`; `ModeInfo.portal_stops`, `portal_every` thay `portals_move`; `BoardInfo.shape` thêm ba hình. v33 (roadmap 39): người xem (`WatchRoom`, `WatchFrom`, `ShowWatchers`, `RemoveWatcher`, `RoomView.watching`, `watchers`, `RoomPerson.shows`), `Said.color` tùy chọn, `Hint.others`. v32 (roadmap 36): `Preparation.map`, `ModeInfo.portals` thành số, `ModeInfo.portals_move`, `ModeTile.part`, `ModeTile.needs`. v31 (roadmap 35): request `ResumeRoom`, `SaveInfo.guests`, `RoomView.awaits`, `ClockView.waits_ms`, `Hint.chance`, lý do hòa `material`. v30 (roadmap 34): `ModeInfo.clashes` đổi kiểu (có lý do) và sáu field mới, app v29 đọc sai. v29 (roadmap 33): `PlayerView.lineups`. v28 (roadmap 32): `VariantInfo.fischer_castling`. v27 (22/12/2026, roadmap 31): `OpenRoom.own_armies`, `OpenRoom.ban_turns`, request `BringArmy`, `RoomBan`, `RoomView.prepare` (`RoomPrepare`), `RoomPerson.ready`. v26 (22/12/2026, roadmap 30): `PlayerView.earlier_points`. v25 (22/12/2026, roadmap 29): `WinCondition` thêm `lose_all`, lý do thắng `gave_away`. v24 (22/12/2026, roadmap 28): `prepare` trong `NewGame`, `OpenRoom`; request chuẩn bị ván, câu đố, `Explain`, `GameStart`, `GetFen`, `Say`; sự kiện `Said`; `BoardInfo.base`; ván lưu `version` 4. v23 (22/12/2026, roadmap 27): `series` trong `NewGame`, `OpenRoom`, `Snapshot`, `RoomView`, `VariantSummary.points`, `Preview.carried`, `Rematch` cho ván ở máy này; ván lưu `version` 3. v22 (22/12/2026, roadmap 26): hành động `arrange`, `PlayerView.arranging`, `passed`, `VariantInfo.lineups`, `PerpetualInfo.times`, `by_sight`, `PointsInfo.counts`, `second_tenths`, `Snapshot.lineups`; app v21 không bắt đầu được ván `janggi`. v21 (21/12/2026, roadmap 24, phần E–K): hành động `pass`, `PlayerView.portals`, `facing`, `Continuation.again`, field mới của `VariantInfo`, `RuleInfo`, `TileInfo`, lý do `perpetual_check`, `perpetual_chase`, `bikjang`, `passes`; app v20 không hiểu chúng. v20 (21/12/2026, roadmap 25): `Move.unit` nêu được hai quân, `PlayerView.points`, `VariantInfo.points`, lý do `points`; app cũ không hiểu nước có `+` và lý do mới. v19 (21/12/2026, roadmap 24): `NewGame.people`, `bots`, `TakeSeat`, `StartRoom`, `RemoveGuest`, `OpenRoom.guests`; `ClockView.left_ms`, `RoomView.people`, `takeback_offer` đổi kiểu, `Joined.game` tùy chọn: app v18 đọc sai. v18 (roadmap 23): `Move.unit`, hành động `fire` (có ô đích), `PlayerView.carried`, `shot_down`, `Continuation.deploy`, `spent`, field của `PieceInfo`, `RuleInfo`, `VariantInfo.losses`, lý do `group_lost`; app v17 không hiểu nước có `unit`. v17 (20/12/2026, roadmap 22): hành động `drop`, `PlayerView.hand`, `opponent_hand`, `promoted`, `count`, `Continuation.struck`, `VariantInfo` (4 luật), `win = "capture_all"`, lý do `all_captured`, `counting`; app v16 không hiểu nước thả. v16 (18/12/2026, roadmap 21): thêm field của `PieceInfo` (4 kỹ năng, `copies = "victims"`), `RuleInfo.multi`, `VariantInfo` (5 luật), `PlayerView.checks`, `ModeInfo.clashes`, lý do thắng `checks`; app v15 không hiểu lý do mới. v15 (roadmap 20): thêm field của `PieceInfo` (7 kỹ năng), `VariantInfo` (4 luật), `Continuation.any_piece`, lý do thắng `stalemate`, `extinction`; app v14 không hiểu lý do mới và lượt nhiều nước bằng quân bất kỳ. v14 (17–18/12/2026, roadmap 17–19) đổi kiểu `Snapshot.draw_offer` (từ `Color` thành `{ by, agreed }`: app v13 đọc sai), thêm `Geometry::kingdoms`, `ModeInfo.layer` và các request phân tích, nhập ván, `DeclineTakeback`: phòng online giữa máy v13 và v14 phải báo lệch phiên bản. v13 (roadmap 16) thêm lý do hòa `agreement` và các request `OfferDraw`, `DeclineDraw`, `Takeback`, `Hint`, `GetPosition`, `PlayBots`. Số này viết ở 3 chỗ: `crates/host/src/protocol.rs`, `app/src/shared/protocol-version.ts`, `scripts/host-smoke.mjs` (`crates/host/tests/host.rs` dùng hằng Rust).
- **Bot trong sương nhớ cảnh đã gặp** (16/12/2026): đi lại một nước từ đúng cảnh cũ (mọi ô của view) mất 2% kỳ vọng mỗi lần; nước bị chặn từ trong sương thì bot tin quân giải thích được lần chặn đứng ở ô chặn. Thêm lý do chặn nước mới thì sửa `explains` trong `crates/brain/src/belief.rs`.
- **Bot `alphabeta` dùng thẳng `GameState` của core**, không có bộ sinh nước riêng: luật mới tự có trong bot. Tìm kiếm không đảo dấu khi cùng một bên đi tiếp (lượt nhiều nước). Ở biến thể có sương bot luôn chơi bằng các lần đoán (`GameState` dựng từ view cộng bàn đoán), nên hiểu cả kỹ năng; bàn nhìn thấy (`sight.rs`) chỉ còn là dự phòng.
- **Bot trong sương đo theo số nút** (`selfplay --nodes 96000` ≈ 48 lần đoán ≈ 100 ms/nước): máy đo thường bận việc khác của user nên đo theo thời gian không tái hiện được. Các lần đoán gộp theo kỳ vọng thắng, không theo centipawn.
- **Lượt nhiều nước không đổi `to_move`, `ply`** (`GameState.pending`); chỉ dùng được với `capture_royal`. Quân bắt chước chọn rule bằng tầm nhìn của luật riêng (`view::visible_to_copy`), để không lộ quân trong sương.
- **Nước đi tính trên bàn mỗi bên tin** (`ambush::believed_board`), `apply` đối chiếu với bàn thật. Kiểu nước mới phải định nghĩa luôn va chạm với quân ẩn (`ambush::collision`).
- **Mọi kiểu nước đi qua `movegen::walk`**; `Candidate.landing` là ô quân thật sự đứng (khác `to` khi qua cổng).
- **Bản đồ công khai, nằm trên `Board`; lịch địa hình chỉ phụ thuộc ply.** Quân bị đẩy (`MoveEvent.pushed`) không rời authority.
- **`checkmate` chưa đi cùng `fog` hay `[ambush]`**: bị từ chối khi nạp biến thể. Vì vậy cờ tướng có hai bản: `xiangqi` (chiếu hết) và `xiangqi-fog` (bắt Tướng).
- **Quân từ game khác chỉ lấy cách đi và luật**, dưới tên truyền thống hoặc tên riêng; không dùng tài nguyên, tên nhân vật, chữ của game khác. User cho phép (15/12/2026) đọc mọi file của The Ouroboros King để kiểm luật; bảng quân đầy đủ nằm trong log của game (đường dẫn ở `docs/history/quan-game-khac.md`).
- **Kỹ năng mới phải tính tới sương ngay từ đầu**: nước bị một quân địch không thấy ngăn (Basilisk, Heir, quân `warded` khi dịch chuyển) vẫn có trong danh sách và bị chặn khi `apply`, như va chạm với quân ẩn; mọi cái chết đi qua `GameState::settle`.
- **Vượt vật cản là `tags` của từng quân**: Dragon `flying`, Mage `phasing`, Scout không có (cách Claude hiểu "chỉ một số quân đặc biệt"; đổi bằng dữ liệu).
- **Perft chậm** (khoảng 0,5 triệu nút/giây ở release). Roadmap 02 quyết định không làm bộ sinh nước nhanh riêng (lý do ở file lịch sử).
- **Fairy-Stockfish là process riêng** (GPL-3), binary chính thức tải bằng `scripts/lib/fsf.mjs` vào `engines/` (gitignore). `check` tải nó và chạy test Rust với `FOG_CHESS_FSF_REQUIRED=1`; mất mạng thì chỉ cảnh báo. Thêm kỹ năng, kiểu nước hay luật mới vào core thì `chess_fsf::fsf_variant` phải dịch đúng hoặc từ chối kèm lý do (`.claude/rules/rust.md`).
- **`BrainInfo.variants`**: bot có field này chỉ chơi các biến thể trong đó (hiện chỉ `fsf`).
- **Online không có server**: chess-host của máy tạo phòng là authority (`Session::Room`), khách chỉ nhận `Snapshot` của màu mình. Broker MQTT công khai chuyển offer/answer WebRTC đã mã hóa; game không kèm máy chủ TURN, người chơi tự khai được (roadmap 24). Không nối thẳng hay qua TURN được thì dòng của ván đi qua broker (relay, khóa ECDH riêng của khách, `app/src/renderer/net/relay.ts`). `peer` chỉ do main đặt. Lý do chọn và các phương án đã bỏ: `docs/history/07-online.md`.
- **Host viết danh sách nước và giữ đồng hồ**; giao diện chỉ hiển thị và đếm lùi. Thêm luật hay kiểu nước mới thì `crates/host/src/notation.rs` phải viết được nó.
- **Ván lưu = thiết lập + danh sách nước**, nạp bằng cách chơi lại (bot nhớ lại qua `Brain::observe`). Đổi luật của quân hay biến thể có thể làm ván lưu cũ không nạp được (host báo nước nào).
- **Mức độ khó**: `chess_brain::LEVELS = 5`, mặc định 4 = bot của các bản trước; mức 6 (`UNFAIR_LEVEL`) thay bot đã chọn bằng bot mạnh nhất, trong sương là `Seer` nhìn thấy `GameState` (chỉ host tạo, chỉ ván offline; giao diện không được nói bot thấy gì). Bot mới có cấp thì thêm vào `create_level`, `has_levels` và bảng ở `docs/rules/bots.md`.
- **Chế độ chơi và bàn là dữ liệu** (roadmap 14, 18): mỗi file chế độ là một loại cờ (`layer = "army"`) hay một cách chơi (`layer = "rule"`); ván là `army+rule+…` + bàn + seed, biến thể có id các phần nối bằng `_` rồi `-<bàn>`, cùng seed cùng ván; `chess-data` ghép thử mỗi loại cờ một mình, với từng cách chơi và với mọi cách chơi không đụng nhau (lấy theo thứ tự xuôi rồi ngược, bỏ cách chơi đụng với cái đã lấy: `ModeDef::clash`) khi nạp. Thêm loại cờ, cách chơi hay bàn = thêm TOML; luật ghép ở `docs/rules/game.md`, mục "Chế độ chơi và bàn". Ván lưu ghép lại từ chuỗi chế độ: đổi field của file chế độ làm ván lưu cũ ra bản đồ khác (`chaos` cũ giữ bằng `LEGACY_MODES`).
- **Phân tích chỉ khi không còn gì bị che** (roadmap 17, `Match::analysis_open`): ván đã kết thúc, hoặc đấu bot ở máy này không sương, không mai phục; ván mấy người cũng được (roadmap 32). Tính năng mới nào tìm kiếm trên bàn thật cũng phải theo điều kiện đó.
- **Ô hiệu ứng là field của loại ô** (roadmap 10): ô mới chỉ cần TOML; một loại ô có tối đa một hiệu ứng "khi dừng" (`explodes`, `broken_by`, `transforms_to`, `switch`). Quân trong rừng đi qua đúng các đường của quân mai phục (`ambush::is_secretive`), nên mọi luật mai phục (bàn tin, va chạm, dò) tự áp dụng. Thay đổi bản đồ do quân gây ra là công khai; biến thể có nó thì hash lặp thế và khóa bot tính lưới ô (`Variant::map_may_change`).
- **Ô của quân bị ăn là `Candidate::taken_on()`** (roadmap 11): khác ô hạ cánh khi bắt tốt qua đường và khi `jump`. Code mới hỏi "nước này ăn quân ở đâu" phải dùng nó, không dùng `landing`.
- **Ăn liên tiếp là lượt nhiều nước** (roadmap 12): `Pending.chain = true`, `may_stop = false`; nước của lượt sinh qua `GameState::turn_candidates`. Bắt buộc ăn lọc danh sách trong `legal_moves` và được kiểm lại trong `apply`, `apply_action`; chỉ tính quân địch bên đi thấy (`takes_in_sight`), nếu không nước dịch chuyển vào sương sẽ lộ quân ở đó.
- **Giao thức giữ v10 cho roadmap 12**: v10 làm cùng ngày và chưa được commit, nên ba field mới (`VariantInfo.forced_capture`, `chain_captures`, `Continuation.chain`) gộp vào v10 thay vì tăng lên v11. Sau khi user commit v10, field mới trên đường host ↔ giao diện thì tăng phiên bản như thường.
- **`chess-data` kiểm tham chiếu giữa các file** (kho báu → quân, cửa → loại ô, `leaves_tile` → loại ô) ngay khi nạp, không chờ biến thể dùng tới.
- **Nhiều người chơi** (roadmap 15): mọi luật theo hướng đi qua `Variant::frame(color)` / `orient`; code mới không được dùng `Color::opposite()` hay coi "bên kia" là duy nhất trừ khi biến thể có đúng hai người (`variant.players().len() == 2`). Bản đồ của biến thể viết cho cả bàn (không mang theo frame), quân và vùng thì mang theo. Bàn nhiều người phải bắt đầu không ai chạm ai (test `on_every_board_of_more_players_nobody_starts_within_reach_of_another`): thêm bàn mới mà test fail thì xếp lại quân hoặc nới bàn.
- **Nước đi với bot là hai request** (roadmap 16): giao diện gửi `MakeMove { hold_bots: true }` rồi `PlayBots`; `MakeMove` không có `hold_bots` vẫn cho bot đi ngay (host:smoke, CLI, file lưu cũ). Xem lại ván khi ván còn chơi không bao giờ dùng `revealed_view`; mỗi tính năng mới cần thấy bàn (phân tích, gợi ý) phải đi qua view của người chơi.
- **Roadmap 20, cách làm** (18/12/2026): ẩn thân dùng lại toàn bộ đường của quân trong rừng (`ambush::is_covered`), nên bàn tin, va chạm, dò tự áp dụng. Rút lui, kẹp, thu phục, liều thân chỉ đi cùng `capture_royal` (luật chiếu không tính được ăn phụ). Ăn phụ (rút lui, kẹp) không kích hoạt `moves_again`. Họ `arcane` không vào túi quân của loại cờ `custom`, để ván lưu cũ ghép lại đúng quân cũ; loại cờ `arcane` dùng field mới `families`. `shuffle` xáo hàng sau bằng một luồng `Rng` riêng (`SHUFFLE_STREAM`), nên bản đồ và loại quân giống hệt khi không xáo; nhập thành dùng luật nhập thành có sẵn (vua tới cột c/g, xe tới d/f).
- **Roadmap 21, cách làm** (18/12/2026): áp sát, phối hợp, nhảy dài là ăn phụ như rút lui, kẹp (cùng luật bảo vệ, không kích hoạt `moves_again`); áp sát, phối hợp, đẩy lùi, tắc kè, nhảy dài chỉ đi với `capture_royal`. Màn khói dùng lại đường của quân trong rừng (`ambush::is_covered`). `moves_by_side`, `progressive` dùng lại `Pending.any_piece` của `moves_per_turn`; số nước của một lượt luôn lấy từ `Variant::moves_in_turn(bên, ply)`. Hai cách chơi đụng nhau thì `ModeDef::clash` nói lý do, `ModeInfo.clashes` đưa lên giao diện; thêm cách chơi mới nói số nước mỗi lượt hay cần thấy vua thì sửa `clash`. Họ `legion` không vào túi quân của loại cờ `custom` (ván lưu cũ ghép lại đúng quân cũ). Id cách chơi ba lần chiếu là `checks` (không có `_`, vì id biến thể ghép nối các phần bằng `_`).
- **Roadmap 22, cách làm** (20/12/2026): nước thả là hành động, nên mọi code đã bỏ hành động ra khỏi nước đi trên bàn vẫn đúng. Thế cờ dựng bằng `GameState::from_setup`. Vua chỉ được thưởng tới gần đích khi quân địch đã vơi (`GOAL_ARMY`): thưởng đủ từ đầu thì bot thua nhiều hơn (đo ở `docs/rules/bots.md`).
- **Roadmap 23, cách làm** (21/12/2026): quân được chở nằm trong `Piece.cargo`, nên một ô vẫn có tối đa một `Piece`. Biến thể có luật hiệp đồng dùng bộ đi riêng (`corps.rs`) và từ chối mọi luật, kỹ năng khác thay vì làm nửa vời. Thế ban đầu theo biên bản ván của tác giả (các nguồn khác nhau). Mỗi anh hùng là một loại quân riêng, không phải cờ trên quân, nên giao diện, FEN và bot không cần biết gì thêm. Phòng không chưa thấy: nước vẫn được mời, súng bắn lúc `apply`, chủ súng không được báo.
- **Roadmap 25, cách làm** (21/12/2026): Tổng lực là hai biến thể mới, `commander-chess` và `commander-fog` không đổi. Giới hạn bằng số lượt (`max_plies = 180`) thay cho 30 phút của tác giả, để ván không phụ thuộc đồng hồ. Bảng điểm là dữ liệu và phải kể đủ mọi quân. Hai quân cùng đi là một nước có `unit` ghép, không phải hai nước, nên lượt đổ quân, ván lưu và PGN không cần cơ chế mới. Điểm trong sương: ẩn máy bay do súng của mình bắn rơi, vì hiện ra là lộ có máy bay vừa bay qua ngoài tầm nhìn.
- **Roadmap 28, cách làm** (22/12/2026): những gì chọn trước ván thành `Choices` (đúng quân, đã bốc xong) rồi mới ghép; ván lưu và PGN giữ `Choices`, nên đổi giá quân không hỏng ván cũ. Không chọn gì thì ván ghép ra như trước, trừ cổng; ván lưu cũ dùng `legacy_portals`. Bộ quân lúc đầu là công khai kể cả trong sương. Cân bằng thì sửa `cost`, không sửa `value`. Bot cấm quân không biết bộ quân của người chơi.
- **Roadmap 29, cách làm** (22/12/2026): `lose_all` là một `WinCondition` mới chứ không phải `capture_all` + cờ: mọi chỗ hỏi "ván kết thúc thế nào" phải xét nó (`Variant::has_no_royal()` gom hai luật không có quân royal). Fairy-Stockfish chơi `janggi` bằng biến thể có sẵn chỉ khi biến thể của mình trùng hẳn (`FsfVariant.builtin`), còn lại vẫn từ chối kèm lý do. `alphabeta` trong sương với hơn hai người giữ cách chấm như `greedy` vì hai cách tìm kiếm đo được đều yếu hơn.
- **Roadmap 30, cách làm** (22/12/2026): bàn của cờ có luật hiệp đồng giữ quân của nó (`Sources::keeps_its_pieces`): chỉ loại cờ `classic`, không bộ quân, cấm quân, thế cờ. Ô do cách chơi rải lên bàn của cờ khác chỉ đặt trên loại ô nhiều nhất trong các ô trống ở giữa và nằm trên nó (`VariantDef.over`; ô mất thì trở lại ô bên dưới, `Variant::bare`). Va chạm của nước hiệp đồng nằm ở `GameState::meet_truth`: tìm đúng nước đó trên bàn thật trước, không có thì dừng trước quân ẩn đầu tiên trên đường. Điểm lượt đi chỉ vào view ở lượt về, do host điền; `view_for` để trống.
- **Roadmap 31, cách làm** (22/12/2026): phần chuẩn bị của phòng nằm ở `RoomDraft` (host), không phải ở core: lượt cấm là `turns[i]` của người `players[i % n]`, cấm xong mới nhận bộ quân, đủ người sẵn sàng thì `prepare::settle` rồi ghép như ván thường, lỗi lúc ghép thành `RoomPrepare.problem` và mọi người chọn lại. Phòng đang chuẩn bị gửi biến thể ghép không bộ quân trong `Joined`, vì `VariantInfo` liệt kê quân và sẽ lộ bộ của chủ phòng. Bộ quân rỗng nghĩa là "dùng bộ của chủ phòng" (ghế bot cũng vậy); chủ phòng cũng không có bộ quân thì bên đó dùng bộ thường của bàn.
- **Roadmap 33, cách làm** (22/12/2026): sông là ô thật (như nước, trôi như dòng chảy), đặt trước mọi thứ khác của ván ghép nên ván không có sông không đổi. `[scatter]` rải trên bản sao của biến thể (`chess_core::scatter::scattered`) theo seed của ván; `Catalog::variant` vẫn là biến thể chưa rải, ván thật dùng `Catalog::variant_for`. Bàn `kingdoms` là nhánh riêng của `compose_with` (`compose_kingdoms`): mode không thêm luật thì trả nguyên `three-kingdoms`. Cách xếp quân đã chọn nằm trong `GameState.lined`. Ván lưu trước phiên bản 6 của bàn có cách xếp, khi ghép sương, nạp với `legacy_lineups`; nhập PGN thử lần lượt luật mới, `legacy_lineups`, thêm `legacy_castling`, thêm `legacy_portals`. Quân Cờ Tư Lệnh trên ô xuất phát có loại ô: `Muster.barred`.
- **Roadmap 34, cách làm** (22/12/2026): bản đồ có luồng ngẫu nhiên riêng và được vẽ sau khi bốc quân, nên cùng seed thì quân giống nhau dù bản đồ đổi. "Công bằng" nghĩa là bằng nhau về số lượng, không về chỗ; thế đầu cho ai lợi ngay thì bốc lại (`starts_fairly`), nên ván vẫn là hàm của seed. Đụng nhau có hai loại: cứng (không ghép được) và mềm (triệt tiêu nhau): cặp mềm chỉ chặn ván mới, vì ván lưu cũ có thể đã dùng. Bản đồ vẽ tay của biến thể có sẵn không đổi.
- **Roadmap 35, cách làm** (22/12/2026): khoảng cách là bảng tính sẵn trong `Variant` theo hình bàn, code luật không tự đo; ván cũ đo bằng `reach_apart`. Mọi luật mới có thể làm ván lưu cũ ra khác nằm sau `Choices.legacy_rules`. Hòa vì không đủ quân chỉ xét khi chắc chắn không ai chiếu hết được nữa (`Variant::dies_out`). Ván của phòng lưu ở máy mở phòng và chỉ mở lại thành phòng, không thành ván ở máy này, vì người ngồi đó sẽ thấy bàn của cả hai bên. Bot tìm chiếu hết chỉ khi nghĩ theo thời gian.
- **Roadmap 36, cách làm** (23/12/2026): không tăng `VERSION` của file lưu (8) và `Edition` (35), vì mọi tổ hợp ghép được trước đây ra đúng ván cũ; chỉ có thêm tổ hợp mới. Lượng đúng bằng thường thì bỏ khỏi `Choices` (`trimmed`), nên không để lại dấu trong file. Ba bàn cũ quá chật thì thêm bàn mới thay vì nới bàn cũ: nới là đổi ván đã lưu.
- **Roadmap 37, cách làm** (23/12/2026): quân khách không sửa file quân: `PieceDef::enlisted` suy binh chủng từ tag và giá lúc dựng biến thể. Bàn nêu quân nào nhường chỗ (`BoardDef.stand_ins`); quân bốc ra bắn được ngay nước đầu thì bị loại và bốc lại. `[scatter]` cho hai người trên bàn vuông giữ đường cũ, để ván đã lưu ra đúng bản đồ cũ; mọi bàn khác đi `scatter::shared_floor`.
- **Roadmap 49, cách làm** (26/12/2026): chỉ một việc cần giao thức mới ("Vì sao sai"), phần còn lại nằm ở giao diện và dữ liệu. Tên khai cuộc cờ vua chuyển từ code của app (`openings.ts`, đã xóa) sang `data/openings/standard.toml`. Nhạc và tiếng của video do máy tự tạo, không kèm file âm thanh nào. Tên thế chiếu hết tính từ thế cuối của lời giải và ghi sẵn vào file câu đố (`chess-cli retag`). Chấp nước là một thế cờ xếp sẵn, nên host không có luật mới. File XQF, CBR, CBL được đọc trong cửa sổ rồi đi cùng đường với PGN; test dựng file bằng code, không kèm file của ai.
- **Roadmap 48, cách làm** (26/12/2026): lời nhờ là dữ liệu riêng của host, chỉ gửi cho đồng đội (`Snapshot.calls`), không nằm trong `PlayerView`, và không ghi vào file lưu. Bot nghe qua `Brain::hear`. Tìm đòn chung chạy ở thread riêng vì bớt giờ nghĩ làm bot yếu đi (đo: 27% điểm). Fairy-Stockfish chỉ xem bàn của người tới lượt, theo luật crazyhouse mà quân ăn được không về tay mình; lời nhờ được xét ngoài engine.
- **Roadmap 47, cách làm** (26/12/2026): `pikafish` là bot riêng trong crate riêng, dùng lại phần nói UCI của `chess-fsf`; nó tự so luật của biến thể với cờ tướng nên biến thể nào khác một chút cũng bị từ chối. File phát hành ghi ở một chỗ (`app/src/shared/pikafish.json`: địa chỉ, dung lượng, SHA-256), app và script cùng đọc; giải nén ở `chess-host` bằng crate `sevenz-rust2` 0.30, chỉ lấy đúng các file đã biết tên. Phòng học hỏi host từng thế cờ (`Study*`), không mở ván, nên không đụng ván đang chơi. Sách và kỳ phổ nằm ở IndexedDB của máy người chơi. Khai cuộc viết tay; tàn cuộc và câu giành ưu thế do `chess-cli finds` sinh, không lấy dữ liệu của Kỳ Viện. Máy này đã cài Pikafish bằng `npm run setup:pikafish` vào `engines/pikafish/` (gitignore).
- **Roadmap 46, cách làm** (26/12/2026): cờ nửa bàn dùng lại `Piece.face` của cờ úp, thêm việc giấu cả chủ của quân; người đi trước luôn cầm Trắng nhờ đổi phe cả bộ úp khi lật quân đầu tiên, nên màu người chơi không đổi giữa ván. Bughouse là **một** ván bốn người trên một bàn 18 cột, đi theo lượt vòng, không phải hai ván chạy song song: một host, một đồng hồ, một danh sách nước. Lời chấp trong phòng theo người. Bạn bè dùng lại cửa và thư kín của thách đấu; chỉ người trong danh sách của mình mời được mình.
- **Roadmap 43, cách làm** (25/12/2026): nước nhiều bước trên bàn tròn đi qua `Variant::stride`, giữ hướng khi tia qua tâm; test trải bàn tròn thành dải phẳng để tính lại bằng tay. Hai luật Byzantine là field của biến thể, việc nhấc Tốt là hành động trong một lượt còn dở. Thách đấu dùng lại đường ghép trận (cửa, thư kín, hẹn), nên không có đường mở ván thứ hai. Mùa giải suy từ ngày trong thỏa thuận đã ký, không thêm tin nào lên broker. Thử nhiều cách cùng lúc thì cách cao nhất phải **đo lại bằng ván khác** mới được tin: `river-10` 62,5% ở vòng đầu chỉ còn 51,7%.
- **Roadmap 42, cách làm** (24/12/2026): không dựng server; mọi tin của người lạ được kiểm chữ ký, độ dài, độ sâu trước khi dùng, và điểm tính lại được từ chuỗi ván hai bên cùng ký. Tất cả nằm ở main (`app/src/main/ladder/`); chess-host không biết gì về xếp hạng. Đổi công thức điểm hay dạng `Contract`, `Card` là hỏng chuỗi ván của mọi người: phải tăng `v`.
- **Roadmap 41, cách làm** (24/12/2026): bàn tròn là một `Geometry` mới, không phải lưới có lỗ: mọi bước đi hỏi `Variant::step`, nên quân nào chỉ cần kề, thẳng, chéo thì chơi được ngay. Fairy-Stockfish trong sương là người chấm của `alphabeta` (`trait Judge`), chỉ nhận bàn đoán; điểm hai bên mỗi bên một nửa vì chỉ tin engine thì yếu hơn. Một thay đổi của bot chỉ được giữ khi thắng bot cũ **ở cùng thời gian nghĩ**: so ở cùng số nút là không công bằng với cách làm nào tốn thêm thời gian ngoài số nút. Hướng Obscuro không qua được phép thử đó nên không có trong code.
- **Roadmap 40, cách làm** (24/12/2026): quân có cách riêng trên bàn Cờ Tư Lệnh không dạy cho `corps.rs`, mà đi bằng `movegen` như ở cờ của nó (`Variant::moves_as_a_unit`); `corps.rs` chỉ học những gì chúng làm với một nhóm quân. Túi quân cũ nằm sau `Choices.legacy_guests`. Hình bàn mới là lưới ô vuông có ô `void`, không phải `Geometry` mới, nên mọi luật có sẵn. Seed của `[[scatter.events]]` chỉ chọn chỗ, lịch ở trong file. Máy phân tích chọn một lần cho cả ván, giới hạn bằng nút, và quên hết trước mỗi thế.
- **Roadmap 39, cách làm** (24/12/2026): view của người xem viết riêng từng field (`watched_view`), không lấy view của ai rồi bớt đi, để field mới không tự lọt ra. Hướng nước trên bàn Tam Quốc đi qua `Variant::step`, nên mọi luật có hướng về sau cũng dùng được. Luật bốc quân mới nằm sau `Choices.legacy_starts`, như các lần đổi trước. Bước e2e mới nằm ở `boards.mjs` vì `smoke.mjs` gần hết hạn giờ; không nới hạn nào.
- **Roadmap 38, cách làm** (23/12/2026): bàn cũ không có file riêng mà tính bằng cách lật file hiện nay, và cả catalog được thay một lần (`for_choices`) nên bộ quân, thế cờ, ghép ván đều hỏi cùng một bàn. PGN không có `Edition` thử bàn mới trước. Test ngẫu nhiên nào cần gặp một tình huống hiếm thì tăng số ván, không hạ điều kiện.
- **Pikafish không được kèm** (22/12/2026, bổ sung 26/12/2026; **user đổi 27/12/2026: kèm trong gói**, xem "Stockfish và Pikafish kèm trong gói" ở trên): file mạng chỉ cho dùng phi thương mại, nên bản đóng gói đã không chứa nó, và từ roadmap 47 người chơi tự bấm tải trong app sau khi đọc giấy phép. Điều kiện phi thương mại vẫn còn nguyên. `docs/rules/pikafish.md`.
- **Roadmap 26, cách làm** (22/12/2026): luật có thể làm lộ chuyện ngoài tầm mắt được xét trên **bàn người bị xét thấy** (`view::seen_board`); luật không xét được như thế (hòa vì lặp thế, bikjang) vẫn bị từ chối ở ván có gì bị che; điểm quân còn lại thì từ roadmap 33 được tính, chỉ hiện khi hết ván. Xếp quân là hành động ngoài lịch sử nước, `ply` 0; code cần vào ván ngay dùng `GameState::lined_up`. `GameState.points` và điểm thưởng của Tổng lực không đổi: điểm quân còn lại tính từ bàn cờ khi cần.
- **Roadmap 24, cách làm** (21/12/2026): Lion đi hai bước là lượt nhiều nước có sẵn (`Pending`, `Continuation.again`). Cổng dời chỗ công khai và chỉ phụ thuộc ply, như lịch địa hình. Bot `fsf` chỉ thấy thế hiện tại nên không biết lặp thế: ở biến thể có `[perpetual]`, `stale_moves` không cho engine chọn lại nước nó đã đi ở đúng thế này khi sắp đủ số lần lặp.
- **Giới hạn giờ của e2e tăng vì thêm bước** (21/12/2026): `online.mjs` 270 → 330 → 420 giây, lớp bọc ngoài trong `scripts/e2e.mjs` 300 → 360 → 450 giây (thêm phòng ba máy và bước TURN; roadmap 31 thêm một phòng cấm quân và mang bộ quân, 22/12/2026). Không bỏ hay nới bước kiểm nào.
- **Elo trên thẻ mức là số đo** (21/12/2026): đổi `alphabeta_level`, `fsf_level` hay làm bot mạnh lên thì đo lại bằng `chess-cli elo` và sửa `LEVEL_ELO` (`app/src/renderer/src/logic.ts`) cùng bảng ở `docs/rules/bots.md`.
- **Dữ liệu có tên tiếng Anh**: `name_en` bắt buộc khi tên có chữ tiếng Việt, `description_en` bắt buộc cho mọi biến thể (test `the_english_interface_has_every_name_it_needs`).

## Đang chờ user

**Việc tiếp theo**: user chọn việc mới từ `docs/roadmap/README.md` (mục "Ý tưởng chưa xếp lịch" và mục "Để lại" của từng roadmap). Các việc khác chỉ user làm được, hoặc user có thể muốn đổi:

- **Pikafish trong gói chỉ hợp lệ khi game miễn phí** (27/12/2026): mạng nơ-ron của Pikafish cấm dùng thương mại nếu chưa được nhóm Pikafish cho phép. Trước khi bán, thu phí hay đặt quảng cáo trong Fog Chess thì bỏ Pikafish khỏi gói hoặc xin phép (`docs/rules/pikafish.md`). Stockfish không có điều kiện này.
- **Chơi thử hai engine trong gói bằng tay**: cài bằng `app/dist/FogChess-0.1.0-setup.exe` rồi mở game, một ván cờ vua hay Chess960 với bot `stockfish`, một ván cờ tướng với bot `pikafish`; trang Cài đặt phải ghi "Có sẵn trong app" ở cả hai thẻ. Nút "Đồng ý và tải về" chỉ còn hiện ở bản không có sẵn engine (Claude đã thử nút đó một lần bằng script trước khi kèm engine vào gói: tải thật 81 MB, cài, đấu một nước, gỡ).
- **Hai bản đóng gói đã làm lại** (27/12/2026): `app/dist/FogChess-0.1.0-setup.exe` (235,2 MB, **bản cài đặt có chọn thư mục**, có sẵn Stockfish và Pikafish) và `app/dist/FogChess-0.1.0.AppImage` (248,0 MB). (1) **File cài đặt chưa được chạy thử**: Claude không được ghi ra ngoài thư mục project. Đã kiểm: thư mục app (`win-unpacked`) mở được và cả bốn bot đi được, và 730 file trong file cài đặt trùng từng byte với thư mục đó. User chạy `FogChess-0.1.0-setup.exe` một lần: nó hỏi cài cho ai (để "chỉ mình tôi"), hỏi thư mục cài (mặc định `%LOCALAPPDATA%\Programs\Fog Chess`, 570 MB), tạo lối tắt, trang cuối có ô mở game; SmartScreen sẽ cảnh báo vì file chưa ký ("More info" → "Run anyway"). Nếu cài lỗi thì báo lại. (2) Bản AppImage **chưa mở thử** với ba engine mới (lần 26/12 thử trong máy ảo Ubuntu với engine cũ): cả ba file Linux là bản chính thức, đã kiểm SHA-256 và là file ELF x86-64 có quyền chạy trong gói, nhưng chưa chạy trên Linux thật. Stockfish Linux cần glibc 2.35 (Ubuntu 22.04 trở lên), Pikafish cần glibc 2.38 (Ubuntu 24.04 trở lên): trên Ubuntu 22.04 bot `pikafish` sẽ không có, thẻ trong Cài đặt nói rõ. Nếu trên Ubuntu 24.04 mà bot `fsf`, `stockfish` hay `pikafish` không hiện thì báo lại.
- **Elo trên thẻ của `alphabeta`** (≈ 800, 950, 1500, 1800, 1900) đo lúc máy đang tải 100%, nên mức 3 tới 5 trên máy rảnh mạnh hơn số ghi. Muốn số chuẩn hơn: lúc không dùng máy chạy `cargo run --release -p chess-cli -- elo --bot alphabeta --level 4 --games 80 --start 1800 --seed 24` (mỗi mức 20–70 phút), rồi sửa `LEVEL_ELO` trong `app/src/renderer/src/logic.ts` và bảng ở `docs/rules/bots.md`.
- **Quân "Vệ" thấy ở đâu?** App Kỳ Viện 1.53 trên Android và bản web `kyvien.net/play/` không có quân này (cách kiểm: `docs/roadmap/49-viec-de-lai-cua-47.md`). Cần ảnh chụp, tên màn hình, hay tên game khác; biết luật của nó thì thêm được bằng một file TOML.
- **Roadmap 49, cách hiểu của Claude** (đổi được; `docs/roadmap/49-viec-de-lai-cua-47.md`):
  - Chấp nước: chỉ đi trên nửa bàn của mình, không ăn quân, không chiếu. Ván có máy giúp hay chấp nước không tính hạng.
  - Lịch ôn 1, 3, 7, 16, 35, 90 ngày; "Đường dài" bắt đầu với 10 sức, đạt +1, không đạt −4, xem gợi ý −1.
  - Bài tàn cuộc có gợi ý hay đi lại không đổi hạng nữa (trước đây có đổi).
- **Chơi thử roadmap 49 bằng tay**: nghe hai bản nhạc nền và tiếng của một video xuất ra; nhập vài file XQF, CBL của chính mình; đọc lại tên 121 khai cuộc cờ vua và 14 thế chiếu hết.
- **Roadmap 48, cách hiểu của Claude** (đổi được; `docs/roadmap/48-viec-de-lai-cua-46.md`):
  - Lời nhờ chỉ là lời nhờ: bot bỏ qua khi làm theo mất quá nhiều (hơn khoảng hai Tốt cho quân cần ăn, ba Tốt cho quân phải giữ).
  - Câu đố hai bàn cho người chơi đi cả hai ghế của đội, vì một mình một ghế thì không ép được đồng đội.
- **Chơi thử roadmap 48 bằng tay**: một ván "Hai bàn, hai đội" với bot, bấm vài lời nhờ dưới bàn cờ; một phòng online có đồng đội là người thật; vài câu đố hai bàn ở trang Câu đố.
- **Roadmap 47, cách hiểu của Claude** (đổi được; `docs/roadmap/47-ky-vien-va-pikafish.md`):
  - Pikafish nay có sẵn trong bản đóng gói (27/12/2026); mạng của nó cấm dùng thương mại, xem mục đầu danh sách này.
  - Không chép kho 120 000 ván, khóa học video của Kỳ Viện; bảng xếp hạng tàn cuộc chung hằng tháng thì cần server.
  - Giữ hòa được 30 nước là đạt.
- **Chơi thử roadmap 47 bằng tay**: một ván cờ tướng với Pikafish; xuất một video rồi mở bằng trình xem của máy; đọc lại tên 25 khai cuộc và 12 chủ đề tàn cuộc.
- **Roadmap 46, cách hiểu của Claude** (đổi được; `docs/roadmap/46-viec-de-lai-cua-45.md`):
  - Cờ nửa bàn theo luật phổ biến ở Đài Loan: Tốt ăn được Tướng, Tướng không ăn được Tốt; quân úp không ăn được; 40 nước yên thì hòa.
  - Bughouse đi lần lượt Trắng, Đen, Đỏ, Lam, hai bàn không chạy cùng lúc; bắt được Vua là thắng, không có chiếu. Khách vào phòng đầu tiên là đồng đội của chủ phòng.
  - Thêm bạn không cần người kia đồng ý, nhưng chỉ bạn của mình mới mời được mình vào phòng.
- **Chơi thử roadmap 46 bằng tay**: một ván cờ nửa bàn (thẻ "Cờ úp"), một ván "Hai bàn, hai đội" với ba bot; hai máy ở hai mạng khác nhau: thêm bạn bằng mã, mở phòng có chấp rồi mời.
- **Roadmap 36, cách hiểu của Claude** (đổi được; `docs/roadmap/36-so-hang-quan-moi-ban-va-luong-dia-hinh.md`):
  - Trên bàn của cờ khác, "hàng Tốt" là Tốt, Binh, Lính của cờ đó; chỗ trống phía sau lấp bằng quân cùng cột ở hàng sau, chỗ của Tướng là quân mạnh nhất.
  - Bàn chữ thập 12, 14 và lục giác 11, 13 hai, năm, sáu người vẫn chỉ có 2 hàng: thêm hàng thì hai đội quân chạm nhau. Muốn nhiều hàng hơn thì dùng ba bàn mới.
  - Địa hình "nhiều" là gấp đôi, "ít" là một nửa; vật thể và cổng tối đa 3 mỗi bên. Tắt hết mọi thứ của một cách chơi thì không cho, phải bỏ cách chơi đó.
  - Lượng đã chọn được nhớ cho ván sau, tới khi bấm "Về như thường".
- **Chơi thử roadmap 36 bằng tay**: 4 hàng quân + Hàng Tốt ngẫu nhiên trên `Lục giác 15` và bàn cờ tướng; "Địa hình" tắt đá, nhiều bùn; "Vật thể" 3 bom, 2 cặp cổng; một phòng online có bản đồ tự chỉnh.
- **Roadmap 44, cách hiểu của Claude** (đổi được; `docs/roadmap/44-co-up.md`):
  - Sĩ, Tượng đã lật đi được khắp bàn; Tướng vẫn ở trong cung.
  - Ăn một quân úp thì chỉ người ăn biết đó là quân gì, bên mất quân không được báo.
  - Quân vừa lật mà làm hở Vua của mình thì Vua bị ăn là thua, kể cả ở ván chiếu hết.
- **Roadmap 45, cách hiểu của Claude** (đổi được; `docs/roadmap/45-nhung-gi-con-thieu.md`):
  - Cờ vịt không đi cùng sương, rừng, mai phục: chỗ đặt được vịt sẽ lộ quân bị che.
  - Ván chấp quân hay chấp giờ không tính hạng.
  - Tạm dừng thì che bàn, và chỉ có ở ván trên máy này.
- **Chơi thử roadmap 45 bằng tay**: nghe thử giọng đọc nước đi (e2e không nghe được; phụ thuộc giọng cài trong máy), đọc lại lời 20 bài học, thử một ván Cờ vịt.
- **Chơi thử roadmap 44 bằng tay**: thẻ "Cờ úp", một ván cờ tướng úp và một ván cờ vua úp; cách chơi "Cờ úp" với bàn janggi hay shogi; một phòng online cờ úp.
- **Roadmap 43, cách hiểu của Claude** (đổi được; `docs/roadmap/43-viec-con-lai-6.md`):
  - Nhấc hai Tốt chặn đầu nhau là quyền, không bắt buộc, và không tính là nước đi. Bên chỉ còn Vua có một lượt để ăn nốt quân cuối của bên kia; ăn được thì hòa.
  - Một mùa là một quý theo giờ UTC; điểm không đặt lại.
  - Mặc định ai cũng thách được bạn khi bạn đang mở trang Xếp hạng hay đang tìm trận; đổi trong mục Tài khoản.
- **Chơi thử roadmap 43 bằng tay**: một ván `byzantine`; một ván bàn tròn với "Quân đoàn"; hai máy cùng mở trang "Xếp hạng", một bên bấm "Thách đấu" cạnh tên bên kia.
- **Chỉ user làm được, từ roadmap 42**: tìm trận giữa hai máy ở hai mạng khác nhau (ví dụ wifi và 4G). Hai bên cùng mở trang "Xếp hạng", chọn cùng loại cờ và thời gian, bấm "Tìm trận".
- **Roadmap 42, cách hiểu và giới hạn** (đổi được; `docs/rules/ladder.md`, mục "Giới hạn đã biết"):
  - Không có server nên không có trọng tài: không chặn được một người lập nhiều tài khoản để tự cho điểm, và chủ phòng sửa app thì nhìn xuyên được sương. Muốn chặn hẳn thì phải dựng và nuôi một server.
  - Ghép trận, bảng xếp hạng dựa vào hai broker MQTT công khai (EMQX, HiveMQ); chúng ngừng thì phần này ngừng theo.
  - Phòng mở bằng mã không tính điểm; chỉ 8 loại cờ có thế đầu cố định được xếp hạng.
- **Roadmap 41, cách hiểu của Claude** (đổi được; `docs/roadmap/41-viec-con-lai-5.md`):
  - Trên bàn tròn, "tiến" là đi vào tâm, qua tâm rồi đi ra tới mép đối diện; Tốt phong cấp ở mép đó.
  - Bàn tròn bốn người mỗi bên chỉ có 12 quân, trong đó 4 Tốt, vì mỗi người chỉ có 5 trong 20 múi.
  - Bot `fsf` trong sương không tự chơi mà chấm các bàn `alphabeta` đoán; Elo ghi trên thẻ ở đó là của `alphabeta`.
  - ~~Hai luật của cờ Byzantine chưa có: thắng khi đối thủ chỉ còn Vua; hai Tốt cùng bên chặn nhau thì bị bỏ khỏi bàn.~~ Xong ở roadmap 43.
- **Chỉ user làm được, từ roadmap 41**: ghi điểm FIDE, chess.com hay lichess của mình ở trang Thống kê rồi chơi các ván tính hạng với bot (khoảng 30 ván mỗi mức thì số đo mới dùng được); thử một phòng online giữa hai mạng khác nhau (ví dụ wifi và 4G).
- **Chơi thử roadmap 41 bằng tay**: một ván trên `Bàn tròn 18 múi · 2 người` và một ván trên `Bàn tròn · 4 người`; `circular` hoặc `byzantine`; `fog` với bot `fsf`.
- **Roadmap 40, cách hiểu của Claude** (đổi được; `docs/roadmap/40-viec-con-lai-4.md`):
  - "Vành khuyên" là bàn ô vuông có lỗ ở giữa, không phải bàn tròn thật. Tốt đứng trước lỗ không phong cấp, phải ăn chéo để đi vòng.
  - Quân có kỹ năng, Pháo, Tốt trên bàn Cờ Tư Lệnh không lên xe, tàu, máy bay. Tắc kè, quân lây, quân thu phục và vài loại tương tự vẫn không vào bàn này.
  - Tắt lựa chọn thì cổng dời như trước: 4 chỗ, mỗi 10 ply.
- **Chơi thử roadmap 40 bằng tay**: một ván trên `Vành khuyên 12` và một ván bốn người trên `Kim cương 16`; `scattered-gates` hai lần với seed khác nhau; bàn Cờ Tư Lệnh với "Quân đoàn"; phân tích một ván cờ vua và một ván cờ tướng.
- **Roadmap 39, cách hiểu của Claude** (đổi được; `docs/roadmap/39-viec-con-lai-3.md`):
  - Người xem ván có sương hay mai phục chỉ thấy bản đồ và tới lượt ai, tới khi ván hết hoặc một người chơi bật cho xem; họ nhắn tin thì người chơi không thấy cho tới hết ván. Mục đích: không ai mách nước được.
  - Sông trên bàn Tam Quốc chảy theo chiều nhìn của chủ mỗi nửa bàn, nằm ngay sau lưng Tốt; ở ngã ba giữa bàn thì quân không trôi.
  - Giữa ván trong sương không mở bàn phân tích; thay vào đó gợi ý nêu nhiều nước.
- **Chơi thử roadmap 39 bằng tay**: xếp thế cờ trên bàn lục giác và cho ba người; `red-cliffs` tới khi bờ sông ngập (30 lượt đi); mở phòng `fog` rồi vào xem bằng máy thứ ba.
- **Roadmap 38, cách hiểu của Claude** (đổi được; `docs/roadmap/38-bien-co-tu-lenh-ben-phai.md`): "bên phải" là nhìn từ phía Trắng. Đen ngồi đối diện nên thấy biển bên trái (trước đây ngược lại). Muốn cả hai bên đều thấy biển bên phải thì phải vẽ bàn của Đen lật gương thay vì xoay.
- **Roadmap 37, cách hiểu của Claude** (đổi được; `docs/roadmap/37-quan-khach-va-ban-do-theo-seed.md`):
  - Quân của cờ khác chỉ thế chỗ Bộ binh, Dân quân, Xe tăng, Pháo binh (7 quân mỗi bên); tàu, máy bay, phòng không, công binh, sở chỉ huy và Tư lệnh ở lại.
  - Quân giá tới 350 (Mã, Tượng…) nhẹ như bộ binh, lên được xe, máy bay, tàu; quân nặng hơn thì không.
  - ~~Loại cờ "Quân đoàn" (`legion`) bị từ chối trên bàn này, vì quân nào của họ đó cũng có kỹ năng mà luật hiệp đồng không biết.~~ Xong ở roadmap 40.
- **Chơi thử roadmap 37 bằng tay**: bàn Cờ Tư Lệnh với "Quân tùy biến", rồi với "Hai bên khác quân"; `scattered-cross`, `scattered-hex`, `scattered-quake` hai lần với seed khác nhau.
- **Roadmap 35, cách hiểu của Claude** (đổi được; `docs/roadmap/35-luc-giac-tam-quoc-va-phong.md`):
  - Hòa vì không đủ quân chỉ ở cờ vua thuần (không địa hình, thả quân, luật ghép hay quân lạ); hai Mã với một Vua thì chưa hòa.
  - Bàn lục giác hai người là chiếu hết, trừ khi có sương, mai phục; ván lục giác cũ đã lưu vẫn là bắt vua.
  - Đồng hồ chờ người mất kết nối tối đa 2 phút mỗi người cho cả ván, không hồi lại.
  - Chỉ người mở phòng lưu được ván; khách cũ nhận lại ghế theo tên.
- **Chơi thử roadmap 35 bằng tay**: Cờ Tam Quốc với "Mai phục" + "Rừng"; bàn lục giác hai người với "Quân huyền thuật"; phòng online hai máy: lưu ván, đóng app, mở lại chơi tiếp; rút mạng máy khách khi tới lượt nó để xem đồng hồ đứng lại.
- **Roadmap 34, cách hiểu của Claude** (đổi được; `docs/roadmap/34-ban-do-ngau-nhien-va-luat-khong-dung-nhau.md`):
  - "Đừng đặt giữa bàn" là đừng **chỉ** đặt giữa bàn: ô nào cũng có thể có đồ, kể cả ở giữa. Thứ chặn, giữ hay giết quân không nằm dưới chân quân và không kề Vua lúc bắt đầu; hàng của Vua để trống cho nhập thành.
  - Mỗi bên vẫn có số ô bằng nhau, chỉ chỗ là khác nhau. Bản đồ vẽ tay của biến thể có sẵn giữ nguyên.
  - Hàng quân thêm vào có đủ quân như hàng sau, Hậu ở chỗ của Vua; luôn còn hai hàng trống ở giữa (8×8 tối đa 3 hàng, 16×16 tối đa 7). Từ roadmap 36 có cả trên các loại bàn khác.
  - Hàng Tốt ngẫu nhiên: quân yếu 60–260 điểm, hai bên giống nhau trừ khi bật "Hai bên khác quân".
- **Chơi thử roadmap 34 bằng tay**: "Vật thể" + "Địa hình" vài ván liền, rê chuột lên từng loại ô; 3 hàng quân + Hàng Tốt ngẫu nhiên trên 12×12; mở một ván lưu cũ có địa hình.
- **Roadmap 33, cách hiểu của Claude** (đổi được; `docs/roadmap/33-ban-do-va-ban-cua-co-khac.md`):
  - Sông chảy cùng một hướng ở hai hàng, hướng bốc theo seed; chỗ cạn ở cùng cột hai hàng. Không có sông trên bàn 8 hàng.
  - Janggi trong sương: cách xếp Mã, Tượng là công khai (như ván thật, hai bên thấy nhau dàn quân); điểm chỉ hiện khi hết ván.
  - Bàn Cờ Tư Lệnh: bộ quân, cấm quân, thế cờ chỉ với quân Cờ Tư Lệnh; cấm hết một nhóm (Hải quân…) thì mất nhóm đó không còn là thua.
- **Chơi thử roadmap 33 bằng tay**: ván "Sông" trên bàn 10x10; Cờ Tam Quốc với "Cửa và cần gạt"; `scattered-fog` hai lần với seed khác nhau; janggi + Sương mù; bàn Cờ Tư Lệnh với bộ quân tự xếp và một lượt cấm.
- **Roadmap 32, cách hiểu của Claude** (đổi được; `docs/roadmap/32-viec-con-lai-2.md`):
  - Nhập thành Chess960 viết và bấm là Vua đi vào ô của Xe mình, như lichess và chess.com. Trong sương, đường nhập thành có ô chưa thấy thì chưa nhập thành được.
  - Ván mấy người: điểm phân tích là phần hơn so với trung bình các đối thủ còn trong ván.
- **Chơi thử roadmap 32 bằng tay**: "Xáo hàng sau" với bot rồi nhập thành, "Xáo hàng sau" + "Sương mù", phân tích một ván Cờ Tam Quốc.
- **Roadmap 31, cách hiểu của Claude** (đổi được; `docs/roadmap/31-phong-mang-quan-va-cam-quan.md`):
  - Chủ phòng quyết định khách có tự xếp bộ quân không; không tự xếp thì khách vẫn cấm quân, và cả phòng dùng bộ của chủ phòng.
  - Lượt cấm theo thứ tự màu của ván, Trắng trước (chủ phòng cầm Đen thì cấm sau); bỏ lượt cấm được. Phòng có thế cờ thì không cấm quân, không mang bộ quân (bàn `commander` có từ roadmap 33, chỉ với quân Cờ Tư Lệnh; bàn `kingdoms` có từ roadmap 35).
  - Trước ván không ai thấy bộ quân của người khác; vào ván rồi thì thấy như ván thường (kể cả ván có sương, như roadmap 28).
  - Lượt về của trận hai lượt giữ bộ quân và lệnh cấm; trận mới (đấu lại, khách mới, bắt đầu sớm) thì cấm và xếp lại.
  - Không có giới hạn thời gian cho phần chuẩn bị: ai không chọn thì chủ phòng mời ra.
- **Chơi thử roadmap 31 bằng tay**: mở phòng hai máy với "Mỗi người tự mang" và 2 lượt cấm; phòng bốn người trên bàn chữ thập có bot; một người rời phòng giữa lúc cấm quân.
- **Roadmap 30, cách hiểu của Claude** (đổi được; `docs/roadmap/30-co-tu-lenh-ghep-luat.md`):
  - Bàn Cờ Tư Lệnh chỉ nhận luật không đổi quân; không có kho báu (nó biến quân thành quân khác).
  - Nhóm có Tư lệnh không mai phục và không trốn trong rừng được.
  - Va chạm theo luật mai phục chung: dừng ở ô cuối trước quân ẩn; phát bắn gặp quân ẩn trên đường thì không bắn.
- **Chơi thử roadmap 30 bằng tay**: Cờ Tư Lệnh với Sương mù + Mai phục, với Rừng, với Địa hình + Bẫy; trận hai lượt `commander-total` với bot (lượt về bot có chơi cho tổng điểm không).
- **Roadmap 29, cách hiểu của Claude** (đổi được; `docs/roadmap/29-viec-con-lai.md`):
  - `antichess`: Tốt chỉ phong thành Hậu, Xe, Tượng, Mã (lichess cho phong cả Vua); hết nước là thắng.
  - ~~Nhập ván Chess960: nhập thành từ ô khác ô thường thì báo lỗi.~~ Xong ở roadmap 32.
  - ~~`alphabeta` trong sương với ba người trở lên vẫn chơi như `greedy`.~~ Roadmap 32: tính thêm quân bị ăn lại.
- **Chơi thử roadmap 29 bằng tay**: `antichess` với bot, "Ăn hết để thắng" ghép với "Quân tùy biến", `janggi` với bot Fairy-Stockfish (bỏ lượt khi hơn điểm), dán một ván cờ tướng WXF vào "Nhập PGN/FEN", kéo thanh âm lượng, chạm giữ quân trên màn hình cảm ứng.
- **Roadmap 28, cách hiểu của Claude** (đổi được; `docs/roadmap/28-chuan-bi-van-va-cau-lac-bo.md`):
  - Mức điểm 70, 100, 130, 170% của bộ quân thường; quân mạnh bị giới hạn số con và không đứng ở hàng Tốt.
  - Cả hai bên biết bộ quân lúc đầu của nhau, kể cả ván có sương.
  - ~~Trong phòng online, bộ quân của chủ phòng là bộ của mọi người, và chưa có lượt cấm.~~ Xong ở roadmap 31.
  - Ván tự chọn quân, cấm quân hay thế cờ không tính hạng.
- **Chơi thử roadmap 28 bằng tay**: xếp một bộ quân 130% rồi cấm 2 quân mỗi bên, xếp một thế cờ tướng, cờ tướng với bot Fairy-Stockfish mức 5, "Quân tùy biến" + "Hai bên khác quân", Rush 3 phút, nhắn tin trong phòng với hai máy thật.
- **Roadmap 27, cách hiểu của Claude** (đổi được; `docs/roadmap/27-co-tu-lenh-viec-de-lai.md`):
  - Đầu hàng, hết giờ hay rời phòng thì đối thủ được 200 điểm, bằng bắt Tư lệnh.
  - Hai lượt bằng điểm thì cả trận hòa, không có ván phân định.
  - Trong phòng, khách bỏ ghế và người khác vào thì trận bắt đầu lại từ lượt đi.
  - ~~Bot không biết điểm của lượt đi, nên lượt về nó vẫn chơi như một ván lẻ.~~ Xong ở roadmap 30.
- **Chơi thử roadmap 27 bằng tay**: `commander-total` có đánh dấu "Trận hai lượt đi – về", đấu bot và trong phòng online; `commander-fog` với bot mức 4, 5.
- **Roadmap 26, cách hiểu của Claude** (đổi được; `docs/roadmap/26-luat-thi-dau.md`):
  - Đuổi mãi theo luật Liên đoàn Cờ tướng châu Á; vòng lặp bị xử ở lần thứ ba, không cảnh cáo trước.
  - `janggi`: ván đáng lẽ hòa thì tính điểm; hai bên đồng ý hòa thì vẫn hòa. Không có luật "chênh 30 điểm thì xử thắng" và không có đuổi mãi.
  - Trong sương mỗi người bị xét theo những gì mình thấy; thế cờ lặp lại không làm ván hòa.
  - Ăn Lion ở xa mà trong sương có quân canh thì được phép, và mất Lion.
- **Chơi thử roadmap 26 bằng tay**: `janggi` (chọn cách xếp, bỏ lượt, điểm), `xiangqi-fog`, `chu-shogi-fog`.
- **Roadmap 24, cách hiểu của Claude** (đổi được; `docs/roadmap/24-nhieu-nguoi-va-viec-de-lai.md`):
  - Game không kèm máy chủ TURN; muốn dùng thì khai trong Cài đặt.
  - Elo trên thẻ mức theo thang của Fairy-Stockfish, chưa đo với người.
- **Chơi thử roadmap 24 bằng tay**: trộn hai loại cờ, ván 4 người với 2 người ở máy này (có sương thì có màn che), `janggi` (nút bỏ lượt), `chu-shogi` (Lion đi hai bước), cách chơi "Đất hiểm" và "Cổng dời chỗ", phòng online ba máy, máy chủ TURN thật (e2e chỉ dùng máy chủ giả).
- **Roadmap 25, cách hiểu của Claude** (đổi được; `docs/roadmap/25-tong-luc.md`):
  - Tổng lực tính điểm sau 90 lượt mỗi bên, thay cho 30 phút của tác giả: sửa `max_plies` trong `data/variants/commander-total*.toml`.
  - Sở chỉ huy 0 điểm (bảng của tác giả không nêu), anh hùng bằng quân gốc, bằng điểm thì hòa.
- **Chơi thử roadmap 25 bằng tay**: `commander-total` (nhóm ba quân: chọn hai quân cùng đi), `commander-total-fog`.
- **Roadmap 23, cách hiểu của Claude** (đổi được; `docs/roadmap/23-co-tu-lenh.md`, luật đầy đủ ở `docs/rules/game.md`, mục "Cờ Tư Lệnh"):
  - Thế ban đầu: Pháo ở d3, j3, Cao xạ ở e4, i4, Không quân ở e2, i2 (theo biên bản ván của tác giả). Bộ cờ của bạn xếp khác thì sửa `setup` trong `data/variants/commander-*.toml`.
  - Tư lệnh được đi vào ô đang bị tấn công (và bị bắt): không có "vùng kiểm soát".
  - Trong sương, chủ súng không được báo khi súng của mình bắn rơi máy bay.
- **Chơi thử roadmap 23 bằng tay**: `commander-chess` (chở quân, đổ quân, ném bom), `commander-fog`.
- **Roadmap 22, cách hiểu của Claude** (đổi được; `docs/roadmap/22-tha-quan-va-viec-de-lai.md`, luật đầy đủ ở `docs/rules/game.md`):
  - Thả quân trong sương: chỉ vào ô đang thấy; không biết tay đối thủ. Thả trúng quân mai phục thì quân ở lại trong tay, quân kia lộ ra, mất lượt.
  - Crazyhouse: Tốt thả ở hàng 2 vẫn đi được hai ô; Xe thả ở góc không nhập thành được.
  - Benedict: chỉ quân vừa đi làm đổi phe, quân đổi phe không kéo theo quân khác; làm Vua đổi phe là thắng.
- **Chơi thử roadmap 22 bằng tay**: `crazyhouse` (bấm hoặc kéo quân trong tay), `shogi`, `draughts-10`, `benedict`, cách chơi "Thả quân" ghép với Sương mù.
- **Roadmap 21, cách hiểu của Claude** (đổi được; `docs/roadmap/21-quan-va-luat-moi-2.md`, luật đầy đủ ở `docs/rules/pieces.md` và `docs/rules/game.md`):
  - Tái sinh (Circe): về ô xuất phát cùng loại gần nhất theo cột rồi theo hàng; không tái sinh lên ô quân vừa đi đứng; chỉ bắt vua. (Từ roadmap 22 quân tái sinh coi như chưa đi, như luật gốc.)
  - Chiếu n lần: chỉ ván không sương, không mai phục; thắng ngay khi đủ n lần, kể cả khi lần chiếu đó cũng là chiếu hết.
  - Lũy tiến tối đa 8 nước mỗi lượt; cách chơi `progressive` dùng 5.
  - Đẩy lùi: ô phía sau có quân bị che thì quân bị ăn chết thay vì bị đẩy (bên đi đoán được có gì ở đó, như hộ vệ trong sương). Nước kiểu Mã không đẩy.
  - Tắc kè là bản đơn giản: chỉ mượn cách ăn của loại quân địch nó thấy bằng luật riêng.
  - Đổi phe khi ăn: quân royal không đổi phe; ăn phụ không đổi phe.
  - Tên, giá trị, biểu tượng của 38 quân mới và bố cục 9 biến thể mới là ước lượng của Claude.
- **Chơi thử roadmap 21 bằng tay**: `ultima` (Phối hợp, Nhảy dài, Tắc kè), `three-check` (huy hiệu số lần chiếu), `monster`, `progressive`, `smoke-fog` (quân kề Kỵ sĩ khói bị che), cách chơi "Tái sinh" ghép với loại cờ "Quân đoàn".
- **Roadmap 20, cách hiểu của Claude** (đổi được; `docs/roadmap/20-quan-va-luat-moi.md`, luật đầy đủ ở `docs/rules/pieces.md` và `docs/rules/game.md`):
  - Tuyệt chủng: phong cấp Tốt cuối cùng cũng là mất loại Tốt (như luật gốc); vua là một loại như mọi loại khác.
  - Hai nước mỗi lượt (Marseillais): lượt đầu của Trắng chỉ một nước; bắt tốt qua đường chỉ ngay sau nước đi hai ô; nước bị quân ẩn chặn vẫn tính là một nước của lượt; nước thứ hai ăn vua thì thắng.
  - Thu phục: quân bị thu phục đổi phe và đứng ở ô quân thu phục vừa rời, không tính là chết; quân nổ, hồi sinh hay làm chết theo (như Zealot) bị ăn như thường, không theo phe; vua không bị thu phục.
  - Hộ vệ hay thánh địa ở trong sương chặn ăn phụ (rút lui, kẹp) im lặng: nước vẫn đi, chỉ quân đó không bị ăn.
  - Ẩn thân: bị che ở mọi ô như quân trong rừng; đối thủ chỉ thấy khi một quân của họ đứng trong tầm dò (kề nó, hoặc xa hơn với quân `detect`); quân royal không ẩn thân được.
  - Tên, giá trị, biểu tượng của 46 quân mới và bố cục 7 biến thể mới là ước lượng của Claude.
- **Chơi thử roadmap 20 bằng tay**: `marseillais` (hai nước mỗi lượt, dòng trạng thái "đi thêm 1 nước nữa"), `shadows-fog` (quân ẩn thân hiện ra khi đứng kề), `arcana` (quân kiểu Ultima), cách chơi "Xáo hàng sau".
- **Cờ Tam Quốc, cách hiểu của Claude, nên xem lại trước tiên** (Claude không xem được video; bảng đầy đủ ở `docs/roadmap/19-co-tam-quoc.md`): Cờ hiệu đặt ở c3, g3; **Tốt đứng ngay trên bờ sông** (hàng 5 của mỗi nửa) nên tốt chạm tốt nước bên cạnh từ nước đầu và tốt cột giữa ăn được cả hai nước kia (muốn xếp như cờ tướng thì đổi hàng `setup` trong `data/variants/three-kingdoms*.toml`); chỉ cột giữa qua sông rẽ được hai đường; không có luật hai Tướng đối mặt; "chiếu dây chuyền" không có luật riêng (bắt Chúa công là thắng); quân thu phục đổi màu ngay, đứng nguyên chỗ. Nếu video có luật khác, user ghi lại để Claude sửa.
- **Roadmap 17 và 18, cách hiểu của Claude** (đổi được; `docs/roadmap/17-van-dau-nang-cao.md`, `18-chon-van-nhieu-lop.md`): phân tích và bàn phân tích mở được ngay trong ván đấu bot không sương (ngoài ra chỉ sau ván); ngưỡng nhận xét 50/100/300 centipawn; ván nhập dùng bot và mức trong cài đặt, không nói biến thể thì là cờ vua chuẩn; Rừng là cách chơi riêng và kéo theo Sương mù; tổ hợp chiếu hết trừ khi có phần cần bắt vua; địa hình của các cách chơi cộng lại (tối đa 50%).
- **Chơi thử roadmap 17–19 bằng tay**: tiếng của lời xin đi lại, cảm giác của bàn Tam Quốc (cỡ quân, đường kẻ trên màn hình nhỏ), tốc độ phân tích một ván dài (mỗi thế 40 000 nút; ván 80 lượt khoảng 81 lần tìm kiếm).

- **Roadmap 16, cách hiểu của Claude** (đổi được; bảng đầy đủ ở `docs/roadmap/16-tinh-nang-co-ban.md`): bot nhận hòa khi nó kém từ 150 trở lên theo những quân nó thấy, chỉ còn vua, hoặc ván không sương quá 80 ply mà chênh không quá 50; mức 6 không bao giờ nhận; mỗi lượt đề nghị một lần. Đi lại chỉ với bot, không giới hạn, rút được cả đầu hàng; gợi ý không giới hạn, chỉ biết những gì người chơi thấy. Premove xếp hàng nhiều nước như chess.com (17/12/2026), chỉ ván hai người. Âm thanh tự tổng hợp, bật mặc định, chưa có thanh âm lượng. Chuột phải như chess.com (17/12/2026): bấm ô tô đỏ, kéo mũi tên cam; Shift xanh lá, Alt xanh dương, Ctrl đổi đỏ ↔ cam. Ô có quân ăn được tô đỏ khi chọn quân. PGN viết theo những gì người chép biết (nước bị che là "?"). Phần "chưa làm" của roadmap 16 (đi lại online, phân tích, hòa nhiều người, nhập PGN/FEN) đã làm ở roadmap 17.
- **Chơi thử roadmap 16 bằng tay**: âm thanh không kiểm được bằng e2e (chỉ kiểm không lỗi); nên nghe thử tiếng đi quân, ăn quân, chiếu, hết ván, sắp hết giờ.

- **Roadmap 15, cách hiểu của Claude** (đổi được; bảng "Đã làm" và "Để lại" ở `docs/roadmap/15-nhieu-nguoi-choi.md`): phòng nhiều khách, đồng hồ cho hơn hai người đã làm ở roadmap 24; quân tùy biến không chơi trên bàn lục giác; bàn lục giác dùng bộ quân kiểu Gliński (tốt không bắt qua đường), bàn 3 và 6 người dùng bộ quân nhỏ (vua, xe, mã, tượng, 5 tốt); bàn chữ thập dùng hàng sau cờ vua; ván không còn người thật nào thì được phân xử theo vật chất; chưa có bàn kim cương, bát giác, vành khuyên.
- **Roadmap 14, cách hiểu của Claude** (đổi được; bảng đầy đủ ở `docs/roadmap/14-che-do-choi.md`): Elo của các mức nay là số đo (roadmap 24); mức 6 "Bất công" bỏ qua bot đã chọn, trong sương dùng bot nhìn xuyên sương, ngoài sương dùng `fsf` mức 5 hoặc `alphabeta` 3 s/nước; thẻ mức 6 chỉ ghi "Không nương tay, cũng chẳng công bằng" và Elo "???"; chế độ có sương, mai phục, vật thể thắng bằng bắt vua (core chưa cho chiếu hết đi cùng chúng); quân tùy biến bốc trong khoảng 3/5 tới 3/2 giá trị quân cũ, hai bên cùng bộ; bản đồ chỉ đặt giữa bàn, đối xứng gương.
- **Roadmap 13, cách hiểu của Claude** (đổi được; `docs/roadmap/13-thu-vien-va-huong-dan.md`): "model như cờ vua" là hình quân kiểu Staunton tự vẽ bằng SVG, không lấy hình từ game gốc nào (kể cả game roguelike); cờ tướng, janggi, shogi giữ hình truyền thống.

- **Roadmap 10 và 11, cách hiểu của Claude** (đổi được; bảng đầy đủ ở `docs/roadmap/10-co-che-moi.md` và `11-quan-moi.md`): dòng chảy chỉ trôi quân của bên vừa đi; rừng không che vua, và quân trong rừng bị đụng phải vẫn bị che nếu không ai dò ra; kho báu, cửa và ô do quân để lại là thay đổi bản đồ công khai, kể cả trong sương; `atomic` giết cả tốt (khác lichess); đích xét bên vừa đi trước, và ở `checkmate` xét trước chiếu hết; `checkers-10` có Vua (bắt buộc ăn và ăn liên tiếp đã thêm ở roadmap 12); `bowman` không phong cấp; `totem`, `scarecrow` chưa có trong biến thể nào.

- **Roadmap 12, cách hiểu của Claude** (đổi được; bảng ở `docs/roadmap/12-luat-co-dam.md`): nhiều cách ăn thì chọn tùy ý (không có luật "phải ăn nhiều quân nhất"); Vua cờ vua cũng bị bắt buộc ăn; quân bị ăn biến mất ngay sau từng bước nhảy; quân đam lên hàng cuối giữa chuỗi thì thành Đam vương và hết lượt (luật cờ đam Anh); chuỗi chỉ nối các nước `jump`. Cờ đam không Vua (thắng khi đối thủ hết quân/hết nước) chưa làm, ghi ở "Ý tưởng chưa xếp lịch".

- **Thử online với một người ở máy khác** (chỉ user làm được): e2e đã chạy hai app trên cùng một máy, cả qua broker giả lẫn broker công khai thật, kể cả relay (app khách bị tắt UDP), nhưng chưa thử hai mạng khác nhau. Hai máy không nối thẳng được thì ván tự đi qua relay (chậm hơn, khoảng 15 giây chờ lúc vào phòng); muốn nối thẳng thì dùng chung Radmin VPN theo hướng dẫn trong app (mục "Không vào được phòng?") hoặc `README.md`, mục "Chơi online". Cách Claude hiểu yêu cầu relay (không tự chuyển giữa ván, chủ phòng không được báo): cuối `docs/history/07-online.md`.
- **Roadmap 06 và 07, cách hiểu của Claude** (đổi được, chi tiết ở cuối `docs/history/06-ui.md` và `docs/history/07-online.md`):
  - "Giống chess.com" hiểu là bố cục, màu bàn, kiểu nút và thanh người chơi; bộ quân là SVG tự vẽ (không dùng bộ quân của chess.com). 172 quân nhập vẫn là token chữ (đĩa cờ tướng, quân shogi, huy hiệu).
  - 5 mức: Mới học, Dễ, Vừa, Khó, Rất khó; mặc định mức 4. Mức 1 thua `greedy` trong sương (42%).
  - Đồng hồ: lượt đầu của Trắng không tính giờ; thời gian bot nghĩ tính vào đồng hồ của bot; đồng hồ online không dừng khi khách mất kết nối.
  - Đầu hàng bấm hai lần; ván online không lưu được; rời phòng giữa ván là thua; không người xem; đấu lại đổi màu.
  - Hai broker công khai EMQX và HiveMQ (kế hoạch ban đầu có ghi cả Mosquitto; bản cài chỉ dùng hai broker này, thêm broker khác ở `DEFAULT_SIGNAL` trong `app/src/main/online.ts`); mã phòng 6 ký tự.
  - Người chạy máy tạo phòng về lý thuyết đọc được sương bằng cách sửa app (không có server trung lập).

- **Phát hành bản đóng gói có Fairy-Stockfish** (roadmap 05): `app/dist/FogChess-0.1.0-setup.exe` (bản cài đặt từ 27/12/2026) chứa binary Fairy-Stockfish (GPL-3) cùng `Copying.txt` và `SOURCE.txt` (link mã nguồn đúng phiên bản). Đưa file này cho người khác là phân phối lại phần mềm GPL: giữ nguyên hai file đó. Claude không phải luật sư; nếu định phát hành công khai hay bán thì user nên tự xem lại điều khoản GPL-3. Không muốn kèm FSF thì bỏ mục `engines/fairy-stockfish` trong `app/electron-builder.yml` và bước `ensureFsf` trong `scripts/dist.mjs`; app vẫn chạy, chỉ thiếu bot `fsf`.
- **Roadmap 05, cách hiểu của Claude** (đổi được, chi tiết ở `docs/history/05-fairy-stockfish.md`, mục cuối):
  - `fsf` ở mức 4 (mặc định) nghĩ 500 ms mỗi nước ở sức mạnh tối đa; mức thấp hơn dùng `Skill Level` (roadmap 06).
  - `fsf` đứng cuối danh sách, `alphabeta` vẫn là bot mặc định; `fsf` bị làm mờ (không ẩn) ở biến thể nó không chơi.
  - Engine lỗi giữa ván thì `alphabeta` chơi nốt, giao diện không báo.
  - Chưa dùng FSF bên trong các lần đoán của bot trong sương (lý do ở `docs/rules/fsf.md`, mục "Chưa làm").

- **Roadmap 04, cách hiểu của Claude** (đổi được, chi tiết ở `docs/history/04-ky-nang.md`, mục cuối):
  - Blinker dịch chuyển tới ô trống và ăn bằng bước Vua, nên quân địch nhìn thấy ở xa không bị ăn bằng dịch chuyển. Trong sương, ô không thấy coi là trống: dịch chuyển vào mà gặp quân địch thì ăn luôn; gặp Vua hay Undying khuất thì nước bị chặn và lộ quân đó. Blinker thấy 8 ô kề.
  - Bom nổ khi quân dừng trên ô, không nổ khi trượt qua. Bán kính 1, xóa mọi quân kể cả quân vừa tới, Vua và Undying (sửa 15/12/2026 theo game gốc), trừ quân `bomb_proof` (Zealot); nổ công khai. Hai Vua cùng nổ thì người đi thắng.
  - Mimic đi như Vua khi chưa có nước của địch, khi không thấy nước đó, hoặc khi quân địch vừa đi là Mimic, Doppel, Blinker hay Wraith.
  - Biến đổi xét theo thứ tự: lây nhiễm, rồi phong cấp thường, rồi phong cấp khi ăn, rồi đổi dạng.
  - Quân nhiều bước, quân bắt chước và bom chỉ dùng với luật bắt vua.
  - Đối thủ biết có lượt dở (vẫn chưa tới lượt mình) nhưng không biết quân nào.
  - Tên, giá trị của 12 quân mới và bố cục `chaos-10`, `chaos-fog`.
- **Roadmap 03, cách hiểu của Claude** (đổi được, chi tiết ở `docs/history/03-bot-trong-suong.md`, mục cuối):
  - `lost` chỉ nêu ô, không nêu quân nào ăn; gồm cả quân bị bom nổ do nước của địch.
  - Lúc đầu bot biết vị trí mọi quân địch (thế ban đầu công khai). Quân địch biến mất khỏi ô đang thấy được coi là đã đi vào sương, kể cả ở biến thể có mai phục.
  - Hằng số của bot chỉnh theo kết quả đấu `greedy`. Chưa làm bot nhìn xuyên sương (`OmniscientBrain`) và hướng Obscuro.
- **Phép có mục tiêu và hồi chiêu** (thiết kế gốc của 04) chưa làm vì user chốt không cần hồi chiêu (Q6). Muốn có thì cần một roadmap mới.

- **Đủ quân của game roguelike, cách hiểu của Claude** (15/12/2026, đổi được bằng dữ liệu; chi tiết ở `docs/history/quan-game-khac.md` và `docs/rules/pieces.md`, mục "Quân lấy từ game khác"):
  - 57/57 quân có quân tương ứng (7 tên trước đây chưa rõ cách đi đã có luật từ log của game). Tên riêng của Fog Chess cho 24 quân mới; giá trị là ước lượng.
  - Còn khác gốc: Mimic chưa có nước địch thì đi như Vua; quân bắt chước không mượn quân dịch chuyển (cả Wraith) hay quân bắt chước; một bên bị đóng băng hết thì hòa; đồ vật, bùa không phải quân; Recruiter đang ẩn để lại quân cũng ẩn (có thể vượt `max_hidden`); hồi sinh đè quân địch không thấy ở ô hồi sinh; trong sương Basilisk/Heir mình không thấy làm nước bị chặn khi gửi (mất lượt, lộ quân đó); nổ giết mọi quân trong bán kính, kể cả Undying và Vua.
  - Reaver, Whirlwind nay **phải** đi thêm sau khi ăn, chỉ một lần mỗi lượt (trước: được dừng, ăn bao nhiêu đi bấy nhiêu); Raider nay là một nước đi vòng qua ô trống (trước: 3 nước bước, ăn giữa đường; cách đó giờ là Marauder). Các ván lưu cũ có lượt kiểu cũ có thể không nạp lại được.
  - Bố cục `dungeon-12` (Wraith ăn được ngay nước đầu, Basilisk đóng băng 5 quân) và `dungeon-fog`.
  - Bot `alphabeta` yếu ở `dungeon-fog` (70%): **đã sửa ngày 16/12/2026**, nay 97,5%. Hai luật mới của bot trong sương (phạt 2% mỗi lần đi lại một nước từ cùng một cảnh; tin có quân địch ở ô chặn nước) áp dụng cho mọi biến thể sương; đổi được, chi tiết ở `docs/history/quan-game-khac.md`, phần 16/12/2026. Còn một ván `mega-16` hòa vì hết 800 ply, chưa xem kỹ. Perft `standard` d5 đo lại: 11,3 s khi máy bận, không chậm đi.
- Quân của Musketeer chess (Fortress, Spider…) chưa thêm vì không đọc được luật.
- **Quân từ game khác, cách hiểu của Claude** (đổi được bằng dữ liệu, xem `docs/history/quan-game-khac.md`): Trebuchet nhảy tới mọi ô trong cột; Sentinel chỉ ăn, không đi; Marcher không bị bắt qua đường; tên và giá trị các quân `rogue`; bố cục `mythic-fog`, `bestiary-12`.

- **Commit**: repo chưa có commit nào (Claude không commit). `Cargo.lock`, `app/package-lock.json`, `rust-toolchain.toml` và thư mục `.claude/rules/` cần được commit cùng.
- **Chơi thử bằng tay**: `npm run dev`, hoặc cài bằng `app/dist/FogChess-0.1.0-setup.exe` rồi mở game (SmartScreen sẽ cảnh báo lần đầu; Windows Firewall có thể hỏi quyền mạng khi tạo phòng online lần đầu). Nên thử kéo thả, phong cấp, đồng hồ, lưu/tải ván, tiếng Anh, chơi online với bạn, `rocks-fog` (cổng), `quake-fog` (địa hình đổi ở nước thứ 7), `mega-16`, `xiangqi`, `chaos-10` (kỹ năng, bom, nút "Dừng lượt"), `dungeon-12` và `dungeon-fog` (quân hầm ngục). `npm run dev` chưa được kiểm vì cửa sổ không tự đóng; bản đóng gói từ 26/12/2026 được `npm run dist` mở thử tự động ở thư mục `win-unpacked` (menu, host, một nước của `alphabeta` và của Fairy-Stockfish), còn chính file portable (bước tự giải nén vào `%TEMP%`) thì chưa.
- **Roadmap 08, những cách hiểu của Claude** (đổi được bằng dữ liệu, xem `docs/roadmap/08-ban-do.md`): Mage xuyên đá nhưng không đậu, Scout không vượt được vật cản; quân bị đẩy lùi về phía nhà khi có nhiều ô gần bằng nhau; bố cục và tên các biến thể mới; giá trị (`value`) của quân nhập là ước lượng.
- **Khác luật gốc của các hệ cờ nhập về** (xem "Chưa cài" ở `docs/rules/pieces.md`): `shogi-lite` không thả quân (shogi đủ luật là `shogi`, từ roadmap 22); Lion và Pháo janggi đã đúng luật từ roadmap 24; `janggi` chưa tính điểm khi hòa; hết nước ở cờ tướng, shogi, shatranj là thua từ roadmap 20 (`stalemate_loses`).
- **Hình quân**: từ roadmap 13 mọi quân ngoài cờ tướng, janggi, shogi có hình kiểu Staunton tự vẽ (`app/src/renderer/src/PieceArt.tsx`, biểu tượng chọn bằng field `icon`); muốn phong cách khác thì user chọn.
- **Mai phục, ba cách hiểu của Claude** (đổi được, xem cuối `docs/roadmap/09-mai-phuc.md`): quân ẩn đi mà vẫn ẩn; mỗi bên 1 quân ẩn ở `ambush-fog`; Scout đi tối đa 2 ô, dò 2 ô, giá trị 250.
- **Bản Linux**: `app/dist/FogChess-0.1.0.AppImage` nay build được ngay trên Windows (`npm run dist -- --linux`). Bản này mới chạy thử trong máy ảo Ubuntu 24.04 (giả lập phần mềm), **chưa chạy trên máy Ubuntu thật**: user chép sang máy Ubuntu, `chmod +x` rồi mở; nếu có gì lạ thì báo lại kèm dòng lỗi ở terminal. File tạm của lần thử (QEMU, ảnh Ubuntu, đĩa máy ảo, khoảng 3,2 GB) còn ở `C:\Users\ADMIN\AppData\Local\Temp\claude\s\448243804332\scratchpad`: nằm ngoài project nên Claude không tự xóa; user xóa được bất cứ lúc nào.
- Ghi chú: mở terminal mới thì `cargo` mới có trong `PATH` (cần khi tự gõ `cargo …`; các lệnh `npm run …` không cần).
