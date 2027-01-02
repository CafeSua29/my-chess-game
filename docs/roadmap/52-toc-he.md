# 52. Tộc và hệ: kích mốc theo bộ quân

**Trạng thái: XONG** 31/12/2026. User yêu cầu 30/12/2026: "có 1 session khác đang làm pve/roguelike trước bạn, tham khảo/nghiên cứu và làm thêm về cơ chế/tính năng Kích các mốc tộc/hệ của các quân cờ (các game cờ tự hành như tft, auto chess, ...)". Không có câu hỏi nào phải chốt; những chỗ Claude tự hiểu nằm ở cuối file.

Luật, dữ liệu, bảng mốc: [rules/synergy.md](../rules/synergy.md). Nhật ký và số đo: [history/52-toc-he.md](../history/52-toc-he.md).

## Rút ra từ các game cùng thể loại

Chỉ lấy **cơ chế chung của thể loại**. Tên tộc, hệ, lời và hiệu ứng là của game này.

| Điều thấy được | Áp dụng ở đây |
|---|---|
| Mỗi quân có một tộc và một hệ; đếm **loại quân khác nhau**, hai con giống nhau tính một | Giữ nguyên. Tám Tốt tính là một loại, nên mốc thưởng cho đội quân đa dạng |
| Mốc nhảy bậc (2/4/6, 3/5/7), quân lẻ giữa hai mốc không cho gì | Giữ nguyên; giao diện luôn nói đang có mấy loại và mốc kế cần mấy |
| Luật cấm phối hợp ("chỉ được một Rồng") làm nghèo đội hình | Không tộc hay hệ nào cấm tộc, hệ khác |
| Ấn cho quân ngoài tộc được tính vào tộc; mạnh quá thì méo cả ván | Ấn là trang bị của Phiêu lưu, tốn chỗ trang bị duy nhất của quân đó |
| Thứ cho "+1 tộc" cả đội làm mốc cuối tới quá sớm | Không có |
| Tộc lớn phải có quân chủ lực ở trong tộc | Mỗi tộc hệ có ít nhất một quân mạnh (test kiểm) |
| Quân quá linh hoạt thì ván nào cũng lấy | Mỗi quân đúng một tộc, một hệ |
| Cửa hàng nghiêng về thứ người chơi đang gom | Phần thưởng quân và ấn của Phiêu lưu cũng vậy |

## Người chơi có gì

| Việc | Ở đâu |
|---|---|
| 10 tộc, 8 hệ; 326 quân, mỗi quân thuộc một tộc và một hệ | Thư viện quân: lọc theo tộc hệ, xem các mốc, thẻ của từng quân ghi tộc hệ |
| Mốc trong ván | Mọi trận của Phiêu lưu, cả hai bên; ván ghép có cách chơi **"Tộc hệ"** |
| Biết ai đang có mốc gì | Thanh tộc hệ cạnh bàn, bảng "Quân trong ván", trang quân |
| Xếp quân theo mốc | Màn chọn bộ quân đếm mốc ngay khi xếp, và đánh dấu quân đưa đội lên mốc |
| Xây đội qua hành trình | Trang Phiêu lưu ghi mốc của đội và của địch; phần thưởng nói quân nào làm lên mốc; 18 **ấn** |

## Chia việc

- **Luật thuần** (`crates/core/src/synergy.rs`): đếm, chọn mốc, làm ra loại quân đã được thêm sức mạnh. Sau bước đó ván là một biến thể bình thường, nên movegen, sương, bot và ký hiệu nước dùng lại được.
- **Dữ liệu**: `data/traits/*.toml`, dòng `traits` của từng quân, `data/modes/synergy.toml`, `data/quest/emblems.toml`.
- **Phiêu lưu** (`crates/quest`): đếm quân khỏe của đội, mốc của kẻ địch, ấn, phần thưởng nghiêng.
- **Giao thức v44**, giao diện (`synergy.ts`, `SynergyPanel.tsx`), lệnh đo `chess-cli tiers`.

## Cách hiểu của Claude (đổi được)

1. **Mốc chốt lúc bắt đầu ván**, không tụt khi quân chết. Nếu đếm theo quân còn sống thì trong sương, mốc của địch tụt sẽ báo cho đối thủ biết quân nào vừa chết.
2. **Vua (thủ lĩnh) được đếm nhưng không nhận sức mạnh**, để bắt Vua vẫn dễ như cũ.
3. **Kẻ địch của Phiêu lưu cũng kích được mốc.** Trước trận có ghi rõ.
4. **Có cả trong ván ghép từ menu**, không chỉ PvE; ở đó nó là một cách chơi phải bật, thắng bằng bắt Vua.
5. **Không tính vào điểm khi xếp bộ quân**: mốc là phần thưởng của việc xếp quân khéo.
6. **Tộc hệ của từng quân do Claude xếp** theo tên và gốc của nó. Đổi một quân: sửa dòng `traits` trong file của nó.

## Để lại

- Bàn lục giác, bàn Tam Quốc, bàn Cờ Tư Lệnh chưa có tộc hệ: quân ở đó là các họ riêng, mỗi họ quá ít quân mạnh để chia tộc.
- Chế độ Phiêu lưu xoay quanh tộc hệ và ghép ba quân giống nhau: đã làm ở [roadmap 57](57-phieu-luu-viec-de-lai.md) (chế độ Hội tộc).
