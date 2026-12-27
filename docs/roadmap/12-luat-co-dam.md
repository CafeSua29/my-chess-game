# 12 — Luật cờ đam: bắt buộc ăn, ăn liên tiếp

**XONG (16/12/2026).** Luật ở `docs/rules/game.md` (mục "Bắt buộc ăn", "Ăn liên tiếp"), con số test ở `docs/dev/testing.md`.

## Yêu cầu của user (16/12/2026)

> làm thêm luật cờ đam đúng: bắt buộc ăn, ăn liên tiếp

Roadmap 11 để `checkers-10` không bắt buộc ăn và mỗi nước chỉ ăn một quân. User trả lời mục "cách hiểu" đó bằng yêu cầu này. Không có câu hỏi CẦN CHỐT: hai luật đã rõ, chi tiết theo cờ đam thông thường, chỗ phải chọn ghi ở bảng dưới.

## Đã làm

- **Hai field mới của biến thể**, mặc định tắt, nên các biến thể khác không đổi:
  - `forced_capture = true`: có nước ăn thì danh sách hợp lệ chỉ còn nước ăn; hành động mai phục cũng bị chặn; host từ chối nước không ăn. Tính trên bàn bên đi tin và chỉ tính quân nó thấy (`takes_in_sight`): quân trong sương mà nước dịch chuyển đáp vào được không tính, nên danh sách không lộ sương.
  - `chain_captures = true`: dựng trên lượt nhiều nước của roadmap 04. Sau một nước ăn bằng rule `jump`, nếu quân đó (chưa đổi loại) còn nhảy ăn được thì `Pending { chain: true, may_stop: false }`; danh sách chỉ còn nước `jump` của nó. Validate: cần quân `jump` và `capture_royal`.
- `Pending.chain` và `Continuation.chain`; khóa bảng chuyển vị của bot tính thêm `chain` và `may_stop`. Bot không cần sửa gì khác: tìm kiếm đã không đảo dấu khi vẫn tới lượt mình.
- `checkers-10` bật cả hai luật; mô tả (vi, en) viết lại. `alphabeta` thắng `greedy` 10–0.
- Giao thức: `VariantInfo.forced_capture`, `chain_captures`, `Continuation.chain`, gộp vào v10 (v10 làm cùng ngày, chưa commit).
- Giao diện: chú giải biến thể có hai dòng luật; dòng trạng thái giữa chuỗi ăn là "phải nhảy ăn tiếp" thay cho "phải đi thêm một nước". CLI in đúng ba kiểu lượt dở.
- FSF từ chối hai luật kèm lý do.
- Test: 10 test mới trong `crates/core/tests/mechanics.rs` (gồm test không rò rỉ dưới sương, đã thử bỏ mặt nạ thì fail), test host `chains_of_jumps_go_through_the_host`, `host:smoke`, e2e (chú giải).

## Cách Claude hiểu (đổi được)

| Chỗ | Đã chọn | Lý do |
|---|---|---|
| Nhiều cách ăn | Chọn tùy ý | User không yêu cầu luật "phải ăn nhiều quân nhất" của cờ đam quốc tế; luật đó cần dò trước cả chuỗi |
| Quân nào bị bắt buộc | Mọi quân, kể cả Vua cờ vua của `checkers-10` | Luật đơn giản, giống antichess |
| Quân bị ăn giữa chuỗi | Biến mất ngay sau từng bước | Mỗi bước là một nước riêng; cờ đam quốc tế chỉ nhấc quân ra sau cả chuỗi |
| Quân đam lên hàng cuối giữa chuỗi | Thành Đam vương và hết lượt | Giống cờ đam Anh; cờ đam quốc tế cho đi tiếp như quân thường và chỉ phong cấp khi dừng ở đó |
| Hành động `*stop` của lượt dở khi có nước ăn | Vẫn được | Dừng không phải là đi một nước; chưa biến thể nào gặp |
| Ăn liên tiếp chỉ cho `jump` | Rule khác (Xe ăn thường, Locust trong biến thể khác) không nối chuỗi | Chuỗi chỉ có nghĩa với nước nhảy qua quân bị ăn |
| `checkmate` | Bắt buộc ăn được (chọn trong nước gỡ chiếu); ăn liên tiếp bị từ chối | Luật chiếu không xét qua các bước của chuỗi |

## Để lại

- Luật thắng "đối thủ hết quân hoặc hết nước" để có cờ đam thật không có Vua.
- Luật "phải ăn nhiều quân nhất" (cờ đam quốc tế), tùy chọn.
- Dịch `forced_capture` sang `mustCapture` của FSF khi có biến thể FSF chơi được dùng nó.
