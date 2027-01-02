# Roadmap 57 — Phiêu lưu: các việc để lại của roadmap 51, 52, 55

**Trạng thái**: **XONG** 01/01/2027 (bắt đầu 31/12/2026). Nhật ký: [history/57](../history/57-phieu-luu-viec-de-lai.md). Luật: [rules/quest.md](../rules/quest.md).

## Yêu cầu của user

"Làm nốt các việc còn thiếu/còn lại/chưa làm đi" (31/12/2026, nói với phiên đã làm roadmap 51). Không cần chốt gì thêm.

Các việc đó là mục "Để lại" của ba roadmap về Phiêu lưu:

| Từ | Việc để lại |
|---|---|
| [51](51-pve-roguelike.md) | Âm thanh riêng, hoạt cảnh cho thuốc và di vật |
| 51 | Mở khóa dần; thành tích của Phiêu lưu trong trang Thành tích |
| 51 | Trận trên bàn khác 8x8, trận nhiều người |
| 51 | Kẻ địch dùng thuốc; trùm có luật riêng |
| [52](52-toc-he.md) | Một chế độ Phiêu lưu xoay quanh tộc hệ; ghép ba quân giống nhau thành quân mạnh hơn |
| 52 | Thành tích theo tộc hệ |
| [55](55-vo-tan-moi-che-do.md) | Thắng rồi đi tiếp thành vô tận |
| 55 | Địch khó thêm sau bước 60–70 |

Không làm ở đây: đóng gói lại (`npm run dist`), vì user đã nói với phiên làm roadmap 56 là chưa cần vội.

## Thiết kế

Mọi thứ vẫn là dữ liệu trong `data/quest/*.toml`; code chỉ thêm các *loại* mới.

### 1. Kẻ địch dùng thuốc

- `[[foe]]` có `potions = ["lightning", …]`: túi của Đen trong trận (`GameState::equip`). Không tính vào ngân sách quân.
- Bot không biết thuốc, và vẫn không cần biết: `chess_brain::Alchemist` bọc một `Brain`. Tới lượt, nó xét các nước `use` trong `view.legal_moves` bằng luật đơn giản (đánh hay thu phục quân đắt nhất đang thấy nếu đáng giá; gọi quân ngay; biến quân rẻ nhất của mình), không có nước nào đáng thì đưa view đã bỏ vật phẩm cho bot bên trong. Nó chỉ nhận `PlayerView` như mọi bot.
- Thuốc đặt ô (`tile`) không có luật dùng: kẻ địch khai thuốc đó thì dữ liệu bị từ chối.
- Trước trận, `QuestStage` nêu **loại** thuốc địch mang (`enemy_potions`), như đã nêu loại quân. Trong trận, túi của địch không có trong view của người chơi (luật có sẵn của `items.rs`).

### 2. Trùm có luật riêng

- `[[foe]]` có `rules = "circe"`: id của một cách chơi có sẵn trong `data/modes`, ghép thêm vào đấu trường của trận đó (`fog+circe`). Trang trước trận chỉ nêu tên và mô tả của riêng luật đó. Đấu trường nào không ghép được với luật đó (`ModeDef::clash`) thì kẻ địch đó không đánh ở đó; không còn đấu trường nào thì dữ liệu bị từ chối.
- `[[foe]]` có `ranks = 3`: đội quân đứng ba hàng (tới 24 quân).
- Trang trước trận nêu luật riêng và thuốc của địch.

### 3. Bàn khác 8x8 và địch sau bước 70

- Đấu trường nhận mọi bàn chữ nhật hai người rộng từ 8 cột; đội quân đứng giữa hai hàng nhà (lệch `(rộng − 8) / 2` cột).
- Từ bước 41 của hành trình vô tận, phần ngân sách còn thừa sau khi thuê quân mạnh dùng cho **hàng thứ ba** của địch (8 ô nữa), tăng dần tới hết ở bước 70. Hành trình có hồi cuối không tới độ sâu đó nên không đổi.
- Bàn lục giác, Tam Quốc, Cờ Tư Lệnh: không làm. Quân của hành trình là quân bàn ô vuông; ở các bàn đó chúng đi khác hẳn (hay không đi được), nên một đội quân không mang qua lại được.

### 4. Trận ba phe

- Đấu trường trên bàn chữ thập ba người: người chơi và hai kẻ địch, ai cũng đánh ai. Còn lại cuối cùng là thắng; thủ lĩnh bị bắt là thua ngay, không chờ hai bot đánh xong.
- Vật phẩm của core chỉ có ở ván hai người: thuốc ở lại hành trình trong trận này (như thuốc không hợp đấu trường).

### 5. Đi tiếp sau khi thắng

- Ở trang thắng của một hành trình có hồi cuối: nút "Đi tiếp vô tận" (`QuestAction::Continue`). Hành trình thành vô tận, nhận chiến lợi phẩm của trùm cuối rồi sang hồi mới.
- Kỷ lục: lần thắng đã được ghi vào kỷ lục thường; khi hành trình kết thúc hẳn, nó ghi thêm vào kỷ lục vô tận.

### 6. Chế độ "Hội tộc" và ghép quân

- `[[mode]]` có `leaning` (phần trăm số lần bốc quân nghiêng về tộc hệ đang gom; mặc định 35) và `merge` (cho ghép quân).
- Ghép (`QuestAction::Merge { piece }`): ba quân cùng loại thành một quân mạnh hơn (giá từ 1,5 tới 2,6 lần một quân, cùng tộc hay hệ nếu có), bốc từ seed. Trang bị của ba quân mất, trừ món của quân đầu tiên.
- Chế độ mới `clans` "Hội tộc": đường thẳng, nhiều cửa hàng, `leaning = 100`, `merge = true`.

### 7. Mở khóa và thành tích

- `[[warband]]` và `[[mode]]` có `unlock`: `{ kind = "wins", count = 1 }`, `{ kind = "wins", mode = "tower", count = 1 }`, `{ kind = "bosses", count = 5 }`, `{ kind = "steps", count = 30 }`. Đang khóa: chế độ Sinh tử (thắng Leo tháp một lần), đội Nghĩa quân (đi 10 bước), đội Đoàn lữ hành (hạ 2 trùm). Điều kiện đi theo `QuestCodex`; giao diện so với kỷ lục ở máy và khóa thẻ chưa mở. Kỷ lục nằm ở giao diện (roadmap 51), nên khóa cũng ở giao diện: host không từ chối.
- Di vật không khóa: túi di vật mà phụ thuộc máy thì "Thử thách hằng ngày" không còn là cùng một hành trình cho mọi người.
- Thành tích của Phiêu lưu và của tộc hệ vào trang Thành tích, tính từ kỷ lục ở máy (thêm các tổng: trùm đã hạ, mốc cao nhất từng đạt).

### 8. Âm thanh và hoạt cảnh

- Tiếng riêng khi dùng thuốc (theo loại hiệu ứng), nhận di vật, mua hàng, thắng và thua trận.
- Ô vừa dùng thuốc lóe sáng theo loại hiệu ứng; di vật vừa nhận nảy lên ở thanh di vật.

## Ảnh hưởng tới code

- `crates/brain`: `alchemist.rs`; `Brain::uses_items`.
- `crates/quest`: `data.rs` (field mới của `FoeDef`, `ArenaDef`, `QuestModeDef`, `WarbandDef`, enum `Unlock`), `world.rs` (đấu trường theo kẻ địch, bàn rộng), `battle.rs`, `run.rs` (hàng ba, `Continue`, `Merge`), `view.rs`.
- `crates/host`: `quest.rs` (túi của địch, nhiều ghế bot, thua ngay khi bị loại), `game.rs`.
- Giao thức: `QuestAction` thêm biến thể, `QuestStage`, `QuestCodex` thêm field: tăng `PROTOCOL_VERSION`. `quest.json` vẫn `version` 1 (field mới có mặc định).
- App: `features/quest`, `shared/lib/sound.ts`, `shared/lib/progress.ts`, `features/club/StatsPage.tsx`, `Board`.

## Test bắt buộc

Đã có, bảng ở [dev/testing.md](../dev/testing.md):

- Bot mang thuốc chỉ chọn nước có trong `legal_moves` (ván sương ngẫu nhiên), bot bên trong không bao giờ nhận nước `use` hay túi đồ; view của người chơi không có túi của địch (`brain/tests/alchemist.rs`, `data/tests/quest_more.rs`, `host/tests/quest_more.rs`).
- Mọi kẻ địch có `rules` đánh dưới luật đó ở mọi đấu trường hai đội của nó; mọi chế độ × mọi đội quân vẫn chơi được tới cuối (`quest_rules.rs`, có từ roadmap 51, nay gồm cả `clans`).
- Trận trên bàn rộng: hai đội đứng giữa. Việc không ai ăn thủ lĩnh ngay nước đầu do `plan_battle` bảo đảm cho mọi đấu trường như trước.
- Hàng thứ ba không có ở hồi 1–3 (trừ bầy ba hàng), có ở hồi 14.
- `Continue` chỉ ở hành trình đã thắng, một lần; `Merge` chỉ khi đủ ba quân và chế độ cho phép.
- Trận ba đạo quân: không ai mang thuốc, người chơi bị loại thì thua ngay (host). Không rò rỉ giữa ba bên là việc của `view_for`, đã có test ở core (roadmap 15).
- e2e `quest.mjs`: thẻ bị khóa, ô lóe sáng, ghép quân, mở khóa, thành tích.

## Cách hiểu của Claude (đổi được)

User không chốt điều nào dưới đây; đổi phần lớn bằng dữ liệu.

1. **Khóa chỉ ở giao diện.** Kỷ lục nằm ở `localStorage` của máy, host không biết, nên host không từ chối một hành trình "chưa mở". Xóa dữ liệu của app là khóa lại.
2. **Ba thứ bị khóa** là Sinh tử, Nghĩa quân, Đoàn lữ hành; ngưỡng thấp (thắng một lần, 10 bước, 2 trùm) để người mới mở được trong buổi đầu. Sửa ở `unlock` của `data/quest/modes.toml`, `warbands.toml`.
3. **Di vật không khóa**, để Thử thách hằng ngày là cùng một hành trình trên mọi máy.
4. **Tám thành tích và ngưỡng của chúng** (thắng 1, thắng ở 3 chế độ, 10 trùm, 30 và 60 bước, mốc 3, hai tộc hệ cùng mốc 3, sáu tộc hệ cùng có mốc) do Claude đặt; chưa ai chơi thật để biết có vừa không (`shared/lib/progress.ts`).
5. **Thắng rồi đi tiếp**: lần thắng tính một lần vào kỷ lục thường; khi hành trình kết thúc hẳn thì ghi thêm một dòng vào kỷ lục vô tận. Điểm không cộng thưởng thắng lần hai.
6. **Trùm đếm ngay khi hạ**, kể cả ở hành trình bỏ dở. Chơi lại cùng một seed thì trùm của lần chơi lại cũng được đếm.
7. **Kẻ địch dùng thuốc theo luật đơn giản** (`Alchemist`), không tìm kiếm: dùng khi lợi từ 3 Tốt trở lên, không dùng lúc đang ăn được thủ lĩnh hay đang bị đe dọa. Chưa đo nó mạnh lên bao nhiêu.
8. **Trận ba đạo quân không có thuốc** cho cả ba bên, vì vật phẩm của core chỉ có ở ván hai người. Mỗi kẻ địch ở đó có 70% ngân sách vì chúng đánh cả nhau. Ván hòa mà người chơi đã bị loại tính là thua.
9. **Luật riêng**: Bạo chúa đánh với "Bắt buộc ăn", Tướng quân với "Tái sinh (Circe)"; Đại hãn có bầy ba hàng. Chọn theo tên của trùm, đổi bằng `rules`, `ranks` trong `data/quest/foes.toml`.
10. **Ghép quân bỏ trang bị của quân thứ hai và thứ ba**; quân mới đứng ở chỗ quân đầu tiên.

## Để lại

- **Đấu trường trên bàn lục giác, bàn tròn, Tam Quốc, Cờ Tư Lệnh**: không làm. Đội quân của hành trình là quân bàn ô vuông, ở các bàn đó chúng đi khác hẳn hay không đi được. Cần một bộ đội quân, kẻ địch riêng cho từng loại bàn; chờ user nói có muốn không.
- **Thuốc ở trận ba đạo quân**: chờ core cho vật phẩm ở ván nhiều người (`items.rs` chỉ nhận hai bên).
- **Màn xếp đội hình** vẽ lưới 8 cột cho mọi đấu trường; trên bàn rộng đội vẫn đứng giữa đúng như xếp, nhưng tên ô ghi theo bàn 8x8. Chờ có người thấy rối.
- **Sức của kẻ địch mang thuốc và của bầy ba hàng** chưa đo bằng tỉ lệ thắng; âm thanh mới chưa có ai nghe (test chỉ kiểm không lỗi).
