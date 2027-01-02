# 07 — Online

**XONG** 15/12/2026 (làm cùng roadmap 06). Việc đã làm, quyết định và các cách hiểu của Claude: [docs/history/07-online.md](../history/07-online.md). Đặc tả giao thức phòng và lớp mạng: [docs/protocol-online.md](../protocol-online.md), mục "Chơi online".

User chốt 15/12/2026: "tôi không có server, kiến trúc online bạn tự chốt sao cho hợp lý, tối ưu nhất là được, không cần tài khoản, dùng mã phòng là được". Không có bảng xếp hạng.

## Đặc tả gốc

**07 — Online.** Crate `chess-server` (axum + WebSocket). Tách `Host` thành `Match` với 2 ghế (người hoặc bot). Dùng cùng envelope JSON, thêm `CreateRoom`/`JoinRoom`/`Reconnect` và sự kiện push "tới lượt bạn" kèm view mới. Renderer tách interface `Transport` gồm `IpcTransport` và `WsTransport`. **CẦN CHỐT VỚI USER**: hosting ở đâu, có tài khoản hay chỉ dùng mã phòng, có bảng xếp hạng không. Seed của bot do server sinh, không nhận từ client và không gửi ra trước khi ván kết thúc.

Đã làm khác đặc tả vì không có server: không có `chess-server`; máy tạo phòng chạy ván trong chess-host của nó (`OpenRoom`, `JoinRoom`, `Reconnect`, `Rematch`, `LeaveRoom` cùng envelope JSON), máy khách nối vào bằng WebRTC. `Match` hai ghế và sự kiện push có như đặc tả. Phòng online không có bot, nên không có seed.

## Để lại

- **Không kèm máy chủ TURN** (từ roadmap 24 người chơi có TURN riêng thì điền trong Cài đặt): hai máy mà cả hai đều sau NAT đối xứng (một số mạng di động, mạng công ty) không nối thẳng được. Từ 15/12/2026 (bổ sung theo yêu cầu của user) ván khi đó **tự chuyển qua relay** trên chính các broker MQTT, mã hóa bằng khóa riêng của từng khách (ECDH): chậm hơn và phụ thuộc giới hạn của broker công khai. Muốn nối thẳng thì hai người vào chung một mạng LAN ảo; app có hướng dẫn từng bước cho Radmin VPN. Chi tiết: `docs/protocol-online.md`, mục "Relay qua broker".
- **Chủ phòng là authority**: người chạy máy tạo phòng mà sửa app hay đọc bộ nhớ thì thấy được sương. Không chống được khi không có server trung lập.
- ~~Không có người xem, không có phòng nhiều hơn 2 người, không có bot trong phòng~~: bot trong phòng từ roadmap 15, nhiều khách từ roadmap 24, người xem từ [roadmap 39](39-viec-con-lai-3.md). Không có danh sách phòng công khai hay ghép cặp ngẫu nhiên (cần server).
- Broker công khai (EMQX, HiveMQ) có thể đổi chính sách; khi đó sửa `DEFAULT_SIGNAL` trong `app/src/main/online.ts`.
