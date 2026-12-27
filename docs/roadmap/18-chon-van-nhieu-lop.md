# Roadmap 18 — Chọn ván nhiều lớp, menu chính, thông tin quân trong trận

User yêu cầu (17/12/2026), không cần chốt:

> ngoài ra dùng custom chess và cổ điển là ngang hàng, hiện tại tôi muôn vừa custom chess vừa sương mù thì ko đc, làm cho tôi chọn nhiều lớp như kiểu lớp 1 là chọn loại cờ (cổ điển hay custom), lớp 2 là các cách chơi mới (sương mù, địa hình, ...), lớp 3 là bàn cờ, lớp 4 là bot, ... kiểu thế, ngoài ra tôi muốn có cách để xem chi tiết thông tin của 1 quân cờ ngay trong trận vì quá nhiều quân cờ mới, ng chơi mới khó tiếp cận đc ngay
> menu đầu tiên cx ko nên để bàn cờ trống ngay từ đầu mà chỉ nên để các option menu như các game hiện nay thôi

## Thiết kế

### Chọn ván nhiều lớp

- `data/modes/` tách thành hai **lớp**: field `layer = "army"` (loại cờ: Cờ vua cổ điển, Quân tùy biến) và `layer = "rule"` (cách chơi: Sương mù, Mai phục, Địa hình, Rừng, Vật thể). Chế độ "Hỗn loạn" bỏ đi: nó là tổ hợp "Quân tùy biến + mọi cách chơi".
- Một ván = **một loại cờ + bất kỳ tập cách chơi nào + một bàn + seed**. Giao thức vẫn gửi `mode` là một chuỗi: id loại cờ rồi các cách chơi nối bằng `+` (`custom+fog+terrain`). Host ghép các phần thành một `ModeDef` rồi gọi `compose` như cũ. Luật thắng: chiếu hết, trừ khi có một phần cần bắt vua (sương, mai phục, rừng, vật thể có bom).
- Giao diện: 4 lớp **Loại cờ → Cách chơi (chọn nhiều) → Bàn → Đối thủ** (bot, mức, màu, đồng hồ), rồi "Chơi". "Biến thể có sẵn" và "Cờ Tam Quốc" (roadmap 19) là loại cờ riêng.

### Menu chính

- Mở app là **menu chính** (không có bàn trống): Chơi với máy, Chơi online, Nhập ván (PGN/FEN), Ván đã lưu, Thư viện quân, Hướng dẫn, Cài đặt, cùng nút "Tiếp tục ván" khi có ván đang chơi.
- Vào ván thì màn hình ván như cũ (bàn, thanh người chơi, cột phải), có nút về menu.

### Thông tin quân trong trận

- Rê chuột lên một quân (của mình, hoặc của đối thủ mà mình đang thấy) hiện thẻ ngắn: tên, họ, cách đi bằng chữ, kỹ năng. Nhấn "Chi tiết" (hoặc phím `I` khi đang chọn quân, hoặc bấm tên quân trong tab "Quân cờ") mở trang quân đầy đủ như thư viện (sơ đồ nước đi) ngay trên bàn.
- Chỉ dùng dữ liệu công khai (`PieceSheet`) của quân có trong `view.cells`: quân trong sương không có trong view nên không thể rê lên.

## Tiến độ

**XONG** 18/12/2026 (giao thức v14).

### Đã làm

- `data/modes/` có `layer`: 2 loại cờ (`classic`, `custom`) và 5 cách chơi (`fog`, `terrain`, `forest`, `objects`, `ambush`). `ModeDef::combine` ghép, `Catalog::mode` đọc `army+rule+…` theo thứ tự bất kỳ; biến thể ghép có id `custom_fog-square-10`. `chess-data` ghép thử mỗi loại cờ một mình, với từng cách chơi và với mọi cách chơi trên mọi bàn khi nạp. **Quân tùy biến + sương mù** giờ chơi được (e2e `31b-custom-fog.png`).
- `chaos` cũ không còn trong danh sách nhưng vẫn đọc được (ván lưu): giữ id và 20% địa hình như trước.
- Giao diện 4 lớp: Loại cờ (Cổ điển, Quân tùy biến, Cờ Tam Quốc, Biến thể có sẵn) → Cách chơi (bật tắt nhiều cái) → Bàn (chỉ bàn mọi phần chơi được) → Đối thủ. Online cũng chọn loại cờ, cách chơi, bàn.
- **Menu chính** lúc mở app (không có bàn trống); "Tiếp tục" khi có ván; mục "Trang chủ" ở thanh trái; màn không có bàn hiện giữa trang.
- **Thông tin quân trong trận**: rê chuột lên quân hiện khung thông tin ở cột phải; phím `i`, nút "Chi tiết" hay bấm quân trong tab "Quân cờ" mở thẻ quân (sơ đồ nước đi, mọi luật) ngay trên bàn.

### Cách hiểu của Claude

- **Rừng là một cách chơi riêng** (không gộp vào Địa hình) và **kéo theo sương mù**: rừng che quân chỉ có nghĩa trong sương (core từ chối rừng không có sương). Chọn Rừng thì ô Sương mù tự bật và khóa.
- **Luật thắng của tổ hợp**: chiếu hết, trừ khi một phần cần bắt vua (sương, rừng, vật thể vì có bom, mai phục). Địa hình một mình giữ chiếu hết như chế độ cũ.
- **Lượng địa hình cộng lại** (Địa hình 25% + Rừng 10% = 35%, tối đa 50%).
- "Cờ Tam Quốc" và "Biến thể có sẵn" là hai thẻ ở lớp loại cờ nhưng không phải file chế độ: Tam Quốc chỉ cho bật Sương mù (mở `three-kingdoms-fog`), bàn cố định; biến thể có sẵn bỏ qua lớp cách chơi và bàn.
- Khung thông tin hiện quân dưới chuột, cả quân đối thủ mình đang thấy; quân trong sương không có trong view nên không rê lên được.

### Để lại

- Thêm cách chơi cho biến thể có sẵn (ví dụ `xiangqi` + Địa hình): biến thể có sẵn có bản đồ, vùng riêng, ghép lớp lên đó cần luật đặt ô khác `compose`.
- Màn hình cảm ứng: không có rê chuột, khung thông tin chỉ mở bằng chú giải hoặc phím. Roadmap 29: chạm giữ một quân mở thẻ quân của nó.
