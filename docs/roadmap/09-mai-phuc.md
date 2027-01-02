# 09 — Mai phục (quân ẩn)

**XONG phần lõi (14/12/2026).** Luật đã cài mô tả ở `docs/rules/ambush.md`; con số test ở `docs/dev/testing.md`. File này giữ lại quyết định của user, chỗ làm khác thiết kế đề xuất ban đầu, và việc còn lại.

## User đã chốt (14/12/2026)

> mai phục là 1 action, tốn nước đi, làm cho 1 quân biến mất với bên kia trên bàn cờ, thêm luôn quân trinh sát cx đc, giá trị và cách đi của quân ẩn như quân đó lúc bình thường vì mai phục chỉ là 1 action giấu quân, quân vẫn là chính nó

| Câu hỏi | Trả lời |
|---|---|
| Mai phục là gì? | **Một hành động tốn một nước đi**, không phải loại quân mới. Quân nào không phải vua cũng dùng được |
| Quân ẩn có giá trị, cách đi thế nào? | Như chính quân đó: mai phục chỉ giấu quân |
| Quân trinh sát? | Có: `scout` (S), dò quân ẩn trong 2 ô |
| Các câu còn lại (va chạm, khi nào lộ, số quân, đối thủ có biết không) | "Theo đề xuất" |

## Đã làm

- `Move.action`, ký hiệu `d1d1*ambush`; `[ambush] max_hidden` trong biến thể; `Piece.hidden`; field `detect` của quân.
- Bàn mỗi bên tin (`ambush::believed_board`): nước hợp lệ và tầm nhìn tính trên đó; `apply` đối chiếu với bàn thật và xử lý va chạm.
- `PlayerView.collision`, `ViewCell.hidden`, `VariantInfo.max_hidden`, `PieceInfo.detect`; `PROTOCOL_VERSION = 3`.
- Quân `scout`, biến thể `ambush-fog`.
- Giao diện: nút "Mai phục" khi chọn quân, vòng nét đứt quanh quân đang ẩn, thông báo va chạm, ô quân vừa lộ được tô.
- CLI: `play` nhận `d1d1*ambush`, in danh sách quân đang mai phục.

## Khác thiết kế đề xuất ban đầu ở đâu

| Đề xuất ban đầu | Đã cài | Lý do |
|---|---|---|
| `stealth = "always" / "still"` khai báo ở quân | Hành động của người chơi, bật bằng `[ambush]` ở biến thể | User chốt: mai phục là action |
| Di chuyển thì hiện | Quân ẩn đi mà không ăn quân thì vẫn ẩn | "Quân vẫn là chính nó": nếu đi là lộ thì mai phục chỉ còn tác dụng với quân đứng yên. **Cách hiểu của Claude, user có thể đổi** (xem dưới) |
| Sau khi ăn quân: hiện tới hết lượt kế tiếp rồi ẩn lại | Ăn quân là hết mai phục; muốn ẩn lại phải tốn một nước | Đơn giản và nhất quán với "mai phục tốn nước đi" |
| Quân địch kề làm **lộ** quân ẩn | Quân địch kề chỉ **phát hiện** (thấy khi còn ở gần); rời đi thì mất dấu | Cho Scout vai trò rõ ràng: đi tuần để dò |
| Số quân ẩn do `setup` quyết định | `max_hidden` trong biến thể | Mai phục không còn gắn với loại quân |
| Làm sau roadmap 03 (cần bot có belief) | Làm ngay theo yêu cầu của user | Bot hiện tại vẫn chơi được vì chỉ nhận `PlayerView`; chúng không suy luận về quân ẩn |

## Còn lại

- **Bot**: `random` và `greedy` dùng mai phục ngẫu nhiên và không đề phòng quân ẩn. `alphabeta` tránh quân ẩn từ [roadmap 39](39-viec-con-lai-3.md).
- ~~**Mai phục cùng `checkmate`**~~: xong ở [roadmap 50](50-viec-con-lai-7.md), theo đúng đề xuất này. Trước đó bị từ chối: muốn có thì phải định nghĩa "chiếu bởi quân mình không thấy" (đề xuất: chiếu chỉ tính với quân mình thấy; vua đi vào ô bị quân ẩn khống chế thì bị bắt, ván kết thúc như `capture_royal`).
- ~~**Địa hình "rừng"** (quân đứng trong rừng tự ẩn)~~: xong ở [roadmap 10](10-co-che-moi.md).
- **Giao diện**: hiệu ứng khi quân lộ ra, lịch sử nước đi có ghi va chạm (roadmap 06).

## Điểm user có thể muốn đổi (không chặn việc gì)

1. Quân ẩn **đi mà vẫn ẩn**. Nếu muốn "đi là lộ" thì đổi một chỗ trong `GameState::apply` và hai test.
2. `max_hidden = 1` ở `ambush-fog`. Tăng lên chỉ cần sửa file biến thể.
3. Scout đi tối đa 2 ô mọi hướng, giá trị 250, dò 2 ô. Đều là dữ liệu trong `data/pieces/scout.toml`.
4. Trong biến thể không sương, đối thủ thấy quân biến mất ở ô nào (biết điểm xuất phát). Nếu muốn mai phục mạnh hơn khi không sương thì cần luật khác, ví dụ giấu ngay từ lúc xếp quân.
