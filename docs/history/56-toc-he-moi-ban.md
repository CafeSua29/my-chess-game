# Roadmap 56 — nhật ký

Tộc hệ trên mọi bàn, đo lại cân bằng.

Đặc tả: [docs/roadmap/56-toc-he-moi-ban.md](../roadmap/56-toc-he-moi-ban.md). Luật và bảng mốc: [docs/rules/synergy.md](../rules/synergy.md).

## Nhật ký

- **Roadmap 56** (31/12/2026, user yêu cầu, không cần chốt). Giao thức **v46**; file lưu `version` 15, PGN `Edition` 50 và `quest.json` `version` 1 không đổi:
  - **core**: `ground.rs` mới (`Ground`: loại bàn theo thứ một mốc cho được); `TraitDef` có bảng mốc riêng cho lục giác, Tam Quốc, Cờ Tư Lệnh; `add_synergy_to` (chỉ vài bên có mốc, để đo); `[[losses]]`, `[perpetual]`, `enlisted` viết lại theo loại quân mới.
  - **data**: dòng `traits` ở 55 quân lục giác và 21 binh chủng; `[[hexagon]]` ở 15 file, `[[commander]]` ở 11 file, `[[kingdoms]]` ở Long tộc; sửa mốc của bàn ô vuông (mục "Số đo").
  - **host**: `TraitInfo.elsewhere`, `PieceEntry.grounds`; màn xếp quân nhận mốc của đúng bàn.
  - **Giao diện**: thư viện quân chia mốc theo bàn; ở ván, chú giải và màn xếp quân chỉ hiện mốc của bàn đang chơi.
  - **CLI**: `chess-cli tiers` xếp đội như người chơi, có `--mode`, `--board`.

## Quyết định

- **Bảng mốc theo loại bàn, không phải theo từng bàn.** Chỉ có bốn kiểu bàn khác nhau về thứ một mốc cho được. Bàn mới cùng kiểu thì dùng luôn.
- **Mốc hứa điều bàn đó không có thì file bị từ chối**, chứ không lặng lẽ bỏ qua.
- **Binh chủng chỉ nhận cách đi, cách bắn, tầm nhìn**: core không cho chúng kỹ năng, và luật gốc của Cờ Tư Lệnh cũng không có.
- **Ván lưu cũ không cần nhánh riêng**: mốc của bàn ô vuông đổi sức nên một ván "Tộc hệ" lưu ngày 31/12/2026 có thể không mở lại được. Bản đóng gói duy nhất (30/12/2026) có trước tộc hệ, nên không người dùng nào có ván như vậy. Trận Phiêu lưu đang dở mà không chơi lại được thì tự bắt đầu lại.

## Số đo

`chess-cli tiers`, bản release, 31/12/2026. Mỗi ván các bên cùng một bộ quân, chỉ một bên có mốc, và mọi quân mốc nhắm tới đều nhận. Bot nghĩ 600 nút mỗi nước (Cờ Tư Lệnh 1 200–2 500). Sai số khoảng 4 điểm phần trăm với 128 ván, 5 với 96, 6 với 64, 7 với 48. Không có mốc thì mỗi bên được 50%, ở Tam Quốc (ba người) là 33%.

Đích: mốc đầu dưới 2 Tốt, mốc cuối 2–3 Tốt (65–75%). Kết quả: mốc cuối ở bàn vuông 62–72%, lục giác 57–77%, Cờ Tư Lệnh 56–72%. Thấp hơn đích rõ nhất là Sát thủ và Cơ giới trên lục giác, Vũ tộc và Thống soái ở Cờ Tư Lệnh; cao hơn một chút là Thú tộc trên lục giác.

**Bàn vuông 8×8**

| Tộc, hệ | Điểm của bên có mốc (số loại quân: điểm, đáng mấy Tốt; số ván) |
|---|---|
| Vương quốc | 3: 50% (+0,0; 128) · 5: 59% (+1,1; 128) · 7: 67% (+2,0; 128) |
| Đông triều | 2: 47% (-0,4; 64) · 4: 60% (+1,2; 64) · 6: 68% (+2,1; 64) |
| Thú tộc | 3: 61% (+1,3; 64) · 5: 59% (+1,0; 64) · 7: 72% (+2,7; 64) |
| Vũ tộc | 2: 57% (+0,8; 128) · 4: 68% (+2,1; 128) |
| Long tộc | 2: 55% (+0,5; 128) · 3: 54% (+0,4; 128) · 4: 69% (+2,3; 128) |
| Vong linh | 2: 58% (+0,9; 128) · 4: 64% (+1,7; 128) |
| Linh tộc | 2: 54% (+0,5; 64) · 3: 70% (+2,4; 64) · 4: 66% (+1,8; 64) |
| Tiên tộc | 2: 55% (+0,6; 128) · 4: 65% (+1,8; 128) |
| Khổng lồ | 2: 53% (+0,3; 128) · 3: 54% (+0,5; 128) · 4: 62% (+1,4; 128) |
| Cơ giới | 2: 55% (+0,6; 128) · 4: 63% (+1,6; 128) |
| Lính | 2: 54% (+0,5; 128) · 4: 70% (+2,5; 128) |
| Chiến binh | 2: 48% (-0,2; 64) · 4: 48% (-0,2; 64) · 6: 63% (+1,6; 64) |
| Kỵ binh | 2: 57% (+0,8; 64) · 4: 69% (+2,2; 64) · 6: 70% (+2,4; 64) |
| Xạ thủ | 2: 52% (+0,3; 64) · 4: 65% (+1,7; 64) |
| Pháp sư | 2: 50% (+0,0; 64) · 4: 55% (+0,5; 64) · 6: 67% (+2,0; 64) |
| Sát thủ | 2: 63% (+1,5; 128) · 4: 66% (+1,9; 128) |
| Hộ vệ | 2: 54% (+0,5; 64) · 4: 70% (+2,5; 64) |
| Thống soái | 2: 49% (-0,1; 64) · 3: 59% (+1,1; 64) · 4: 63% (+1,6; 64) |

**Bàn lục giác `hex-11`**

| Tộc, hệ | Điểm của bên có mốc (số loại quân: điểm, đáng mấy Tốt; số ván) |
|---|---|
| Vương quốc | 3: 53% (+0,4; 128) · 5: 58% (+0,9; 128) · 7: 74% (+3,0; 128) |
| Đông triều | 2: 54% (+0,5; 64) · 4: 70% (+2,5; 64) |
| Thú tộc | 3: 57% (+0,8; 128) · 5: 77% (+3,5; 128) |
| Long tộc | 2: 67% (+2,0; 64) · 3: 61% (+1,3; 64) |
| Linh tộc | 2: 52% (+0,3; 64) · 3: 66% (+1,9; 64) · 4: 70% (+2,5; 64) |
| Khổng lồ | 2: 57% (+0,8; 128) · 3: 63% (+1,5; 128) |
| Cơ giới | 2: 46% (-0,5; 64) · 4: 60% (+1,2; 64) |
| Lính | 2: 58% (+0,9; 128) · 4: 69% (+2,3; 128) |
| Chiến binh | 2: 56% (+0,7; 128) · 4: 69% (+2,3; 128) |
| Kỵ binh | 2: 53% (+0,3; 128) · 4: 62% (+1,5; 128) · 6: 75% (+3,1; 128) |
| Xạ thủ | 2: 51% (+0,1; 64) · 4: 69% (+2,2; 64) |
| Pháp sư | 2: 55% (+0,6; 64) · 4: 58% (+0,9; 64) · 6: 67% (+2,0; 64) |
| Sát thủ | 2: 47% (-0,4; 64) · 4: 57% (+0,8; 64) |
| Hộ vệ | 2: 59% (+1,1; 128) · 4: 71% (+2,6; 128) |
| Thống soái | 2: 46% (-0,5; 64) · 3: 60% (+1,2; 64) |

**Cờ Tư Lệnh**

| Tộc, hệ | Điểm của bên có mốc (số loại quân: điểm, đáng mấy Tốt; số ván) |
|---|---|
| Vương quốc | 4: 51% (+0,1; 96) · 6: 61% (+1,3; 96) |
| Vũ tộc | 2: 47% (-0,4; 96) · 4: 56% (+0,7; 96) |
| Long tộc | 2: 60% (+1,2; 48) · 3: 52% (+0,2; 48) · 4: 64% (+1,6; 48) |
| Vong linh | 2: 54% (+0,5; 96) · 4: 66% (+1,9; 96) |
| Cơ giới | 5: 48% (-0,2; 96) · 7: 60% (+1,2; 96) |
| Lính | 2: 44% (-0,7; 48) · 4: 66% (+1,8; 48) |
| Kỵ binh | 2: 59% (+1,1; 48) · 4: 72% (+2,6; 48) |
| Xạ thủ | 3: 60% (+1,2; 64) · 5: 67% (+2,0; 64) |
| Pháp sư | 2: 51% (+0,1; 64) · 4: 50% (+0,0; 64) · 6: 66% (+1,9; 64) |
| Hộ vệ | 2: 48% (-0,2; 96) · 4: 66% (+1,9; 96) |
| Thống soái | 2: 59% (+1,1; 48) · 4: 59% (+1,1; 48) |

**Tam Quốc**

| Tộc, hệ | Điểm của bên có mốc (số loại quân: điểm, đáng mấy Tốt; số ván) |
|---|---|
| Long tộc | 2: 45% (+1,4; 72) · 3: 38% (+0,6; 72) · 4: 39% (+0,7; 72) |

Sát thủ trên lục giác đo trong sương (`--mode custom+fog`), vì ở đó chỉ sương mới có đủ bốn loại Sát thủ. Ở Tam Quốc chỉ đo Long tộc, tộc duy nhất có bảng mốc riêng ở bàn đó.

Đã đổi vì số đo (trước → sau):

| Mốc | Trước | Sau |
|---|---|---|
| Vương quốc 7, bàn vuông và lục giác: ai ăn quân giá tới 3 điểm thì chết theo → quân giá tới 2 điểm ăn một quân rồi thì đi, ăn thêm được một ô | 92%, 98% | 67%, 74% |
| Vong linh 4, bàn vuông: chỉ quân giá tới 4 điểm | 81% | 64% |
| Lính, bàn vuông: mốc 2 tiến chéo → lùi chéo; mốc 4 ăn ngay trước mặt → tiến chéo | 71%, 89% | 54%, 70% |
| Vũ tộc 4, bàn vuông: chỉ quân giá tới 3 điểm | 85% | 68% |
| Lính 4, lục giác: tiến chéo → đi và ăn ngang | 83% | 69% |
| Xạ thủ 3, Cờ Tư Lệnh: bỏ Hải quân | 75% | 60% |
| Vương quốc 6, Cờ Tư Lệnh: bắn cách hai ô thay cho bước chéo | 54% | 61% |
| Cơ giới 7, Cờ Tư Lệnh: bắn theo tám hướng thay vì bốn | 52% | 60% |
| Hộ vệ 4, Cờ Tư Lệnh: ăn chéo tới hai ô | 48–55% | 66% |
| Vong linh 4, Cờ Tư Lệnh: tới 5 điểm thay vì 4 | 53% | 66% |

## Kiểm tra khi xong

| Lệnh | Kết quả (31/12/2026, Windows 10) |
|---|---|
| `npm run check` | qua cả 7 bước trong 753 giây: 1 465 test Rust, không test nào bị bỏ qua; 560 test vitest (43 file) |
| `npm run host:smoke` | qua (giao thức 46) |
| 10 file e2e | qua hết. Đã xem ảnh `boards/43-synergy-*.png` (ba bàn) và `23b-piece-knight-traits.png` (mốc theo bàn ở thư viện) |
| Test mới | data `synergy_boards.rs` 7, core `synergy.rs` thêm 3 (thành 14), data `synergy.rs` thêm 1 (thành 8), `synergy.test.ts` thêm 2; host `synergy.rs` nay chạy trên cả bốn loại bàn |

Test cũ phải đổi:

- `kingdoms_board.rs`, `smoke.mjs`: danh sách cách chơi của bàn Tam Quốc thêm "Tộc hệ" (17 thành 18).
- host `a_written_move_names_one_move`: bản ghi ván không ghi việc dừng sớm một lượt nhiều bước, nên lượt **cuối** của bản ghi được phép dài thêm khi đọc lại. Mọi lượt trước đó vẫn phải giống hệt.

**Chưa chạy**: Linux; đóng gói (user: chưa cần vội).

Lỗi tìm ra trong lúc làm, đã sửa:

- **Bàn lục giác, bàn nhiều người**: hàng quân viết chung cho mọi bên, nên `add_synergy` chỉ đếm đội của Trắng và đổi quân của mọi bên như Trắng. Tìm ra vì mốc Vương quốc 7 đo được 48% trên lục giác mà 100% trên bàn vuông. Test: `a_bonus_for_one_player_changes_no_other_army`, `every_game_is_told_the_tiers_of_its_board`.
- **Cách đo của roadmap 52 sai ở ba chỗ**: chỉ một quân mỗi loại được nhận mốc trong khi ván thật cả tám Tốt cùng nhận; quân bốc theo luật chiếu hết nên thiếu nhiều quân của "Tộc hệ"; ván bị cắt giữa chừng thì tính cả `value` của mốc là lợi thế.

## Chơi thử bằng tay và việc chỉ user làm được

- Chơi với máy → "Tự tùy chỉnh" → bật "Tộc hệ" → chọn bàn lục giác, Tam Quốc hay Cờ Tư Lệnh. Bấm hàng chip cạnh bàn để xem mốc.
- **Chưa có người thật chơi thử.** Số đo là bot đấu với chính nó: nó cho biết mốc đáng bao nhiêu, không cho biết chơi có vui không.

## Cách hiểu của Claude (đổi được)

Ba điều ở cuối [đặc tả](../roadmap/56-toc-he-moi-ban.md#cách-hiểu-của-claude-đổi-được).

## Để lại

- Đóng gói bản mới (user: chưa cần vội).
- Quân riêng của Banqi và cờ tròn (Tốt của `circular`, `byzantine`) không có tộc hệ: luật gốc cố định bộ quân.
