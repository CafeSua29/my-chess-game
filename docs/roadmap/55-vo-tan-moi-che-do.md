# 55. Vô tận cho mọi chế độ Phiêu lưu

**Trạng thái: XONG** 31/12/2026, nhật ký ở [history/55-vo-tan-moi-che-do.md](../history/55-vo-tan-moi-che-do.md). User yêu cầu 30/12/2026: "có 1 session pve, roguelike đang làm trước bạn nhưng tôi quên bảo nó phải làm cả endless mode cho tất cả các chế độ đó, đợi nó xong thì bạn làm bổ sung". Không có câu hỏi nào phải chốt; những chỗ Claude tự hiểu nằm ở cuối file.

Luật: [rules/quest.md](../rules/quest.md), mục "Vô tận".

## Người chơi có gì

- Trước khi bắt đầu, mỗi chế độ có hồi cuối (Leo tháp, Đột kích, Tháp sương mù, Sinh tử, Săn trùm, Đấu trường tuyển quân, Thủ thành, Thử thách hằng ngày) cho chọn **độ dài**: "Tới trùm cuối" như cũ, hoặc "Vô tận".
- Vô tận giữ nguyên luật riêng của chế độ (sương, thương vong, số mạng, cách bốc đường đi, trụ đủ lượt…) nhưng không có hồi cuối: hạ trùm cuối thì nhận chiến lợi phẩm và sang hồi mới, tới khi hết mạng hay bỏ cuộc.
- Kỷ lục vô tận tính riêng cho từng chế độ, kèm số bước đi xa nhất.
- Chế độ "Vô tận" có sẵn giữ nguyên, không có lựa chọn này.

## Chỗ phải sửa của phần đã có

Đo ngày 31/12/2026 (60 đội mỗi ô): **đi càng sâu địch càng yếu**, nên chế độ "Vô tận" cũ dễ dần. Khi ngân sách vượt giá của quân mạnh nhất, `battle::draw_army` bốc ngẫu nhiên mọi quân, kể cả quân yếu; hàng trước thì luôn là lính.

| Kẻ địch | Bước 28 | Bước 60 | Bước 120 | Ngân sách ở bước 120 |
|---|---|---|---|---|
| Quân tuần tra | 3 944 | 3 909 | 3 790 | 20 100 |
| Chúa rồng | 5 837 | 8 443 | 5 952 | 29 145 |
| Quân vây thành | 6 282 | 5 143 | 4 229 | 36 180 |

## Chia việc

- `crates/quest`: `Run.endless`, hồi cuối của lượt chơi hỏi ở một chỗ, sức địch từ hồi 4, vàng thay di vật khi đã đủ di vật.
- Giao thức v45: `QuestBegin.endless`, `QuestView.endless`.
- Giao diện: chọn độ dài, tên trang, kỷ lục riêng.

## Test bắt buộc

- Mọi chế độ: hạ trùm cuối ở vô tận thì có chiến lợi phẩm và hồi mới; ở độ dài thường vẫn là thắng.
- Sức địch không giảm khi đi sâu; mọi chế độ chơi vô tận tới sâu mà trận nào cũng dựng được.
- Hành trình thường ra y như cũ với cùng seed; `quest.json` cũ (không có `endless`) đọc được.
- Kỷ lục thường và vô tận không lẫn nhau.

## Cách hiểu của Claude (đổi được)

1. **"Tất cả các chế độ đó" là 8 chế độ có hồi cuối.** Chế độ "Vô tận" có sẵn không đổi tên, không gộp vào.
2. **Độ dài chọn trước khi bắt đầu**, không hỏi lúc hạ trùm cuối.
3. **Tới hết hồi cuối, hai độ dài là cùng một hành trình** với cùng seed; vô tận không dễ hay khó hơn ở đoạn đó.
4. **Vô tận không có "thắng"**: nó kết thúc khi hết mạng hay bỏ cuộc, và so bằng điểm cùng số bước.
5. **Từ bước 21 địch mạnh lên nhanh hơn**, cả ở chế độ "Vô tận" có sẵn: trước đây đi càng sâu càng dễ.
6. **Kỷ lục vô tận tách khỏi kỷ lục thường** của cùng chế độ.
7. **Thử thách hằng ngày cũng có vô tận**, cùng seed của ngày đó.

## Để lại

Cả hai việc đã làm ở [roadmap 57](57-phieu-luu-viec-de-lai.md): thắng rồi đi tiếp thành vô tận; địch có hàng quân thứ ba từ bước 41 (trần cũ là 16 ô quân).
