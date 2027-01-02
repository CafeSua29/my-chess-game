# Roadmap 30 — Cờ Tư Lệnh ghép với cách chơi khác, bot biết điểm lượt đi

User yêu cầu (22/12/2026), không cần chốt:

> làm nốt các việc còn thiếu/còn lại/chưa làm đi

"Còn lại" là phần [roadmap 23](23-co-tu-lenh.md) và [27](27-co-tu-lenh-viec-de-lai.md) để lại: ghép luật hiệp đồng với cách chơi khác, mai phục, cổng, địa hình động; bot không biết điểm mang từ lượt đi; bot nghĩ rất ngắn ở `commander-fog` chưa mạnh hơn; lượng giá chưa tính Tư lệnh hở; thử cách chấm lượt nhiều bước ở biến thể khác.

## Thiết kế

| Phần | Cách làm |
|---|---|
| Bàn Cờ Tư Lệnh | bàn `commander` (`base = "commander-chess"`) trong nhóm "Bàn của cờ khác": chọn Cờ Tư Lệnh rồi thêm cách chơi. Quân giữ nguyên: chỉ loại cờ "Cổ điển" (quân của chính ván đó), không bộ quân, không cấm quân, không thế cờ riêng (lý do hiện trên thẻ bị khóa) |
| Cách chơi đi được | sương mù, mai phục, rừng, địa hình, vật thể (không có kho báu), bẫy, cổng dời chỗ, hết nước là thua, tuyệt chủng, bắt buộc ăn, chiếu n lần |
| Cách chơi bị từ chối | xáo hàng sau, hai bên khác quân, atomic, súng trường, Circe, Andernach, Benedict, thả quân, hai nước một lượt, lũy tiến, ăn hết để thắng: chúng đổi quân, đổi điều một lần ăn làm, hay đổi số nước một lượt |
| Ô của cách chơi | chỉ đặt trên đất liền (`ground`, loại ô nhiều nhất trong các ô trống giữa hai bên) và **nằm trên** nó (`over`): ô đó vừa theo luật của nó vừa giữ luật vào được của đất liền. Biển và bờ biển giữ nguyên |
| Core | bộ đi `corps.rs` hiểu cổng, bùn, bẫy, bom, băng, thánh địa, dòng chảy, sự kiện địa hình; luật ghép (bắt buộc ăn, tuyệt chủng tính cả quân được chở, chiếu n lần, hết nước là thua) |
| Mai phục và rừng | nhóm quân vào mai phục được, trừ nhóm có Tư lệnh; quân rời nhóm ẩn vẫn ẩn, ăn quân thì lộ; rừng che nhóm không có Tư lệnh. Va chạm: nước dừng ở ô cuối trước quân ẩn, phát bắn vào đường có quân ẩn không xảy ra, súng phòng không ẩn bắn thì lộ (`GameState::meet_truth`) |
| Bot, trận hai lượt | `PlayerView.earlier_points`: điểm hai bên mang từ lượt đi, chỉ có ở lượt về. Tìm kiếm tính thắng thua theo tổng điểm cả trận (`Limits.earlier`) |
| Bot nghĩ ngắn trong sương | khi giờ ít, chấm trước những nước ít bị bắn rơi và có lợi nhất; lần đoán làm dở vẫn được dùng |
| Bot không sương | lượng giá phạt Tư lệnh có quân địch trong tầm ăn cộng một (`EXPOSED`) |
| Giao thức | v26 (`PlayerView.earlier_points`) |

## Test bắt buộc

Mỗi cơ chế bản đồ với quân hiệp đồng (cổng, bùn, bẫy, bom, băng, thánh địa, dòng chảy, ô nằm trên ô khác), mỗi luật ghép, mỗi va chạm với quân ẩn; ván ngẫu nhiên có mai phục không bao giờ lộ nhóm bị che (`crates/core/tests/corps_map.rs`); bàn `commander` chỉ nhận loại cờ cổ điển và đúng các cách chơi trên, ô nằm trên đất liền, không kho báu, từ chối bộ quân, cấm quân, thế cờ kèm lý do, ván ngẫu nhiên giữ sương (`crates/data/tests/commander_board.rs`); `earlier_points` chỉ có ở lượt về (`crates/host/tests/series.rs`); bot ăn Tư lệnh khi đủ thắng cả trận và không ăn khi thua trận (`crates/brain/tests/corps.rs`); bot đo có đối chứng.

## Tiến độ

Xong 22/12/2026, giao thức v26.

- **Bàn Cờ Tư Lệnh với cách chơi khác**: chọn ở bước "Bàn", nhóm "Bàn của cờ khác" (10 bàn). Ô của cách chơi rải trên đất liền giữa hai bên, đối xứng như mọi ván ghép.
- **Mai phục, rừng, cổng, địa hình động** chạy với quân chở quân, bắn không rời chỗ và phòng không. Ván ngẫu nhiên có mai phục: hơn 3 000 lần nhóm quân bị che, có va chạm, view không lần nào lộ.
- **Bot biết điểm lượt đi**: lượt về chơi cho tổng điểm (ví dụ không ăn Tư lệnh nếu 200 điểm đó vẫn thua trận, mà tìm ăn thêm quân trước).
- **Bot nghĩ ngắn trong sương** (`commander-fog`, `alphabeta` với `greedy`): 100 ms/nước, máy rảnh 95,8% (bản cũ cùng seed 92,5%, 120 ván); bốn trận chạy cùng lúc 90,0% (bản cũ 81,9%, 160 ván); 50 ms/nước 88,3% (87,5%).
- **Tư lệnh hở** (không sương, 100 ms/nước, bản mới với bản không có lượng giá này): `commander-chess` 55,6% (160 ván), `commander-total` 61,9% (80 ván); gộp 57,7%. Trong sương thì ngang: `commander-fog` 51,7% (120 ván).
- **Tính nước trả lời khi lượt còn dở ở biến thể khác** (100 ms, bật cho mọi biến thể so với chỉ Cờ Tư Lệnh): `dungeon-12` 48,1%, `chu-shogi` 40,0% (80 ván mỗi biến thể); cùng `chaos-10` của roadmap 27 (47,3%) thì không biến thể nào hơn, nên vẫn chỉ bật cho Cờ Tư Lệnh.

Số đo ở [bots.md](../rules/bots-measured.md#cờ-tư-lệnh-roadmap-30).

### Cách hiểu của Claude

- Tác giả Cờ Tư Lệnh không nói gì về ghép luật; Claude giữ nguyên quân và thế đầu, chỉ thêm luật không đổi quân.
- Kho báu bị bỏ khi ghép "Vật thể": nó biến quân thành quân khác, mà quân hiệp đồng không có quân để biến thành. Mô tả ván nói rõ điều này.
- Va chạm với quân ẩn theo luật mai phục chung: quân dừng ở ô cuối nó đi được trước quân ẩn, quân ẩn lộ, hết lượt. Phát bắn (không rời chỗ) gặp quân ẩn trên đường thì không bắn.
- Nhóm có Tư lệnh không ẩn được (như Vua trong mai phục).
- `earlier_points` chỉ có ở lượt về; lượt đi không có gì mang theo.

### Để lại

- Bàn Cờ Tư Lệnh với bộ quân khác, cấm quân, thế cờ riêng: làm xong ở [roadmap 33](33-ban-do-va-ban-cua-co-khac.md), chỉ với quân của Cờ Tư Lệnh; quân của cờ khác vào từ [roadmap 37](37-quan-khach-va-ban-do-theo-seed.md).
