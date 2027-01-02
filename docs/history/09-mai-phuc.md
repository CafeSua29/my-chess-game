# Lịch sử — Roadmap 09: mai phục (14/12/2026)

Luật đã cài: `docs/rules/ambush.md`. Quyết định của user, chỗ làm khác đề xuất ban đầu và việc còn lại: `docs/roadmap/09-mai-phuc.md`.

## Nhật ký

- `chess-core`: `Move.action` (`d1d1*ambush`); `Piece.hidden`; `[ambush] max_hidden` ở biến thể; `detect` ở quân; module `ambush` (bàn mỗi bên tin, phát hiện, va chạm); `GameState::apply` tìm nước trên bàn người đi tin rồi thực hiện trên bàn thật; `view_for` tính mọi thứ trên bàn người xem tin.
- Dữ liệu: quân `scout` (đi tối đa 2 ô mọi hướng, giá trị 250, `detect = 2`); biến thể `ambush-fog` (Scout thay Mã cột g, `max_hidden = 1`).
- Giao thức: `PROTOCOL_VERSION` 2 → 3 (`Move.action`, `ViewCell.hidden`, `PlayerView.collision`, `VariantInfo.max_hidden`, `PieceInfo.detect`).
- Giao diện: nút "Mai phục" trong thẻ trạng thái khi quân đang chọn có hành động; vòng nét đứt và làm mờ quân đang ẩn; thông báo va chạm; ghi chú tầm dò trong chú giải quân.
- CLI: `play` nhận `d1d1*ambush`, in danh sách quân đang mai phục và thông báo va chạm.
- Test mới: `crates/core/tests/ambush.rs` (17 test), `brains_cannot_tell_where_a_hidden_piece_stands`, `ambush_goes_through_the_host_without_leaking`; kịch bản mai phục trong `host:smoke` và `e2e` (ảnh `app/e2e/out/04-ambush.png`).

## Số đo

- `ambush-fog` lúc bắt đầu: 33 nước (18 nước đi + 15 hành động mai phục).
- `greedy` đấu `random` trên `ambush-fog`, 200 ván, seed 1: +200 −0 =0, trung bình 24,2 ply.
- Các con số cũ không đổi: `fog`/`open` 20 nước mở đầu, `fantasy-fog` 22, 32 ô sương, perft `open` d4 = 197742.

## Quyết định

- **Mai phục thuộc về biến thể, không thuộc về quân**: user chốt "mai phục là 1 action", nên quân nào không phải vua cũng dùng được; biến thể chỉ khai báo `max_hidden`.
- **Quân ẩn đi mà vẫn ẩn** (cách hiểu của Claude từ câu "quân vẫn là chính nó"); ăn quân hoặc bị đụng thì lộ.
- **Phát hiện khác lộ**: quân địch trong tầm `detect` thấy quân ẩn chừng nào còn ở gần; quân ẩn vẫn đang mai phục. Nhờ vậy Scout (`detect = 2`) có vai trò đi dò.
- **Bàn mỗi bên tin**: cách duy nhất để `legal_moves` và vùng sương không làm lộ quân ẩn. Biến thể không có `[ambush]` dùng thẳng bàn thật (`Cow::Borrowed`), không tốn thêm gì.
- **Va chạm mất lượt**: nếu được đi lại thì người chơi dò quân ẩn miễn phí.
- **`opponent_last_move` bị che theo `MoveEvent.secret`**: quân đang ẩn với mình trước hoặc sau nước đi, và mọi hành động mai phục.
- **`[ambush]` không đi cùng `checkmate`**: luật chiếu với quân không nhìn thấy cần thiết kế riêng (có từ [roadmap 50](../roadmap/50-viec-con-lai-7.md)).
- **Hành động đứng cuối `legal_moves`** và giao diện lọc riêng: bấm ô nguồn hai lần không được thành mai phục.
- **Vua không mai phục**: ván thắng bằng bắt vua, vua tàng hình làm hỏng trò chơi.
- **Làm trước roadmap 03** theo yêu cầu của user: bot hiện tại chơi được nhưng không suy luận về quân ẩn.

## Chuyển từ `docs/progress.md` (27/12/2026)

### Cách hiểu của Claude (đổi được)

- **Mai phục, ba cách hiểu của Claude** (đổi được, xem cuối `docs/roadmap/09-mai-phuc.md`): quân ẩn đi mà vẫn ẩn; mỗi bên 1 quân ẩn ở `ambush-fog`; Scout đi tối đa 2 ô, dò 2 ô, giá trị 250.
