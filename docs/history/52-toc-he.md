# Roadmap 52 — nhật ký

Tộc và hệ: đủ số loại quân khác nhau của một tộc hay hệ thì kích mốc, như các game cờ tự hành.

Đặc tả: [docs/roadmap/52-toc-he.md](../roadmap/52-toc-he.md). Luật và bảng mốc: [docs/rules/synergy.md](../rules/synergy.md).

## Nhật ký

- **Roadmap 52** (30–31/12/2026, user yêu cầu, không cần chốt; làm sau roadmap 51 và 53 theo lời user "đợi nó làm xong rồi làm tiếp"). Giao thức **v44**; file lưu `version` 15, PGN `Edition` 50 và `quest.json` `version` 1 không đổi:
  - **core**: `synergy.rs` mới (`TraitDef`, `Boon`, `count_traits`, `add_synergy`); `PieceDef.traits`, `revives_as`; `VariantDef.made`, `synergy`, `letters`; `PieceKind.letter`, `source_id()`; cách chơi `synergy` trong `compose.rs`.
  - **data**: 10 tộc, 8 hệ (`data/traits`), dòng `traits` ở 326 quân, `data/modes/synergy.toml`, 18 ấn (`data/quest/emblems.toml`).
  - **quest**: mốc của đội và của địch, ấn, phần thưởng nghiêng về thứ đang gom.
  - **host**: `VariantInfo.synergy`, `Pieces.traits`, `ArmyRules.traits`, các field của hành trình; danh sách nước viết bằng chữ của quân gốc.
  - **Giao diện**: thanh tộc hệ cạnh bàn, bảng mốc, lọc thư viện, đếm mốc khi xếp quân, trang Phiêu lưu, 11 hình mới, ngôi sao của quân lão luyện.
  - **CLI**: `chess-cli tiers` đo mỗi mốc đáng bao nhiêu.
  - → `docs/rules/synergy.md`, `docs/rules/quest.md`, `docs/rules/game.md`, `docs/protocol.md`, `docs/architecture.md`

## Quyết định

- **Mốc là loại quân khác, không phải luật chạy trong ván.** Đếm xong thì mỗi quân được thêm sức mạnh thành một loại quân riêng của ván (`knight__s1`). Nhờ đó movegen, sương, va chạm với quân ẩn, bot, danh sách nước không phải biết tới tộc hệ, và không có đường mới nào để lộ bí mật.
- **Chốt lúc bắt đầu ván.** Các game cờ tự hành cũng đếm đội hình trước trận. Đếm theo quân còn sống thì trong sương, mốc tụt sẽ báo quân nào vừa chết.
- **Chữ viết nước đi tách khỏi `symbol`**: hai bên có thể có cùng loại quân với mốc khác nhau, nên một ván có thể có hai loại "Mã". FEN cần chữ duy nhất, người đọc cần thấy chữ N.
- **Kho chữ cho quân dài thêm** (85 → 185 chữ, chỉ nối vào cuối nên ván cũ không đổi): bàn 16×16, bảy hàng quân, hai bên khác quân và khác mốc cần tới 97 loại.
- **Thắng bằng bắt Vua**: nhiều mốc (trở lại sau khi chết, chết theo, nổ) không đi cùng luật chiếu hết.
- **Cờ úp đi cùng được**: đội quân vốn công khai, chỉ chỗ đứng bị xáo.
- **Không bot nào phải sửa**: bot thấy các loại quân mới như mọi quân, và `value` của mốc nói nó đáng thêm bao nhiêu.

## Số đo

**Đã đo lại ở [roadmap 56](56-toc-he-moi-ban.md#số-đo)**: cách đo dưới đây chỉ cho mốc vào một quân của mỗi loại, nên các mốc có nhiều quân cùng nhận bị đo thấp.

`chess-cli tiers`, bản release, 31/12/2026: hai bên cùng một bộ quân, chỉ một bên có mốc, 64 ván mỗi mốc (sai số khoảng 6 điểm phần trăm), riêng Đông triều, Thú tộc, Khổng lồ, Kỵ binh, Sát thủ 128 ván (sai số 4). Bản đầu có 18 trong 46 mốc cho từ 75% điểm trở lên; đã hạ qua bốn lượt đo, mỗi lượt một seed khác.

| Tộc, hệ | Điểm của bên có mốc (số loại quân: điểm, đáng mấy Tốt) | Bản đầu, trước khi hạ |
|---|---|---|
| Vương quốc | 3: 51% (+0,1) · 5: 58% (+0,9) · 7: 66% (+1,9) | 3: 48% · 5: 57% · 7: 58% |
| Đông triều | 2: 52% (+0,2) · 4: 56% (+0,7) · 6: 71% (+2,5) | 2: 56% · 4: 73% · 6: 90% |
| Thú tộc | 3: 59% (+1,0) · 5: 62% (+1,5) · 7: 75% (+3,1) | 3: 61% · 5: 79% · 7: 95% |
| Vũ tộc | 2: 52% (+0,2) · 4: 72% (+2,7) | 2: 55% · 4: 79% |
| Long tộc | 2: 49% (-0,1) · 3: 52% (+0,3) · 4: 69% (+2,2) | 2: 52% · 3: 68% · 4: 89% |
| Vong linh | 2: 55% (+0,5) · 4: 62% (+1,4) | 2: 55% · 4: 91% |
| Linh tộc | 2: 62% (+1,4) · 3: 48% (-0,3) · 4: 66% (+1,9) | 2: 55% · 3: 84% · 4: 94% |
| Tiên tộc | 2: 48% (-0,3) · 4: 70% (+2,4) | 2: 45% · 4: 52% |
| Khổng lồ | 2: 53% (+0,3) · 3: 57% (+0,8) · 4: 66% (+2,0) | 2: 61% · 3: 73% · 4: 91% |
| Cơ giới | 2: 48% (-0,3) · 4: 66% (+1,9) | 2: 52% · 4: 77% |
| Lính | 2: 53% (+0,4) · 4: 73% (+2,8) | 2: 49% · 4: 66% |
| Chiến binh | 2: 58% (+0,9) · 4: 62% (+1,4) · 6: 73% (+2,8) | 2: 55% · 4: 67% · 6: 88% |
| Kỵ binh | 2: 51% (+0,1) · 4: 68% (+2,2) · 6: 69% (+2,3) | 2: 57% · 4: 65% · 6: 90% |
| Xạ thủ | 2: 60% (+1,2) · 4: 62% (+1,4) | 2: 42% · 4: 65% |
| Pháp sư | 2: 46% (-0,5) · 4: 55% (+0,5) · 6: 70% (+2,5) | 2: 50% · 4: 83% · 6: 100% |
| Sát thủ | 2: 55% (+0,6) · 4: 64% (+1,7) | 2: 55% · 4: 94% |
| Hộ vệ | 2: 64% (+1,6) · 4: 68% (+2,1) | 2: 52% · 4: 93% |
| Thống soái | 2: 64% (+1,6) · 3: 67% (+2,0) · 4: 73% (+2,9) | 2: 56% · 3: 84% · 4: 82% |

## Kiểm tra khi xong

| Lệnh | Kết quả (31/12/2026, Windows 10) |
|---|---|
| `npm run check` | qua cả 7 bước trong 541 giây: 1 447 test Rust, không test nào bị bỏ qua; 556 test vitest (43 file) |
| `npm run host:smoke` | qua (giao thức 44, 38 phần chế độ), có một ván ghép với "Tộc hệ" |
| 10 file e2e | qua hết. Sau lượt đó còn sửa cách trình bày bảng mốc, vài nhãn chữ, và thêm bước "bộ quân bốn loại Rồng" vào `club.mjs`, nên chạy lại `smoke.mjs`, `club.mjs`, `quest.mjs` (qua); bảy file kia không chạy lại. Đã xem ảnh trong `app/e2e/out/` |
| Test mới | core `synergy.rs` 11, data `synergy.rs` 7, host `synergy.rs` 4, 3 test trong `quest_rules.rs`, `synergy.test.ts` 9 |

Lỗi tìm ra trong lúc làm, đã sửa:

- Bàn 16×16 với mọi cách chơi cùng lúc hết chữ cho các loại quân: thêm chữ vào cuối kho, có test cho bộ quân lớn nhất.
- Bảng mốc ở tab "Quân cờ" vỡ hàng vì nhận luật CSS của `.legend li`: chỉ thấy khi xem ảnh, nay `smoke.mjs` đo bề rộng của nó.
- `smoke.mjs` xóa ảnh của `learn.mjs`, `quest.mjs`, `window.mjs` khi chạy sau chúng: thêm ba thư mục đó vào danh sách chừa lại.

**Chưa chạy**: Linux; đóng gói (`app/dist/` là của ngày 30/12/2026, chưa có tộc hệ).

## Chơi thử bằng tay và việc chỉ user làm được

- Chơi với máy → Quân tùy biến → bật **"Tộc hệ"** → Bộ quân của tôi: chọn thử vài quân cùng tộc và nhìn bảng mốc đổi theo.
- Phiêu lưu → một chế độ bất kỳ: trước trận xem mốc của đội mình và của địch; nhận một **ấn** và đeo cho quân ngoài tộc.
- Thư viện quân → lọc theo tộc hay hệ, xem quân nào Claude xếp vào tộc bạn thấy không hợp.
- **Cân bằng chưa được người chơi thật thử**: số đo ở trên là bot đấu bot.

## Cách hiểu của Claude (đổi được)

Sáu điều ở cuối [đặc tả](../roadmap/52-toc-he.md#cách-hiểu-của-claude-đổi-được).

## Để lại

- Bàn lục giác, Tam Quốc, Cờ Tư Lệnh chưa có tộc hệ: đã làm ở [roadmap 56](56-toc-he-moi-ban.md).
- Chế độ Phiêu lưu xoay quanh tộc hệ (Hội tộc), ghép ba quân giống nhau, ba thành tích theo tộc hệ: đã làm ở [roadmap 57](57-phieu-luu-viec-de-lai.md). Thống kê theo tộc hệ (tộc nào hay dùng, thắng bao nhiêu) thì chưa có: chờ user nói có cần không.
