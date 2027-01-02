# Roadmap 17, 18, 19 — nhật ký

Đi lại online, phân tích sau ván, hòa khi nhiều người, nhập PGN/FEN

Đặc tả và việc để lại: [docs/roadmap/17-van-dau-nang-cao.md](../roadmap/17-van-dau-nang-cao.md).

Chọn ván nhiều lớp (loại cờ × cách chơi × bàn × bot), menu chính, thông tin quân trong trận

Đặc tả và việc để lại: [docs/roadmap/18-chon-van-nhieu-lop.md](../roadmap/18-chon-van-nhieu-lop.md).

Cờ Tam Quốc (cờ tướng 3 người)

Đặc tả và việc để lại: [docs/roadmap/19-co-tam-quoc.md](../roadmap/19-co-tam-quoc.md).

## Nhật ký

- **Roadmap 17, 18, 19** (17–18/12/2026, user yêu cầu, không cần chốt), giao thức v14:
  - **17**: xin đi lại trong phòng online (`Takeback`/`DeclineTakeback`, `Snapshot.takeback_offer`); đề nghị hòa với mọi số người (`draw_offer = { by, agreed }`); phân tích sau ván (`AnalyzeGame`, alpha-beta 40 000 nút trên bàn thật, 5 mức nhận xét, giao diện tô màu nước và tổng kết) và bàn phân tích (`Analysis*`), chỉ mở khi không còn gì bị che; nhập PGN/FEN (`ImportGame`, header của Fog Chess để mở lại đúng ván ghép). → `docs/roadmap/17-van-dau-nang-cao.md`
  - **18**: chế độ thành hai lớp (`layer`: loại cờ `classic`, `custom`; cách chơi `fog`, `terrain`, `forest`, `objects`, `ambush`), chuỗi `army+rule+…` (quân tùy biến + sương mù chơi được), `chaos` cũ vẫn đọc được với đúng bản đồ cũ; tab "Ván mới" 4 lớp; **menu chính** thay bàn trống lúc mở app; thông tin quân khi rê chuột, thẻ quân (phím `i`). → `docs/roadmap/18-chon-van-nhieu-lop.md`
  - **19**: Cờ Tam Quốc (`Geometry::Kingdoms`, ba nửa bàn cờ tướng nối ở bờ sông, ngã ba ở cột giữa), quân `kingdom_general` và `kingdom_banner`, luật thu phục (`annex`), biến thể `three-kingdoms`, `three-kingdoms-fog`; bàn vẽ ba nửa quanh tâm, tên Thục/Ngụy/Ngô. Sửa thêm: FSF không cản chân được nhảy (1, 3) mà trước đó bị dịch im lặng, nay từ chối kèm lý do. → `docs/roadmap/19-co-tam-quoc.md`
  - Lỗi tìm ra khi chạy e2e: cột phải vẫn render bản ẩn của form khi trang rộng (hai bản của mọi ô nhập), nay chỉ render một bản.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 17, 18, 19 (18/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass, 7 bước trong 376,2 s: fmt, clippy, 507 test Rust, 57 file type sinh khớp, tsc hai phía, 144 test vitest |
| `npm run host:smoke` | pass; giao thức 14, 39 biến thể, 234 quân, `AnalyzeGame` và bàn phân tích (d4, nước hay nhất d5), `ImportGame` FEN và nước PGN sai, `ListModes` 2 loại cờ + 5 cách chơi, `custom+fog` trên `square-10`, `chaos` cũ ra `chaos-square-10`, `three-kingdoms` 39 nước đầu, phòng sương: xin đi lại rồi từ chối, khách không phân tích được khi đang chơi |
| `npm run e2e` | pass: `smoke.mjs` 57 ảnh (menu chính, thiết lập theo lớp, `custom+fog`, rừng kéo theo sương, phân tích sau ván, bàn phân tích, nhập FEN, Tam Quốc, thẻ quân), `online.mjs` 8 ảnh (xin đi lại trong phòng: chủ phòng từ chối khách, rồi khách cho chủ phòng đi lại e4). Đã xem ảnh 00, 00b, 28b, 31b, 43, 44, 46, 47, 49, online-03a |
| Đếm quân FSF dịch được (test tạm, đã xóa) | 137 / 234 (`kingdom_general` được, `kingdom_banner` bị từ chối) |

## Cách hiểu của Claude (đổi được)

- **Cờ Tam Quốc, cách hiểu của Claude, nên xem lại trước tiên** (Claude không xem được video; bảng đầy đủ ở `docs/roadmap/19-co-tam-quoc.md`): Cờ hiệu đặt ở c3, g3; **Tốt đứng ngay trên bờ sông** (hàng 5 của mỗi nửa) nên tốt chạm tốt nước bên cạnh từ nước đầu và tốt cột giữa ăn được cả hai nước kia (muốn xếp như cờ tướng thì đổi hàng `setup` trong `data/variants/three-kingdoms*.toml`); chỉ cột giữa qua sông rẽ được hai đường; không có luật hai Tướng đối mặt; "chiếu dây chuyền" không có luật riêng (bắt Chúa công là thắng); quân thu phục đổi màu ngay, đứng nguyên chỗ. Nếu video có luật khác, user ghi lại để Claude sửa.
- **Roadmap 17 và 18, cách hiểu của Claude** (đổi được; `docs/roadmap/17-van-dau-nang-cao.md`, `18-chon-van-nhieu-lop.md`): phân tích và bàn phân tích mở được ngay trong ván đấu bot không sương (ngoài ra chỉ sau ván); ngưỡng nhận xét 50/100/300 centipawn; ván nhập dùng bot và mức trong cài đặt, không nói biến thể thì là cờ vua chuẩn; Rừng là cách chơi riêng và kéo theo Sương mù; tổ hợp chiếu hết trừ khi có phần cần bắt vua; địa hình của các cách chơi cộng lại (tối đa 50%).

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 17–19 bằng tay**: tiếng của lời xin đi lại, cảm giác của bàn Tam Quốc (cỡ quân, đường kẻ trên màn hình nhỏ), tốc độ phân tích một ván dài (mỗi thế 40 000 nút; ván 80 lượt khoảng 81 lần tìm kiếm).
