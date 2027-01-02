# Roadmap 27 — Cờ Tư Lệnh: trận hai lượt, bot giữ quân quý, bàn xem trước

User yêu cầu (21/12/2026), không cần chốt:

> làm nốt các việc trong mục còn thiếu/Còn lại đi

"Còn lại" là phần [roadmap 23](23-co-tu-lenh.md) và [25](25-tong-luc.md) để lại: trận hai lượt đi – về cộng điểm, bot không biết giữ con tàu và máy bay cuối cùng, bàn xem trước không vẽ quân được chở, bản đóng gói cũ.

## Thiết kế

| Phần | Cách làm |
|---|---|
| Trận hai lượt | `Series { game, earlier }` trong host (`series.rs`): lượt đi, đổi màu, lượt về, cộng điểm. Chỉ biến thể tính điểm theo quân đã ăn (`commander-total`, `commander-total-fog`). Luật duy nhất trong core là `GameState::match_points`: bỏ ván hay hết giờ thì đối thủ được điểm như bắt được Tư lệnh |
| Nơi chọn | ô "Trận hai lượt đi – về, cộng điểm" khi tạo ván (đấu bot, hai người một máy) và khi mở phòng |
| Sương | `Snapshot.series.total` chỉ cộng điểm người nhận đã biết khi ván đang chơi |
| Lưu ván | bản lưu số 3 có `series`; bản cũ nạp như ván lẻ |
| Bot | chấm mỗi bước của lượt nhiều bước kèm nước đối thủ trả lời, giá của quân khan hiếm, bỏ đếm nước, tìm kiếm rút gọn, cân rủi ro bay vào súng chưa thấy, xét nhiều thế hơn cho ít nước hơn ([bots.md](../rules/bots-measured.md#cờ-tư-lệnh-roadmap-27)) |
| Core | cùng luật, tính nhanh hơn: đi một nước nhanh gấp khoảng 7 lần, tìm nước đe dọa Tư lệnh nhanh gấp 3 |
| Bàn xem trước | `Preview.carried`, `MiniBoard` vẽ quân được chở |
| Giao thức | v23 |

## Test bắt buộc

Điểm hai lượt cộng đúng khi đổi màu, với bot, hai người, phòng; bỏ ván mất 200; lưu giữa trận rồi nạp lại; view và `series` trong sương không nói gì thêm; hàm tìm nước đe dọa trùng với cách tính ngây thơ (test có sẵn `threats_match…` trong `tests/movegen.rs`); bot đo có đối chứng.

## Tiến độ

Xong 22/12/2026, giao thức v23.

- **Trận hai lượt**: xong lượt đi, nút trong hộp hết ván là "Đánh lượt về"; hai bên đổi màu, đồng hồ đặt lại. Thanh người chơi ghi điểm ván này và tổng; dòng trạng thái nói đang ở lượt nào, ai hơn. Đấu bot, hai người một máy, phòng online đều được. Xong lượt về, trong phòng có thể mở trận mới. `janggi` cũng tính điểm nhưng tính quân còn lại, nên không có trận.
- **Bot**: ở `commander-fog`, 500 ms/nước (mức 4), thắng `greedy` 88,8% (80 ván; bot cũ đo cùng lúc, cùng seed: 57,5%); ở 100 ms/nước vẫn như cũ (54% so với 59%, 160 ván mỗi bản). Thắng 100% ở `commander-chess`. Hai nguyên nhân bot yếu: ở 500 ms/nước trong sương nó không xong nổi một lần đoán; và khi quân rời nhóm mà lượt còn dở, nó quên nước trả lời của đối thủ (lỗi có từ roadmap 04). Số đo ở [bots.md](../rules/bots-measured.md#cờ-tư-lệnh-roadmap-27).
- **Bàn xem trước**: vẽ quân được chở. Biến thể có sẵn chưa có thế đầu nào như vậy, nên kiểm bằng biến thể tạm trong test.

### Cách hiểu của Claude

- Đầu hàng, hết giờ hay rời phòng thì đối thủ được 200 điểm (giá Tư lệnh 100 + `bonus` 100), để bỏ ván không có lợi hơn thua. Tác giả không nêu trường hợp này.
- Hai lượt bằng điểm thì cả trận hòa.
- Trong phòng, khách bỏ ghế và người khác vào thì trận bắt đầu lại từ lượt đi.
- Đi lại (`Takeback`) chỉ trong lượt đang đánh.

### Để lại

- ~~Nghĩ rất ngắn thì bot chưa mạnh hơn trước ở `commander-fog` (đo ở 100 ms/nước; mức 3, 150 ms, chưa so với bản cũ): một lần đoán vẫn tốn khoảng 0,1 giây.~~ Xong ở [roadmap 30](30-co-tu-lenh-ghep-luat.md).
- ~~Bot không biết điểm mang từ lượt đi: view không nói, nên lượt về nó chơi như một ván lẻ.~~ Xong ở [roadmap 30](30-co-tu-lenh-ghep-luat.md).
- ~~Lượng giá chưa tính Tư lệnh hở khi không có sương (tìm kiếm tự thấy vài nước).~~ Xong ở [roadmap 30](30-co-tu-lenh-ghep-luat.md).
- ~~Ở các biến thể khác có lượt nhiều bước (`chaos-*`, `dungeon-*`, `chu-shogi`), bot vẫn chấm bước đầu mà không tính nước trả lời: ở `chaos-10` sửa không thấy mạnh hơn.~~ Đo ở [roadmap 30](30-co-tu-lenh-ghep-luat.md): `dungeon-12`, `chu-shogi` cũng không hơn (`chu-shogi` yếu đi), nên giữ như cũ.
- ~~Ghép luật Cờ Tư Lệnh với cách chơi khác, mai phục, cổng, địa hình động (từ roadmap 23).~~ Xong ở [roadmap 30](30-co-tu-lenh-ghep-luat.md).
