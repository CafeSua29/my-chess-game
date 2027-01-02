# Giao thức: chơi online

## Chơi online

Không có server. **Máy tạo phòng là authority**: chess-host của máy đó giữ `GameState` của ván, ngồi một ghế cho người tại máy, mỗi khách một ghế (v19: tới năm khách), ghế còn lại là bot. Máy khách không chạy ván, chỉ gửi request và nhận `Snapshot` làm cho màu của nó, giống hệt giao diện đấu bot. Vì vậy sương và quân ẩn không bao giờ đi qua mạng (quy tắc bất biến 1).

Hai máy nối thẳng bằng WebRTC. Khi không nối thẳng được (mạng chặn, NAT đối xứng), các dòng của ván đi qua chính các broker MQTT đã chuyển tín hiệu, mã hóa bằng khóa riêng của khách đó: **relay** (mục "Relay qua broker"). Hai đường mang cùng các dòng; host và giao diện không phân biệt.

### Đường đi của một dòng

```
giao diện khách ──IPC──▶ main khách ──▶ cửa sổ net khách ══WebRTC hoặc relay══▶ cửa sổ net chủ ──▶ main chủ ──stdin──▶ chess-host
                                                                                        (đặt peer)
chess-host ──stdout──▶ main chủ ─┬─ dòng không có peer ─▶ giao diện chủ
                                 └─ dòng có peer N ─────▶ cửa sổ net chủ ══▶ khách N (bỏ peer)
```

- Khách gửi `{ id, req }` như giao diện thường. Main của chủ phòng đọc lại dòng đó (id nguyên 1..2³²−1, `req` là object có `type`, tối đa 1 MiB), dựng `RequestEnvelope` mới với `peer` là số nó cấp cho kết nối đó. Field nào khác khách gửi kèm bị bỏ. Dòng hỏng → `{ id: 0, res: Error }` trả cho khách, host không thấy.
- Phòng của ván xếp hạng: dòng `{"ladder": …}` là hai main nói với nhau (chữ ký), main giữ lại, không chuyển cho chess-host. Chủ phòng chưa thấy chữ ký của khách thì chỉ nhận `Hello`.
- Dòng ra của host có `peer` thì chỉ đi tới khách đó (bỏ `peer`); dòng không có `peer` đi tới giao diện của chủ phòng. Giao diện chủ phòng không bao giờ nhận dòng của khách.
- Kết nối của khách đứt (kênh đóng, hoặc không nghe gì 15 giây qua WebRTC, 20 giây qua relay) thì main gửi `PeerLeft { peer }`. Giao diện không gửi được `PeerLeft` (main từ chối).
- Mạng chạy trong một **cửa sổ ẩn riêng** (`net.html`, preload `net.js`), không phải cửa sổ game: WebRTC chỉ có trong Chromium, và cửa sổ game của chủ phòng không bao giờ cầm được dòng gửi cho khách.

### Mã phòng và tín hiệu

- Mã phòng: 6 ký tự trong `23456789ABCDEFGHJKLMNPQRSTUVWXYZ` (bỏ 0, 1, I, O), sinh từ 6 byte ngẫu nhiên của main (30 bit). Hiện dạng `ABC-DEF`; khi nhập, chữ thường, khoảng trắng và gạch ngang đều được chấp nhận.
- Ván xếp hạng (roadmap 42) dùng chính phòng này, chỉ khác là mã do hai app tự trao cho nhau ([rules/ladder.md](rules/ladder.md)). Khi đó `NetConfig.hide` làm offer và answer có `sdp` rỗng: không thử WebRTC, vào thẳng relay. Một bên gửi `sdp` rỗng là đủ.
- Từ mã, PBKDF2-SHA256 (100 000 vòng, salt `fog-chess room v1`) sinh 384 bit: 16 byte đầu (hex) làm tên topic `fogchess/v1/<hex>`, 32 byte sau làm khóa AES-256-GCM. Broker chỉ thấy topic (hash của mã) và bản mã; tin nhắn không giải được bằng khóa của phòng bị bỏ qua.
- Tín hiệu đi qua **MQTT 3.1.1 trên WebSocket bảo mật** tới các broker công khai không cần tài khoản: `wss://broker.emqx.io:8084/mqtt` và `wss://broker.hivemq.com:8884/mqtt`. Hai bên dùng mọi broker cùng lúc, tin trùng (cùng nonce) chỉ xử lý một lần; một broker hỏng không làm hỏng phòng. Chủ phòng thử nối lại broker mất kết nối mỗi 10 giây; mất hết quá 30 giây thì giao diện chủ phòng báo người mới không vào được nữa (người đã vào bằng WebRTC vẫn chơi tiếp; khách đi qua relay thì mất kết nối).
- Chủ phòng nghe ở `<base>/h`. Khách tự đặt id ngẫu nhiên `g` (8 byte hex), nghe ở `<base>/g/<g>`, gửi **offer** WebRTC (`{t:"offer", g, n, sdp, k}`) lên `<base>/h` mỗi 3 giây cho tới khi có **answer** (`{t:"answer", g, n, sdp, k}`), tối đa 20 giây. `k` là khóa công khai cho relay; bản trước khi có relay không gửi `k`, và khi đó chỉ thử nối thẳng. Chủ phòng nhớ answer theo `g` và gửi lại nếu offer tới lần nữa; offer tới trong lúc answer đang làm thì bị bỏ (answer sắp tới).
- Không trickle ICE: mỗi bên đợi gom địa chỉ xong (tối đa 5 giây) rồi mới gửi SDP. STUN: `stun.l.google.com:19302`, `stun.cloudflare.com:3478`. Game không kèm máy chủ TURN nào; người chơi có TURN riêng thì điền trong cài đặt (mục "TURN của người chơi"), không có thì hai máy không nối thẳng được sẽ đi qua relay. Electron tắt việc giấu IP LAN bằng mDNS (`WebRtcHideLocalIpsWithMdns`) để hai máy cùng mạng LAN, kể cả mạng LAN ảo như Radmin VPN, nối thẳng được: địa chỉ của card mạng ảo là một ứng viên ICE như địa chỉ LAN.
- Biến môi trường (cho test): `FOG_CHESS_SIGNAL_URLS` (danh sách URL cách nhau bởi dấu phẩy) thay broker; `FOG_CHESS_ICE` thay STUN (`none` = chỉ địa chỉ trong máy).

### TURN của người chơi

Roadmap 24. TURN là máy chủ chuyển tiếp chuẩn của WebRTC. Không có TURN công cộng nào miễn phí mà ổn định, nên game không kèm sẵn: ai có (tự dựng `coturn`, hay thuê) thì điền **địa chỉ, tên, mật khẩu** ở Cài đặt, mục "Máy chủ TURN". **Chỉ cần một trong hai máy** có TURN.

- `app/src/shared/turn.ts`: `turnUrls` nhận một tới bốn địa chỉ (`turn.vi-du.com:3478`, `turn:…`, `turns:…`), không ghi giao thức thì thử cả UDP lẫn TCP; `turnState` báo `none | ready | bad-address | no-account`. Chỉ `ready` mới được dùng.
- Đường đi của mật khẩu: `localStorage` của cửa sổ game → lệnh `host`/`join` (`turn?`) → main kiểm lại (`isTurnServer`) → cửa sổ net (`NetConfig.turn`) → `iceServers`. Nó **không** được gửi cho người kia, broker hay chess-host, và không ghi vào log. Nó nằm dạng chữ thường trong hồ sơ của app trên máy, như mọi cài đặt khác.
- WebRTC tự ưu tiên nối thẳng, rồi tới TURN; không được cả hai mới tới relay qua broker. `OnlineReply.via` là `"direct" | "turn" | "relay"`: `"turn"` khi cặp ứng viên được chọn có một đầu loại `relay`. Giao diện khách báo đang đi qua TURN.
- Nút **"Thử máy chủ"** (lệnh `check-turn`): cửa sổ net mở một kết nối chỉ dùng TURN và đợi ứng viên `relay` đầu tiên; có là máy chủ nhận tài khoản này. Trả lời `turn-checked`.
- Ván qua TURN vẫn mã hóa đầu cuối (DTLS của WebRTC): máy chủ TURN chỉ thấy bản mã.

### Kênh dữ liệu

- Một DataChannel có thứ tự tên `game`. Mỗi dòng JSON đi thành một hay nhiều khung: `M<dòng>` (cả dòng), `C<phần>` (còn tiếp), `E<phần>` (phần cuối); mỗi khung tối đa 16 000 ký tự; một dòng ghép lại tối đa 4 triệu ký tự. `P` là ping, gửi mỗi 4 giây; 15 giây không nhận gì thì coi kết nối đã đứt.
- Khách gửi `Hello` trước tiên: giao thức khác nhau thì khách báo "máy tạo phòng chạy phiên bản game khác" và rời phòng. Sau đó `JoinRoom`.
- Khách mất kết nối thì giao diện có nút "Kết nối lại": nối lại bằng cùng mã (thử nối thẳng, không được thì relay) rồi gửi `Reconnect { token }`. Trong lúc đó ghế được giữ và đồng hồ vẫn chạy.
- Chủ phòng thoát app hoặc host dừng thì phòng mất: khách nhận `Closed` (nếu kịp) hoặc thấy kết nối đứt. Ván online không lưu được.

### Relay qua broker

Khi nào: khách thử nối thẳng tối đa **15 giây** kể từ khi có answer (dừng sớm nếu WebRTC báo `failed`). Không được, và answer có `k`, thì khách chuyển sang relay. Đo trong e2e (khách không có UDP): khoảng 16 giây từ lúc bấm "Vào phòng" tới khi vào phòng qua relay.

- **Khóa**: mỗi lần vào phòng, hai bên sinh cặp khóa ECDH P-256 mới; `k` là khóa công khai (65 byte dạng không nén, hex). Bí mật chung ECDH (256 bit) qua HKDF-SHA256 (salt `fog-chess relay v1`, info `<g>/up` và `<g>/down`) ra hai khóa AES-256-GCM: `up` cho chiều khách → chủ phòng, `down` cho chiều ngược lại. Người chỉ biết mã phòng đọc được `k` của hai bên nhưng không tính được khóa, nên không đọc hay giả được dòng của ván; tin bị dội ngược chiều, hay tin của khách khác, không mở được.
- **Topic**: khách → chủ phòng `<base>/r/<g>/h`, chủ phòng → khách `<base>/r/<g>/g`. Chủ phòng đăng ký topic của khách **trước** khi gửi answer; khách đăng ký topic của mình trước khi gõ cửa.
- **Tin relay**: JSON `{a, s?, f?, x?}` mã hóa bằng khóa của chiều đó (12 byte IV ngẫu nhiên đứng trước, như tín hiệu). `a`: mọi khung tới số này đã tới. `s`, `f`: khung số `s` (đếm từ 1) là `f`, cắt như kênh dữ liệu (`M`/`C`/`E`, tối đa 16 000 ký tự). `x: true`: bên gửi đóng relay. Tin chỉ có `a` là xác nhận, ping, hoặc gõ cửa.
- **Mở**: khách gõ cửa (`{a: 0}`) mỗi giây, đợi tối đa 15 giây. Chủ phòng coi relay mở khi nhận tin đầu tiên mở được bằng khóa: lúc đó nó đóng kết nối WebRTC còn đang chờ của khách đó, cấp `peer` và trả lời ngay. Nối thẳng được thì relay đã chuẩn bị cho khách đó bị bỏ.
- **Tin cậy**: mỗi tin đi qua mọi broker (nên tới nhiều lần) và broker có thể làm mất tin. Khung được xếp lại theo `s`, khung trùng bị bỏ; khung chưa được xác nhận sau 2,5 giây thì gửi lại; bên nhận xác nhận sau 150 ms nếu không có khung chiều ngược mang theo `a`; không gửi gì 4 giây thì ping; không nghe gì 20 giây thì relay đóng. Khung vượt quá 1024 số so với khung đã giao thì relay đóng.
- Khách đi qua relay giữ kết nối broker như chủ phòng (nối lại broker mất mỗi 10 giây). Rời phòng thì mỗi bên gửi `x` trước khi ngắt broker, để bên kia biết ngay chứ không phải đợi 20 giây.
- Giao diện khách hiện "Hai máy không nối thẳng được nên ván đang đi qua máy chủ trung gian" (`OnlineReply.via = "relay"`). Chủ phòng không biết khách đi đường nào.
- Lỗi: answer không có `k` (máy tạo phòng chạy bản cũ) → `no direct connection could be made between the two computers`; relay không mở → `neither a direct connection nor the relay through the signalling server worked`. Giao diện dịch cả hai và gợi ý Radmin VPN.

### Giới hạn đã biết

- Máy chủ phòng có `GameState` trong bộ nhớ của chess-host: người chủ phòng sửa app hoặc đọc bộ nhớ được thì thấy được sương. Không chống được việc này khi không có server trung lập; ván online coi như chơi giữa người quen.
- Broker công khai có thể đổi chính sách hoặc ngừng chạy; khi đó thêm URL khác bằng cách sửa `DEFAULT_SIGNAL` trong `app/src/main/online.ts`.
- Relay chậm hơn nối thẳng (mỗi dòng đi lên broker rồi xuống) và phụ thuộc broker công khai: EMQX bỏ tin QoS 0 khi một client gửi quá nhanh (giới hạn `messages_rate` của nó); relay gửi lại nên chỉ chậm thêm. Mọi tin đi qua cả hai broker nên tốn gấp đôi băng thông. Đã thử qua EMQX và HiveMQ thật (`online.mjs --public`).
- Muốn nối thẳng khi mạng chặn mà không có TURN: hai người vào chung một mạng LAN ảo (Radmin VPN, ZeroTier, Tailscale). Hướng dẫn từng bước cho Radmin VPN nằm trong app (mục "Không vào được phòng?" ở màn "Chơi online") và ở `README.md`, mục "Chơi online".
