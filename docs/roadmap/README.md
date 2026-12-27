# Roadmap sau bootstrap

Bootstrap đã cho ra bản chơi được: luật `capture_royal`, sương mù, quân tùy biến, bot `random` và `greedy`, app Electron, bản đóng gói. Roadmap 01–49 đã xong. Bảng:

| # | Việc | File | Cần chốt với user trước |
|---|---|---|---|
| 01 | Luật chuẩn (nhập thành, bắt tốt qua đường, checkmate…) | [01-luat-chuan.md](01-luat-chuan.md) | **XONG** 14/12/2026 |
| 02 | Bot alpha-beta (không sương) | [02-bot-alpha-beta.md](02-bot-alpha-beta.md) | **XONG** 15/12/2026 |
| 03 | Bot trong sương | [03-bot-trong-suong.md](03-bot-trong-suong.md) | **XONG** 15/12/2026 |
| 04 | Kỹ năng/phép của quân (có đề xuất cho các quân cần kỹ năng từ game cờ roguelike, 14/12/2026) | [04-ky-nang.md](04-ky-nang.md) | **XONG** 15/12/2026 (kỹ năng thụ động; phép có hồi chiêu không làm, Q6) |
| 05 | Fairy-Stockfish | [05-fairy-stockfish.md](05-fairy-stockfish.md) | **XONG** 15/12/2026 (bot `fsf` cho 8 biến thể không sương; trong sương từ roadmap 41) |
| 06 | UI | [06-ui.md](06-ui.md) | **XONG** 15/12/2026 (kiểu chess.com, user chốt) |
| 07 | Online | [07-online.md](07-online.md) | **XONG** 15/12/2026 (không server: WebRTC, mã phòng, user chốt) |
| 08 | Bản đồ: vật cản, địa hình (cả địa hình động), portal, nhiều cỡ bàn, quân nhập từ cờ tướng/shogi/fairy | [08-ban-do.md](08-ban-do.md) | **XONG** 14/12/2026 |
| 09 | Mai phục (quân ẩn) | [09-mai-phuc.md](09-mai-phuc.md) | **XONG phần lõi** 14/12/2026 |
| 10 | Cơ chế mới: rừng, tháp canh, thánh địa, bùn, dòng chảy, kho báu, cần gạt và cửa, cổng một chiều, đích (vua đồi, đua), atomic | [10-co-che-moi.md](10-co-che-moi.md) | **XONG** 16/12/2026 (user yêu cầu, không cần chốt) |
| 11 | 45 quân mới (ăn kiểu cờ đam `jump`, để lại ô `leaves_tile`) | [11-quan-moi.md](11-quan-moi.md) | **XONG** 16/12/2026 (user yêu cầu, không cần chốt) |
| 12 | Luật cờ đam: bắt buộc ăn (`forced_capture`), ăn liên tiếp (`chain_captures`) | [12-luat-co-dam.md](12-luat-co-dam.md) | **XONG** 16/12/2026 (user yêu cầu, không cần chốt) |
| 13 | Thư viện quân, hướng dẫn bản đồ | [13-thu-vien-va-huong-dan.md](13-thu-vien-va-huong-dan.md) | **XONG** 16/12/2026 (user yêu cầu, không cần chốt) |
| 14 | Chế độ chơi × bàn × độ khó, mức "Bất công" | [14-che-do-choi.md](14-che-do-choi.md) | **XONG** 17/12/2026 (user yêu cầu, không cần chốt) |
| 15 | Nhiều người chơi (3, 4, 6), bàn chữ thập và lục giác | [15-nhieu-nguoi-choi.md](15-nhieu-nguoi-choi.md) | **XONG** 17/12/2026 (user yêu cầu, không cần chốt) |
| 16 | Những gì một game cờ thường có: âm thanh, đề nghị hòa, đi lại, xem lại ván, gợi ý, premove, xoay bàn, mũi tên, PGN, cài đặt | [16-tinh-nang-co-ban.md](16-tinh-nang-co-ban.md) | **XONG** 17/12/2026 (user yêu cầu, không cần chốt) |
| 17 | Đi lại online, phân tích sau ván, hòa khi nhiều người, nhập PGN/FEN | [17-van-dau-nang-cao.md](17-van-dau-nang-cao.md) | **XONG** 18/12/2026 (user yêu cầu, không cần chốt) |
| 18 | Chọn ván nhiều lớp (loại cờ × cách chơi × bàn × bot), menu chính, thông tin quân trong trận | [18-chon-van-nhieu-lop.md](18-chon-van-nhieu-lop.md) | **XONG** 18/12/2026 (user yêu cầu, không cần chốt) |
| 19 | Cờ Tam Quốc (cờ tướng 3 người) | [19-co-tam-quoc.md](19-co-tam-quoc.md) | **XONG** 18/12/2026 (user yêu cầu, không cần chốt) |
| 20 | 46 quân mới (họ `arcane`: ẩn thân, rút lui, kẹp, tê liệt, bảo vệ, thu phục, chết sau khi ăn), luật biến thể (hết nước là thua, tuyệt chủng, nhiều nước mỗi lượt, súng trường), 7 biến thể, 8 chế độ (Chess960…) | [20-quan-va-luat-moi.md](20-quan-va-luat-moi.md) | **XONG** 18/12/2026 (user yêu cầu, không cần chốt) |
| 21 | 38 quân mới (họ `legion`: áp sát, phối hợp, đẩy lùi, màn khói, tắc kè, nhảy dài), luật biến thể (Andernach, Circe, Quái vật, lũy tiến, ba lần chiếu), 9 biến thể, 5 chế độ | [21-quan-va-luat-moi-2.md](21-quan-va-luat-moi-2.md) | **XONG** 18/12/2026 (user yêu cầu, không cần chốt) |
| 22 | Thả quân (`[drops]`: `crazyhouse`, `crazyhouse-fog`, `shogi`, `minishogi`), cờ đam không Vua (`draughts-10`, `checkers`), Benedict, đếm nước của makruk, bot hiểu đích và tay quân, Fairy-Stockfish cho 5 biến thể nữa | [22-tha-quan-va-viec-de-lai.md](22-tha-quan-va-viec-de-lai.md) | **XONG** 21/12/2026 (user yêu cầu, không cần chốt) |
| 23 | Cờ Tư Lệnh: 21 quân họ `commander`, biến thể `commander-chess`, `commander-fog`; quân chở quân, bắn không rời chỗ, phòng không, anh hùng, mất một binh chủng là thua | [23-co-tu-lenh.md](23-co-tu-lenh.md) | **XONG** 21/12/2026 (user yêu cầu, không cần chốt) |
| 24 | Trộn nhiều loại cờ, chọn số người và bot, nhiều người một máy, phòng nhiều khách, đồng hồ và mai phục cho mọi số người; chiếu mãi và đuổi mãi, chu shogi (Lion), janggi, ô bẫy, băng, cổng dời chỗ, TURN, đo Elo | [24-nhieu-nguoi-va-viec-de-lai.md](24-nhieu-nguoi-va-viec-de-lai.md) | **XONG** 21/12/2026 (user yêu cầu, không cần chốt) |
| 25 | Cờ Tư Lệnh, phần để lại: hai trong ba quân của một nhóm rời đi bằng một nước; cách chơi "Tổng lực" tính điểm (`[points]`, biến thể `commander-total`, `commander-total-fog`) | [25-tong-luc.md](25-tong-luc.md) | **XONG** 21/12/2026 (user yêu cầu, không cần chốt) |
| 26 | Luật thi đấu: đuổi mãi theo luật châu Á, chiếu mãi và đuổi mãi trong sương và khi có ba người, luật đổi Lion trong sương (`chu-shogi-fog`), janggi chọn cách xếp quân và tính điểm | [26-luat-thi-dau.md](26-luat-thi-dau.md) | **XONG** 22/12/2026 (user yêu cầu, không cần chốt) |
| 27 | Cờ Tư Lệnh, các việc để lại: trận Tổng lực hai lượt đi – về cộng điểm, bot giữ con tàu và máy bay cuối cùng và chơi tốt hơn trong sương, bàn xem trước vẽ quân được chở | [27-co-tu-lenh-viec-de-lai.md](27-co-tu-lenh-viec-de-lai.md) | **XONG** 22/12/2026 (user yêu cầu, không cần chốt) |
| 28 | Chuẩn bị ván: bộ quân theo điểm, cấm quân, xếp thế cờ, hai bên khác quân; cổng ngẫu nhiên; mọi loại cờ một lần bấm với bàn riêng; lý do không đi được; câu đố, luyện tập, thống kê, xem lại ván, nhắn tin | [28-chuan-bi-van-va-cau-lac-bo.md](28-chuan-bi-van-va-cau-lac-bo.md) | **XONG** 22/12/2026 (user yêu cầu, không cần chốt) |
| 29 | Các việc còn lại: cờ ăn hết để thắng (`antichess`, cách chơi `giveaway`), Fairy-Stockfish cho `janggi`, `antichess`, `extinction`, bot đấu bot nhiều người, nhập ván của chương trình khác, âm lượng, chạm giữ quân, bỏ khe 1 pixel ở bàn 9×10 | [29-viec-con-lai.md](29-viec-con-lai.md) | **XONG** 22/12/2026 (user yêu cầu, không cần chốt) |
| 30 | Cờ Tư Lệnh ghép với cách chơi khác (bàn `commander`: sương, mai phục, rừng, địa hình, bẫy, cổng, luật ghép), bot biết điểm lượt đi, nghĩ ngắn trong sương tốt hơn, tính Tư lệnh hở | [30-co-tu-lenh-ghep-luat.md](30-co-tu-lenh-ghep-luat.md) | **XONG** 22/12/2026 (user yêu cầu, không cần chốt) |
| 31 | Khách trong phòng online mang bộ quân riêng; cấm quân theo lượt trong phòng | [31-phong-mang-quan-va-cam-quan.md](31-phong-mang-quan-va-cam-quan.md) | **XONG** 22/12/2026 (user yêu cầu, không cần chốt) |
| 32 | Các việc còn lại: nhập thành Chess960, cờ tướng WXF có ba Tốt cùng cột, phân tích ván mấy người, đo bot thả quân và bot trong sương nhiều người | [32-viec-con-lai-2.md](32-viec-con-lai-2.md) | **XONG** 22/12/2026 (user yêu cầu, không cần chốt) |
| 33 | Sông, cửa và cần gạt thành cách chơi; bản đồ theo seed trong biến thể viết tay (`[scatter]`); cách chơi trên bàn Tam Quốc; quân tùy biến trên bàn lục giác (họ `hex_fairy`); janggi với sương, mai phục; bàn Cờ Tư Lệnh với bộ quân, cấm quân, thế cờ | [33-ban-do-va-ban-cua-co-khac.md](33-ban-do-va-ban-cua-co-khac.md) | **XONG** 22/12/2026 (user yêu cầu, không cần chốt) |
| 34 | Bản đồ ở chỗ ngẫu nhiên trên cả bàn, không đối xứng; rà các cách chơi đụng nhau; giải thích ô và vật thể trên bàn; cách chơi 3–7 hàng quân, hàng Tốt ngẫu nhiên | [34-ban-do-ngau-nhien-va-luat-khong-dung-nhau.md](34-ban-do-ngau-nhien-va-luat-khong-dung-nhau.md) | **XONG** 22/12/2026 (user yêu cầu, không cần chốt) |
| 35 | Các việc còn lại: bàn Tam Quốc với mai phục, rừng, bom, cổng, mọi loại cờ, bộ quân, cấm quân; bàn lục giác với mọi loại cờ (32 quân mới) và chiếu hết; hòa vì không đủ quân; lưu ván của phòng online, đồng hồ chờ người mất kết nối; bot đoán quân của từng đối thủ, tìm chiếu hết ở cờ thả quân | [35-luc-giac-tam-quoc-va-phong.md](35-luc-giac-tam-quoc-va-phong.md) | **XONG** 22/12/2026 (user yêu cầu, không cần chốt) |
| 36 | Số hàng quân (3–7) và hàng Tốt ngẫu nhiên trên bàn chữ thập, lục giác, bàn của cờ khác; chỉnh lượng từng loại địa hình, vật thể, cổng; 5 quân lục giác nhẹ, 3 bàn mới | [36-so-hang-quan-moi-ban-va-luong-dia-hinh.md](36-so-hang-quan-moi-ban-va-luong-dia-hinh.md) | **XONG** 23/12/2026 (user yêu cầu, không cần chốt) |
| 37 | Quân của cờ khác đánh trên bàn Cờ Tư Lệnh (`custom`, `arcane`, `eastern`, `uneven`, bộ quân, thế cờ); `[scatter]` cho mọi số người, mọi hình bàn, cùng sự kiện địa hình và cổng dời chỗ | [37-quan-khach-va-ban-do-theo-seed.md](37-quan-khach-va-ban-do-theo-seed.md) | **XONG** 23/12/2026 (user yêu cầu, không cần chốt) |
| 38 | Biển của Cờ Tư Lệnh chuyển sang bên phải | [38-bien-co-tu-lenh-ben-phai.md](38-bien-co-tu-lenh-ben-phai.md) | **XONG** 23/12/2026 (user yêu cầu, không cần chốt) |
| 39 | Các việc còn lại: thế cờ xếp tay trên mọi bàn, bộ quân và cấm quân trên bàn lục giác; người xem phòng online; sông, dòng chảy, sự kiện địa hình trên bàn Tam Quốc (biến thể `red-cliffs`); gợi ý nêu ba nước; bot nhớ quân mai phục tại chỗ | [39-viec-con-lai-3.md](39-viec-con-lai-3.md) | **XONG** 24/12/2026 (user yêu cầu, không cần chốt) |
| 40 | Các việc còn lại: chỉnh lịch dời cổng; `[scatter]` rải cổng và ô biến đổi (`scattered-gates`, `scattered-gates-hex`); sông trên bàn 9 hàng; 6 bàn bát giác, kim cương, vành khuyên; quân có kỹ năng, Pháo, Tốt của cờ khác trên bàn Cờ Tư Lệnh; Fairy-Stockfish phân tích sau ván | [40-viec-con-lai-4.md](40-viec-con-lai-4.md) | **XONG** 24/12/2026 (user yêu cầu, không cần chốt) |
| 41 | Các việc còn lại: bàn tròn thật cho 2, 3, 4 người; cờ tròn thời xưa (`circular`, `byzantine`); bot `fsf` chơi trong sương; công cụ đo Elo của bot với người; hướng Obscuro đã thử, không dùng | [41-viec-con-lai-5.md](41-viec-con-lai-5.md) | **XONG** 24/12/2026 (user yêu cầu, không cần chốt) |
| 42 | Tài khoản trên máy người chơi, xếp hạng có chữ ký hai bên, tự ghép trận với người lạ, bảng xếp hạng | [42-tai-khoan-xep-hang.md](42-tai-khoan-xep-hang.md) | **XONG** 24/12/2026 (user yêu cầu, không cần chốt) |
| 43 | Các việc còn lại: hai luật cờ Byzantine; mọi kiểu nước và kỹ năng trên bàn tròn; thách đấu; mùa giải; Fairy-Stockfish trong sương có bản đồ đã thử, không dùng | [43-viec-con-lai-6.md](43-viec-con-lai-6.md) | **XONG** 25/12/2026 (user yêu cầu, không cần chốt) |
| 44 | Cờ úp cho mọi loại cờ: cách chơi `facedown`, biến thể `xiangqi-facedown`, `standard-facedown`; bot chia quân úp nhiều lần rồi lấy trung bình | [44-co-up.md](44-co-up.md) | **XONG** 25/12/2026 (user yêu cầu, không cần chốt) |
| 45 | Những gì một game cờ cần mà game chưa có: `racing-kings`, `horde`, `duck`; ván dở tự lưu; byoyomi, trễ, chấp giờ, tạm dừng; chấp quân; xem máy đấu máy; gõ và đọc nước đi; học từ nước sai; 20 bài học; năm bộ quân; chép ảnh bàn cờ | [45-nhung-gi-con-thieu.md](45-nhung-gi-con-thieu.md) | **XONG** 25/12/2026 (user yêu cầu, không cần chốt) |
| 46 | Các việc để lại của roadmap 45: cờ úp nửa bàn (`banqi`), bốn người hai bàn (`bughouse`), chấp quân và chấp giờ trong phòng online, bạn bè và mời vào phòng, câu đố cho `racing-kings`, `horde`, `duck` | [46-viec-de-lai-cua-45.md](46-viec-de-lai-cua-45.md) | **XONG** 26/12/2026 (user yêu cầu, không cần chốt) |
| 47 | Những gì app học cờ tướng Kỳ Viện có mà game chưa có: bot `pikafish` (người chơi tự tải), phòng học cờ tướng (khai cuộc, sách riêng, tinh luyện, kỳ phổ, đoán nước, xuất video), 108 thế tàn cuộc theo chủ đề, 118 câu trung cuộc, ghi nước kiểu Việt Nam, đảo bàn trái phải | [47-ky-vien-va-pikafish.md](47-ky-vien-va-pikafish.md) |
| 48 | Các việc để lại của roadmap 46: đồng đội nhờ nhau ở `bughouse`, bot biết nghe và biết tìm đòn chung, câu đố cho `bughouse` và `banqi`, Fairy-Stockfish chơi `bughouse` | [48-viec-de-lai-cua-46.md](48-viec-de-lai-cua-46.md) |
| 49 | Việc để lại của roadmap 47 và những gì app Kỳ Viện thật có: phòng học cờ vua, video có tiếng, 5 bài học cờ tướng, ôn theo lịch, "Vì sao sai", file XQF/CBR/CBL, thống kê kỳ phổ, tên thế chiếu hết, chấp nước, máy giúp, "Đường dài", cờ mù ba mức, nhạc nền | [49-viec-de-lai-cua-47.md](49-viec-de-lai-cua-47.md) | **XONG** 26/12/2026 (user yêu cầu, không cần chốt); còn hỏi quân "Vệ" thấy ở đâu |

Mỗi file ghi lại đặc tả gốc, việc đã làm và việc để lại.

## Thứ tự gợi ý

Mọi roadmap đã xong. Việc tiếp theo chọn từ mục "Để lại" của từng file, hoặc từ bảng "Ý tưởng chưa xếp lịch" dưới đây; mỗi việc mới cần user chọn.

## Ý tưởng chưa xếp lịch

Ý tưởng mới ghi một dòng vào bảng này. Khi user muốn làm thì nó thành một file đánh số (`10-…md`) có đủ: thiết kế đề xuất, ảnh hưởng tới code, test bắt buộc, câu hỏi CẦN CHỐT VỚI USER.

| Ý tưởng | Ghi chú |
|---|---|
| Đo Elo với người thật | Công cụ đo có từ [roadmap 41](41-viec-con-lai-5.md), còn thiếu ván của người thật. Số hiện có theo thang Fairy-Stockfish ([bots.md](../rules/bots.md#elo-của-các-mức)) |
| Bản đóng gói: biểu tượng riêng, ký số, `.deb` | Hiện là biểu tượng mặc định của Electron, file `.exe` chưa ký (SmartScreen cảnh báo). Windows là bản cài đặt NSIS có chọn thư mục từ 27/12/2026 (trước đó portable; thêm lại được bằng một target `portable` trong `electron-builder.yml`), Linux là AppImage. Thêm được `.deb` |
| Dò lại engine khi lần đầu quá chậm | Host dò Fairy-Stockfish một lần, chờ 10 giây; quá hạn thì bot `fsf` vắng tới khi mở lại app. Máy thật cần khoảng 1 giây, chỉ thấy quá hạn trong máy ảo giả lập (26/12/2026). Nếu người chơi máy yếu gặp thì cho dò lại ở lần hỏi sau |
| Bot `fsf` cho cờ vua ghép từ menu | `BrainInfo.variants` của `fsf` chỉ liệt kê biến thể trong catalog, nên ở ván cờ vua mở từ menu (`classic-square-8`) giao diện không mời `fsf` dù host chơi được. Bot `stockfish` (27/12/2026) đã liệt kê cả id ván ghép (`STOCKFISH_MODES`); làm tương tự cho `fsf` thì phải thử từng tổ hợp chế độ × bàn mà nó dịch được |
| `alphabeta` mạnh hơn nữa | Sau lần làm ngày 27/12/2026 ([bots.md](../rules/bots.md#tìm-kiếm-chọn-lọc-27122026)) còn các hướng chưa thử: bảng chuyển vị trong quiescence, cửa sổ hẹp quanh điểm vòng trước (aspiration), nối dài nước duy nhất, lượng giá an toàn Vua và cấu trúc Tốt (phải viết theo dữ liệu quân, không theo id). Mỗi nút tốn khoảng 25 µs, phần lớn ở `GameState::apply`: bộ đi quân nhanh hơn trong core sẽ lợi cho mọi biến thể. Nhiều luồng, history, LMP, futility đã thử và không hơn |
| Mở thử bản AppImage tự động | `dist` trên Windows không chạy được AppImage; cách thử bằng QEMU đã làm tay ngày 26/12/2026 (`docs/progress.md`). Trên máy Linux thì `dist` tự mở thử |

## Khi bắt đầu một roadmap

1. Đọc file của nó. Có mục CẦN CHỐT VỚI USER chưa được trả lời thì dừng và hỏi (ghi vào `docs/progress.md`, mục "Đang chờ user").
2. Ghi vào `docs/progress.md` mục "Trạng thái".
3. Việc chỉ xong khi `npm run check` pass và tài liệu trong `docs/rules/`, `docs/protocol.md`, `docs/dev/testing.md` đã theo kịp code.
