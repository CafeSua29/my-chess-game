# Roadmap 43 — Các việc còn lại (đợt 6)

User yêu cầu 24/12/2026: "làm nốt các việc để lại của roadmap 41, 42 đi". Không cần chốt. Giao thức v36, file lưu `version` 12, PGN `Edition` 43.

## Việc đã làm

| Việc | Kết quả |
|---|---|
| Hai luật của cờ Byzantine | Đối thủ chỉ còn Vua thì thua (trừ khi nước ngay sau đó cũng ăn hết quân bên kia: hòa). Hai Tốt của đối thủ chạy ngược chiều và chặn đầu nhau thì bên kia được nhấc cả hai khỏi bàn mà không mất lượt ([players.md](../rules/players.md), mục "Cờ Byzantine") |
| Mọi kiểu nước và kỹ năng trên bàn tròn | `bent`, `path`, `edge`, `jump`, đi hai bước (`again`), dịch chuyển, rút lui, kẹp, áp sát, phối hợp, đẩy lùi chạy được khi đi vòng quanh bàn và khi băng qua tâm. Quân nào cũng ghép được vào bàn tròn; ván lưu cũ giữ túi quân cũ |
| Người chấm ngoài cho biến thể có sương và bản đồ hay mai phục | Đã làm thử và đo: **không mạnh hơn** `alphabeta`, nên không đưa vào game. Vòng đầu `river-10` 62,5%, `rocks-fog` 57,5% (120 ván); đo lại bằng ván mới còn 51,7% và 48,9% (180 ván, ± 7,3) ([số đo](../rules/bots-measured.md#trong-sương-có-bản-đồ-hay-mai-phục-roadmap-43-không-dùng)) |
| Thách đấu | Nút cạnh tên một người trên bảng xếp hạng và trong ván cũ: mời riêng người đó một ván tính điểm. Người nhận thấy lời mời ở bất kỳ trang nào, có 60 giây để trả lời, và chọn được ai thách mình lúc nào ([ladder.md](../rules/ladder.md), mục "Thách đấu") |
| Mùa giải | Mỗi quý một mùa. Bảng xếp hạng xem theo mùa này, mùa trước hay mọi lúc; trang của mình có thành tích từng mùa. Điểm không bị đặt lại ([ladder.md](../rules/ladder.md#mùa-giải)) |

## Nguồn của luật Byzantine

- [chessvariants.org: Byzantine Chess](https://chessvariants.org/historic.dir/byzantine.html) và [arXiv math/0701598](https://arxiv.org/pdf/math/0701598): hai Tốt chặn đầu nhau thì đối thủ bỏ cả hai, không tính là nước đi; chỉ còn Vua là thua.
- [James Adams Historic Enterprises](https://jamesadamshistoricenterprises.com/treasuretrove/gamesbyzantinechess.html) và [bài về zatrikion trên chess.com](https://www.chess.com/blog/introuble2/zatrikion-chess-in-byzantium-eastern-roman-empire): thế đầu và bối cảnh.

## Cách hiểu của Claude

- **Nhấc hai Tốt là quyền, không phải bắt buộc**, và chỉ làm được khi sau đó còn nước đi. Nhấc xong vẫn phải đi một nước.
- **Vua trơ**: bên vừa bị ăn hết quân có đúng một lượt để ăn nốt quân cuối của bên kia. Làm được thì hòa.
- **Mùa là quý theo giờ UTC**, tính theo ngày ghi trong bản thỏa thuận hai bên đã ký. Không ai phải công bố mùa.
- **Thách đấu không cho biết thêm gì về người chơi** ngoài việc app của họ đang mở. Mức mặc định chỉ nhận lời khi đang mở trang Xếp hạng hay đang tìm trận; có mức "Không ai" và "Suốt lúc app đang mở".
- **Bị từ chối thì 2 phút sau mới thách lại người đó được**; nhận nhiều nhất 5 lời mời một lúc.
- **Chỉ tin số đo lại được**: thử bảy cách cùng lúc thì cách cao nhất dễ cao nhờ may.

## Lỗi cũ tìm ra

- Test sao lưu tài khoản (roadmap 42) có lúc quá hạn 5 giây khi máy bận, vì tạo khóa từ mật khẩu 6 lần (bước này chậm có chủ ý). Đã tách thành hai test, kiểm đủ những điều cũ; hạn giờ giữ nguyên.

## Để lại

- **Chỉ user làm được**: ván của người thật để đo Elo của bot (khoảng 30 ván mỗi mức); tìm trận, thách đấu và phòng online giữa hai mạng khác nhau.
- **Cần một server làm trọng tài**: chặn một người lập nhiều tài khoản, và chủ phòng sửa app để nhìn xuyên sương.
