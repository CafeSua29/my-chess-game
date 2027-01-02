# Roadmap 23 — Cờ Tư Lệnh

User yêu cầu (20/12/2026), không cần chốt:

> thêm các quân cờ và 1 luật chơi nữa từ Cờ Tư Lệnh Việt Nam vào game cho tôi

Cờ Tư Lệnh (Commander Chess) là cờ của người Việt, tác giả Nguyễn Quí Hải: hải, lục, không quân trên bàn 11x12 có biển, bờ biển và sông.

## Nguồn luật

| Nguồn | Dùng cho |
|---|---|
| [Board Game Arena, tiếng Việt](https://vi.doc.boardgamearena.com/Gamehelpcommanderchess) | luật đầy đủ |
| [Blog của tác giả](https://haiduongblog.wordpress.com/2012/06/11/tham-din/) | bảng quân, hỏi đáp, biên bản ván (thế ban đầu) |
| [RulesPal, sách luật kèm bộ cờ](https://rulespal.com/commander-chess/rulebook) | giới hạn chở quân |
| [ancientchess.com](https://ancientchess.com/commander-chess), [Thăng Long Kỳ Đạo](https://thanglongkydao.com/threads/co-tu-lenh.6512/) | đối chiếu |

Các nguồn không khớp nhau ở vài chỗ. **Thế ban đầu** lấy theo biên bản ván của chính tác giả (RulesPal đổi chỗ Pháo với Cao xạ và đặt Không quân ở hàng 3).

## Thiết kế

Nguyên tắc: mọi thứ là **dữ liệu**, không viết riêng cho một quân. Luật đầy đủ: [rules/game.md](../rules/commander.md#cờ-tư-lệnh).

| Field | Ở đâu | Luật |
|---|---|---|
| `carries`, `carries_tags` | quân | chở quân phe mình trên ô của nó; nước đi nêu ai đi (`Move.unit`) |
| `remote = "when_barred" / "optional"` | rule | ăn mà không rời chỗ (`*fire`): khi không đứng được ở ô đích, hoặc tùy người chơi (ném bom) |
| `targets`, `blocked_by` | rule | chỉ ăn, chỉ bị chặn bởi quân mang tag |
| `flak`, `airborne` | quân | phòng không và quân bị nó bắn |
| `hero` | quân | quân anh hùng nó trở thành |
| `[[losses]]` | biến thể | mất hết một nhóm quân là thua (lý do `group_lost`) |

- Một ô vẫn có tối đa một `Piece`; quân được chở nằm trong `Piece.cargo`. Mọi code cũ đọc "ô này có quân gì" vì vậy vẫn đúng.
- Biến thể có các luật này đi qua bộ đi riêng `crates/core/src/corps.rs`; mọi luật, kỹ năng khác bị từ chối khi ghép cùng. Biến thể cũ không đổi gì.
- **Sương**: thấy quân chở thì thấy quân nó chở; phòng không chưa thấy không để lại dấu vết trong danh sách nước nhưng vẫn bắn; chỉ chủ máy bay biết nó rơi ở đâu.

## Test bắt buộc

Mỗi luật có test hành vi; hai thế chỉ khác nhau ở phần bị che cho view giống hệt; ván ngẫu nhiên giữ bí mật và không làm mất hay sinh thêm quân; ván lưu và PGN chơi lại ra đúng thế; FSF từ chối kèm lý do.

## Tiến độ

**XONG** 21/12/2026. Giao thức v18, 343 quân, 21 loại ô, 64 biến thể.

### Đã làm

- 21 quân họ `commander`: 11 quân gốc và 10 quân anh hùng; ô `sea`, `ground`; biến thể `commander-chess`, `commander-fog`.
- Core: `corps.rs`, lượt đổ quân (`Pending.deploy`), FEN và ký hiệu của nhóm quân. Host: danh sách nước (`NT`, `x`, `_`, `&`, `†`, `^`), lưu ván giữa lượt, phòng online.
- Bot: cả ba bot chơi được hai biến thể; `alphabeta` hiểu quân được chở, lượt đổ quân, và trong sương nhớ nhóm quân, đoán khẩu súng vừa bắn rơi máy bay của nó. Số đo: [rules/bots.md](../rules/bots-measured.md#cờ-tư-lệnh-roadmap-23).
- Giao diện: đĩa quân có hình binh chủng, quân được chở là đĩa nhỏ, dấu ngắm ở ô chỉ bắn được, hộp "Quân nào đi?", nút "Dừng lượt" khi đổ quân, chữ cho mọi luật (vi, en), mục trong Hướng dẫn, biển, bờ biển, sông có ngầm.
- Sửa kèm theo: vạch sông (cả cờ tướng) không còn mất ở ô được tô sáng; quân nhảy tới mọi ô trong tầm được tả gọn ("Đi tối đa 4 ô theo mọi hướng, vượt qua mọi quân"); kịch bản e2e "mất quân trong sương" dùng seed cố định vì trước đó hỏng ngẫu nhiên 14/400 lần.

### Cách hiểu của Claude (đổi được)

- Đi vào ô đang bị tấn công thì được, và Tư lệnh đi vào đó thì bị bắt: không có "vùng kiểm soát" như bản trên Board Game Arena, vì game này không có luật chiếu ở `capture_royal`.
- Lên xe, lên tàu tốn một nước; mỗi quân trong nhóm xuống bằng nước của chính nó, mỗi lượt một lần (roadmap 25: hai quân cùng xuống bằng một nước cũng được).
- Anh hùng có giá trị cao hơn quân gốc 100 điểm; giá trị quân chỉ để bot lượng giá và hiện chênh lệch.

### Để lại

- ~~Hai trong ba quân của một nhóm rời đi cùng nhau bằng một nước.~~ ~~Cách chơi "Tổng lực", tính điểm.~~ Xong ở [roadmap 25](25-tong-luc.md).
- ~~Lượng giá riêng cho con tàu, máy bay cuối cùng; `alphabeta` trong sương mới thắng `greedy` 62,5% (40 ván).~~ Xong ở [roadmap 27](27-co-tu-lenh-viec-de-lai.md).
- ~~Ghép luật hiệp đồng với chế độ chơi, mai phục, cổng, địa hình động.~~ Xong ở [roadmap 30](30-co-tu-lenh-ghep-luat.md).
- ~~Ảnh xem trước bàn ở Hướng dẫn (`Response::Preview`) chưa vẽ quân được chở.~~ Xong ở [roadmap 27](27-co-tu-lenh-viec-de-lai.md); chưa biến thể nào bắt đầu với quân đang chở nhau.
