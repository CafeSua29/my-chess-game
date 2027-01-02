# Quân từ các game cờ khác (14/12/2026)

Yêu cầu của user: "tham khảo các game cờ có các quân custom khác nữa, trên máy của tôi có cài sẵn the ouroboros king, còn nhiều game khác, thêm toàn bộ các quân cờ từ các game đó vào game cho tôi". Làm tiếp sau roadmap 08, không có số roadmap riêng.

## Đã làm

- **Hai kiểu nước mới** (cài trong `movegen::walk`, va chạm trong `ambush::collision`):
  - `min` cho `slide` và `bent`: không dừng trước bước thứ `min`, ô gần vẫn phải trống.
  - `kind = "bent"` với `turn = "orthogonal" | "diagonal"`: nhảy chặng đầu rồi trượt ra xa điểm xuất phát (Griffon, Manticore, Osprey, Unicorno, Zurafa).
- **65 quân mới** (tổng 145): 9 quân họ `rogue` (cách đi lấy cảm hứng từ các game cờ roguelike, tên riêng), 7 quân `historic` (shatranj, courier, Tamerlane, Grande Acedrex), 2 quân `makruk`, 14 quân shogi (tori, chu, tenjiku shogi), 33 quân fairy. Danh sách và cách đi: `docs/rules/pieces.md`.
- **5 biến thể mới** (tổng 19): `shatranj`, `makruk`, `courier` (12x8), `mythic-fog` (10x10, sương, mai phục, bộ quân `rogue`), `bestiary-12` (12x12, 22 loại quân).
- Test mới `crates/core/tests/bestiary.rs` (14 test); bảng bàn trống thêm 65 dòng; e2e thêm 2 kịch bản. Giao thức không đổi (v4).
- Đề xuất cho các quân cần kỹ năng ghi ở `docs/roadmap/04-ky-nang.md` (K1–K10, câu hỏi Q1–Q6), chờ user.

## Quyết định của Claude

- **Không giải nén, không đọc tài nguyên của game cài trên máy.** Chỉ xem tên thư mục và hai file CSV nhỏ trong thư mục save (tên quân user đã gặp). Cách đi lấy từ trang hướng dẫn công khai do người hâm mộ viết. Không dùng tên nhân vật, hình hay chữ của game: quân mang tên truyền thống của fairy chess hoặc tên riêng (họ `rogue`).
- Cách đi trùng quân có sẵn thì không thêm file (Tượng + Vua = `dragon_horse`, Xe + Tượng + Mã = `amazon`, Xe + Mã = `chancellor`, trượt chéo + dọc = `flying_ox`, viền 5x5 = `squirrel`).
- `trebuchet` "nhảy tới bất kỳ ô nào trong cột" được cài là leap `[0, ±1..15]`; `sentinel` là quân chỉ ăn (không đi); `marcher` không bị bắt qua đường và không bắt qua đường.
- `mythic-fog`: hai bên xếp lật nửa vòng để không Trebuchet nào đứng cùng cột với Trebuchet đối phương (đứng cùng cột thì ăn nhau ngay nước đầu). `bestiary-12` bỏ `nao` khỏi setup (thay bằng `leon`) vì Nao trắng ở l2 nhảy qua tốt h10 ăn được Vua đen ở g12 ngay nước đầu; `nao` vẫn có trong catalog.
- `makruk` chưa có luật đếm nước; `shatranj` hết nước vẫn là hòa (ghi ở "Ý tưởng chưa xếp lịch").
- Musketeer chess (Fortress, Spider…) chưa thêm: không đọc được luật (trang trả 403/429).

## Kiểm tra

- `npm run check` pass 7 bước: 182 test Rust, 34 vitest, 25 file type không đổi.
- Perft của 5 biến thể mới khớp chương trình JS độc lập (không đọc dữ liệu hay code Rust). Lần chạy đầu lệch 1 nút ở độ sâu 2 của `bestiary-12`. So từng nước: nước `l2g12` (Nao ăn Vua) kết thúc ván; engine đếm nhánh đó là 0, script JS đếm là 1. Engine đúng, setup sai (ăn được vua ngay nước đầu), nên đã đổi setup. Trebuchet ở `mythic-fog` được xếp lại vì lý do thiết kế, không phải vì lệch perft.
- `npm run host:smoke` pass 14 bước (19 biến thể), cả trên binary và dữ liệu đã đóng gói.
- `npm run e2e` pass 11 bước; đã xem ảnh `10-mythic-fog.png`, `11-bestiary-12.png`.
- `npm run dist`: `app/dist/FogChess-0.1.0-portable.exe` 105,7 MB, gói có 145 quân, 19 biến thể.
- `greedy` đấu `random`: `mythic-fog` +200, `bestiary-12` +200; ba biến thể chiếu hết phần lớn hòa (bot chưa biết chiếu hết).

## Nguồn

- https://kinuthedragon.github.io/OuroKing/howtoplay.html (cách đi các quân, trang người hâm mộ)
- https://en.wikipedia.org/wiki/Makruk
- https://chessvariants.org/historic.dir/tamerlane.html
- https://www.gnu.org/software/xboard/whats_new/rules/Courier.html

# Đủ quân của game roguelike (15/12/2026)

Yêu cầu của user: "thêm toàn bộ các quân còn thiếu, cái nào đang lệch gốc thì làm lại cho đúng, cái/cơ chế gì cần/chưa có dẫn đến không làm được thì làm cái đó trước (nếu không quá vô lý hoặc không ảnh hưởng quá lớn, không quá khác biệt với gameplay hiện tại) để làm tiếp; game tôi có cài sẵn trên máy, cái gì chưa rõ/không chắc thì bạn có thể đọc (bạn có thể đọc hết toàn bộ file game, tôi không giới hạn bạn)".

## Đã làm

- **Nguồn**: game tự ghi bảng 57 quân (id, luật đi) vào file log của nó trong thư mục `AppData/LocalLow` của user; chỗ bảng mô tả chưa rõ thì đọc mã .NET của game bằng công cụ dịch ngược (`dotnet tool install ilspycmd --version 9.1.0.7988 --tool-path <scratchpad>/tools`, .NET SDK 9 có sẵn trên máy; chỉ đọc, công cụ và mã dịch ngược nằm ở scratchpad tạm của phiên, không vào repo). Trước đó 33/57 quân có quân tương ứng, 24 thiếu, 4 lệch gốc. Nay **57/57**.
- **Cơ chế mới** (cài trước, rồi mới thêm quân):
  - Kiểu nước `path` (đi từng ô qua ô trống, tối đa `max` bước; `turn = "fan"` cho hình quạt), `edge` (chạy viền bàn), `swap` (đổi chỗ với quân mình); `teleport mode = "capture"` với `same_color`.
  - Kỹ năng `immobile`, `spares_royal`, `warded`, `respawns`, `mirrors`, `returns`, `leaves`, `kills_captor`, `explodes`, `bomb_proof`, `grants`, `freezes`, `shields`; `broken_by` cho loại ô (đá bị Prowler phá).
  - `moves_again` nay bắt buộc và một lần mỗi lượt (`Pending.may_stop`, `Continuation.may_stop`).
  - Cái chết gom vào `GameState::settle` (chết theo, nổ dây chuyền, bom, hồi sinh).
- **24 quân mới** (tổng 181, họ `rogue` 45): `shifter_queen`, `shifter_knight`, `skirmisher`, `standard_bearer`, `lure`, `drake`, `wyrmling`, `egg`, `basilisk`, `prowler`, `zealot`, `roc`, `sphinx`, `mirage`, `arquebusier`, `firebird`, `ember`, `heir`, `recruiter`, `wraith`, `halberdier`, `conjurer`, `brute_left`, `brute_right`.
- **Làm lại cho đúng gốc**: `raider` (một nước `path` 3 bước), `whirlwind` (bỏ bước Vua), `squire_errant` (1 ô ngang/dọc hoặc chéo tối đa 2), `marcher` (đi chéo lên không cần ăn), `undying` (`spares_royal`; nổ giết được), `reaver`/`whirlwind` (đi thêm bắt buộc), `doppel`/`chimera`/`amazon` (`warded`: game coi ba quân này là cùng một loại mà quân ăn bằng dịch chuyển không ăn được).
- **2 biến thể mới** (tổng 23): `dungeon-12` (12x12, không sương, 23 quân mới, đá và bom), `dungeon-fog` (10x10, sương, mai phục 1 quân, 15 quân hầm ngục, đá).
- **Giao thức v9**: `Continuation.may_stop`, 13 field kỹ năng mới trong `PieceInfo`, `broken_by` trong `TileInfo`. Giao diện: ô đổi chỗ có vòng nét đứt (class `swap`), trạng thái "phải đi tiếp" khi nước thêm là bắt buộc, chú giải cho 13 kỹ năng và ô bị phá, tag `breaker`.
- Bot `fsf`: từ chối `path`, `edge`, `swap` và các kỹ năng mới kèm lý do; `warded` và `bomb_proof` không làm quân bị từ chối (biến thể FSF chơi được không có dịch chuyển hay bản đồ). 123/181 quân biểu diễn được.
- Test mới `crates/core/tests/rogue.rs` (28 test); bảng bàn trống thêm 24 dòng; e2e thêm bước `dungeon-fog` (Lure đổi chỗ, ảnh `14b-dungeon-swap.png`).

## Quyết định của Claude

- **Đọc file của game** theo cho phép của user (15/12/2026), chỉ để lấy luật đi. Không chép tên, hình, chữ của game vào repo: quân mang tên riêng của Fog Chess.
- Giữ cách làm "dùng quân có sẵn khi cách đi trùng": thêm Xe + Vua = `dragon_king`, Tượng + Mã = `archbishop`, quân cờ vua; quân game ghi là Vua, Hậu với luật chỉ có ý nghĩa giữa các trận (mất hẳn sau khi chết) dùng `king`, `queen`.
- **Còn khác gốc** (liệt kê đầy đủ ở `docs/rules/pieces-sources.md`, mục "Quân lấy từ game khác"): Mimic chưa có nước địch thì đi như Vua; quân bắt chước không mượn quân dịch chuyển hay quân bắt chước; một bên bị đóng băng hết thì hòa `no_moves`; đồ vật và bùa không phải quân; quân để lại của quân ẩn cũng ẩn; hồi sinh đè quân địch bên đó không thấy; Basilisk/Heir trong sương chặn nước khi gửi; nổ giết mọi quân trong bán kính.
- Bố cục `dungeon-12`: Wraith ăn được ngay 18 quân ở nước đầu, Basilisk đóng băng 5 quân bên cạnh, hai tốt kề Standard Bearer đi như Hậu: giữ vì đó là luật của quân, không phải lỗi setup.
- Giá trị (`value`) của 24 quân mới là ước lượng cho bot.
- Hai glyph trùng (`sphinx` và `shifter_bishop` cùng "Sx") được đổi: `sphinx` dùng "Sp".

## Kiểm tra

- `npm run check` pass 7 bước (259 s): 352 test Rust (FSF bắt buộc chạy), 84 vitest, 39 file type đồng bộ.
- Con số đếm tay được kiểm lại bằng chương trình JS độc lập (không đọc code Rust): bảng bàn trống của 24 quân mới và 3 quân sửa; perft `mythic-fog` không mai phục d1..d3 = 60, 3597, 223034 (chương trình đó ra lại con số cũ 42, 1763, 78968 với luật Marcher cũ).
- `npm run host:smoke` pass (giao thức 9, 23 biến thể).
- `npm run e2e` pass (`smoke.mjs` thêm bước `dungeon-fog`, `online.mjs`); đã xem ảnh `14b-dungeon-swap.png`: Lure b2 được chọn, 29 vòng nét đứt trên quân mình, sương phía trên, 4 ô đá. Lần chạy đầu fail ở bước `chaos-10` vì chú giải có hai dòng chứa "dịch chuyển" (Doppel nay `warded`); bước đó giờ tìm đúng câu của Blinker. Khi xem ảnh `13-chaos-legend.png` thấy câu "dịch chuyển (tới ô trống, hoặc ăn quân ở xa)" sai với Blinker (chỉ dịch chuyển để đi; Wraith mới dịch chuyển để ăn, mà `PieceInfo.teleports` không phân biệt hai cách): đổi thành "dịch chuyển (tới ô xa mà không cần đường đi)", chạy lại e2e pass.
- `greedy` đấu `random` (200 ván): `chaos-10` 100%, `chaos-fog` 100%, `dungeon-12` 99,5%, `dungeon-fog` 97,0%.
- `alphabeta` đấu `greedy` (bảng ở `docs/rules/bots.md`): `chaos-10` 100% (200 ván, 100 ms/nước; trước đây 98,5%), `dungeon-12` 98,8% (200 ván, 100 ms/nước), `chaos-fog` 100% (40 ván, 96 000 nút/nước; trước đây 92,5%), `dungeon-fog` 70,0% (40 ván, 100 ms/nước, vì đo theo nút cần nhiều giờ; đã tìm nguyên nhân và sửa ngày 16/12/2026, phần cuối file này). Lần đo 200 ván đầu tiên (một tiến trình) bị dừng sau 25 phút; đo lại bằng 3 tiến trình song song mỗi biến thể. Một ván `dungeon-12` thua sau 8 ply: một test tạm (đã xóa) chơi thêm 60 ván ở 20 000 nút, không ván nào thua trong 24 ply đầu.
- Sau khi đổi chuỗi chú giải, `npm run check` chạy lại pass (540 s, máy đang chạy hai lần đo bot cùng lúc).
- Chưa đo lại tốc độ perft: lúc đo (16/12/2026, 01:07) một chương trình khác không thuộc project chiếm gần hết CPU, perft `standard` d5 mất 38 s (33,5 s CPU) so với 9 s trên máy rảnh trước đây. Đường đi nước của `standard` không có code mới đáng kể (mọi kiểm tra của kỹ năng mới đều chỉ chạy khi biến thể có quân cần nó), và cùng một bộ test chạy chậm 2–3 lần chỉ vì máy bận, nên Claude coi chênh lệch là do máy. Đo lại ngày 16/12/2026: 11,3 s khi máy bận khoảng 85%, nên không chậm đi (phần cuối file này).

# Bot yếu ở `dungeon-fog` (16/12/2026)

Yêu cầu của user: "tìm hiểu vì sao bot yếu ở dungeon-fog rồi sửa". Lúc thêm `dungeon-fog`, `alphabeta` chỉ thắng `greedy` 70,0% (+28 −12 =0, 40 ván, 100 ms/nước), các biến thể sương khác 85,5–100%.

## Nguyên nhân

Hai nguyên nhân riêng, tìm bằng các test tạm (đã xóa) in thống kê từng nước và từng ván:

1. **Mỗi lần đoán quá chậm.** Trong 80 nước của bot ở 100 ms/nước, 43 nước (54%) không xong lần đoán nào trong 80 ms và rơi về bàn nhìn thấy (`sight`, sức ngang `greedy`); các nước còn lại trung bình 3,4 lần đoán (`fog` 41,4, `chaos-fog` 11,1). Một lần đoán chỉ 100–1 500 nút nhưng tốn 130–210 ms. Đo từng phép tính trên thế `dungeon-fog`: `apply` 46 µs (tính tầm nhìn đầy đủ hai lần mỗi nước, để có mặt nạ ô không thấy cho quân dịch chuyển và hào quang), `threats` 336 µs, `is_attacked` 11–13 µs. Quiescence sinh mọi nước trên bàn trần rồi lọc nước ăn; trong đó có nhiều nước Wraith dịch chuyển ăn quân ở ô không thấy, mỗi nước bị một lần `apply` đắt từ chối.
2. **Lặp vòng tới hết 400 ply.** Sửa xong tốc độ, đo theo nút (96 000 nút/nước, 40 ván, seed 1) được +36 −0 =4. Cả 4 ván hòa là vòng lặp 2 ply kéo tới giới hạn 400 ply, bàn không đổi:
   - ván 5 và 21: hai bên ăn qua ăn lại quân hồi sinh (Ember, Firebird). Vật chất không đổi, nên nước ăn chỉ hơn nước kế tiếp khoảng 40 phần triệu kỳ vọng.
   - ván 6: Arquebusier (bắn rồi quay về) bắn mãi một Firebird vừa hồi sinh.
   - ván 13: bot cứ phong cấp ăn vua bằng một quân mà Basilisk trong sương đóng băng. View có `collision` chỉ ra ô chặn, nhưng niềm tin bỏ qua nó, nên lần đoán nào cũng cho nước đó thành công. Chỉ thêm phạt lặp thì chưa đủ: bot đổi qua lại giữa hai nước phong cấp bị chặn, và mỗi lần nó thoát ra bằng một nước khác thì cảnh mới lại bắt đầu đếm từ 0.

## Đã sửa

Tốc độ (không đổi nước nào bot chọn):

- `movegen::Unseen`: mặt nạ ô không thấy tính lười; điều kiện `same_color` của Wraith xét trước khi hỏi mặt nạ. `apply` 46 µs → 3–7 µs.
- `movegen::captures_for`: các nước ăn quân và phong cấp của `moves_for`, cùng thứ tự, chỉ đi các luật ăn được. Quiescence dùng nó; trong sương, nước ăn bằng dịch chuyển tới ô không thấy bị bỏ trước khi thử (engine cũng từ chối nước đó).
- `Variant::capture_reach`: tầm ăn tối đa của mỗi loại quân, tính từ dữ liệu (`None` khi không chắc: trượt không giới hạn, `bent`, `hop`, dịch chuyển, `edge`, cổng, quân bắt chước). `is_attacked` và `attacks` bỏ qua quân ở xa hơn tầm đó, trừ khi một quân bên cạnh trao thêm cách đi (Standard Bearer). 11–13 µs → 4–7 µs.
- `threats`: một lượt duyệt ghi lại các quân đang tấn công ô đích và các ô trên đường của chúng (`Walk.crossed`, chỉ theo hướng về phía ô đích). Quân vừa đi không đứng trên đường nào, không hạ xuống đường nào và không đổi quân bên cạnh (đóng băng, trao cách đi) thì không cần gọi lại `is_attacked`. 336 µs → 50–95 µs.
- Lỗi phụ thấy khi đọc code: khóa thế của bot (`position_key`) không tính lưới ô ở biến thể có quân phá ô, nên đá bị phá mà khóa không đổi (`dungeon-12`, `dungeon-fog`). Đã sửa, có test.

Bot trong sương:

- **Tin có quân ở ô chặn nước**: nước bị chặn mà ô chặn nằm trong sương thì niềm tin đặt vào đó một bóng khuất giải thích được lần chặn (Basilisk kề quân vừa đi, Heir đủ gần ô đích, quân royal hay `warded` ở cuối nước dịch chuyển), không có thì bóng gần nhất. Các lần đoán khi đó cũng chặn nước ấy.
- **Không đi vòng tròn**: bot nhớ nó đã đi nước nào từ mỗi cảnh (mọi ô của view kể cả sương, lưới ô, lượt dở; không tính ply). Mỗi lần đã đi làm nước đó mất 2% kỳ vọng (`REPEAT` = 20 000 phần triệu). `observe` cũng ghi vào trí nhớ này.

## Quyết định của Claude

- **Phạt lặp theo (cảnh, nước)**, không theo thế cờ: trong sương bot không biết thế cờ thật, chỉ biết nó thấy gì. Phạt tăng theo số lần lặp, nên vòng nào cũng dừng; 2% đủ lớn hơn chênh lệch giữa các nước yên lặng (vài chục tới vài trăm phần triệu) mà nhỏ hơn giá trị một quân.
- **Không thêm điểm vị trí** vào lượng giá trong sương để thoát vòng: roadmap 03 đã thử, bot thua `greedy` trên bàn lớn (`docs/rules/bots.md`). Hai luật mới chỉ có tác dụng khi bot thật sự gặp lại cảnh cũ hoặc bị chặn từ trong sương.
- Bot không sương ở biến thể `capture_royal` vẫn không có luật lặp: chưa thấy vòng lặp ở đó (`dungeon-12` 1 ván hòa trong 200, chưa xem kỹ).

## Kiểm tra

- **Sửa tốc độ không đổi nước nào bot chọn** (đo theo nút thì ván tái hiện y hệt):
  - Ba test mới trong `crates/core/tests/movegen.rs`, trên các thế của một ván ngẫu nhiên ở cả 23 biến thể: `captures_for` khớp phần ăn quân của `moves_for`; `is_attacked` khớp các nước hạ xuống ô đó; `threats` khớp định nghĩa tính chậm. Cố ý làm sai tầm nhảy (ngắn đi 1) hay đường tắt của `threats` thì test tương ứng fail.
  - Số nút mỗi lần đoán trên các thế `dungeon-fog` giữ nguyên qua mọi bước sửa.
  - `chaos-fog`, 40 ván, 96 000 nút/nước: 40/40 ván giống hệt lần đo sáng cùng ngày, với cả bản trước và bản sau đường tắt `threats` (968 s và 1 146 s, lần đo sáng 2 166 s; máy bận ở cả ba lần). `dungeon-fog` 2 ván: giống hệt (65 và 160 ply), 107 s thay vì hơn 19 phút.
  - Vi đo trên thế `dungeon-fog`: `apply` 46 → 3–7 µs, `is_attacked` 11–13 → 4–7 µs, `threats` 336 → 50–95 µs (`fog` 46 → 10–15 µs, `chaos-fog` 98 → 17–21 µs).
  - Perft `standard` d5 = 4 865 609 nút, 11,3 s khi máy bận khoảng 85% vì chương trình khác (trước đây 9 s trên máy rảnh). Lần 38 s ngày 15/12 là do máy.
- **Hai luật trong sương**: hai test mới trong `crates/brain/tests/alphabeta.rs` (`a_move_stopped_by_a_basilisk_in_the_fog_is_not_tried_again`, `in_the_fog_alphabeta_does_not_go_round_in_circles`). Bỏ phần đặt bóng vào ô chặn, hay đặt `REPEAT` = 0, thì test tương ứng fail. Ván 5, 6, 13, 21 (bốn ván hòa) chơi lại thành bốn ván bot thắng (79, 190, 115, 97 ply).
- **Kết quả** (`alphabeta` đấu `greedy`, seed 1):
  - `dungeon-fog`, 96 000 nút/nước, 40 ván: trước khi sửa không đo được (mỗi nước vài giây); sau khi sửa tốc độ +36 −0 =4 (95,0%, 124,7 ply); sau hai luật trong sương **+39 −1 =0 (97,5%, 95,4 ply)**.
  - `dungeon-fog`, 100 ms/nước, 40 ván: trước **+28 −12 =0 (70,0%, 750 s)**; bản đầu tiên chỉ sửa tốc độ +35 −4 =1 (88,8%, 294 s); bản cuối **+39 −1 =0 (97,5%, 260 s)**. Cả ba lần máy đều bận vì chương trình khác. Bản cuối: 15% số nước còn rơi về bàn nhìn thấy, trung bình 8,7 lần đoán (trước: 54%, 3,4).
  - Đo lại cả bảng sương (`docs/rules/bots.md`): cùng số thắng thua ở 6 biến thể, ±1–2 ván ở 4 biến thể; `fog` vẫn +188 −12 (94,0%; 8/200 ván khác, đều là ván thắng dài). Bản trước hai luật trong sương chơi lại `fog` ra đúng dòng cũ của bảng (+188 −12, 27,6 ply).

## Chuyển từ `docs/progress.md` (27/12/2026)

### Cách hiểu của Claude (đổi được)

- **Đủ quân của game roguelike, cách hiểu của Claude** (15/12/2026, đổi được bằng dữ liệu; chi tiết ở `docs/history/quan-game-khac.md` và `docs/rules/pieces-sources.md`, mục "Quân lấy từ game khác"):
  - 57/57 quân có quân tương ứng (7 tên trước đây chưa rõ cách đi đã có luật từ log của game). Tên riêng của Fog Chess cho 24 quân mới; giá trị là ước lượng.
  - Còn khác gốc: Mimic chưa có nước địch thì đi như Vua; quân bắt chước không mượn quân dịch chuyển (cả Wraith) hay quân bắt chước; một bên bị đóng băng hết thì hòa; đồ vật, bùa không phải quân; Recruiter đang ẩn để lại quân cũng ẩn (có thể vượt `max_hidden`); hồi sinh đè quân địch không thấy ở ô hồi sinh; trong sương Basilisk/Heir mình không thấy làm nước bị chặn khi gửi (mất lượt, lộ quân đó); nổ giết mọi quân trong bán kính, kể cả Undying và Vua.
  - Reaver, Whirlwind nay **phải** đi thêm sau khi ăn, chỉ một lần mỗi lượt (trước: được dừng, ăn bao nhiêu đi bấy nhiêu); Raider nay là một nước đi vòng qua ô trống (trước: 3 nước bước, ăn giữa đường; cách đó giờ là Marauder). Các ván lưu cũ có lượt kiểu cũ có thể không nạp lại được.
  - Bố cục `dungeon-12` (Wraith ăn được ngay nước đầu, Basilisk đóng băng 5 quân) và `dungeon-fog`.
  - Bot `alphabeta` yếu ở `dungeon-fog` (70%): **đã sửa ngày 16/12/2026**, nay 97,5%. Hai luật mới của bot trong sương (phạt 2% mỗi lần đi lại một nước từ cùng một cảnh; tin có quân địch ở ô chặn nước) áp dụng cho mọi biến thể sương; đổi được, chi tiết ở `docs/history/quan-game-khac.md`, phần 16/12/2026. Còn một ván `mega-16` hòa vì hết 800 ply, chưa xem kỹ. Perft `standard` d5 đo lại: 11,3 s khi máy bận, không chậm đi.
- Quân của Musketeer chess (Fortress, Spider…) chưa thêm vì không đọc được luật.
- **Quân từ game khác, cách hiểu của Claude** (đổi được bằng dữ liệu, xem `docs/history/quan-game-khac.md`): Trebuchet nhảy tới mọi ô trong cột; Sentinel chỉ ăn, không đi; Marcher không bị bắt qua đường; tên và giá trị các quân `rogue`; bố cục `mythic-fog`, `bestiary-12`.
