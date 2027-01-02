# Roadmap 64 — nhật ký

Trợ giúp trong sương, và mã hành trình của Phiêu lưu.

Đặc tả và bảng tham khảo: [docs/roadmap/64-tro-giup-trong-suong.md](../roadmap/64-tro-giup-trong-suong.md). Luật đã làm: [docs/rules/fog.md](../rules/fog.md#trợ-giúp-trong-sương), [docs/rules/quest.md](../rules/quest.md). Giao thức: [docs/protocol-messages.md](../protocol-messages.md), v51.

## Nhật ký

- **Roadmap 64** (01–02/01/2027, user yêu cầu 01/01/2027: "tìm kiếm/search/... xem các game cờ/roguelike/... khác có cơ chế/tính năng/ux/... nào mà game mình chưa có/nên có/phù hợp/... thì làm thêm/sửa/... cho tôi", và dặn đợi các phiên chạy trước xong rồi mới làm). Thứ tự ghi vào repo đã thống nhất với các phiên khác: roadmap 61 → 62 → 63 → 64 → 65. Phiên "Game cờ so với chess.com" (roadmap 65) nhận phần so với các nền tảng cờ; roadmap này nhận phần game có sương, game chiến thuật theo lượt và game cờ roguelike.
  - **Tra cứu** (01/01/2027, ba lượt): game cờ roguelike 2019–2026, game có sương và game chiến thuật theo lượt, nền tảng cờ. Chỉ lấy cơ chế và cách trình bày. Bảng "thấy ở đâu, vì sao hợp" ở file đặc tả. Điều rút ra: game đã có rất nhiều nội dung, thứ thiếu nhất là **giúp người chơi đọc bàn trong sương**: sương của game không nhớ gì, 412 loại quân không ai nhớ hết cách đi, và ở cờ sương không ai báo khi Vua sắp bị ăn.
  - **Rust**: `crates/brain/src/lookout.rs` (`threats`, `reach`, `foresee`, chỉ nhận `&Variant` và `&PlayerView`; dựng bàn bằng `position::view_board`, ô sương là ô trống). Host: `Request::Threats { of? }`, `Request::Foresee { mv }`, `GetPosition.eyes`; `Match::threats`, `Match::foresee` (từ chối nước không có trong `legal_moves` của người hỏi), `Match::position_through`; khách của phòng được gửi `Threats`, `Foresee`. `PROTOCOL_VERSION` 50 → 51 ở ba chỗ, `npm run gen:types` (156 type), một bước mới trong `scripts/host-smoke.mjs`.
  - **Giao diện**: `features/match/fogAids.ts` (so hai view liên tiếp: `sightings`, `remember`, `ghostAge`), `useFogAids.ts` (trí nhớ riêng từng người chơi ở một máy, hỏi host, chờ 120 ms khi rê chuột), `FogNotes.tsx` (dòng tin, lời chú của lớp phủ); `shared/board/Aids.tsx` và `aids.css` (mỗi thứ một lớp `<span class="aid-…">` trong ô, bóng mờ `.aid-ghost`); `Board` nhận prop `aids`; `App.tsx`: `aidsLive`, phím `X`, nút trong "Công cụ", `hold` (hỏi `Foresee` trước khi gửi nước ở biến thể ăn Vua là thắng), ô chọn "Xem ván qua mắt" sau ván. Ba mục trong Cài đặt → "Khi chơi": `fogMemory`, `foresight`, `guardRoyal`, mặc định bật.
  - **Phiêu lưu**: `typedSeed` (`quest.ts`), ô `input[name="quest-seed"]` trên trang bắt đầu, mã hiện ở đầu trang hành trình (`.quest-seed[data-quest-seed]`). Host không đổi: `QuestBegin.seed` đã có từ roadmap 51.
  - **Đổi giữa chừng**:
    - Bóng mờ lúc đầu bị xóa khi một quân cùng loại hiện ra ở chỗ khác ("chắc là nó đã đi tới đó"). e2e cho thấy sai ngay ở nước thứ hai: bot đi một Tốt khác và bóng của Tốt d5 biến mất. Đổi thành: bóng ở lại tới khi ô của nó được thấy lại, tối đa 10 lượt.
    - `Foresee` lúc đầu nhận mọi nước; nay chỉ nhận nước trong `legal_moves`, để không ai dùng nó dò bàn bằng nước không đi được.
    - Mã tự nhập lúc đầu định không tính kỷ lục; nay tính như thường (lý do ở mục "Cách hiểu").
    - Bước e2e mới lúc đầu viết vào `smoke.mjs`; rule `e2e.md` không cho, chuyển sang `play.mjs`.
  - → `docs/rules/fog.md` (hai mục mới), `docs/rules/quest.md`, `docs/protocol-messages.md`, `docs/protocol-history.md`, `docs/core-map.md`, `docs/app-renderer.md`, `docs/dev/testing-{host,brain,ui}.md`, `.claude/rules/protocol.md`, `.claude/rules/app-board.md`

## Quyết định

Quyết định còn hiệu lực cho cả repo ("trợ giúp chỉ từ view của người hỏi thì có ở mọi loại ván") nằm ở `docs/progress.md`. Của riêng roadmap này:

- **Không thêm field nào vào `PlayerView` hay `Snapshot`**: mọi trợ giúp là request riêng, trả lời từ view của người hỏi, hoặc là phép so hai view ở giao diện. Nhờ vậy bot, người xem, file lưu không đổi gì.
- **`lookout` nằm ở `chess-brain`**, không ở core hay host: nó là "đọc một view", cùng loại việc với bot, và dùng lại `position::view_board`. Host chỉ gọi.
- **Ô sương là ô trống** với `Threats` và `Foresee`: tia của quân địch đi xuyên sương, `gains` là "nếu trong sương không có gì chắn". Cách khác (coi ô sương là vật cản) sẽ báo thiếu mối nguy; báo thừa an toàn hơn cho người chơi.
- **`GetPosition.eyes` chỉ mở khi ván đã kết thúc**, kể cả với màu của chính người hỏi và với người xem.
- **Cảnh báo hở Vua đi qua thanh xác nhận có sẵn** (`.confirm-move`), không có hộp thoại mới: một cách hỏi lại cho mọi lý do.
- **Trí nhớ không lưu xuống đĩa**: mở lại ván đã lưu hay đi lại nước thì bóng mờ bắt đầu trống. Lưu nó vào file lưu là đổi định dạng file lưu cho một tiện ích.
- **Bot bỏ cuộc không làm trong roadmap này** (lý do ở mục "Để lại" của file đặc tả).

## Kiểm tra

Lượt cuối, 02/01/2027, trên repo (phiên của roadmap 65 chờ lượt này xong mới sửa code):

- `npm run check`: qua đủ 8 bước trong 1180 giây (`cargo test` 1570 test, không bài nào bị bỏ qua; vitest 49 file, 609 test).
- `npm run host:smoke`: qua, với bước mới (`Threats`, `Foresee` của một nước hợp lệ, `Foresee` của nước không hợp lệ và `GetPosition { eyes }` khi ván còn chơi đều trả `Error`).
- `npm run e2e`: cả 11 file qua trong một lượt: `smoke` 64 bước, `club` 12, `boards` 16, `play` 13, `study` 17, `learn` 8, `online` 22, `ladder` 13, `quest` 21, `window` 8, `mobile` 9. Đã mở xem ảnh `play/15-fog-aids.png`, `16-fog-ghost.png`, `17-king-exposed.png`, `quest/02-bossrush.png`.
- Test mới: `crates/brain/tests/lookout.rs` (5), `crates/host/tests/lookout.rs` (4: không rò rỉ qua sương; khách hỏi được từ view của mình, người xem thì không, nước không hợp lệ bị từ chối; `eyes` chỉ mở sau ván; mọi biến thể đi kèm game trả lời `Threats` và `Foresee` cho từng nước của thế đầu mà view không đổi), `features/match/fogAids.test.ts` (8), một bài cho `typedSeed` trong `quest.test.ts`, một bước của `play.mjs`, ô nhập mã trong `quest.mjs`.
- Test cũ bị sửa, không bỏ bước nào:
  - `crates/host/tests/{basics,lineups,people,watch}.rs`: thêm `eyes: None` vào các request `GetPosition` (field mới của type).
  - `app/e2e/smoke.mjs`, bước bốn người trên bàn chữ thập: sau b5-c5 bấm thêm `.confirm-yes`. Nước đó mở đường chéo cho Tượng ở f1 ăn Vua, nên cảnh báo hở Vua (mới, bật sẵn) hỏi lại; một bài test của host đã xác nhận `Foresee` trả `exposed: [f1]`.
  - `scripts/host-smoke.mjs`: `PROTOCOL_VERSION = 51`.
- Rule `.claude/rules/protocol.md` vượt 16 KB sau khi thêm gạch đầu dòng của roadmap này (`docs:check` đỏ): đã rút gọn gạch đó, phần lý do nằm ở `docs/rules/fog.md`. File còn cách ngưỡng 28 byte: bẫy mới của vùng giao thức cần tách file.
- Chưa chạy: `npm run e2e:android` (cần thiết bị), `npm run dist` (không đổi gì ở đóng gói).

## Chơi thử bằng tay và việc chỉ user làm được

Chưa người thật nào dùng các trợ giúp này. Nên thử, ở Chơi với máy → một ván có sương:

1. Đi vài nước: quân địch vừa khuất có để lại bóng mờ kèm số lượt không, dòng tin cạnh bàn có dễ đọc không, 10 lượt là lâu hay chóng.
2. Phím `X` (hay Công cụ → nút ô bị đe dọa): lớp sọc đỏ có rối bàn không. Bấm một quân địch: chấm cam chỉ tầm đi của nó; Esc hay bấm lần nữa thì cất.
3. Chọn một quân rồi rê chuột lên ô đích: ô sẽ thấy thêm sáng lên, ô sẽ mất tầm nhìn tối đi. 120 ms là nhanh hay chậm.
4. Đi một nước để Vua trong tầm ăn của một quân địch đang thấy: thanh "Vẫn đi?" hiện, quân đó tô đỏ. Câu hỏi này bật sẵn ở mọi biến thể ăn Vua là thắng, cả ván không sương như bàn chữ thập bốn người.
5. Hết ván: dưới thanh xem lại chọn "Xem ván qua mắt" → đối thủ, rồi lùi từng nước.
6. Phiêu lưu: gõ một mã ở trang bắt đầu, bắt đầu hai lần với cùng mã, cùng chế độ và đội quân: đường đi phải giống nhau.

Một ván trong phòng online và một trận Phiêu lưu có sương (Tháp sương mù) cũng có đủ các trợ giúp: chưa thử bằng tay, mới có test của host (`a_guest_is_answered_from_their_own_view_and_a_piece_in_sight_threatens`).

## Cách hiểu của Claude (đổi được)

1. **Các trợ giúp không làm ván thôi tính hạng, và có ở phòng online, trận Phiêu lưu.** Chúng không gợi ý nước, chỉ vẽ điều người chơi tự thấy; cả hai bên đều có. Muốn tắt ở ván xếp hạng thì nói.
2. **"Cảnh báo hở Vua" bật sẵn.** Người mới chơi cờ sương thua nhiều nhất vì để Vua bị ăn mà không biết. Người quen có thể thấy phiền: tắt ở Cài đặt, hay nói để đổi mặc định.
3. **Bóng mờ sống tối đa 10 lượt, và không bị xóa khi quân cùng loại hiện ra ở chỗ khác.**
4. **Hành trình có mã tự nhập tính kỷ lục, tinh thạch, nhiệm vụ như thường.** Game chơi một mình, không có bảng xếp hạng chung; muốn hành trình chơi lại theo mã không tính thì nói.
