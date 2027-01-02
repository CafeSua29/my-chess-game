# Tài khoản, xếp hạng, ghép trận online

Roadmap 42. Chơi với người lạ mà không có server: app tự tìm đối thủ, mở ván, tính điểm. Phòng bằng mã cho bạn bè vẫn như cũ ([protocol.md](../protocol-online.md#chơi-online)) và không tính điểm.

Code: `app/src/shared/ladder.ts` (luật tính điểm, mùa giải, kiểu dữ liệu, kiểm tin của người lạ), `app/src/main/ladder/` (khóa, sổ, ghép trận, thách đấu, bạn bè, ván tính điểm, bảng xếp hạng), `app/src/renderer/net/bus.ts` (đường tới broker), `app/src/renderer/src/features/ladder/LadderPage.tsx`, `Duels.tsx` và `Friends.tsx` (giao diện; người có tài khoản thấy trang chia bốn phần `[data-ladder-tab]`: `play` tìm trận, `friends` bạn bè, `board` bảng xếp hạng, `games` mùa của mình và ván đã tính điểm; người chưa có tài khoản chỉ thấy form tạo tài khoản và bảng xếp hạng). chess-host không biết gì về xếp hạng: luật cờ và đồng hồ vẫn do nó giữ, giao thức của nó không đổi.

## Tài khoản

- Tài khoản là một **cặp khóa Ed25519**. Khóa công khai là danh tính; `#ABC123` sau tên là 6 ký tự rút từ khóa đó, để phân biệt người trùng tên.
- Khóa riêng nằm trong `<userData>/ladder/account.json`, được hệ điều hành niêm phong (`safeStorage`: DPAPI trên Windows, libsecret trên Linux, Keychain trên macOS). Chép file sang máy khác thì không mở được; app báo `locked`. Trên Android, iOS file nằm trong vùng riêng của app, app khác không đọc được, nên không niêm phong; Android không đưa nó vào bản sao lưu của Google.
- Một tài khoản dùng được trên cả máy tính và điện thoại bằng đoạn sao lưu dưới đây.
- **Sao lưu**: đoạn chữ `FOGCHESS1.…`, niêm phong bằng mật khẩu (scrypt N = 32768, AES-256-GCM), gồm khóa, tên, danh sách chặn, danh sách bạn, điểm và 5 ván gần nhất của mỗi loại cờ. Lấy lại vào máy đã có đúng tài khoản đó thì chỉ thêm những ván mới hơn. Quên mật khẩu thì không cứu được.
- Mỗi lúc chỉ một cửa sổ app dùng được tài khoản của một hồ sơ (`requestSingleInstanceLock`), vì hai cửa sổ sẽ ghi đè ván của nhau.

## Loại cờ và thời gian

| Loại cờ | Biến thể |
|---|---|
| Cờ vua, Cờ vua sương mù, Cờ vua sương mù + mai phục | `standard`, `fog`, `ambush-fog` |
| Cờ tướng, Cờ tướng sương mù | `xiangqi`, `xiangqi-fog` |
| Shogi, Cờ vua thả quân, Cờ Tư Lệnh | `shogi`, `crazyhouse`, `commander-chess` |

Thời gian: 5+3, 10+5, 20+10. Cả hai chọn được nhiều cùng lúc. Thêm loại cờ là thêm một dòng vào `LADDERS` và tên vào `ladderStrings.ts`. **Không thêm biến thể bốc quân hay bản đồ theo seed**: máy mở phòng biết seed.

## Tính điểm

- **Glicko, tính từng ván một.** Bắt đầu 1200, độ chưa chắc (RD) 350; RD không xuống dưới 60. Điểm có dấu `?` khi RD trên 110. Mọi loại cờ có điểm riêng; các mức thời gian dùng chung điểm.
- Điểm và RD luôn là số nguyên, làm tròn sau mỗi ván, để hai máy tính ra cùng một số.
- **Bản thỏa thuận** (`Contract`): id ngẫu nhiên, loại cờ, thời gian, hai bên với tên, khóa và điểm **trước ván**. Cả hai ký trước nước đầu tiên. Hết ván cả hai ký **kết quả** (băm của bản thỏa thuận cộng ai thắng).
- **Chuỗi ván**: `standing.last` là băm của ván vừa tính, nên ván sau nối vào ván trước. **Thẻ** (`Card`) là điểm hiện tại kèm 5 ván gần nhất làm bằng chứng, chủ thẻ ký. Người nhận kiểm chữ ký của từng ván, tính lại điểm qua 5 ván đó và so với điểm ghi trên thẻ.
- Mỗi app nhớ người khác đã đi xa tới đâu (`players.json`). Thẻ có ít ván hơn, hay cùng số ván mà khác ván, bị từ chối (`old`): chép lại hồ sơ cũ để giấu một ván thua thì những người đã thấy ván đó không ghép với mình nữa.

## Tìm trận

Mọi tin đi qua các broker MQTT của lớp online, trên topic `fogchess/ladder/v1/…`:

| Topic | Nội dung |
|---|---|
| `seek` | Mỗi người đang tìm nói 3 giây một lần: khóa của lần tìm này (X25519), tài khoản, điểm, muốn chơi gì, phiên bản giao thức. Có chữ ký. Im 12 giây là hết tìm |
| `to/<khóa>` | Thư riêng cho một lần tìm, niêm phong bằng X25519 + HKDF + AES-256-GCM: `invite` → `accept` → `room` (mã phòng và bản thỏa thuận đã ký), hoặc `no` |
| `card/<loại cờ>/<tài khoản>` | Thẻ trên bảng xếp hạng, gửi dạng retained |
| `who/<loại cờ>` | Hỏi "ai có thẻ?"; app đang nối broker trả lời bằng cách gửi lại thẻ của mình |
| `open/who`, `open/here` | Hỏi "ai nhận thách đấu?", và lời đáp có chữ ký: khóa công khai của "cửa" (X25519), hoặc `gone` khi đi ([Thách đấu](#thách-đấu)) |

- Trong hai người hợp nhau, khóa nhỏ hơn thì mời và mở phòng. **Màu quân** lấy từ băm của hai khóa: không ai chọn được.
- Chênh lệch điểm cho phép là 100, thêm 15 mỗi giây chờ; sau 45 giây thì ai cũng được.
- Tin có thể mất hoặc tới hai lần: mỗi bước gửi lại 2 giây một lần cho tới bước sau; bước đã qua tới lần nữa thì trả lời lại. Không xong trong hạn thì bỏ, tìm tiếp, và để người đó yên 60 giây.
- Người đã chặn không bao giờ được ghép.
- **Ai cũng ghi được lên broker**, nên không tin nào được làm app dừng: `readJson` bỏ tin lồng quá 16 tầng, khóa tìm trận không tạo được bí mật chung (điểm bậc thấp của X25519) bị bỏ ngay khi nghe thấy, và `LadderService.onBusMessage` bắt mọi lỗi còn lại. Dữ liệu từ phòng của người lạ hỏng tới mức giao diện không vẽ được thì `Boundary.tsx` hiện lời báo và nút mở lại.
- **Địa chỉ IP**: mặc định ván đi thẳng qua relay (`NetConfig.hide`: offer và answer có `sdp` rỗng), nên hai người lạ không biết IP của nhau. Chỉ khi **cả hai** bật "Nối thẳng hai máy" thì mới dùng WebRTC. Broker luôn thấy IP của người nối vào nó.

## Thách đấu

Roadmap 43, `main/ladder/challenge.ts`. Trên bảng xếp hạng, cạnh người đang nhận thách đấu có nút **Thách đấu**; danh sách ván đã tính điểm cũng có, cạnh đối thủ gần nhất. Bấm nút rồi chọn thời gian. Người kia thấy lời mời ở góc màn hình, dù đang mở trang nào, và nhận hoặc từ chối. Ván sau đó là một ván xếp hạng như mọi ván: cùng bản thỏa thuận, cùng cách tính điểm, vẫn giấu địa chỉ IP trừ khi cả hai cho phép nối thẳng.

**Ai thách được tôi** (trang Tài khoản, lưu trong hồ sơ):

| Mức | Nghĩa |
|---|---|
| Không ai | Không bao giờ hiện nút cạnh tên mình |
| Khi tôi mở trang Xếp hạng hoặc đang tìm trận (mặc định) | Chỉ khi app vốn đã nối broker vì việc đó |
| Suốt lúc app đang mở | App giữ một đường nối tới broker từ lúc mở |

Người không hiện trên bảng xếp hạng thì không ai thách được. Đang chơi ván xếp hạng hay đang ghép trận thì tạm không nhận, và mọi lời mời đang chờ được trả lời "đang bận".

**Các bước.** Mọi thư giữa hai người đều niêm phong; người ngoài chỉ thấy có thư đi qua.

1. Người mở bảng gửi `open/who` 20 giây một lần. App nào nhận thách đấu thì đáp `open/here` sau một khoảng ngẫu nhiên dưới 1,5 giây, không quá một lần mỗi 10 giây. Lời đáp có giá trị 50 giây; lời đáp cũ gửi lại không làm ai "có mặt" trở lại, vì chỉ lời có giờ mới hơn mới được tính.
2. A gửi `dare` tới cửa của B: loại cờ, thời gian, lời tìm trận có chữ ký và thẻ. Gửi lại 2 giây một lần tới khi B đáp `heard`. Quá 12 giây không ai đáp thì coi như B không còn ở đó.
3. B kiểm chữ ký, phiên bản giao thức và thẻ rồi mới hiện lời mời. Có 60 giây để trả lời. A rút lời được bất cứ lúc nào (`withdraw`), B từ chối bằng `refuse`.
4. B nhận lời thì app của B mời A theo đúng cách của [Tìm trận](#tìm-trận) (`invite` → `accept` → `room`), nhưng `Matchmaker` chạy ở chế độ **đích danh** (`Appointment`): không đăng tìm, không xét chênh lệch điểm, và A chỉ nhận lời mời của đúng B, đúng lời thách đó. Hỏng ở bước nào thì dừng hẳn, không tìm người khác.

- Hai người thách nhau cùng một ván thì coi như đã đồng ý, không ai phải bấm nhận.
- Mỗi người chỉ có một lời thách đang gửi. Người nhận giữ tối đa 5 lời mời, mỗi người thách một lời (lời mới thay lời cũ).
- Vừa bị từ chối thì 2 phút sau mới thách lại được. Người bị chặn không nhận được câu trả lời nào, trông giống như không liên lạc được.
- Kiểm một lời thách tốn khoảng 20 chữ ký, nên app chỉ kiểm 20 lời mỗi 10 giây; phần còn lại bị bỏ, người thách thật sẽ gửi lại.

## Bạn bè

Roadmap 46, `main/ladder/friends.ts`. Danh sách bạn nằm **trên máy của người chơi** (`account.json`, có trong bản sao lưu, tối đa 200 người). Không có server nào biết ai là bạn của ai, nên quan hệ là một chiều: thêm ai vào danh sách không cần người đó đồng ý, họ chỉ được báo và có nút thêm lại.

**Thêm bạn** bằng một trong ba cách: nút cạnh tên trên bảng xếp hạng hay trong danh sách ván đã chơi; **mã bạn bè** `tên@khóa công khai` mà người kia gửi (trang Xếp hạng có ô chép mã của mình); hoặc nút "Thêm lại" khi có người vừa thêm mình.

**Bạn có đang ở đó không** dùng đúng lời hỏi `open/who`, `open/here` của [Thách đấu](#thách-đấu), nên cũng theo đúng mức "Ai thách được tôi" người đó đã chọn: chọn "Không ai" hay không hiện trên bảng xếp hạng thì bạn bè cũng không thấy. Chỉ hỏi khi trang Xếp hạng đang mở hay khi mình đang ở một phòng chờ người.

**Mời vào phòng.** Mở phòng online (loại cờ nào cũng được, không tính điểm), danh sách bạn đang ở đó hiện ngay dưới mã phòng. Bạn thấy lời mời ở góc màn hình dù đang mở trang nào; bấm nhận là vào thẳng phòng, không phải gõ mã.

| Thư, tới cửa của người kia | Nghĩa |
|---|---|
| `friend` | "tôi vừa thêm bạn", ký với `Purpose` `friend`. Mất thì thôi, không gửi lại |
| `invite` | mã phòng và biến thể, ký với `Purpose` `invite`. Gửi lại 2 giây một lần tới khi được đáp |
| `room` | lời đáp: `heard`, `coming`, `declined`, `busy`, `stranger`, `silent` |
| `uninvite` | phòng đã đầu hay đã đóng |

- Quá 12 giây không ai đáp thì coi như bạn không ở đó. Lời mời đứng 120 giây. Người nhận giữ tối đa 5 lời mời và 5 lời báo thêm bạn; mỗi người mời một lời, lời mới thay lời cũ.
- **Chỉ bạn mới mời được**: người nhận phải có người mời trong danh sách của mình, không thì app tự đáp `stranger`. Vào phòng là nối hai máy với nhau, nên người lạ không được đòi điều đó.
- Thư ký kèm địa chỉ cửa người nhận: chuyển lời mời của người khác cho người thứ ba thì không ai nhận. Người bị chặn không nhận được câu trả lời nào; chặn ai thì người đó cũng rời danh sách bạn.
- Đang chơi ván xếp hạng hay đang ghép trận thì app đáp "đang bận".
- Không có nhắn tin giữa bạn bè: nhắn trong phòng thì có ([club.md](club.md)).

## Mùa giải

Roadmap 43. **Một mùa là một quý, theo giờ UTC** ("Mùa 4/2026" là tháng 10 tới hết tháng 12). Ván thuộc mùa nào là theo ngày trong bản thỏa thuận hai bên đã ký, nên không cần ai công bố mùa, và không có tin mới nào trên broker.

- **Điểm không đặt lại.** Mùa mới chỉ bắt đầu một bảng trống. Đặt lại điểm sẽ làm gãy chuỗi ván dùng để kiểm điểm.
- **Bảng xếp hạng có ba cách xem**: "Mùa này" (ai đã chơi trong mùa, mặc định), "Mùa trước" (điểm lúc hết mùa), "Mọi lúc" (như roadmap 42, trong 90 ngày).
- **Số ván trong mùa của người khác** chỉ đếm được trong 5 ván mà thẻ mang theo; có thể còn nhiều hơn thì hiện dấu `+`.
- **Điểm cuối mùa trước** đọc từ thẻ: điểm "trước ván" của ván đầu tiên sau mùa đó (`standingIn`). Người đã chơi từ 5 ván trở lên trong mùa mới thì thẻ mới không còn nhớ mùa trước; app giữ lại thẻ cũ nhớ nhiều nhất (`finals` trong `players.json`) cho những ai nó đã thấy. Vì vậy bảng mùa trước của hai máy có thể khác nhau.
- **Mùa của mình** đếm đủ từng ván (`SeasonRecord`: số ván, thắng, hòa, thua, điểm đầu và cuối, điểm cao nhất), giữ 40 mùa cho mỗi loại cờ, có trong bản sao lưu.
- Không có danh hiệu hay phần thưởng: không có server thì không ai xác nhận được ai đứng đầu.

## Ván tính điểm

`main/ladder/rated.ts`, gắn vào `Online`. Hai main nói với nhau bằng dòng riêng `{"ladder": …}` cạnh request của ván (`start`: chữ ký dưới bản thỏa thuận; `end`: kết quả, lý do, chữ ký; `off`: chữ ký đồng ý hủy ván); chess-host không nhận các dòng này và chúng không bao giờ mang gì về thế cờ.

- Chủ phòng chỉ nhận `Hello` của khách cho tới khi khách đưa đúng chữ ký. Trong ván, main từ chối `Takeback`, `DeclineTakeback`, `Rematch`, `WatchRoom` của khách.
- Khách kiểm phòng nhận được (`Joined`) đúng với bản thỏa thuận: biến thể, màu, đồng hồ (đúng hai số đã hẹn, không có thêm trễ, byoyomi hay chấp giờ), hai người, không phải trận hai lượt, không có bước chuẩn bị. Sai thì ván không bắt đầu.
- Main đọc kết quả từ chính các snapshot đi qua nó (`game.view.outcome`), không hỏi giao diện.

| Chuyện xảy ra | Kết quả |
|---|---|
| Hết ván bình thường | Cả hai ký. Người thua nói mình thua thì tin ngay |
| Rời phòng giữa ván | Người rời thua |
| Đóng app hay app hỏng giữa ván | Thua: ván đang mở được ghi vào file từ nước đầu, lần mở sau tính là thua (`LadderState.left`) |
| Khách mất mạng | App khách tự nối lại, đồng hồ vẫn chạy. Quá 2 phút chủ phòng thắng |
| Chủ phòng biến mất, broker vẫn trả lời | Khách thử lại 4 lần (hơn một phút) rồi thắng |
| Chính máy mình mất mạng | Không tự nhận thắng. Ván không được tính ở máy mình |
| Đối thủ chưa đi nước đầu tiên sau 1 phút | Người đang chờ có nút "Hủy ván, không tính điểm" |

Kết quả chỉ có một chữ ký vẫn hợp lệ (đối thủ đã bỏ đi).

**Hủy ván** (`RatedGame.callOff`): đồng hồ của nước đầu tiên không chạy, nên đối thủ ngồi xa máy thì chờ mãi không hết giờ. App của người chờ gửi `off`; app bên kia tự trả lời `off` khi đúng là người của nó chưa đi và đã tới lượt ít nhất 45 giây (hai máy không thấy ván bắt đầu cùng lúc). Bên hỏi chỉ bỏ ván sau khi có trả lời. Bên kia vừa đi xong thì không trả lời, và ván đi tiếp. Người đang tới lượt không hủy được.

## Bảng xếp hạng

- HiveMQ giữ tin retained, EMQX thì không (đo 24/12/2026), nên có thêm câu hỏi `who`. App cũng nhớ thẻ đã thấy trong `players.json`.
- Người chắc điểm (RD ≤ 110) đứng trước, rồi tới người còn dấu `?`, trong mỗi nhóm xếp theo điểm. Thẻ quá 90 ngày không hiện. Cột "Đối thủ gần đây" đếm người khác nhau trong 5 ván của thẻ: điểm cao mà chỉ gặp một người thì đáng ngờ.
- Tắt "Hiện tôi trên bảng xếp hạng" thì app gửi một lời gỡ có chữ ký và xóa tin retained. Tin rỗng của người khác không gỡ được thẻ của ai trên màn hình đang mở.
- Kiểm một thẻ tốn khoảng 20 chữ ký: main làm 4 thẻ một lần, mỗi 25 ms. Cửa sổ net bỏ tin dài hơn 48 KB và tin tới quá dồn dập.

## Giới hạn đã biết

- **Một người lập hai tài khoản rồi cho mình thắng**: không chặn được khi không có server. Cột "Đối thủ gần đây" chỉ giúp nhận ra.
- **Chủ phòng sửa app thì nhìn xuyên được sương**, như mọi phòng online. Hai bên không chọn được ai là chủ phòng, nhưng khoảng một nửa số ván thì đúng người đó.
- Người ta có thể khai "đối thủ bỏ trận" trong khi không phải. Đối thủ vẫn giữ ván có hai chữ ký hoặc bản của mình, nhưng không có ai phân xử.
- Kẻ phá có thể ghi đè tin retained trên broker công khai: thẻ biến mất khỏi bảng của người mở sau, cho tới khi chủ thẻ lên lại. Không làm điểm của ai tăng được.
- Ít người chơi thì chờ lâu; app chỉ thấy người đang mở trang tìm trận cùng lúc.
- **Ai cũng biết được một người có đang mở app hay không**, nếu người đó nhận thách đấu. Muốn kín thì chọn "Không ai".
- Bảng "Mùa trước" chỉ gồm những người mà thẻ của họ còn nhớ mùa đó.
- Broker công khai ngừng chạy thì cả ghép trận, bảng xếp hạng lẫn phòng online đều mất, tới khi đổi `DEFAULT_SIGNAL`.
