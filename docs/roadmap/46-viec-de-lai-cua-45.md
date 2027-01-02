# Roadmap 46 — Các việc để lại của roadmap 45

User yêu cầu 25/12/2026: "làm nốt các việc để lại của roadmap 45 đi". Không cần chốt. Giao thức v39, file lưu `version` 14, PGN `Edition` vẫn 43.

## Việc đã làm

| Việc | Kết quả |
|---|---|
| Cờ úp nửa bàn (`banqi`) | 32 quân cờ tướng xáo chung, úp trên bàn 8×4; mỗi lượt lật một quân hay đi một quân, ăn theo bậc. Trong thẻ "Cờ úp". Chơi với bot, hai người một máy, hoặc trong phòng ([facedown.md](../rules/facedown.md#cờ-nửa-bàn-banqi)) |
| Cờ bốn người hai bàn (`bughouse`) | Hai đội hai người, quân ăn được sang tay đồng đội. Thẻ riêng ở màn hình chọn ván; ghế trống là bot ([game.md](../rules/game.md#luật)) |
| Chấp quân, chấp giờ trong phòng online | Chủ phòng chọn ai chấp ai, chấp gì. Lời chấp theo người, nên đấu lại đổi màu vẫn đúng ([prepare.md](../rules/prepare.md#chấp-trong-phòng)) |
| Bạn bè, không cần server | Danh sách bạn trên máy mình, mã bạn bè, thấy ai đang mở app, mời vào phòng một lần bấm ([ladder.md](../rules/ladder.md#bạn-bè)) |
| Câu đố cho ba biến thể của roadmap 45 | Bầy Tốt 23 câu, Đua Vua 27 câu, cờ vịt 40 câu. Câu cờ vịt đòi cả ô đặt vịt ([club.md](../rules/club.md)) |
| Đo bot ở ba biến thể đó | `alphabeta` thắng `greedy` 40–0 ở cả ba; trên thang Fairy-Stockfish, mức 2 được 970 ở Bầy Tốt và 1162 ở Đua Vua, cờ vua đo cùng lúc 931, nên không cần chỉnh ([bots.md](../rules/bots-fog.md#cờ-vịt-đua-vua-roadmap-45)) |

Lỗi cũ tìm ra trong lúc làm, đã sửa: chép FEN của một ván cờ vịt làm mất con vịt. Nay viết bằng `*` và đọc lại đúng ô.

## Cách hiểu của Claude

- **Cờ nửa bàn**: luật phổ biến ở Đài Loan. Người lật quân đầu tiên cầm phe của quân đó; trong game người đi trước vì thế luôn là Trắng. Tốt ăn được Tướng, Tướng không ăn được Tốt. Pháo phải nhảy qua đúng một quân để ăn, kể cả khi ăn quân ngay gần. Quân úp không ăn được. Hòa sau 40 nước liền không ăn, không lật.
- **Bughouse đi theo lượt vòng tròn**, Trắng, Đen, Đỏ, Lam, chứ không phải hai bàn chạy cùng lúc. Chơi cùng lúc thì đồng hồ và mạng quyết định ván cờ, và cả lõi luật giả định mỗi lúc chỉ một người tới lượt.
- **Bughouse không có chiếu**: bắt được Vua là thắng. Vì thế không có tranh cãi "chiếu hết nhưng đồng đội sắp gửi quân sang đỡ".
- **Trong phòng bughouse**, khách vào đầu tiên là đồng đội của chủ phòng.
- **Bạn bè là danh sách của riêng mình**: thêm ai không cần họ đồng ý, nhưng chỉ người nằm trong danh sách của mình mới mời được mình vào phòng. Bạn chỉ thấy mình khi mình đang nhận thách đấu.
- **Ván có chấp, ván mời bạn đều không tính điểm xếp hạng.**

## Không làm

- **Phép chủ động có hồi chiêu**: user đã chốt ở roadmap 04 (Q6) là kỹ năng không có hồi chiêu.
- **Giải đấu**: cần một nơi mọi người cùng tin để xếp cặp và công bố kết quả khi có người tắt máy, tức là một server chạy thật.

Câu đố hằng ngày chung cho mọi người, việc mà roadmap 45 xếp vào nhóm cần server, thật ra đã có từ roadmap 28: trang Câu đố, tab "Trong ngày", ai mở cùng ngày thì ra cùng câu.

## Để lại

- Bot chưa biết thương lượng với đồng đội ở bughouse ("đừng đổi Hậu vội", "cần một Mã"): mỗi bot chỉ tự tính quân mình ăn sẽ vào tay đồng đội.
- `banqi` và `bughouse` chưa có câu đố, và Fairy-Stockfish không chơi hai trò này.
