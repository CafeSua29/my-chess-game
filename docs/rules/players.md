# Nhiều người chơi, bàn nhiều hình

## Nhiều người chơi, bàn nhiều hình

Roadmap 15. **Ghế trống** (roadmap 24, `players::seats`): bàn có thể ít người hơn số chỗ (chữ thập 3 người, lục giác 5 người); chỗ trống không có quân, các người còn lại vẫn ngồi đúng hướng của mình. Biến thể có `players = N` (2..=6, mặc định 2) và `geometry = "square" | "hex" | "kingdoms"` (mặc định `square`; `kingdoms` là bàn Cờ Tam Quốc, roadmap 19). Người chơi theo thứ tự lượt: Trắng, Đen, Đỏ (`Red`), Lam (`Blue`), Lục (`Green`), Vàng (`Yellow`).

- **Hướng của từng người** (`Frame`, `crates/core/src/players.rs`): ô bàn = `m · ô riêng + t`, với `m` là ma trận nguyên 2x2. Quân viết vector theo hướng của Trắng; quân của người khác đi theo `m · vector`. Hai người trên bàn vuông: Đen là phép lật dọc như trước (mọi biến thể cũ không đổi). Bốn người trên bàn vuông: mỗi người xoay 90° so với người trước (Đen ngồi bên trái Trắng, Đỏ đối diện, Lam bên phải); chỉ bàn vuông. Bàn lục giác: xoay 60° · k quanh tâm (2 người: k = 3; 3 người: k = 2; 6 người: k = 1).
- **Bàn lục giác** lưu trong lưới vuông (2R+1)x(2R+1) bằng tọa độ trục (axial): `q` = cột − R, `r` = hàng − R (tính từ tâm); ô có `|q|`, `|r|`, `|q + r|` đều ≤ R là của bàn, các ô khác tự thành ô `void` (cột `a` có các ô `a6`..`a11`, góc `a1` và `k11` không thuộc bàn). Sáu hướng kề là (±1, 0), (0, ±1), (1, -1), (-1, 1); bộ quân `hex_*` (họ `hex`) viết vector theo các hướng này ([pieces.md](pieces.md)). Giao diện vẽ ô lục giác đầu bằng.
- **Ô `void`** (`data/tiles/void.toml`): không phải ô của bàn, không vào, không đi qua; quân đứng trước nó coi như ở mép bàn (trừ lỗ có ô của bàn ở phía bên kia, như giữa vành khuyên). Góc bị cắt của bàn chữ thập, bát giác, kim cương, vành khuyên, phần ngoài hình lục giác. Sự kiện địa hình không được đặt hay gỡ `void`.
- **Setup chung**: biến thể nhiều người hoặc lục giác chỉ viết quân của Trắng (chữ thường là lỗi); quân của từng người khác là ảnh qua frame của người đó (lỗi nếu ảnh rơi ra ngoài bàn hay đè lên quân khác). Vùng (`[[zones]]`) cũng mang theo frame: mỗi người có vùng riêng. Bản đồ (ô, cổng) viết cho cả bàn, không mang theo.
- **Phong cấp ở hàng cuối**: quân phong cấp khi ô ngay trước mặt nó (theo frame) nằm ngoài bàn hoặc là `void`. Tốt lục giác trên bàn 91 ô phong cấp ở mép đối diện.
- **Bắt tốt qua đường** dùng ô giữa của bước đôi, theo hướng của quân.
- **Luật thắng với hơn hai người**: chỉ `capture_royal`. Người mất hết quân royal thì **bị loại**: quân còn lại của người đó rời bàn (biến thể `annex = true`: về tay người vừa bắt, mục "Cờ Tam Quốc"). Lượt đi vòng theo thứ tự, bỏ qua người đã bị loại. Tới lượt mà không còn nước nào thì cũng bị loại. Còn một người thì người đó thắng (`royal_captured`). Hết `max_plies` thì hòa.
- **Đầu hàng, hết giờ** với hơn hai người: người đó bị loại, ván tiếp tục (`GameState::resign(variant, color)`, `time_out(variant, color)`).
- **Phân xử** (`WinReason::Adjudicated`): host kết thúc ván khi không còn người thật nào trong ván (chỉ còn bot): người còn trong ván có nhiều giá trị quân nhất thắng (`GameState::adjudicate`); bằng nhau thì người đi trước theo thứ tự lượt.
- **Khoảng cách trên bàn lục giác** (roadmap 35): "quanh nó", "cách n bước" (vụ nổ, bom, nguyên tử, tháp canh, tầm dò, hào quang, bùn) đếm theo ô lục giác: một ô có **sáu** ô kề, không phải tám (`Variant::apart`). Đường thẳng của rút lui, áp sát, đẩy lùi là sáu đường cạnh và sáu đường chéo của lục giác; kẹp theo ba trục cạnh. Trước đó đo trên lưới vuông lưu bàn, nên vụ nổ lệch về hai góc; ván lưu cũ giữ cách đo ấy (`Choices.legacy_rules`). Phối hợp (`coordinates`) cần hình chữ nhật nên bị từ chối.
- **Chiếu hết trên bàn lục giác** (roadmap 35): hai người thì được, như cờ Gliński. Không có luật hòa vì không đủ quân ở đây.
- **Bị từ chối kèm lý do**: chiếu hết với hơn hai người ("needs two players"); lặp thế, bỏ lượt, luật đổi Lion với hơn hai người; FEN và Fairy-Stockfish với bàn nhiều người hoặc lục giác.
- **Sương**: mỗi người chỉ thấy ô quân mình tới được; quân của mọi người khác là địch. `PlayerView.out` liệt kê người đã bị loại (công khai). Xem [fog.md](fog.md). Mai phục với hơn hai người (roadmap 24): mỗi người biết quân ẩn nào thì ghi riêng ([ambush.md](ambush.md)).

## Bàn tròn

Roadmap 41. `geometry = "round"` (`Geometry::Round`, `crates/core/src/players.rs`): bàn chia thành múi và vòng như mạng nhện. Trong lưới, **cột là múi** (`a`, `b`… sang phải khi nhìn từ mép vào; tối đa 22 múi, tới `v`; số múi chẵn), **hàng là vòng** (hàng 1 ở mép, hàng cuối sát tâm). Mỗi người giữ một phần bằng nhau, số múi liền nhau.

- **Các múi nối vòng**: múi cuối kề múi `a`. Xe đi ngang là đi vòng quanh bàn, không dừng lại trên ô xuất phát của nó và không đi hai vòng.
- **Tiến là đi vào tâm. Qua tâm**: từ vòng trong cùng đi tiếp thì sang vòng trong cùng của múi đối diện rồi đi ra mép (`round_step`). Đi thẳng thì ra đúng múi đối diện; đi chéo thì ra múi kế bên múi đối diện, và tiếp tục vòng về cùng phía. Vì vậy với hai người mỗi cột của bàn vuông thành một đường kính: 4 vòng qua tâm là 8 hàng như bàn thường.
- **Ở phần bàn của người khác, tiến là đi ra**: quân đã sang phần của đối thủ thì "phía trước" của nó là mép bên đó, nên Tốt đi hết đường kính và **phong cấp ở mép bên kia**. Tốt đi hai ô, bắt qua đường, nhập thành giữ như cờ vua.
- **Màu ô**: Tượng giữ màu ô trên `round-18` và `round-22` (nửa số múi là số lẻ), và cả `round-18-3`; trên `round-20-4` qua tâm thì đổi màu.
- **Khoảng cách** ("quanh nó", "cách n bước": nổ, tháp canh, hào quang, tầm dò) đo theo bước vua trên chính bàn này, kể cả vòng qua múi cuối và qua tâm (`Variant::apart`, `grid_apart`).
- **`moat`**: hai đội quân kề nhau ở mép sẽ chạm nhau, nên múi cuối của mỗi người bị cắt `moat` vòng từ mép vào (ô `void`). Đội quân sâu hơn `moat` hàng thì bị từ chối ("strike each other round the board"): `round-18` chỉ nhận 2 hàng, `round-22` và `round-18-3` nhận 3. `round-20-4` có đội quân sẵn 3 hàng, nên không có cách chơi thêm hàng quân.
- **Luật thắng**: hai người thì theo luật của chế độ, cổ điển là chiếu hết; ba, bốn người thì bắt vua, như mọi bàn nhiều người.
- **Mọi kiểu nước đi vòng được** (roadmap 43): `bent`, `path`, `edge`, `jump`, đi hai bước một lượt (`again`), dịch chuyển, cùng leap, slide, hop. Một nước được đi từng bước một trên chính bàn này (`Variant::stride`), nên đoạn sau của nước gấp khúc đi tiếp đúng hướng sau khi qua tâm. Chỉ còn nhập thành kiểu Chess960 (`fischer_castling`) bị từ chối.
- **Kỹ năng theo đường thẳng** (roadmap 43) đi theo đường quân vừa đi, không theo lưới:
  - **Rút lui**: quân địch ngay sau lưng, tính theo **đường ngắn hơn** quanh bàn. Đi từ `a3` sang `b3` là rời xa `r3`, dù trên lý thuyết Hậu cũng tới `b3` được bằng đường dài.
  - **Áp sát**: ô kế tiếp trên đường nó vừa tới, kể cả khi đường đó vừa qua tâm.
  - **Kẹp**: `c4`, `l4`, `l3` là một đường (qua tâm); `r3`, `a3`, `b3` cũng vậy (qua múi cuối).
  - **Phối hợp**: hai góc còn lại lấy theo múi và vòng của Vua và quân.
  - **Đẩy lùi**: quân bị đẩy đi tiếp cùng hướng, qua tâm thì ra phía bên kia. Không còn chỗ thì mất.
- **Ván cũ giữ luật cũ** (`Choices.legacy_round`): ván lưu trước `version` 12, hay PGN có `Edition` dưới 43, ghép lại với túi quân cũ (không có những quân trên) và hai biến thể bàn tròn theo luật cũ.
- **Vành khăn**: vòng trong cùng toàn ô `void` thì giữa bàn là lỗ, quân của `circular` và `byzantine` không qua được, kể cả Mã và Alfil.
- **Sương, mai phục, bản đồ, bot** chạy như trên bàn vuông: view tính theo nước đi trên chính bàn này nên không có đường riêng nào để rò rỉ (`the_fog_keeps_its_secrets_round_the_board`). Fairy-Stockfish chỉ chơi trên bàn ô vuông nên từ chối.
- **Giao diện** (`roundLayout`) vẽ mỗi ô là một mảnh vành khuyên, phần của người xem ở dưới, múi đầu ở bên trái; các vạch giữa bàn nối múi với múi đối diện.

### Cờ Byzantine

Roadmap 43, `crates/core/src/zatrikion.rs`. Hai luật tùy chọn, hiện chỉ `byzantine` dùng. Nguồn: [chessvariants.org](https://chessvariants.org/historic.dir/byzantine.html), [arXiv math/0701598](https://arxiv.org/pdf/math/0701598).

- **Chỉ còn Vua là thua** (`bare_king = true`): sau một lượt mà một bên chỉ còn Vua thì bên đó thua, `Win { reason: "bare_king" }`. Ngoại lệ: nếu **ngay lượt sau** bên đó cũng làm được cho bên kia chỉ còn Vua thì ván đi tiếp một lượt. Làm thật thì hòa (`Draw { reason: "bare_kings" }`), không làm thì thua. Hai bên cùng trơ Vua một lúc cũng hòa.
- **Hai Tốt chặn đầu nhau** (`blocked_pair = ["<tốt đi phải>", "<tốt đi trái>"]`): hai Tốt cùng bên đi ngược chiều trên một vòng, đứng ngay trước mặt nhau, thì không con nào đi được nữa. Tới lượt mình, **đối thủ** được nhấc cả hai khỏi bàn rồi vẫn đi nước của mình.
  - Là hành động `*lift` ở ô của Tốt loại đầu (`from == to`). Sau đó lượt còn dở (`Pending { any_piece, moves_left: 1, may_stop: false }`): `ply` và `to_move` không đổi, phải đi tiếp một nước. Nhiều cặp thì nhấc được từng cặp một.
  - Không bắt buộc. Không có nước thường nào nhưng còn cặp để nhấc thì chưa phải hết nước, vì nhấc xong có thể có nước.
  - Nhấc xong mà Vua mình bị chiếu thì cặp đó không được nhấc, trừ khi còn nước đỡ được sau đó.
  - Danh sách nước và PGN ghi `~j2k2` trước nước đi của lượt ấy. Chủ của hai Tốt thấy hai ô đó trong `lost`.
- Cả hai cần chiếu hết, hai người, không sương, không mai phục, và không đi cùng thả quân, tính điểm, bắt buộc ăn, nhiều nước một lượt, bỏ lượt, xếp quân trước ván: khác thì báo lỗi.
- Fairy-Stockfish không có hai luật này, nên `byzantine` do `alphabeta` chơi và phân tích.

## Nhiều người ở một máy, phòng nhiều khách

Roadmap 24. Mỗi ghế của ván là một **người** hay một **bot**; mọi tổ hợp đều chơi được (toàn người cũng được), trừ ván không có người nào.

- **Ở một máy** (`NewGame.people`, `bots`): các người thay nhau ngồi trước màn hình. Ván **không che gì** (không sương, mai phục, rừng): sau mỗi lượt màn hình tự chuyển sang người tới lượt (cài đặt "Xoay bàn theo người tới lượt"). Ván **có gì bị che**: sau khi đi xong, màn hình vẫn là của người vừa đi; bấm "Chuyển máy" thì bàn bị che kín, người kế tiếp bấm nhận chỗ (`TakeSeat`) mới thấy bàn của mình. Host chỉ cho **người tới lượt** ngồi vào, nên không ai xem được bàn của người khác, kể cả khi sửa giao diện.
- Đi lại: người vừa đi được đi lại khi ván không che gì; ván có gì bị che thì không ai đi lại (lượt đó đã cho người đi thấy thêm thứ mới). Đề nghị hòa: người ở máy và bot đều phải đồng ý.
- **Phòng online** (`OpenRoom.guests`): tới năm khách; khách cầm các màu ngay sau chủ phòng, ghế còn lại là bot. Ván bắt đầu khi đủ khách hoặc khi chủ phòng bấm bắt đầu (ghế trống thành bot). Khách mất kết nối giữ ghế (đồng hồ vẫn chạy) tới khi quay lại hoặc chủ phòng cho ra (`RemoveGuest`). Đấu lại: mọi người đồng ý, mỗi người dịch một màu.
- Không còn người nào trong ván (đầu hàng, bị loại, rời phòng) thì ván được phân xử ngay.

## Cờ Tam Quốc

Roadmap 19, biến thể `three-kingdoms` và `three-kingdoms-fog`. Cờ tướng ba người: **Thục** (Trắng trong code, đỏ trên giao diện, đi trước), **Ngụy** (Đen, xanh dương), **Ngô** (Đỏ, xanh lá), đi lần lượt ngược chiều kim đồng hồ.

- **Bàn** (`geometry = "kingdoms"`, `crates/core/src/players.rs`): ba nửa bàn cờ tướng 9 cột x 5 hàng, lưu chồng lên nhau trong lưới 9x15, mỗi nửa xuôi chiều của chủ nó: hàng 1–5 là của Thục, 6–10 của Ngụy, 11–15 của Ngô, hàng đầu mỗi nửa là hàng sau (cung, quân lớn), hàng cuối mỗi nửa (5, 10, 15) là **bờ sông**. Giao diện vẽ ba nửa bàn quanh một tam giác ở giữa (`kingdomsLayout`): các bờ sông nối với nhau.
- **Qua sông**: bước tới trước từ bờ sông sang bờ sông của nước láng giềng, ở cột đối xứng (`a` ↔ `i`), rồi đi tiếp theo chiều ngược lại. Đi từ cột bên trái tâm sang nước bên trái (`(h + 2) % 3`), từ cột bên phải sang nước bên phải (`(h + 1) % 3`), **cột giữa (`e`) rẽ sang cả hai** ("ngã ba tam giới": một nước đi tới được hai ô). Bước chéo sang phía mà nó cắt đường giữa. Nước dài (Xe, Pháo, Mã, Tượng) đi từng bước theo cách đó; quân chặn trên đường vẫn chặn, Mã vẫn bị cản chân.
- **Quân** mỗi nước (18): Chúa công (`kingdom_general`, royal, như Tướng: một bước thẳng trong cung), 2 Sĩ, 2 Tượng (không qua sông), 2 Mã, 2 Xe, 2 Pháo, 5 Tốt và 2 **Cờ hiệu** (`kingdom_banner`, Hỏa, Kỳ, Phong: đi thẳng hai điểm rồi chéo một điểm, tức nhảy (1, 3) theo 8 hướng, bị cản khi có quân đứng ở một trong hai điểm thẳng). Xếp như cờ tướng; Pháo ở b3, h3, Cờ hiệu ở c3, g3; Tốt đứng ngay **trên bờ sông** (a5, c5, e5, g5, i5), nên ngay nước đầu tốt đã chạm tốt nước bên cạnh (tốt e5 ăn được cả e10 lẫn e15). Tốt ở nước khác thì đi tới trước theo chiều của nửa bàn đó và đi ngang được.
- **Không có** luật hai tướng đối mặt, chiếu hết hay hết nước (bắt Chúa công là thắng: `win = "capture_royal"`).
- **Thu phục** (`annex = true`): người bắt Chúa công của một nước nhận mọi quân còn lại của nước đó (quân đổi màu, đứng nguyên chỗ, đi theo hướng của người mới ở nửa bàn nó đứng). Nước mất Chúa công bị loại (`PlayerView.out`). Nước cuối cùng còn Chúa công thắng; hết `max_plies` (600) thì hòa.
- **Lặp thế** (roadmap 26): thế lặp lại lần thứ ba thì hòa, trừ khi có nước chiếu mãi hay đuổi mãi một quân: nước đó **bị loại** (quân rời bàn, không ai thu phục), hai nước còn lại chơi tiếp.
- **Sương** (`three-kingdoms-fog`): như mọi biến thể sương ([fog.md](fog.md)); hai nước kia đều là địch. Chiếu mãi, đuổi mãi xét theo những gì mỗi nước tự thấy.
- **Khoảng cách qua sông** (roadmap 35): "quanh nó", "cách n bước" tính bằng số bước Vua đi thật, qua cả đường nối giữa ba nửa bàn (`Variant::apart`, bảng tính sẵn lúc dựng biến thể). Vụ nổ, tháp canh, rừng, bùn, tầm dò của quân mai phục ở bờ sông lan sang cả hai nước láng giềng.
- **Ghép với cách chơi** (roadmap 33, 35): bàn `kingdoms` trong nhóm "Bàn của cờ khác" nhận mọi loại cờ (quân tùy biến, huyền thuật, quân đoàn, phương Đông, trộn, mỗi nước một bộ khác nhau) và các cách chơi: sương mù, địa hình, rừng, vật thể (bom, tháp canh, cổng), mai phục, nguyên tử, bắt buộc ăn, súng trường, hết nước là thua, đổi phe khi ăn, bẫy, cổng dời chỗ, cửa và cần gạt, sông (roadmap 39), năm hàng quân và hàng Tốt ngẫu nhiên (roadmap 36) (`ModeInfo.boards`). Loại cờ bốc quân giữ Chúa công và Tốt; mỗi nửa bàn có số ô địa hình và vật thể bằng nhau ở chỗ khác nhau ([map.md](map-boards.md#bàn-tam-quốc)). Mang bộ quân riêng, cấm quân, thế cờ xếp tay (roadmap 39): [prepare.md](prepare.md#bàn-tam-quốc). Không có: xáo hàng sau, số hàng quân khác năm, và các luật chỉ cho hai người (tuyệt chủng, hai nước mỗi lượt, chiếu n lần, thả quân…). Giao diện: chọn loại cờ Cờ Tam Quốc rồi bật cách chơi; chỉ Sương mù thì vẫn là `three-kingdoms-fog`, có cách chơi khác thì host ghép `classic+<cách chơi>` trên bàn `kingdoms` (id `classic_<cách chơi>-kingdoms`). Muốn quân khác thì chọn loại cờ đó rồi chọn bàn Tam Quốc.
- **Từ chối kèm lý do** trên bàn này: `checkmate`; kiểu nước khác `leap`/`slide`/`hop`; nhập thành, bắt tốt qua đường và các kỹ năng đi theo hướng (dịch chuyển, rút lui, kẹp, áp sát, phối hợp, đẩy lùi); số người khác 3; Fairy-Stockfish ([fsf.md](fsf.md)).
