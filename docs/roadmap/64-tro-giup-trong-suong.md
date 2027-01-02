# 64. Trợ giúp trong sương, và vài cơ chế của game cờ roguelike

**Trạng thái: XONG** 02/01/2027 (Claude Code). Nhật ký, kiểm tra và việc chơi thử: [docs/history/64-tro-giup-trong-suong.md](../history/64-tro-giup-trong-suong.md). Luật đã làm: [docs/rules/fog.md](../rules/fog.md#trợ-giúp-trong-sương), [docs/rules/quest.md](../rules/quest.md).

User yêu cầu 01/01/2027: "tìm kiếm/search/... xem các game cờ/roguelike/... khác có cơ chế/tính năng/ux/... nào mà game mình chưa có/nên có/phù hợp/... thì làm thêm/sửa/... cho tôi".

Phiên "Game cờ so với chess.com" (roadmap 65) làm song song phần so với chess.com, lichess, xiangqi.com; hai phiên đã chia việc: roadmap này **không** làm tính năng kiểu nền tảng cờ (nhãn nước đi, chuỗi ngày, bộ thẻ nước sai, Solo Chess…).

## Tham khảo

Ba lượt tra cứu ngày 01/01/2027: game cờ roguelike 2019–2026, nền tảng cờ, game có sương và game chiến thuật theo lượt. Chỉ lấy **cơ chế và cách trình bày**; không lấy tên, hình, chữ hay nội dung của game nào.

| Ý | Thấy ở đâu | Vì sao hợp với game này |
|---|---|---|
| Bóng mờ ở chỗ thấy quân địch lần cuối | Frozen Synapse, StarCraft II (nhà ở "vị trí biết lần cuối") | Sương của game này không nhớ gì: quân địch khuất là mất dấu, người chơi phải tự nhớ cả bàn |
| Lớp phủ vùng nguy hiểm, tầm của một quân địch | Fire Emblem (một phím cho mọi quân địch, chọn một quân để xem riêng), Battle for Wesnoth; người chơi game cờ roguelike hay xin "luôn tô ô đang bị tấn công" | 412 loại quân: không ai nhớ hết cách đi |
| Tóm tắt những gì vừa đổi sau lượt địch | Trọng tài của Kriegspiel ("mất quân ở ô X", không nói ai ăn), Wesnoth dừng nước đi khi thấy địch | Trong sương không có nước vừa đi của đối thủ; thứ duy nhất biết được là thay đổi trong tầm nhìn |
| Xem trước sẽ thấy gì ở ô định tới | XCOM 2 (biểu tượng mục tiêu khi rê lên ô đích) | Tầm nhìn ở đây là nước đi được của quân mình: đi một quân là đổi phần bàn mình thấy |
| Hỏi lại khi nước đi để Vua bị ăn | chess.com ghi rõ ở cờ sương "người chơi không được báo khi Vua bị chiếu" | Ván sương thắng bằng bắt Vua, không có luật chiếu cứu người chơi |
| Xem lại ván bằng mắt đối thủ | Strategus (xem lại lộ cả hai bên), bàn thứ ba của trọng tài Kriegspiel | Sau ván sương, câu hỏi hay nhất là "lúc đó họ thấy gì" |
| Nhập và chép seed của hành trình | Slay the Spire, Balatro | Hành trình đã tất định theo seed; chỉ thiếu chỗ nhập và chỗ chép |
| Bot bỏ cuộc khi ván đã ngã ngũ (**chưa làm**, mục "Để lại") | Người chơi The Ouroboros King phàn nàn đoạn "dọn bàn" kéo dài; Passant, Rook kết thúc sớm ván đã định | Trận Phiêu lưu là ván thật: thắng thế rồi vẫn phải chiếu hết |

## Nguyên tắc chống rò rỉ

Mọi trợ giúp ở đây là thứ **người chơi tự suy ra được từ view của chính mình**:

- Phần Rust (`chess_brain::lookout`) chỉ nhận `&Variant` và `&PlayerView`. Nó không có đường nào tới `GameState`, nên không thể nói điều view chưa nói. Ô trong sương được coi là trống.
- Phần giao diện (bóng mờ, tóm tắt) chỉ so các view đã nhận.
- Riêng "xem bằng mắt người khác" đọc bàn thật, nên chỉ mở khi ván đã kết thúc (lúc đó mọi thứ đã lộ, như `revealed_view`).

## Thiết kế

### 1. Bóng mờ quân địch (giao diện)

- Khi một ô đang thấy quân địch chuyển thành sương, giao diện giữ một **bóng mờ** của quân đó ở ô ấy, kèm số lượt đã qua.
- Bóng mất khi ô đó được thấy lại (dù trống hay có quân), hoặc khi đã quá 10 lượt (`GHOST_TURNS`). Một quân cùng loại hiện ra ở chỗ khác **không** xóa bóng: đó có thể là một quân khác (bản đầu xóa bóng cũ nhất cùng loại, e2e cho thấy nó xóa nhầm ngay ở nước thứ hai của ván).
- Bóng chỉ là trí nhớ: quân thật có thể đã đi. Vẽ mờ và xám, không bao giờ giống quân thật. Quân úp không để lại bóng.
- Trí nhớ dựng lại từ các view giao diện đã nhận trong phiên này; mở lại ván đã lưu, đi lại nước thì bắt đầu trống. Khi xem lại ván, khi ván đã kết thúc thì không vẽ.
- Ván nhiều người một máy có che: trí nhớ giữ riêng theo `perspective`.
- Tắt được: Cài đặt → "Nhớ quân địch trong sương" (`fogMemory`), tắt cả bóng lẫn dòng tin của mục 2.

### 2. Tóm tắt sau lượt địch (giao diện)

So hai view liên tiếp của cùng người chơi, viết dòng tin cạnh bàn: quân địch **hiện ra** ở đâu, quân địch nào **khuất** (thành bóng mờ). Tin chạy từ nước đi của mình tới nước kế. Nước địch đi ngay trong tầm nhìn không phải tin (bàn đã cho thấy); quân mình mất ở đâu đã có dòng riêng từ `lost`. Chỉ có ở biến thể có sương (`info.fog`).

### 3. Vùng nguy hiểm (`Threats`, giao thức v51)

- `Request::Threats { of }` → `Response::Threats { squares }`.
- Không có `of`: mọi ô mà một quân địch **đang thấy** ăn được nếu có quân mình đứng đó (`movegen::is_attacked` trên bàn của view).
- Có `of` (ô của một quân địch đang thấy): mọi ô quân đó đi tới được (`movegen::destinations_from`).
- Giao diện: phím `X` hay nút trong mục "Công cụ" bật tắt lớp phủ sọc đỏ; bấm vào một quân địch khi không cầm quân nào thì hiện riêng tầm của nó (chấm cam), bấm lần nữa hay Esc thì cất. Lớp phủ hỏi lại sau mỗi view mới. Có ở mọi ván, không chỉ ván sương.
- Tên trên giao diện là "Mối đe dọa đang thấy": quân trong sương không được tính, và lời chú nói rõ điều đó.

### 4. Xem trước tầm nhìn, 5. cảnh báo hở Vua (`Foresee`)

- `Request::Foresee { mv }` → `Response::Foresight { gains, losses, exposed }`: đi thử `mv` trên bàn của view (`movegen::play`), rồi tính lại tầm nhìn (`visible_squares`). `mv` phải nằm trong `legal_moves` của người hỏi, nếu không host trả `Error`.
  - `gains`: ô đang là sương sẽ thấy được nếu không có gì chắn trong sương.
  - `losses`: ô đang thấy sẽ thành sương.
  - `exposed`: ô của những quân địch đang thấy sẽ ăn được quân royal của mình sau nước đó.
- Giao diện: đang cầm quân mà rê lên một ô đi được thì sau 120 ms hỏi `Foresee` và tô `gains` (viền sáng), `losses` (tối đi). Chỉ ở biến thể có sương.
- Trước khi gửi nước đi ở biến thể thắng bằng bắt quân royal (`win = capture_royal`), giao diện hỏi `Foresee`; có `exposed` thì giữ nước lại trong thanh xác nhận có sẵn, tô đỏ các quân đang dọa. Tắt được trong Cài đặt ("Xem trước tầm nhìn" `foresight`, "Cảnh báo hở Vua" `guardRoyal`; cả hai mặc định bật).
- Hành động tại chỗ (mai phục, thả quân, vật phẩm) không đổi bàn theo cách `movegen::play` biết: trả lời rỗng.

### 6. Xem lại bằng mắt người khác (`GetPosition.eyes`)

`GetPosition { turn, eyes }`: khi ván **đã kết thúc** và `eyes` là một người chơi, host trả view người đó có lúc ấy (không có nước đi). Ván còn chơi mà có `eyes` thì trả lỗi. Thanh xem lại của ván che gì đó có thêm ô chọn: Sự thật, và từng người chơi.

### 7. Mã hành trình (giao diện)

`QuestBegin.seed` đã có. Trang bắt đầu có ô "Mã hành trình" (`input[name="quest-seed"]`, số nguyên 0 tới 4294967295, để trống thì bốc ngẫu nhiên; gõ sai thì nút bắt đầu bị khóa). Trang hành trình hiện mã (`.quest-seed[data-quest-seed]`) để ghi lại hay đưa cho người khác. Chế độ theo lịch (hằng ngày, tuần) có mã của ngày nên không có ô nhập và không hiện mã.

Hành trình có mã tự nhập **tính như mọi hành trình**: kỷ lục, tinh thạch, nhiệm vụ đều được ghi (thiết kế ban đầu định không tính; đổi vì game chơi một mình, không có bảng xếp hạng chung để bảo vệ, và người chơi lại một mã đã biết chỉ tự bớt vui của mình).

## Để lại

Ghi ở bảng "Ý tưởng chưa xếp lịch" của [README](README.md):

- **Bot bỏ cuộc khi ván đã ngã ngũ.** Chưa làm vì một ván kết thúc bằng bot xin thua đổi ba thứ cùng lúc: ván lưu là thiết lập cộng danh sách nước và nạp bằng cách chơi lại, nên việc bot xin thua phải tái hiện được từ cùng seed; trận Phiêu lưu ghi kết quả qua `settle_quest`; và mọi số đo bot (`/measure-bot`) phải đo lại vì ván ngắn đi. Cần một roadmap riêng, có ngưỡng do user chốt (bot được bỏ cuộc sớm tới đâu).
- **Mục tiêu phụ của mỗi trận, phần thưởng kèm bất lợi** (thấy ở các game cờ roguelike): là nội dung của Phiêu lưu, cần con số cân bằng; chờ user chơi thử các chặng thử thách của roadmap 63 trước.
- **Bỏ một bóng mờ bằng chuột phải, nút chép mã hành trình**: tiện ích nhỏ, chờ user dùng thử bản này rồi nói có cần không.

## Ảnh hưởng tới code

- `crates/brain/src/lookout.rs` (mới), `crates/host/src/{protocol,lib,game}.rs`, `PROTOCOL_VERSION` 50 → 51.
- `app/src/renderer/src/features/match/` (mới): `fogAids.ts` (hàm thuần + test), `useFogAids.ts` (hỏi host), `FogNotes.tsx` (dòng tin); `shared/board/Aids.tsx`, `aids.css` (lớp vẽ), `Board.tsx` (prop `aids`), `app/App.tsx` (trạng thái, phím `X`, `hold` trước khi gửi nước), Cài đặt, chữ hai ngôn ngữ.
- `features/quest` cho mã hành trình.

## Test bắt buộc

- `crates/brain/tests/lookout.rs`: vùng nguy hiểm của vài thế; tầm của một quân; xem trước tầm nhìn khớp với `view_for` sau khi đi thật ở thế không có gì trong sương; `exposed`.
- `crates/host/tests/lookout.rs`: hai ván chỉ khác nhau ở quân trong sương cho cùng câu trả lời `Threats`, `Foresee` (không rò rỉ); khách của phòng hỏi được, người xem thì không; `Foresee` từ chối nước không hợp lệ; `eyes` bị từ chối khi ván còn chơi và sau ván trả đúng view của người kia; mọi biến thể đi kèm game trả lời được ở thế đầu.
- vitest cho `fogAids.ts`; e2e `play.mjs`: một ván sương (lớp phủ bật tắt, tầm của một quân địch, xem trước tầm nhìn, bóng mờ, dòng tin) và một ván hở Vua; `quest.mjs`: mã hành trình.

## Cách hiểu của Claude (đổi được)

- Các trợ giúp này không làm ván thôi tính hạng: chúng không gợi ý nước, chỉ vẽ điều người chơi tự thấy. Cả hai bên của ván online đều có.
- Trận Phiêu lưu cũng có chúng (khác `Hint`, vốn bị tắt ở đó).
- "Cảnh báo hở Vua" bật mặc định: người mới chơi cờ sương thua nhiều nhất vì để Vua bị ăn mà không biết. Người chơi quen thì tắt trong Cài đặt.
- Bóng mờ sống tối đa 10 lượt: lâu hơn thì gần như chắc quân đã đi, bóng chỉ còn làm rối bàn.
- Hành trình có mã tự nhập tính kỷ lục như thường (lý do ở mục 7).
