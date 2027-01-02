# Roadmap 33 — nhật ký

Sông, cửa và cần gạt thành cách chơi; bản đồ theo seed trong biến thể viết tay (`[scatter]`); cách chơi trên bàn Tam Quốc; quân tùy biến trên bàn lục giác (họ `hex_fairy`); janggi với sương, mai phục; bàn Cờ Tư Lệnh với bộ quân, cấm quân, thế cờ

Đặc tả và việc để lại: [docs/roadmap/33-ban-do-va-ban-cua-co-khac.md](../roadmap/33-ban-do-va-ban-cua-co-khac.md).

## Nhật ký

- **Roadmap 33 — sông, bản đồ theo seed, bàn Tam Quốc, quân lục giác, janggi trong sương, bàn Cờ Tư Lệnh** (22/12/2026, user yêu cầu "làm nốt các việc còn lại/chưa làm đi", không cần chốt; làm trên bản sao trong lúc roadmap 32 chạy, rồi gộp vào), giao thức v29, file lưu phiên bản 6:
  - Cách chơi **Sông** (`river`: hai hàng sông chảy giữa bàn, chừa chỗ cạn; bàn vuông từ 10 hàng) và **Cửa và cần gạt** (`gates`); 2 loại ô `river_east`, `river_west`.
  - **Bản đồ theo seed** trong biến thể viết tay (`[scatter]`): biến thể `scattered`, `scattered-fog`.
  - **Bàn Tam Quốc** (`kingdoms`) ghép được 8 cách chơi; ô giống nhau trong ba nửa; ba nước giữ quân.
  - **Quân tùy biến trên bàn lục giác**: 12 quân họ `hex_fairy`.
  - **Janggi với sương, mai phục**: cách xếp công khai (`PlayerView.lineups`), điểm chỉ hiện khi hết ván; bot đặt quân ma theo cách xếp.
  - **Bàn Cờ Tư Lệnh** có bộ quân, cấm quân, thế cờ, chỉ với quân của Cờ Tư Lệnh (cả trong phòng online).
  - → `docs/roadmap/33-ban-do-va-ban-cua-co-khac.md`

## Quyết định

- **Roadmap 33, cách làm** (22/12/2026): sông là ô thật (như nước, trôi như dòng chảy), đặt trước mọi thứ khác của ván ghép nên ván không có sông không đổi. `[scatter]` rải trên bản sao của biến thể (`chess_core::scatter::scattered`) theo seed của ván; `Catalog::variant` vẫn là biến thể chưa rải, ván thật dùng `Catalog::variant_for`. Bàn `kingdoms` là nhánh riêng của `compose_with` (`compose_kingdoms`): mode không thêm luật thì trả nguyên `three-kingdoms`. Cách xếp quân đã chọn nằm trong `GameState.lined`. Ván lưu trước phiên bản 6 của bàn có cách xếp, khi ghép sương, nạp với `legacy_lineups`; nhập PGN thử lần lượt luật mới, `legacy_lineups`, thêm `legacy_castling`, thêm `legacy_portals`. Quân Cờ Tư Lệnh trên ô xuất phát có loại ô: `Muster.barred`.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 33 (22/12/2026, sau khi gộp vào repo đã có roadmap 32):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 286 giây: 929 test Rust (gồm cả test sinh type), không test nào bị bỏ qua, 87 file sinh tự động khớp, `tsc` sạch, 254 test vitest. Fairy-Stockfish bắt buộc. Lúc máy bận, vài test FSF quá hạn ("engine did not answer in time"); chạy lại với `--test-threads=1` thì qua, hạn giữ nguyên |
| `npm run host:smoke` | qua (giao thức 29, 74 biến thể, 364 quân, 28 loại ô, `fsf` 17 biến thể); lần đầu hỏng vì script còn đợi file lưu phiên bản 5, sửa thành 6 |
| `npm run e2e` | qua `smoke.mjs`, `club.mjs`, `online.mjs` (92 bước, 109 ảnh). Trước đó hỏng ba chỗ: (1) bước mới Cờ Tam Quốc với "Cửa và cần gạt" không có ô seed, vì form coi ván Tam Quốc ghép là chưa chọn gì (lỗi thật: ván đó không bắt đầu được; sửa bằng `kingdomsComposed` trong `logic.ts`, có test) và `finishSetup` bấm nhầm mục ghế bot của ván ba người (sửa selector); (2) bước `classic-cross-12` của roadmap 15 không đặt seed: 5 trong 40 seed bot Đen ăn Vua Đỏ ngay sau e11-e9, ván hết trước khi Đỏ đầu hàng (đặt seed 3); (3) hướng dẫn còn đếm 26 thẻ ô, nay 28. Đã xem `48b-kingdoms-gates.png`, `66-commander-board-prepare.png`, `34b-analysis-four.png` |
| Đếm quân FSF dịch được (test tạm, đã xóa) | 154 / 364: cả 12 quân `hex_fairy` bị từ chối vì không đối xứng trái–phải |
| Gộp | làm trên bản sao, gộp ba chiều vào repo đã có roadmap 32: 53 file chép, 26 file gộp; phiên bản file lưu 5 đã là của roadmap 32 nên roadmap 33 dùng 6. Script Python sửa file trên Windows đã ghi CRLF vào 16 file, đổi lại LF trước khi gộp |

## Cách hiểu của Claude (đổi được)

- **Roadmap 33, cách hiểu của Claude** (đổi được; `docs/roadmap/33-ban-do-va-ban-cua-co-khac.md`):
  - Sông chảy cùng một hướng ở hai hàng, hướng bốc theo seed; chỗ cạn ở cùng cột hai hàng. Không có sông trên bàn 8 hàng.
  - Janggi trong sương: cách xếp Mã, Tượng là công khai (như ván thật, hai bên thấy nhau dàn quân); điểm chỉ hiện khi hết ván.
  - Bàn Cờ Tư Lệnh: bộ quân, cấm quân, thế cờ chỉ với quân Cờ Tư Lệnh; cấm hết một nhóm (Hải quân…) thì mất nhóm đó không còn là thua.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 33 bằng tay**: ván "Sông" trên bàn 10x10; Cờ Tam Quốc với "Cửa và cần gạt"; `scattered-fog` hai lần với seed khác nhau; janggi + Sương mù; bàn Cờ Tư Lệnh với bộ quân tự xếp và một lượt cấm.
