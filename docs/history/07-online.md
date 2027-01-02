# Lịch sử roadmap 07: Online

Xong 15/12/2026, làm cùng roadmap 06 ([06-ui.md](06-ui.md)). Đặc tả gốc và việc để lại: [roadmap/07-online.md](../roadmap/07-online.md). Giao thức phòng, đường đi của dữ liệu, mã phòng và kênh: [protocol-online.md](../protocol-online.md), mục "Chơi online".

User chốt 15/12/2026: "tôi không có server, kiến trúc online bạn tự chốt sao cho hợp lý, tối ưu nhất là được, không cần tài khoản, dùng mã phòng là được".

## Đã làm

- **Host**: phiên `Room` hai ghế bên cạnh ván đấu bot (`Session::Solo`); `Match` dùng chung cho cả hai (`Seat::Local | Bot | Remote`). Request `OpenRoom`, `JoinRoom`, `Reconnect`, `Rematch`, `LeaveRoom`, `PeerLeft`; response `Room`, `Joined`, `Done`; sự kiện `View`, `Game`, `Room`, `Closed` (`EventEnvelope`); field `peer` trên mọi envelope. Khách chỉ được gửi 8 loại request.
- **main** (`app/src/main/online.ts`): sinh mã phòng, đặt `peer` lên dòng của khách, chuyển dòng có `peer` của host thẳng tới cửa sổ mạng, báo `PeerLeft`; phía khách gửi request tới phòng và nhận sự kiện. Kiểm người gửi của từng kênh IPC.
- **Cửa sổ mạng ẩn** (`app/src/renderer/net/`): client MQTT 3.1.1 trên WebSocket tự viết (khoảng 200 dòng, không thêm gói), khóa phòng PBKDF2 + AES-GCM bằng Web Crypto, WebRTC DataChannel với khung dòng và ping.
- **Giao diện**: màn "Chơi online" (tên, nhập mã, chọn biến thể, màu, thời gian, tạo phòng, hướng dẫn); đầu phòng có mã lớn, nút sao chép, trạng thái đối thủ, nút kết nối lại; đấu lại đổi màu; rời/đóng phòng. Khách kiểm phiên bản giao thức của phòng trước khi vào.
- **Test**: `crates/host/tests/online.rs` (9), vitest `mqtt` (6), `signal` (5), `peer` (3), `main/online` (7), `room-code` (4); e2e `app/e2e/online.mjs` hai app thật qua broker giả trong máy; `host:smoke` thử luồng phòng. Đã chạy `online.mjs --public` (15/12/2026): cả luồng chạy qua broker công khai thật (EMQX, HiveMQ), WebRTC trong máy.

## Quyết định

- **Không server, máy tạo phòng là authority.** Các lựa chọn đã cân nhắc:
  - *Server riêng* (đặc tả gốc, `chess-server` + axum): user không có server.
  - *Gửi cả ván qua broker MQTT công khai*: không cần WebRTC, đi qua mọi NAT, nhưng mỗi nước đi qua máy chủ của bên thứ ba, chậm hơn, phụ thuộc giới hạn kích thước và tần suất của broker miễn phí.
  - *Dịch vụ tín hiệu kiểu PeerJS*: một máy chủ bên thứ ba duy nhất, có giới hạn và có thể ngừng.
  - *Chỉ chơi trong LAN*: không đủ cho bạn bè ở xa.
  - Chọn **WebRTC nối thẳng hai máy**, broker công khai **chỉ** chuyển hai gói tín hiệu (offer, answer) đã mã hóa. Sau khi nối, ván không còn đi qua bên thứ ba; mất broker giữa ván không ảnh hưởng.
- **Ván chạy trong chess-host của chủ phòng**, cùng `Host` với ván đấu bot: không có bộ luật thứ hai, sương và quân ẩn không bao giờ rời máy chủ phòng dưới dạng khác `Snapshot` của màu người nhận (quy tắc bất biến 1).
- **`peer` do main đặt**, không bao giờ do khách hay giao diện: khách không giả được chủ phòng, giao diện chủ phòng không đọc được dòng của khách.
- **Mạng trong cửa sổ ẩn riêng**: WebRTC chỉ có trong Chromium (không có trong Node của main), và tách khỏi cửa sổ game để giao diện chủ phòng không cầm được dòng của khách.
- **Hai broker cùng lúc** (`wss://broker.emqx.io:8084/mqtt`, `wss://broker.hivemq.com:8884/mqtt`), tin trùng bỏ theo nonce: một broker hỏng không làm hỏng phòng. Chỉ dùng MQTT trên WebSocket bảo mật (WSS), vì trang Chromium không mở được TCP thô. Mạng chặn cổng 8084/8884 thì không vào được phòng.
- **Mã phòng 6 ký tự** (30 bit, bỏ ký tự dễ nhầm), tên topic là hash PBKDF2 của mã: broker và người nghe lén topic không biết mã, không đọc được SDP (có địa chỉ IP). Đổi lại, mã ngắn để đọc qua điện thoại; đoán mã cần chạy PBKDF2 cho từng mã thử trong lúc phòng còn mở.
- **Không trickle ICE**: đợi gom địa chỉ (tối đa 5 giây) để chỉ gửi một offer và một answer qua broker.
- **STUN công khai (Google, Cloudflare), không TURN**: TURN cần máy chủ chuyển tiếp có băng thông, không có bản miễn phí đáng tin. Hai máy cùng LAN nối thẳng (tắt mDNS che IP).
- **Test không ra Internet**: broker giả (`app/e2e/broker.mjs`, dùng `ws`) và `FOG_CHESS_ICE=none`; kiểm broker thật bằng `online.mjs --public` khi cần.

## Cách hiểu của Claude (đổi được)

- **Một khách mỗi phòng**, không người xem; người thứ hai vào phòng đầy nhận lỗi "phòng đã đủ người".
- **Màu**: chủ phòng chọn Trắng, Đen hoặc ngẫu nhiên; đấu lại thì đổi màu; ván bắt đầu ngay khi khách vào.
- **Mất kết nối**: ghế của khách được giữ tới khi chủ phòng đóng phòng; khách bấm "Kết nối lại" (cùng mã, `token` cũ); đồng hồ không dừng. Chủ phòng thoát là hết phòng.
- **Rời phòng giữa ván là thua** (cả chủ phòng lẫn khách).
- **Tên người chơi** tối đa 24 ký tự, không bắt buộc; không có tài khoản, không bảng xếp hạng (user chốt).
- **Ván online không lưu được**.
- **Thông báo khi không nối được**: gợi ý Radmin VPN, ZeroTier, Tailscale.

## Bổ sung 15/12/2026: relay qua broker, hướng dẫn Radmin VPN

User yêu cầu (15/12/2026): "làm thêm phương án chuyển ván qua broker khi WebRTC lỗi, làm thêm luôn hướng dùng radmin vpn".

Đã làm:

- **Relay** (`app/src/renderer/net/relay.ts`): khách thử nối thẳng 15 giây (dừng sớm khi WebRTC báo `failed`); không được thì các dòng của ván đi qua chính hai broker MQTT. Offer và answer mang thêm `k` (khóa công khai ECDH P-256); field tùy chọn, nên app cũ và app mới vẫn nối thẳng được với nhau. Khung dòng như DataChannel, có số thứ tự, xác nhận, gửi lại, ping, `x` khi rời phòng. Đặc tả: `docs/protocol-online.md`, mục "Relay qua broker".
- `SignalLink` có thêm `listen` (topic thô, cả trên broker nối lại sau), `publish`, `stayConnected` (khách đi qua relay cũng nối lại broker mất). Chủ phòng bỏ qua offer gửi lại trong lúc đang làm answer (trước đây có thể sinh hai kết nối cho cùng một khách).
- Giao diện khách hiện ghi chú khi đi qua relay (`OnlineReply.via`); hai lỗi mới được dịch: phòng chạy bản cũ không relay được, và cả relay cũng không qua.
- **Hướng dẫn Radmin VPN**: mục "Không vào được phòng? Chơi qua Radmin VPN" trong màn "Chơi online" (tiếng Việt và tiếng Anh, 4 bước), và mục "Chơi online" trong `README.md`.
- Test: vitest `relay` (8 test, có hai broker giả và một broker tắt giữa chừng), `signal` thêm 1, `main/online` thêm 1; e2e `online.mjs` thêm phần khách mất UDP rồi vào lại qua relay (khoảng 16 giây) và ảnh mục trợ giúp; đã chạy `online.mjs --public`, relay qua EMQX và HiveMQ thật đều qua.

Quyết định:

- **Relay chỉ bật khi nối thẳng hỏng**, không chạy song song: nối thẳng nhanh hơn và không phụ thuộc broker; relay là đường dự phòng.
- **Khóa riêng cho mỗi khách bằng ECDH**, không dùng khóa của phòng: ai biết mã phòng (người được chia sẻ mã, hoặc đoán mã) đọc được tín hiệu nhưng không đọc hay chèn được dòng của ván. Mỗi chiều một khóa (HKDF, info `<g>/up`, `<g>/down`) để tin bị broker dội ngược không mở được.
- **Topic riêng cho relay** (`<base>/r/<g>/h`, `<base>/r/<g>/g`) thay vì trộn với tín hiệu: không phải thử nhiều khóa, broker giả của test không cần wildcard.
- **Tự làm cho tin cậy** (số thứ tự, xác nhận, gửi lại) trên QoS 0 thay vì dùng QoS 1: tin vẫn đi qua hai broker nên vẫn phải bỏ trùng; QoS 1 cần thêm PUBACK trong client MQTT tự viết và không giúp khi một broker rớt.
- **Không thêm biến môi trường để ép relay**: e2e tắt UDP của app khách từ test (`setWebRTCIPHandlingPolicy`), nên đường tự chuyển được thử thật.

Cách hiểu của Claude (đổi được):

- "Khi WebRTC lỗi" hiểu là khi không mở được kênh trong 15 giây sau answer. Kênh WebRTC đang chơi mà đứt thì vẫn như cũ: khách bấm "Kết nối lại", lần nối lại đó tự thử relay nếu cần. Không tự chuyển giữa chừng.
- Chủ phòng không được báo khách đang đi qua relay (chỉ khách thấy ghi chú).
- "Hướng dẫn dùng Radmin VPN" đặt ở mục trợ giúp của màn "Chơi online" và ở README; các lỗi không nối được trỏ tới mục đó. ZeroTier, Tailscale chỉ được nhắc tên (cho máy Linux).

## Chuyển từ `docs/progress.md` (27/12/2026)

### Chơi thử bằng tay và việc chỉ user làm được

- **Thử online với một người ở máy khác** (chỉ user làm được): e2e đã chạy hai app trên cùng một máy, cả qua broker giả lẫn broker công khai thật, kể cả relay (app khách bị tắt UDP), nhưng chưa thử hai mạng khác nhau. Hai máy không nối thẳng được thì ván tự đi qua relay (chậm hơn, khoảng 15 giây chờ lúc vào phòng); muốn nối thẳng thì dùng chung Radmin VPN theo hướng dẫn trong app (mục "Không vào được phòng?") hoặc `README.md`, mục "Chơi online". Cách Claude hiểu yêu cầu relay (không tự chuyển giữa ván, chủ phòng không được báo): cuối `docs/history/07-online.md`.
