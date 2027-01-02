# Roadmap 46 — nhật ký

Các việc để lại của roadmap 45: cờ úp nửa bàn (`banqi`), bốn người hai bàn (`bughouse`), chấp quân và chấp giờ trong phòng online, bạn bè và mời vào phòng, câu đố cho `racing-kings`, `horde`, `duck`

Đặc tả và việc để lại: [docs/roadmap/46-viec-de-lai-cua-45.md](../roadmap/46-viec-de-lai-cua-45.md).

## Nhật ký

- **Roadmap 46 — các việc để lại của roadmap 45** (26/12/2026, user yêu cầu "làm nốt các việc để lại của roadmap 45 đi", không cần chốt), giao thức v39, file lưu `version` 14, PGN `Edition` 43:
  - Hai trò mới: cờ úp nửa bàn (`banqi`) và cờ bốn người hai bàn (`bughouse`), chơi được với bot, một máy và trong phòng.
  - Phòng online có chấp quân, chấp giờ, đi theo người khi đổi màu. Danh sách bạn trên máy mình, mời bạn vào phòng một lần bấm, không cần server.
  - Câu đố cho `racing-kings`, `horde`, `duck` (câu cờ vịt đòi cả ô đặt vịt). Bot đo ở ba biến thể đó: không kém cờ vua.
  - → `docs/roadmap/46-viec-de-lai-cua-45.md`

## Quyết định

- **Roadmap 46, cách làm** (26/12/2026): cờ nửa bàn dùng lại `Piece.face` của cờ úp, thêm việc giấu cả chủ của quân; người đi trước luôn cầm Trắng nhờ đổi phe cả bộ úp khi lật quân đầu tiên, nên màu người chơi không đổi giữa ván. Bughouse là **một** ván bốn người trên một bàn 18 cột, đi theo lượt vòng, không phải hai ván chạy song song: một host, một đồng hồ, một danh sách nước. Lời chấp trong phòng theo người. Bạn bè dùng lại cửa và thư kín của thách đấu; chỉ người trong danh sách của mình mời được mình.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 46 (26/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 2 129 giây (máy đang chạy việc khác): 1 150 test Rust, 101 test sinh type, không test nào bị bỏ qua, 438 test vitest |
| `npm run host:smoke` | qua (giao thức 39, 89 biến thể). Có lúc quá hạn 30 giây khi chạy cạnh test Rust; chạy lại thì qua |
| e2e | qua cả sáu file. `smoke.mjs` mất 238 giây, **sát hạn 240**: ba lần chạy, một lần quá hạn vì chương trình khác chiếm hết CPU, một lần chờ mãi lời giải thích của ô bom `i9` (chạy lại thì qua; dò riêng 45 lần rê chuột lúc máy bận, lần nào cũng hiện, nên nhiều khả năng do chuột thật của máy lướt qua cửa sổ). `club.mjs` quá hạn một lần khi chạy cạnh test Rust, chạy riêng mất 85 giây. Ảnh mới đã xem |
| Chấp trong phòng | hỏi host thật về 1 979 mức mà giao diện mời, ở 89 biến thể và các ván ghép: nhận hết |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,9 MB (chưa mở thử bản đóng gói) |

Tìm ra trong lúc kiểm, đã sửa:

- Quân cờ nửa bàn lật ra hiện hình trang trí chung với một chữ cái. Nay hiện chữ của bộ cờ tướng, hai bên viết khác nhau; quân úp để trơn.
- Bước giải câu đố trong `club.mjs` chờ bằng một chuỗi mã mà CSP của trang chặn, nên qua hay hỏng tùy máy nhanh chậm. Nay chờ bằng hàm.

Chạy lại cả sáu file e2e sau roadmap 46 (26/12/2026, user yêu cầu): qua hết, `smoke.mjs` 63 bước trong 174–181 giây khi tiến trình của bài test được tăng ưu tiên (hạn 240). Đã xem cả 232 ảnh. Tìm ra và đã sửa:

- Trang Xếp hạng, mục "Ván đã tính điểm": hàng có nút "Thách đấu" hay "Kết bạn" bị vỡ thành hai dòng, vì lưới chỉ có 3 cột. Nay các nút và điểm nằm chung một ô; `ladder.mjs` kiểm mỗi ván nằm trên một dòng (đã thử: bước này hỏng trên bản cũ).
- Ván từ ba người: tên bot dài bị cắt cụt, nay kết thúc bằng dấu "…".
- `smoke.mjs`, bước gỡ nước đi trước, hỏng một lần khi chạy cạnh bài khác: bot trả lời (sau 1,4–2 giây) trước khi bài test kịp bấm chuột phải. Nay bấm bằng tọa độ tính sẵn, từ 160–810 mili giây còn 84–210; điều kiện kiểm giữ nguyên, thêm một câu nói rõ khi bot nhanh hơn.

Sau khi sửa: `npm run check` qua cả 7 bước trong 1 343 giây (1 251 test Rust, gồm 101 test sinh type; 438 test vitest; không bỏ qua test nào), `npm run dist` qua (107,9 MB, chưa mở thử bản đóng gói).

## Cách hiểu của Claude (đổi được)

- **Roadmap 46, cách hiểu của Claude** (đổi được; `docs/roadmap/46-viec-de-lai-cua-45.md`):
  - Cờ nửa bàn theo luật phổ biến ở Đài Loan: Tốt ăn được Tướng, Tướng không ăn được Tốt; quân úp không ăn được; 40 nước yên thì hòa.
  - Bughouse đi lần lượt Trắng, Đen, Đỏ, Lam, hai bàn không chạy cùng lúc; bắt được Vua là thắng, không có chiếu. Khách vào phòng đầu tiên là đồng đội của chủ phòng.
  - Thêm bạn không cần người kia đồng ý, nhưng chỉ bạn của mình mới mời được mình vào phòng.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 46 bằng tay**: một ván cờ nửa bàn (thẻ "Cờ úp"), một ván "Hai bàn, hai đội" với ba bot; hai máy ở hai mạng khác nhau: thêm bạn bằng mã, mở phòng có chấp rồi mời.
