# Fog Chess

Cờ vua chơi offline với bot, có **sương mù** (bạn chỉ thấy những ô quân mình đi tới được), **mai phục** (tốn một nước để giấu một quân khỏi mắt đối thủ), **bản đồ** (đá, sông, tường, vực, rừng che quân, tháp canh, thánh địa, bùn, dòng chảy, kho báu, cần gạt và cửa, cổng dịch chuyển một chiều, hai chiều và dời chỗ, ô bẫy, băng nứt dưới chân quân, địa hình đổi giữa ván), luật thắng khác (vua đồi, đua sang bên kia, cờ nguyên tử, tuyệt chủng, hết nước là thua, ba lần chiếu), luật đặc biệt (hai nước mỗi lượt kiểu Marseillais, cờ Quái vật, cờ lũy tiến, cờ súng trường, xáo hàng sau kiểu Chess960, Knightmate, Andernach đổi phe khi ăn, Circe quân bị ăn sống lại, Benedict không ăn mà làm quân đổi phe), **thả quân** (shogi đủ luật, crazyhouse, cả trong sương), cờ đam (có Vua, quốc tế 10x10, Anh 8x8), **janggi** và **chu shogi** (Lion đi hai bước mỗi lượt), **Cờ Tam Quốc** (cờ tướng ba người: Thục, Ngụy, Ngô), **Cờ Tư Lệnh** Việt Nam (hải, lục, không quân trên bàn 11x12 có biển và sông, cả bản trong sương) và **412 quân** khai báo bằng file dữ liệu: quân cờ vua, cờ tướng, janggi, shogi, makruk, các thế cờ cổ (shatranj, courier, Tamerlane), fairy chess (Griffon, Manticore…), quân lấy cảm hứng từ các game cờ roguelike, 48 quân riêng của game (Dragon, Mage, Hoàng đế, Thợ xây, Ma cà rồng…), 45 quân huyền thuật (ẩn thân, rút lui, kẹp, tê liệt, hộ vệ, thu phục…), 44 quân cho bàn lục giác (tiên, huyền thuật, quân đoàn, phương Đông) và 38 quân đoàn (áp sát, phối hợp, nhảy dài ăn nhiều quân, tắc kè, đẩy lùi, màn khói…).

- Chạy trên **Windows, Linux, macOS, Android** và **iOS** (hai bản của Apple xem mục [Đóng gói](#đóng-gói): cách mở, và phần còn phải làm).
- Lõi luật và bot viết bằng **Rust**.
- Giao diện là **React + TypeScript**, chạy trong **Electron** trên máy tính và **Capacitor** trên điện thoại.
- App chạy Rust như một process riêng (`chess-host`) và trao đổi bằng JSON qua stdin/stdout (trên iOS: một luồng trong app).

Mở app là menu chính (Chơi với máy, Phiêu lưu, Chơi online, Nhập PGN/FEN, Ván đã lưu, Thư viện quân, Hướng dẫn, Cài đặt). Trong ván có những thứ một game cờ thường có: đồng hồ (cộng giây, trễ, byoyomi, chấp giờ, tạm dừng), lưu và tải ván, **ván dở tự lưu** để mở lại khi vào app, đi lại và gợi ý (khi chơi với bot; trong phòng online thì xin đi lại), đề nghị hòa (cả ván nhiều người), xem lại từng nước, **phân tích sau ván** (chấm từng nước, nước nên đi; ván mấy người cũng được) và **bàn phân tích** để thử nước khác, **nhập PGN/FEN** để mở ván, rê chuột lên một quân để xem nó đi thế nào (phím `i` mở thẻ quân đầy đủ), premove xếp hàng nhiều nước (chuột phải để hủy), mũi tên và tô màu ô bằng chuột phải như chess.com, ô có quân ăn được tô đỏ khi chọn quân, xoay bàn, âm thanh, chép PGN, phím tắt (←/→ xem lại, F xoay bàn, Esc bỏ chọn) và trang Cài đặt (màu bàn, tọa độ, hiệu ứng, tự phong Hậu…). Gợi ý nêu tới ba nước, mỗi nước kèm khả năng thắng. Gợi ý và xem lại ván trong sương chỉ dùng những gì bạn đã thấy.

Bấm một thẻ là chơi được ngay cờ vua, cờ tướng, cờ úp (cả cờ nửa bàn), bughouse bốn người, shogi, janggi, makruk, cờ cổ, cờ đam, Cờ Tư Lệnh hay Cờ Tam Quốc. Trước khi vào ván còn có thể:

- **xếp bộ quân của mình** trong một mức điểm (mỗi quân có giá theo sức), bot chơi cùng bộ, bộ ngẫu nhiên hay quân thường;
- **cấm quân** lần lượt với đối thủ, quân bị cấm trong bộ thì phải đổi;
- **xếp một thế cờ** bất kỳ rồi chơi tiếp từ đó, trên bàn nào cũng được, kể cả bàn lục giác và ván nhiều người;
- cho **hai bên bốc quân khác nhau**;
- **chấp quân** hay chấp giờ khi hai bên không ngang sức, cả trong phòng online; cờ tướng và cờ vua chấp được cả **nước đi trước**;
- nhờ **máy gợi ý mọi nước**, hay đi thay;
- để **hai bot đấu nhau** rồi ngồi xem.

Ngoài ván cờ có **25 bài học** cho người mới (quân cờ, luật, chiếu hết, cờ tướng, sương mù), câu đố (tính hạng, mỗi ngày một câu, Rush), luyện tàn cuộc và tọa độ, xem lại ván với độ chính xác và đồ thị lợi thế, **học từ nước sai** của chính mình, tên khai cuộc, hạng theo từng loại cờ, thống kê (có cả phép đo bot mạnh bao nhiêu theo thang FIDE, chess.com hay lichess, khi bạn ghi điểm của mình), thành tích, nhắn tin trong phòng online. Tất cả nằm trên máy bạn, không cần tài khoản.

**Phiêu lưu** là phần chơi một mình kiểu roguelike: bạn dẫn một đội quân qua chuỗi trận đánh với bot, giữa các trận có cửa hàng, trại nghỉ, sự kiện và kho báu. Đội quân lớn dần; **di vật** cho lợi thế suốt hành trình, **thuốc** dùng một lần ngay trên bàn cờ thay cho một nước đi (sét đánh, tường đá, gọi viện binh, thu phục quân địch…), **trang bị** cho từng quân thêm kỹ năng, **dấu ấn** khắc lên quân cho nó thêm sức mạnh hay trả vàng sau mỗi trận thắng. Trên đường đi còn có chặng **thử thách** (một trận ngắn có mục tiêu riêng như "ăn ba quân trong mười hai lượt", đạt thì có thưởng, không đạt không mất gì), chặng **cờ thế** (giải một câu đố để lấy thưởng) và **thuốc uống** dùng ngay giữa hai trận. Có hai mươi chế độ: Leo tháp, Đột kích, Tháp sương mù, Sinh tử, Vô tận, Săn trùm, Đấu trường tuyển quân, Thủ thành, Hội tộc (gom tộc hệ, ghép ba quân giống nhau thành một quân mạnh hơn), Thử thách hằng ngày, và mười chế độ thêm sau: Chớp nhoáng (mỗi trận có hạn lượt), Hỗn chiến (trận nào cũng ba đạo quân), Đại chiến trường (bàn rộng, địch ba hàng), Biệt đội (đội năm quân), Cờ tự hành (bạn tuyển và xếp quân, quân tự đánh), Loạn thế (mỗi trận một luật lạ), Giải đấu (bảng điểm với năm kỳ thủ), Canh bạc (nâng cược trước trận), Thử thách tuần và Võ đài tinh nhuệ. Mỗi chế độ có **bậc thử thách** mở dần, mỗi bậc thêm một lời nguyền và thêm điểm; hành trình kết thúc cho **tinh thạch** để mua **thiên phú** dùng cho mọi hành trình sau; mỗi ngày có ba nhiệm vụ, và nhật ký giữ các hành trình gần nhất. Gần như chế độ nào cũng chơi **vô tận** được, chọn từ đầu hay sau khi thắng: hạ trùm cuối thì đi tiếp, kẻ địch mạnh dần, kỷ lục tính riêng. Vài kẻ địch mang thuốc và dùng nó, vài trùm đánh theo luật riêng; có đấu trường rộng tới 12x12 và trận ba đạo quân. Một chế độ và hai đội quân mở khóa dần theo kỷ lục. Luật: [docs/rules/quest.md](docs/rules/quest.md), [docs/rules/quest-modes.md](docs/rules/quest-modes.md).

**Tộc và hệ** như ở các game cờ tự hành: mỗi quân thuộc một tộc (Vương quốc, Long tộc, Vong linh…) và một hệ (Kỵ binh, Pháp sư, Sát thủ…). Đội quân có đủ số loại quân khác nhau của một tộc hay hệ thì kích mốc, và các quân đó mạnh lên suốt ván: bước thêm được, chết thì trở lại một lần, ăn quân rồi thì lên cấp… Có ở mọi trận Phiêu lưu (cả kẻ địch cũng kích mốc) và là cách chơi "Tộc hệ" của ván ghép, trên mọi bàn; bàn lục giác, Tam Quốc và Cờ Tư Lệnh có mốc riêng. Mốc hiện có: [docs/rules/synergy.md](docs/rules/synergy.md).

Có bốn luật thắng, chọn theo biến thể:

- `capture_royal` (các biến thể có sương, `open`, `bestiary-12`): **bắt được vua đối thủ thì thắng**, không có chiếu.
- `checkmate` (`standard`, `xiangqi`, `janggi`, `shogi`, `minishogi`, `shogi-lite`, `crazyhouse`, `capablanca`, `shatranj`, `makruk`, `courier`…): có chiếu, chiếu hết, hòa do hết nước, luật 50 nước và lặp thế 3 lần (shogi: 4 lần). Cờ vua mà hai bên không còn đủ quân để chiếu hết (Vua với Vua, thêm một Mã hay một Tượng) thì hòa ngay. Ở cờ tướng, janggi và shogi bên **chiếu mãi** thì thua; ở cờ tướng **đuổi mãi** một quân cũng thua (theo luật thi đấu châu Á). Cờ tướng sương mù và Cờ Tam Quốc cũng có hai luật này; trong sương mỗi người chỉ bị xét theo những gì mình thấy.
- `capture_all` (cờ đam `draughts-10`, `checkers`, cờ nửa bàn `banqi`): không có vua, **ăn hết quân đối thủ** hoặc để họ hết nước đi thì thắng.
- `lose_all` (`antichess`, cách chơi "Ăn hết để thắng"): cờ ngược, Vua là quân thường, có nước ăn thì phải ăn, **mất hết quân** hoặc hết nước đi thì thắng.

Cờ tướng, shogi và shatranj thì hết nước là thua, như luật gốc. Biến thể còn có thể bật thêm luật: tuyệt chủng (mất hết một loại quân là thua), nhiều nước mỗi lượt (cùng số cho hai bên, mỗi bên một số như cờ Quái vật, hay tăng dần như cờ lũy tiến), súng trường (ăn mà quân đứng yên), đổi phe khi ăn (Andernach), quân bị ăn sống lại ở ô xuất phát (Circe), chiếu đủ n lần là thắng.

Nhập thành và bắt tốt qua đường có ở mọi biến thể dùng vua, xe, tốt của cờ vua; vua, xe, tốt của cờ cổ (`shatranj`, `makruk`, `courier`) và quân cờ tướng thì không. Ván "Xáo hàng sau" và ván nhập từ thế Chess960 nhập thành theo luật Chess960: bấm Vua rồi bấm Xe của mình. Phong cấp theo luật của từng loại tốt.

| Biến thể | Mô tả |
|---|---|
| `standard` | Cờ vua chuẩn, không sương |
| `xiangqi-facedown`, `standard-facedown` | Cờ úp (cờ tướng, cờ vua): quân xáo rồi đặt úp, đi như quân vốn đứng ở ô đó, đi xong nước đầu mới lật. Mọi cờ khác thì chọn cách chơi "Cờ úp" |
| `banqi` | Cờ nửa bàn: 32 quân cờ tướng xáo chung và úp trên nửa bàn, mỗi lượt lật hay đi một quân, ăn theo bậc |
| `bughouse` | Bốn người, hai đội, hai bàn cờ vua: quân bạn ăn được sang tay đồng đội để thả |
| `racing-kings` | Đua Vua: không ai được chiếu, Vua tới hàng 8 trước thì thắng |
| `horde` | Bầy Tốt: 36 Tốt không Vua đấu đội quân thường |
| `duck` | Cờ vịt: đi xong thì dời con vịt tới một ô trống để chắn đường. Mọi loại cờ hai người khác thì chọn cách chơi "Con vịt" |
| `fog` | Cờ vua trong sương |
| `fantasy-fog` | Sương, có Dragon và Mage |
| `ambush-fog` | Sương, có mai phục và quân Scout dò quân ẩn |
| `open` | Như `fog` nhưng thấy toàn bàn, để debug |
| `rocks-fog` | Sương, 4 ô đá và một cặp cổng dịch chuyển |
| `quake-fog` | Sương, giữa bàn trồi lên thành đá rồi sụt xuống theo chu kỳ |
| `shatranj` | Cờ cổ Ba Tư: Alfil, Ferz, tốt đi 1 ô |
| `makruk` | Cờ Thái |
| `capablanca` | Bàn 10x8, thêm Archbishop và Chancellor |
| `courier` | Cờ Courier trung cổ, bàn 12x8 |
| `shogi`, `minishogi` | Shogi đủ luật, có thả quân: bàn 9x9 và bàn nhỏ 5x5 |
| `shogi-lite` | Bàn 9x9, quân shogi, không thả quân |
| `chu-shogi`, `chu-shogi-fog` | Shogi lớn 12x12, 46 quân mỗi bên: Lion đi hai bước mỗi lượt, luật đổi Lion, Thái tử là vua thứ hai; bản thường và bản trong sương |
| `crazyhouse`, `crazyhouse-fog` | Cờ vua thả quân: quân ăn được vào tay bạn và thả lại được; bản thường và bản trong sương |
| `draughts-10`, `checkers` | Cờ đam quốc tế 10x10 và cờ đam Anh 8x8, không Vua |
| `commander-chess`, `commander-fog` | Cờ Tư Lệnh: tàu chở quân, máy bay ném bom, phòng không, anh hùng; bản thường và bản trong sương |
| `commander-total`, `commander-total-fog` | Cờ Tư Lệnh, cách chơi Tổng lực: chỉ thắng khi bắt được Tư lệnh, hết 90 lượt mỗi bên thì tính điểm theo quân đã diệt; chọn được trận hai lượt đi – về, đổi màu, cộng điểm |
| `benedict` | Không ăn quân: quân vừa đi tấn công quân nào thì quân đó đổi sang phe mình |
| `xiangqi`, `xiangqi-fog` | Cờ tướng 9x10, bản thường và bản trong sương |
| `janggi` | Cờ tướng Triều Tiên 9x10: Pháo nhảy qua quân để đi, đường chéo trong cung, được bỏ lượt, chọn cách xếp Mã và Tượng trước ván, ván hòa thì tính điểm quân còn lại |
| `river-10` | Bàn 10x10 có sông và cầu, trong sương |
| `mythic-fog` | Bàn 10x10 trong sương, mai phục, bộ quân phiêu lưu: Warlord, Chimera, Griffon, Archer, Trebuchet… |
| `bestiary-12` | Bàn 12x12 không sương, 22 loại quân fairy |
| `wild-12` | Bàn 12x12: đá, hai cặp cổng, mai phục, Pháo |
| `mega-16` | Bàn 16x16: 20 loại quân, đủ loại địa hình, cầu ngập theo chu kỳ |
| `marseillais` | Mỗi lượt đi hai nước, bằng quân nào cũng được |
| `extinction` | Mất hết quân của một loại (Hậu, Xe, Mã, Tốt…) là thua |
| `rifle` | Cờ súng trường: ăn quân mà quân ăn vẫn đứng nguyên ô |
| `knightmate` | Vua đi như Mã, hai Mã thay bằng hai quân đi như Vua |
| `arcana` | Quân kiểu cờ Ultima: rút lui để ăn, kẹp, làm tê liệt quân địch |
| `shadows-fog` | Sương, có quân ẩn thân chỉ hiện ra khi bị áp sát |
| `conclave-10` | Bàn 10x10: quân thu phục, hộ vệ, liều thân, kẹp |
| `ultima` | Đủ bộ quân cờ Ultima: Kẹp, Phối hợp, Nhảy dài, Tắc kè, Rút lui, Bất động |
| `andernach` | Cờ vua chuẩn, quân ăn quân thì đổi sang phe kia |
| `circe` | Quân bị ăn sống lại ở ô xuất phát |
| `monster` | Trắng chỉ có Vua và 4 Tốt nhưng đi hai nước mỗi lượt |
| `progressive` | Lượt thứ n đi n nước (tối đa 5) |
| `three-check` | Chiếu đủ ba lần là thắng |
| `antichess` | Cờ ăn hết để thắng: bắt buộc ăn, ai mất hết quân trước thì thắng |
| `legion-10` | Bàn 10x10 với quân đoàn: Lính giáo, Xe công thành, Người khổng lồ, Linh dương… |
| `smoke-fog` | Sương, Kỵ sĩ khói và Mạng che giấu quân đứng kề |
| `siege-10` | Bàn 10x10: quân đẩy lùi và áp sát |
| `glacier-10` | Bàn 10x10, giữa bàn là băng mỏng: quân rời đi thì băng nứt rồi tan thành nước |
| `ruins-fog` | Sương, ô bẫy nuốt quân đầu tiên dừng ở đó, mầm cây mọc thành rừng che quân, cổng dời chỗ mỗi 12 lượt |
| `scattered`, `scattered-fog` | Đá, nước, bùn (bản sương thêm rừng và tháp canh) rải lại mỗi ván ở chỗ ngẫu nhiên trên cả bàn |
| `scattered-cross`, `scattered-hex` | Cũng vậy cho bốn người trên bàn chữ thập có sương, ba người trên bàn lục giác |
| `scattered-quake` | 10x10 có sương: địa hình rải mỗi ván, giữa bàn trồi sụt theo lịch, một cặp cổng dời chỗ |
| `circular`, `byzantine` | Cờ tròn thời xưa trên một vành khăn 64 ô: Tốt chạy vòng quanh bàn về hai phía, Xe đi hết cả vòng; bản sau dùng quân của cờ cổ Ba Tư, thắng cả khi đối thủ chỉ còn Vua, và nhấc được hai Tốt của đối thủ đang chặn đầu nhau |
| `scattered-gates`, `scattered-gates-hex` | Cổng, chỗ cổng dời tới và những ô sẽ biến đổi (đá trồi, nước dâng) cũng đổi chỗ mỗi ván; bản sau cho ba người trên bàn lục giác, có sương |

Trong app, biến thể được nhóm theo cỡ bàn.

Ngoài biến thể viết sẵn, tab "Ván mới" chọn theo lớp: **loại cờ** (cổ điển, quân tùy biến, quân huyền thuật, quân đoàn, quân phương Đông; đánh dấu nhiều loại để trộn chung một ván), rồi **cách chơi** bật tắt tùy ý (sương mù, địa hình, rừng, vật thể, mai phục, xáo hàng sau kiểu Chess960, nguyên tử, bắt buộc ăn, tuyệt chủng, hai nước mỗi lượt, súng trường, hết nước là thua, đổi phe khi ăn, tái sinh, lũy tiến, ba lần chiếu, thả quân, Benedict, ô bẫy, cổng dời chỗ, ăn hết để thắng, sông chảy ngang bàn, cửa và cần gạt, 3 tới 7 hàng quân mỗi bên trên mọi bàn đủ sâu, hàng Tốt ngẫu nhiên; địa hình, vật thể và cổng rơi vào chỗ ngẫu nhiên trên cả bàn, chọn được từng thứ nhiều, ít hay không có, và cổng dời qua mấy chỗ, bao lâu một lần; ví dụ quân tùy biến trong sương mù; cách chơi đụng nhau bị khóa kèm lý do; rê chuột hay chạm giữ một ô trong ván thì hiện tên và tác dụng của nó), rồi **bàn**: vuông 8x8 tới 16x16 cho hai người, **chữ thập** 12x12, 14x14 và 16x16 cho 3 hoặc 4 người, **lục giác** cho 2, 3, 5 hoặc 6 người (quân tùy biến, huyền thuật, quân đoàn và phương Đông trên đó là quân viết riêng cho lục giác), **bát giác, kim cương, vành khuyên** (có lỗ ở giữa) cho 2 hoặc 4 người, **bàn tròn** (ô chia theo vòng và múi, đi vòng quanh bàn hay băng qua tâm) cho 2, 3 hoặc 4 người, và bàn của cờ khác: cờ tướng, janggi, shogi… ghép được cách chơi; janggi trong sương vẫn xếp Mã Tượng và tính điểm; Cờ Tam Quốc thêm sương, mai phục, rừng, địa hình, sông, cổng, cửa và cần gạt, bộ quân riêng, thế cờ…, và có bản "Trận Xích Bích" với bờ sông ngập rồi cạn; Cờ Tư Lệnh có bộ quân, cấm quân, thế cờ, và nhận gần như mọi quân của các cờ khác đánh chung (Mã, Pháo, Tốt phong cấp, quân có kỹ năng…).

Bước **người chơi** chọn số bên (2 tới 6) và số người ngồi ở máy này; các ghế còn lại là bot, mỗi ghế có thể chọn bot và mức riêng. Nhiều người một máy thì thay nhau đi; ván có sương hay mai phục có màn che giữa hai lượt để không ai thấy bàn của người khác. Ván hơn hai người: ai mất vua hay hết giờ thì bị loại, người cuối cùng thắng. Phòng online nhận tới năm khách, ghế trống là bot; ván trong phòng lưu lại được để hôm khác mở phòng chơi tiếp, và đồng hồ chờ người mất kết nối tối đa hai phút.

## Bot

| Bot | Cách chơi |
|---|---|
| `alphabeta` (mặc định) | Tính trước nhiều nước trong nửa giây; trong sương nó nhớ quân địch đã thấy và đoán phần bị che |
| `greedy` | Ăn quân giá trị nhất nó thấy |
| `random` | Đi ngẫu nhiên |
| `fsf` | [Fairy-Stockfish](https://github.com/fairy-stockfish/Fairy-Stockfish), engine mạnh nhất ở đây. Chỉ chơi các biến thể mà nó biểu diễn được. Không sương: `standard`, `open`, `capablanca`, `crazyhouse`, `bughouse`, `hill`, `racing-kings`, `horde`, `knightmate`, `three-check`, `extinction`, `antichess`, `shatranj`, `makruk`, `courier`, `shogi`, `minishogi`, `shogi-lite`, `xiangqi`, `janggi`. Trong sương nó chấm các bàn mà `alphabeta` đoán, nên thường mạnh hơn `alphabeta`: `fog`, `fantasy-fog`, `xiangqi-fog`, `crazyhouse-fog`, `hill-fog`, `race-fog` |
| `pikafish` | [Pikafish](https://www.pikafish.com), engine cờ tướng mạnh nhất hiện nay. Chỉ chơi cờ tướng không sương. Có sẵn trong bản đóng gói |
| `stockfish` | [Stockfish 19](https://stockfishchess.org) chính thức, engine cờ vua mạnh nhất hiện nay. Chỉ chơi cờ vua thường và Chess960, không sương. Có sẵn trong bản đóng gói |

Fairy-Stockfish 14.0.1 XQ là phần mềm **GPL-3** của Fabian Fichter và cộng sự. Fog Chess không chứa code của nó mà chạy nó như một chương trình riêng. `npm run setup` (và `check`, `e2e`, `dist`) tải bản chính thức vào `engines/fairy-stockfish/`, kèm `Copying.txt` (giấy phép) và `SOURCE.txt` (link mã nguồn). Bản đóng gói chứa cả ba file; khi phát hành lại thì giữ nguyên chúng. Không tải được thì app vẫn chạy, chỉ thiếu bot `fsf`. Xem [docs/rules/fsf.md](docs/rules/fsf.md).

Pikafish cũng là phần mềm GPL-3, nhưng mạng nơ-ron đi kèm **không được dùng cho mục đích thương mại** nếu chưa được nhóm Pikafish cho phép. Bản đóng gói của Fog Chess có sẵn nó cùng hai giấy phép (`resources/engines/pikafish/`) vì Fog Chess phát miễn phí; **nếu bán hay thu phí game thì phải bỏ Pikafish khỏi gói hoặc xin phép trước** ([docs/rules/pikafish.md](docs/rules/pikafish.md)). Khi phát triển thì cài bằng `npm run setup:pikafish`.

Stockfish là phần mềm GPL-3 của nhóm Stockfish, mạng nơ-ron nằm trong chương trình và cùng giấy phép. Bản đóng gói có sẵn nó (`resources/engines/stockfish/`, kèm `Copying.txt`, `AUTHORS`, `SOURCE.txt`; khi phát hành lại thì giữ nguyên chúng); Fog Chess chạy nó như một chương trình riêng. Khi phát triển thì cài bằng `npm run setup:stockfish`.

## Phòng học cờ tướng và cờ vua

Trang **Phòng học** trong app: 25 khai cuộc cờ tướng và 121 khai cuộc cờ vua có tên, sách khai cuộc tự viết (nhiều biến, ghi chú, máy gợi ý 5 nước, đồ thị điểm, nhập và xuất PGN, JSON, mở từ một thế cờ bất kỳ), luyện theo sách rồi **ôn lại theo lịch**, câu hỏi khai cuộc có chấm điểm, kho kỳ phổ (nhập PGN, XQF, CBR, CBL, đọc cả nước viết bằng chữ Hán; lọc và thống kê theo kỳ thủ), **kho ván đi kèm game** (41 648 ván đấu thật của cờ tướng với tên kỳ thủ và giải đấu viết tiếng Việt, 46 959 ván cờ vua của các kỳ thủ Elo từ 2500; lọc theo kỳ thủ, đối thủ, giải đấu, năm, Elo, khai cuộc, kết quả, cặp đấu), đoán nước của kỳ thủ, xuất ván thành video MP4 có tiếng. Đi sai thì hỏi được máy vì sao. Trang **Luyện tập** có 288 thế tàn cuộc cờ tướng theo chủ đề, trang **Câu đố** có thêm 241 câu trung cuộc, 576 thế chiếu hết lấy từ ván đấu thật (chủ đề "Thực chiến", kèm tên ván) và lọc được theo tên thế chiếu hết. Nguồn và giấy phép của kho ván: [docs/credits.md](docs/credits.md). Chi tiết: [docs/rules/study.md](docs/rules/study.md).

## Chơi online

Không cần server hay tài khoản: một người bấm **Tạo phòng** ở màn "Chơi online" và gửi mã 6 ký tự cho người kia; người kia nhập mã và bấm **Vào phòng**. Ván chạy trên máy người tạo phòng; hai máy nối thẳng với nhau (WebRTC), tín hiệu ban đầu đi qua broker MQTT công khai và được mã hóa bằng khóa sinh từ mã phòng. Cả hai máy cần Internet.

Nếu mạng chặn kết nối thẳng (mạng công ty, trường học, 4G của vài nhà mạng), sau khoảng 15 giây ván **tự chuyển qua máy chủ trung gian** (chính các broker đó), mã hóa bằng khóa riêng của hai người. Ván vẫn chơi được, chỉ chậm hơn một chút.

**Vào xem**: ai có mã phòng thì bấm **Vào xem** để xem ván mà không giữ chỗ chơi, tối đa 8 người, vào được cả khi ván đang diễn ra. Ván có sương hay mai phục thì người xem không thấy gì hơn người chơi, trừ khi một người chơi cho họ nhìn cùng; ván kết thúc thì thấy hết.

Ai có máy chủ **TURN** riêng thì điền địa chỉ, tên và mật khẩu ở Cài đặt, mục "Máy chủ TURN" (có nút thử); khi đó ván đi qua TURN thay vì broker. Chỉ cần một trong hai người có. Game không kèm sẵn máy chủ TURN nào.

### Chơi qua Radmin VPN

Muốn nối thẳng (nhanh hơn) khi mạng chặn, hoặc khi cả máy chủ trung gian cũng không qua được, hai người dùng chung một mạng LAN ảo. Với Radmin VPN (miễn phí, cho Windows):

1. Cả hai tải Radmin VPN ở <https://www.radmin-vpn.com>, cài rồi mở.
2. Một người bấm **Create network**, đặt tên mạng và mật khẩu, rồi gửi hai thứ đó cho người kia.
3. Người kia bấm **Join network** và nhập đúng tên, mật khẩu đó. Khi máy của người kia hiện chấm xanh trong mạng là hai máy đã thấy nhau.
4. Giữ Radmin VPN chạy, rồi tạo phòng và nhập mã trong Fog Chess như bình thường. App tự tìm ra đường nối qua mạng Radmin, không cần nhập địa chỉ IP. Nếu Windows hỏi quyền tường lửa cho Fog Chess, chọn **Allow access**.

Máy Linux, hoặc không dùng được Radmin VPN: ZeroTier hay Tailscale làm được việc tương tự (hai người vào cùng một mạng). Hướng dẫn này cũng có trong app, mục "Không vào được phòng?" ở màn "Chơi online". Chi tiết kỹ thuật: [docs/protocol-online.md](docs/protocol-online.md), mục "Chơi online".

### Đấu xếp hạng với người lạ

Trang **Xếp hạng**: tạo tài khoản (chỉ cần một cái tên, tài khoản nằm trên máy bạn), chọn các loại cờ và mức thời gian muốn chơi rồi bấm **Tìm trận**. App tự tìm người đang tìm cùng lúc, mở ván và tính điểm cho cả hai. Có 8 loại cờ (cờ vua, cờ vua sương mù, sương mù kèm mai phục, cờ tướng, cờ tướng sương mù, Shogi, cờ vua thả quân, Cờ Tư Lệnh) và ba mức 5+3, 10+5, 20+10. Mỗi loại cờ có điểm và bảng xếp hạng riêng.

- **Thách đấu**: bấm nút cạnh tên một người trên bảng xếp hạng (hay trong ván cũ) để mời riêng người đó một ván tính điểm. Mục Tài khoản có lựa chọn ai được thách bạn, và lúc nào.
- **Bạn bè**: thêm một người từ bảng xếp hạng, từ ván đã chơi, hay bằng mã bạn bè họ gửi. Mở phòng rồi thì thấy bạn nào đang mở app và mời họ vào bằng một lần bấm. Danh sách nằm trên máy bạn.
- **Mùa giải**: mỗi quý một mùa. Bảng xếp hạng xem được theo mùa này, mùa trước hay mọi thời gian; điểm không bị đặt lại.
- Rời ván hay đóng app giữa chừng là thua. Mất mạng thì app tự nối lại; quá 2 phút là thua.
- Hai người không thấy địa chỉ IP của nhau, trừ khi cả hai cho phép nối thẳng.
- Nhớ **tạo bản sao lưu** trong mục Tài khoản: cài lại máy mà không có nó thì mất điểm và tên.
- Không có server làm trọng tài, nên không chặn được người tự lập hai tài khoản để tăng điểm. Chi tiết: [docs/rules/ladder.md](docs/rules/ladder.md).

## Cài môi trường

Cần có: **Node.js ≥ 22.12**, **Rust ≥ 1.85** (qua rustup), **Git**, và trình liên kết C của hệ điều hành.

### Windows

```
winget install --id OpenJS.NodeJS.LTS -e
winget install --id Git.Git -e
winget install --id Rustlang.Rustup -e
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --quiet --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Lệnh cuối cần quyền admin. Máy đã có Visual Studio 2022 kèm "Desktop development with C++" thì bỏ qua lệnh đó. Cài xong hãy **mở terminal mới** để `cargo` có trong `PATH`.

### Linux (Ubuntu/Debian)

```
sudo apt install -y build-essential git
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
```

Cài Node 22 trở lên từ <https://nodejs.org> hoặc bằng `nvm install 22`. Gói tùy chọn: `xvfb` để chạy smoke test giao diện trên máy không có màn hình.

### Kiểm tra

```
npm run doctor
npm run setup
```

`doctor` in bảng ✓/✗ kèm cách sửa cho từng mục thiếu. `setup` cài các gói npm của app. Lần đầu chạy lệnh Rust, rustup tự tải đúng bản ghim trong `rust-toolchain.toml`.

## Các lệnh

Mọi lệnh chạy ở **thư mục gốc** của repo.

| Việc | Lệnh |
|---|---|
| Kiểm tra môi trường | `npm run doctor` |
| Cài phụ thuộc của app | `npm run setup` |
| Chạy app khi phát triển | `npm run dev` |
| Kiểm tra toàn bộ (cổng "xong") | `npm run check` |
| Kiểm / sửa định dạng và lint của TypeScript | `npm run lint` / `npm run format` |
| Smoke test host | `npm run host:smoke` |
| Smoke test giao diện | `npm run e2e` |
| Cài Pikafish cho repo (tùy chọn) | `npm run setup:pikafish` |
| Cài Stockfish 19 cho repo (tùy chọn) | `npm run setup:stockfish` |
| Sinh lại type TypeScript từ Rust | `npm run gen:types` |
| Đóng gói | `npm run dist` |
| Chơi thử bản Android trên điện thoại hay máy ảo đang nối | `npm run e2e:android` |
| Test Rust | `cargo test --workspace` |
| Chơi bằng text | `cargo run -p chess-cli -- play --variant fog --as white --bot greedy` |
| Bot đấu bot | `cargo run --release -p chess-cli -- selfplay --a greedy --b random --games 200` |
| Perft | `cargo run --release -p chess-cli -- perft --variant standard --depth 4` (thêm `--fen "<fen>"` để bắt đầu từ một thế cờ) |
| Xem biến thể và bot | `cargo run -p chess-cli -- list`, `cargo run -p chess-cli -- show fantasy-fog` |
| Biến thể Fairy-Stockfish chơi được | `cargo run -p chess-cli -- fsf` (thêm `--variant <id>` để xem file `variants.ini` sinh ra) |
| Đo Elo của một mức bot | `cargo run --release -p chess-cli -- elo --bot alphabeta --level 3 --games 100` (đấu với Fairy-Stockfish; đừng chạy việc nặng khác cùng lúc) |
| Đo giá của một quân trong bộ quân | `cargo run --release -p chess-cli -- appraise --pieces wolf,blinker` |
| Đo sức của các mốc tộc, hệ | `cargo run --release -p chess-cli -- tiers --traits dragon,mage` (thêm `--board hex-11` hay `--board commander` để đo trên bàn khác) |
| Sinh câu đố | `cargo run --release -p chess-cli -- puzzles --variant xiangqi --count 60` (in ra nội dung file `data/puzzles/<biến thể>.toml`) |
| Sinh câu đố từ kho ván đi kèm game | `cargo run --release -p chess-cli -- puzzles --variant xiangqi --games --count 600 --moves 4 --seconds 3000 --threads 8` (in ra nội dung file `data/puzzles/xiangqi-master.toml`; khoảng 25 phút) |
| Làm lại kho ván đi kèm game | `node scripts/games-library.mjs --in <thư mục trang ván>` cho cờ tướng, thêm `--variant standard` với thư mục file PGN của Lichess cho cờ vua (cần `chess-host` bản release; xem [docs/rules/study.md](docs/rules/study.md)) |
| Sinh thế trung cuộc, tàn cuộc cờ tướng | `cargo run --release -p chess-cli -- finds --kind endgames --count 9` (hay `--kind gains`; cần Pikafish) |
| Viết lại tên thế chiếu hết trong file câu đố | `cargo run --release -p chess-cli -- retag data/puzzles/xiangqi.toml` |

`npm run check` chạy lần lượt: `cargo fmt --check`, `cargo clippy`, `cargo test`, kiểm tra type TypeScript còn khớp với Rust, hình quân còn khớp với `app/art/`, `tsc` cho main và renderer, rồi `vitest`.

Sửa code Rust thì phải build lại host mới thấy thay đổi trong app. `npm run dev` tự build; chạy `electron-vite dev` trực tiếp thì không.

## Đóng gói

```
npm run dist
```

Lệnh này build `chess-host` bản release, build app, đóng gói cho **hệ điều hành đang chạy**, rồi tự mở thử gói vừa làm (menu hiện, bot đi được một nước) trước khi báo xong. Kết quả nằm trong `app/dist/`:

- Windows: `FogChess-<phiên bản>-setup.exe`, bản cài đặt (khoảng 235 MB, có sẵn Stockfish và Pikafish).
- Linux: `FogChess-<phiên bản>.AppImage` (một file, không cần cài) và `FogChess-<phiên bản>-amd64.deb` (cài vào máy Ubuntu, Debian).

Trên Windows còn làm được bản Linux mà không cần máy Linux, WSL hay Docker:

```
npm run dist -- --linux          # chỉ hai gói Linux
npm run dist -- --win --linux    # cả ba
```

Lần đầu lệnh này tải Zig, cargo-zigbuild và squashfs-tools-ng vào `target/tools/` (khoảng 370 MB sau khi giải nén, không cài gì vào hệ thống). Chi tiết: [docs/dev/environment.md](docs/dev/environment.md), mục "Đóng gói".

macOS và Android cũng làm được từ Windows; iOS thì Apple chỉ cho build trên Mac:

```
npm run dist -- --mac                            # hai file .zip: Apple Silicon và Intel
npm run dist -- --android                        # một file .apk (cần Android SDK và JDK 21)
npm run dist -- --win --linux --mac --android    # mọi bản làm được trên Windows
npm run dist -- --ios                            # chỉ trên Mac có Xcode; file .ipa chưa ký
```

`dist` xóa `app/dist/` trước khi làm, nên muốn có nhiều bản thì gọi trong một lệnh. Không có máy Mac thì dùng GitHub Actions: push repo lên GitHub, vào tab **Actions**, chọn **Apple**, bấm **Run workflow**; vài chục phút sau tải được file `.dmg` và `.ipa` ở cuối trang của lần chạy đó. Công cụ cần cài, cách ký: [docs/dev/packaging.md](docs/dev/packaging.md).

### Lưu ý trên Windows

- Chép file `-setup.exe` sang máy khác rồi mở: trình cài hỏi cài cho ai ("chỉ mình tôi" là mặc định và không cần quyền admin) rồi hỏi **thư mục cài** (mặc định `%LOCALAPPDATA%\Programs\Fog Chess`), tạo lối tắt trên màn hình và trong Start, và trang cuối có ô mở game. Chọn thư mục mà tài khoản không ghi được (như `C:\Program Files`) thì phải chọn "mọi người dùng máy" để Windows xin quyền admin. Cài xong chiếm khoảng 570 MB. Không phải cài gì thêm (kể cả Visual C++ Redistributable). Gỡ ở Settings → Apps; ván đã lưu và cài đặt được giữ lại.
- File `.exe` chưa ký số nên **SmartScreen sẽ cảnh báo** ở lần chạy đầu. Chọn "More info" → "Run anyway".
- Trước 27/12/2026 là bản portable: nó tự giải nén vào `%TEMP%` mỗi lần mở, và từ khi có sẵn hai engine thì mỗi lần là khoảng 570 MB. Bản cài đặt chỉ giải nén một lần.
- Nếu `npm run dist` dừng với lỗi `Cannot create symbolic link : A required privilege is not held by the client`: thêm `toolsets: { winCodeSign: "1.1.0" }` vào `app/electron-builder.yml`. Nếu vẫn lỗi thì bật Developer Mode (Settings → System → For developers), hoặc chạy `npm run dist` một lần trong terminal admin.

### Lưu ý trên Linux

- Chép file `.AppImage` sang máy Ubuntu, cho nó quyền chạy rồi mở: `chmod +x FogChess-<phiên bản>.AppImage`, sau đó `./FogChess-<phiên bản>.AppImage` (hoặc chuột phải → Properties → cho phép chạy như chương trình, rồi bấm đúp). File chép qua USB định dạng FAT/NTFS hay tải về luôn mất quyền chạy, nên bước `chmod` là bắt buộc.
- Không cần `libfuse2`. Nếu máy báo thiếu `fusermount` (bản Ubuntu server tối giản), chạy `./FogChess-<phiên bản>.AppImage --appimage-extract-and-run`, hoặc `sudo apt install -y fuse3`.
- Ubuntu 23.10 trở lên chặn sandbox của Electron bằng AppArmor. Bản AppImage tự nhận ra và mở không có sandbox đó; muốn giữ sandbox thì `sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0` trước khi mở.
- Bản `.deb`: `sudo apt install ./FogChess-<phiên bản>-amd64.deb` (nhớ `./`, để `apt` tự cài các thư viện còn thiếu). Game có trong menu ứng dụng, hoặc gõ `fog-chess`. Gỡ bằng `sudo apt remove fog-chess`; ván đã lưu được giữ lại. Bản này giữ sandbox của Electron trên mọi bản Ubuntu.
- Cả hai gói dành cho Ubuntu 20.04 trở lên, máy x86-64 (host cần glibc 2.17, Fairy-Stockfish cần 2.29). Đã chạy thử trên Ubuntu 24.04; bản 20.04 và 22.04 chưa thử.

### Lưu ý trên macOS

- `FogChess-<phiên bản>-mac-arm64.zip` cho máy chip Apple (M1 trở đi), `-mac-x64.zip` cho máy Intel; cần macOS 13 trở lên. Bấm đúp để giải nén rồi kéo **Fog Chess** vào thư mục Applications.
- App chưa được Apple chứng nhận (cần tài khoản Apple Developer, 99 USD một năm), nên **lần mở đầu bị chặn**: bấm Done, vào System Settings → Privacy & Security, kéo xuống và bấm **Open Anyway**. Hoặc chạy trong Terminal: `xattr -cr "/Applications/Fog Chess.app"`.
- Hai file này build trên Windows và chưa được mở trên máy Mac thật nào.

### Lưu ý trên Android

- Cần Android 8 trở lên, chip ARM 64-bit (mọi điện thoại đời mới); chạy được cả trên giả lập Android của PC (khi đó không có Stockfish và Pikafish). Chép file `.apk` sang máy, mở nó và cho phép cài từ nguồn không xác định khi được hỏi.
- Bản cài sau chỉ cài đè lên bản trước khi được ký bằng **cùng một khóa**. Mặc định là khóa debug của máy build; muốn phát cho người khác lâu dài thì tạo khóa riêng ([docs/dev/packaging.md](docs/dev/packaging.md), mục "Android").
- Chơi cùng phòng, xếp hạng với bản máy tính được. Muốn dùng chung một tài khoản xếp hạng thì chép đoạn sao lưu ở trang Xếp hạng sang.

### Lưu ý trên iOS

- File `.ipa` build ra **chưa ký nên iPhone không nhận**. Cần ký bằng tài khoản Apple Developer trong Xcode, hoặc ký lại bằng Apple ID thường qua Sideloadly hay AltStore (hết hạn sau 7 ngày).
- iOS không cho app chạy chương trình khác, nên bản này không có Fairy-Stockfish, Stockfish và Pikafish; `alphabeta` và mọi phần khác vẫn đủ.
- Phần của iOS mới chỉ được viết, **chưa từng được build** vì cần máy Mac.

## Thêm quân, loại ô hoặc biến thể

Quân, loại ô và biến thể là **dữ liệu**, không cần sửa code Rust (trừ khi cần một kiểu di chuyển mới).

1. Tạo `data/pieces/<id>.toml`. `id` phải trùng tên file. Ví dụ một quân đi như Xe nhưng tối đa 3 ô:

   ```toml
   id = "guard"
   name = "Guard"
   symbol = "G"      # một chữ HOA, không trùng với quân khác trong cùng biến thể
   value = 350       # centipawn, tốt = 100

   [[moves]]
   kind = "slide"
   vectors = [[1, 0]]
   symmetry = "rotate4"
   max = 3
   ```

2. Tạo hoặc sửa `data/variants/<id>.toml`: thêm `"guard"` vào `pieces` và đặt chữ `G`/`g` vào `setup`.
3. Chạy `cargo run -p chess-cli -- show <id biến thể>` để xem bàn và số nước mở đầu, rồi `npm run check`.

Bản đồ cũng khai báo trong file biến thể (`tiles`, `map`, `portals`, `[[zones]]`, `[[events]]`); loại ô mới là một file `data/tiles/<id>.toml`.

File sai (field lạ, symbol trùng, hàng setup không đủ ô, thiếu vua, quân đứng trên ô nó không vào được…) bị từ chối kèm thông báo chỉ rõ chỗ sai. Định dạng đầy đủ: [docs/rules/pieces.md](docs/rules/pieces.md), [docs/rules/game.md](docs/rules/game.md) và [docs/rules/map.md](docs/rules/map.md).

## Cấu trúc repo

```
crates/core    chess-core    luật thuần, không I/O
crates/data    chess-data    đọc data/ thành Catalog đã validate
crates/quest   chess-quest   hành trình PvE (Phiêu lưu): đường đi, đội quân, di vật, thuốc, trang bị
crates/brain   chess-brain   bot (random, greedy, alphabeta)
crates/fsf     chess-fsf     bot fsf: chạy Fairy-Stockfish qua UCI
crates/pikafish chess-pikafish bot pikafish: chạy Pikafish qua UCI, chỉ cờ tướng
crates/stockfish chess-stockfish bot stockfish: chạy Stockfish chính thức qua UCI, chỉ cờ vua
crates/host    chess-host    authority: giữ ván cờ, trả PlayerView qua JSON lines
crates/embed   chess-embed   chess-host dưới dạng thư viện C, cho app iOS
crates/cli     chess-cli     list | show | play | selfplay | perft | fsf | elo | puzzles | finds
data/          quân, tộc và hệ, loại ô, biến thể, câu đố, bài học, khai cuộc, tàn cuộc, nội dung của Phiêu lưu (TOML); kho ván (PGN)
engines/       Fairy-Stockfish, Pikafish và Stockfish do script tải về (không commit)
app/           Electron: main, preload, renderer; mobile, android, ios: bản điện thoại
scripts/       script Node cho mọi lệnh npm
docs/          tài liệu
```

## Tài liệu

- [docs/architecture.md](docs/architecture.md): kiến trúc, API của `chess-core`, app Electron.
- [docs/protocol.md](docs/protocol.md): giao thức host ↔ giao diện.
- [docs/rules/game.md](docs/rules/game.md), [docs/rules/pieces.md](docs/rules/pieces.md), [docs/rules/fog.md](docs/rules/fog.md), [docs/rules/ambush.md](docs/rules/ambush.md), [docs/rules/quest.md](docs/rules/quest.md), [docs/rules/map.md](docs/rules/map.md): luật đã cài. [docs/rules/bots.md](docs/rules/bots.md), [docs/rules/fsf.md](docs/rules/fsf.md): bot.
- [docs/roadmap/](docs/roadmap/README.md): các bước tiếp theo (bot mạnh hơn, kỹ năng, giao diện, online…).
- [docs/dev/environment.md](docs/dev/environment.md): máy build, phiên bản, ghi chú Windows và Linux. [docs/dev/packaging.md](docs/dev/packaging.md): macOS, Android, iOS.
- [docs/app-mobile.md](docs/app-mobile.md): app trên điện thoại hoạt động thế nào.
- [docs/dev/testing.md](docs/dev/testing.md): các lớp kiểm tra và danh sách test bắt buộc.
- [docs/progress.md](docs/progress.md): việc đang làm; lịch sử ở [docs/history/](docs/history/bootstrap.md).
- `AGENTS.md` và `.claude/rules/`: hướng dẫn cho các agent viết code (quy tắc làm việc, quy tắc theo vùng code). `CLAUDE.md` chỉ nhập `AGENTS.md` cho Claude Code.
