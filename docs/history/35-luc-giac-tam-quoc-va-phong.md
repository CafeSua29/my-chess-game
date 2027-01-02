# Roadmap 35 — nhật ký

Các việc còn lại: bàn Tam Quốc với mai phục, rừng, bom, cổng, mọi loại cờ, bộ quân, cấm quân; bàn lục giác với mọi loại cờ (32 quân mới) và chiếu hết; hòa vì không đủ quân; lưu ván của phòng online, đồng hồ chờ người mất kết nối; bot đoán quân của từng đối thủ, tìm chiếu hết ở cờ thả quân

Đặc tả và việc để lại: [docs/roadmap/35-luc-giac-tam-quoc-va-phong.md](../roadmap/35-luc-giac-tam-quoc-va-phong.md).

## Nhật ký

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

## Quyết định

- **Roadmap 35, cách làm** (22/12/2026): khoảng cách là bảng tính sẵn trong `Variant` theo hình bàn, code luật không tự đo; ván cũ đo bằng `reach_apart`. Mọi luật mới có thể làm ván lưu cũ ra khác nằm sau `Choices.legacy_rules`. Hòa vì không đủ quân chỉ xét khi chắc chắn không ai chiếu hết được nữa (`Variant::dies_out`). Ván của phòng lưu ở máy mở phòng và chỉ mở lại thành phòng, không thành ván ở máy này, vì người ngồi đó sẽ thấy bàn của cả hai bên. Bot tìm chiếu hết chỉ khi nghĩ theo thời gian.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 35 (23/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 716 giây: 983 test Rust (Fairy-Stockfish bắt buộc, không test nào bị bỏ qua), 266 test vitest, type giao thức đồng bộ |
| `npm run host:smoke` | qua (giao thức 31, 74 biến thể); bước mới: lưu ván của phòng, mở lại, người cũ nhận đúng ghế. Có lần quá hạn 30 giây khi cargo đang biên dịch song song; chạy lại lúc máy rảnh thì qua |
| `npm run e2e` | qua `smoke.mjs`, `club.mjs`, `online.mjs` (96 bước). Ảnh mới đã xem: `36b-hex-arcane.png`, `38` (gợi ý có %), `48c-kingdoms-custom.png`, `online-14` tới `online-16`. Có lần bước premove quá hạn lúc CPU 100%, chạy lại thì qua |
| `npm run dist` | `app/dist/FogChess-0.1.0-portable.exe`, 107,5 MB (chưa mở thử bản đóng gói) |
| Bot | số đo ở `docs/rules/bots.md` |

## Cách hiểu của Claude (đổi được)

- **Roadmap 35, cách hiểu của Claude** (đổi được; `docs/roadmap/35-luc-giac-tam-quoc-va-phong.md`):
  - Hòa vì không đủ quân chỉ ở cờ vua thuần (không địa hình, thả quân, luật ghép hay quân lạ); hai Mã với một Vua thì chưa hòa.
  - Bàn lục giác hai người là chiếu hết, trừ khi có sương, mai phục; ván lục giác cũ đã lưu vẫn là bắt vua.
  - Đồng hồ chờ người mất kết nối tối đa 2 phút mỗi người cho cả ván, không hồi lại.
  - Chỉ người mở phòng lưu được ván; khách cũ nhận lại ghế theo tên.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 35 bằng tay**: Cờ Tam Quốc với "Mai phục" + "Rừng"; bàn lục giác hai người với "Quân huyền thuật"; phòng online hai máy: lưu ván, đóng app, mở lại chơi tiếp; rút mạng máy khách khi tới lượt nó để xem đồng hồ đứng lại.
