# Roadmap 25 — Cờ Tư Lệnh: hai quân cùng rời nhóm, Tổng lực

User yêu cầu (21/12/2026), không cần chốt:

> thêm tất cả những j trong mục chưa có cho tôi

"Mục chưa có" là hai điều [roadmap 23](23-co-tu-lenh.md) để lại: hai trong ba quân của một nhóm rời đi bằng một nước, và cách chơi "Tổng lực".

## Nguồn luật

| Nguồn | Dùng cho |
|---|---|
| [Blog của tác giả](https://haiduongblog.wordpress.com/2012/06/11/tham-din/) | Tổng lực: chỉ kết thúc khi mất Tư lệnh, tối đa 30 phút, bảng điểm |
| [Board Game Arena, tiếng Việt](https://vi.doc.boardgamearena.com/Gamehelpcommanderchess) | nhóm quân tách ra tùy ý trong một lượt |

Bảng điểm của tác giả: Bộ binh, Công binh, Cao xạ, Dân quân 10; Xe tăng, Tên lửa 20; Pháo binh 30; Không quân 40; Hải quân 80; Tư lệnh 100. Bên thắng được thưởng 100.

## Thiết kế

Luật đầy đủ ở [rules/game.md](../rules/commander.md#cờ-tư-lệnh).

| Phần | Cách làm |
|---|---|
| Hai quân cùng đi | `Move.unit` nêu hai id nối bằng `+`, quân chở trước (`c4g4@air_force+tank`). Quân thứ ba ở lại phải đứng được ở ô đó. Hai quân cùng đi thì không bắn từ xa: chỉ quân đứng một mình mới bắn không rời chỗ, như cả nhóm đã vậy |
| Phần còn lại của nhóm | đi cùng nhau hay từng quân (roadmap 23 chỉ cho từng quân) |
| `[points]` | bảng điểm trong file biến thể, `bonus`; tới `max_plies` hoặc hết nước thì nhiều điểm hơn thắng (lý do `points`), bằng điểm thì hòa (`move_limit`) |
| Sương | `PlayerView.points` là phần mỗi bên biết: điểm của mình không gồm máy bay địch bị súng của mình bắn rơi, cho tới hết ván |
| Giao thức | v20: `Move.unit` có `+`, `PlayerView.points`, `VariantInfo.points`, lý do `points` |

Hai biến thể cũ `commander-chess`, `commander-fog` giữ cách thắng cũ, không tính điểm.

## Test bắt buộc

Mỗi cách tách nhóm có test, kể cả khi quân ở lại không đứng được; điểm đúng cho mọi cách mất quân; hết lượt thì thắng, hòa đúng; view trong sương giống hệt khi điểm tăng mà mình không được biết; bot dùng điểm ở lượt cuối; e2e đi một nước hai quân và xem ván thắng bằng điểm.

## Tiến độ

**XONG** 21/12/2026. Giao thức v20.

### Đã làm

- Core: `Unit::Pair` trong `corps.rs`, `PointsDef`, `PointRules`, `GameState.points`, `WinReason::Points`, `PlayerView.points`. Dữ liệu: `commander-total`, `commander-total-fog`.
- Bot: `alphabeta` tính điểm khi tìm kiếm chạm giới hạn lượt; `greedy`, `random` chơi được cả hai biến thể. Số đo: [rules/bots.md](../rules/bots-measured.md#cờ-tư-lệnh-roadmap-23).
- Giao diện: hộp "Quân nào đi?" có lựa chọn hai quân, huy hiệu điểm, số lượt còn lại, lời kết "thắng bằng điểm", mục trong Hướng dẫn (vi, en).

### Cách hiểu của Claude (đổi được)

- **90 lượt mỗi bên thay cho 30 phút**: đồng hồ là của host và chỉ bật khi người chơi chọn; số lượt thì ván với bot, ván lưu, ván xem lại cho cùng kết quả. Đổi ở `max_plies` trong file biến thể. Vẫn chọn được đồng hồ; hết giờ là thua.
- Bảng của tác giả không nêu Sở chỉ huy: tính 0. Không nói gì về anh hùng: tính như quân gốc.
- Bằng điểm thì hòa.

### Để lại

- ~~Trận hai lượt đi – về cộng điểm (tác giả dùng cho giải đấu).~~ Xong ở [roadmap 27](27-co-tu-lenh-viec-de-lai.md).
