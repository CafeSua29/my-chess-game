# Roadmap 36 — nhật ký

Số hàng quân (3–7) và hàng Tốt ngẫu nhiên trên bàn chữ thập, lục giác, bàn của cờ khác; chỉnh lượng từng loại địa hình, vật thể, cổng; 5 quân lục giác nhẹ, 3 bàn mới

Đặc tả và việc để lại: [docs/roadmap/36-so-hang-quan-moi-ban-va-luong-dia-hinh.md](../roadmap/36-so-hang-quan-moi-ban-va-luong-dia-hinh.md).

## Nhật ký

- **Roadmap 36 — số hàng quân, hàng Tốt ngẫu nhiên trên mọi bàn, chỉnh lượng địa hình** (23/12/2026, user yêu cầu "làm nốt các việc để lại của roadmap 34 đi", không cần chốt), giao thức v32, file lưu vẫn `version` 8:
  - **Số hàng quân** (3–7) có thêm trên bàn chữ thập, lục giác và bàn của cờ khác khi bàn đủ sâu; bàn không đủ sâu thì từ chối kèm lý do. Ba bàn mới: `cross-16`, `cross-16-3`, `hex-15`.
  - **Hàng Tốt ngẫu nhiên** có thêm trên bàn lục giác (họ mới `hex_light`, 5 quân) và bàn của cờ khác, trừ `minishogi`, `commander`.
  - **Lượng địa hình**: từng loại địa hình không/ít/vừa/nhiều, từng vật thể và cổng 0–3 mỗi bên (`crates/core/src/amounts.rs`, `app/src/renderer/src/mapAmounts.ts`); dùng được khi đấu bot, nhiều người một máy, phòng online; có trong file lưu và PGN.
  - Ván cũ không đổi: 14 490 tổ hợp chế độ, bàn, seed cũ ra giống hệt bản trước.
  - Lỗi cũ tìm ra khi chạy test, đã sửa: một test của phòng online nạp lại dữ liệu 40 lần, làm bộ test host mất nhiều phút.
  - → `docs/roadmap/36-so-hang-quan-moi-ban-va-luong-dia-hinh.md`
- **Ô màu của người chơi thành hình tròn** (23/12/2026, user yêu cầu): sửa một chỗ, `.color-chip` trong `styles.css`, nên phòng online, cấm quân, danh sách nước, chỗ chọn màu, xếp thế cờ và màn che chuyển lượt cùng đổi; thêm `flex: none` để tên dài không ép nó thành bầu dục. Chỉ CSS. `npm run check` qua 7 bước (484 giây: 993 test Rust, 266 test vitest), `npm run e2e` qua cả ba file; đã xem `28c-setup-players.png`, `34-cross-four.png`, `62-curtain.png`, `online-11-room-ban.png`. Chưa đóng gói lại.

## Quyết định

- **Roadmap 36, cách làm** (23/12/2026): không tăng `VERSION` của file lưu (8) và `Edition` (35), vì mọi tổ hợp ghép được trước đây ra đúng ván cũ; chỉ có thêm tổ hợp mới. Lượng đúng bằng thường thì bỏ khỏi `Choices` (`trimmed`), nên không để lại dấu trong file. Ba bàn cũ quá chật thì thêm bàn mới thay vì nới bàn cũ: nới là đổi ván đã lưu.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 36 (23/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 706 giây (máy đang bận): 1019 test Rust, gồm các test sinh type (Fairy-Stockfish bắt buộc, không test nào bị bỏ qua), 273 test vitest, type giao thức đồng bộ |
| `npm run host:smoke` | qua (giao thức 32, 77 biến thể) |
| e2e | qua `smoke.mjs`, `club.mjs`, `online.mjs`, chạy song song sau một lần build: 93 bước, 148 ảnh. Ảnh mới đã xem: `71` (số hàng quân), `76`, `76b`, `77` (chỉnh lượng), `78`, `79`, `80` (đội quân dày trên `cross-16`, `hex-15`, bàn cờ tướng), `online-10a-room-map.png` |
| So với bản trước | 14 490 tổ hợp chế độ, bàn, seed: ván nào trước đây ghép được thì ra giống hệt |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,5 MB. Lần đầu bị dừng giữa chừng vì hết thời gian chờ của lệnh (máy đang bận), lần chạy lại xong |

## Cách hiểu của Claude (đổi được)

- **Roadmap 36, cách hiểu của Claude** (đổi được; `docs/roadmap/36-so-hang-quan-moi-ban-va-luong-dia-hinh.md`):
  - Trên bàn của cờ khác, "hàng Tốt" là Tốt, Binh, Lính của cờ đó; chỗ trống phía sau lấp bằng quân cùng cột ở hàng sau, chỗ của Tướng là quân mạnh nhất.
  - Bàn chữ thập 12, 14 và lục giác 11, 13 hai, năm, sáu người vẫn chỉ có 2 hàng: thêm hàng thì hai đội quân chạm nhau. Muốn nhiều hàng hơn thì dùng ba bàn mới.
  - Địa hình "nhiều" là gấp đôi, "ít" là một nửa; vật thể và cổng tối đa 3 mỗi bên. Tắt hết mọi thứ của một cách chơi thì không cho, phải bỏ cách chơi đó.
  - Lượng đã chọn được nhớ cho ván sau, tới khi bấm "Về như thường".

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 36 bằng tay**: 4 hàng quân + Hàng Tốt ngẫu nhiên trên `Lục giác 15` và bàn cờ tướng; "Địa hình" tắt đá, nhiều bùn; "Vật thể" 3 bom, 2 cặp cổng; một phòng online có bản đồ tự chỉnh.
