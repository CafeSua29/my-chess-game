# Roadmap 31 — Khách trong phòng mang bộ quân riêng, cấm quân trong phòng

User yêu cầu (22/12/2026), không cần chốt:

> cho khách trong phòng online mang bộ quân riêng và cấm quân

Đây là mục "Để lại" của [roadmap 28](28-chuan-bi-van-va-cau-lac-bo.md). Luật ở [prepare.md](../rules/prepare.md#trong-phòng-online).

## Thiết kế

| Phần | Cách làm |
|---|---|
| Mở phòng | `OpenRoom.own_armies` (khách tự mang bộ quân), `OpenRoom.ban_turns` (mỗi người cấm mấy quân). Giao diện: phần "Đội hình" khi tạo phòng có thêm "Đội hình của khách" và "Cấm quân trước ván" |
| Phần chuẩn bị | trước mỗi trận: cấm theo lượt (`RoomBan`, bot cấm tự động), rồi mọi người chốt bộ quân (`BringArmy`); đủ thì host ghép ván với các bộ đó (`room_draft.rs`) |
| Bí mật | bộ quân chỉ người mang biết cho tới khi ván bắt đầu; ai cũng phải chốt lại ở mỗi trận để "sẵn sàng" không lộ ai có quân bị cấm; trước ván đầu phòng hiện biến thể trơn |
| Giao diện | `RoomDraft.tsx`: ô cấm của từng người, bảng quân để cấm khi tới lượt, bộ dựng đội hình (dựng bằng host của chính máy đó), nút "Sẵn sàng" |
| Giao thức | v27 |

## Tiến độ

Xong 22/12/2026.

### Cách hiểu của Claude

- Ai không tự mang thì chơi bộ của chủ phòng, như trước roadmap này; chủ phòng không mang thì quân thường của bàn.
- Cấm lại ở mỗi trận mới (đấu lại, khách mới, bắt đầu sớm). Lượt về của trận hai lượt giữ nguyên quân cấm và bộ quân.
- Không có giới hạn thời gian cho phần chuẩn bị: ai không chọn thì chủ phòng mời ra (`RemoveGuest`), như khi mất kết nối.
- Khách không tự chọn được "đối thủ bốc ngẫu nhiên" trong phòng: phòng chỉ có bộ của từng người và bộ của chủ phòng.
