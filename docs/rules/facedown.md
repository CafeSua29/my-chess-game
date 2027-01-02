# Cờ úp (`facedown`, roadmap 44)

Quân của mỗi bên được xáo rồi đặt úp. Quân úp đi như quân vốn đứng ở ô đó; đi xong nước đầu thì lật lên và từ đó là chính nó. Đây là cờ tướng úp (jieqi) mở rộng cho **mọi loại cờ** của game.

Chơi bằng ba cách:

- Thẻ "Cờ úp" ở màn hình chọn ván: biến thể `xiangqi-facedown` (Cờ tướng úp), `standard-facedown` (Cờ vua úp).
- Cách chơi `facedown` ("Cờ úp") ghép với loại cờ, bàn và cách chơi bất kỳ: `classic+facedown` trên bàn `shogi`, `custom+fog+facedown`… Ghép được với mọi cách chơi khác.
- Biến thể viết tay: `facedown = true`.

Thẻ "Cờ úp" còn có `banqi`, cờ nửa bàn, với luật riêng ở [cuối trang](#cờ-nửa-bàn-banqi).

Code: `crates/core/src/facedown.rs`. Bot: `crates/brain/src/facedown.rs`.

## Luật

**Xáo quân.** Mỗi bên xáo quân của chính mình trên các ô xuất phát của chính mình, hai bên xáo riêng. Nằm ngửa từ đầu:

- quân royal (Vua, Tướng), nên lúc nào cũng biết ai phải giữ ai;
- quân không đi được (`immobile`);
- quân không thể đổi chỗ với quân loại khác. Quân chỉ đổi chỗ với quân vào được cùng những ô như nó (cùng `enter`): trên bàn Cờ Tư Lệnh tàu đổi với tàu, quân trên bộ đổi với quân trên bộ.

Không có gì để xáo thì biến thể bị từ chối kèm lý do.

**Đi.** Quân úp mang luật của quân vốn đứng ở ô đó (*quân bìa*): nước đi, ăn, chiếu, chặn, nhập thành, kỹ năng. Quân bìa đi theo quân cho tới khi lật, dù nó bị đẩy hay trôi sang ô khác.

**Lật.** Quân lật ngay sau nước đầu tiên của chính nó, ở ô nó dừng:

- Nước bị quân ẩn chặn lại giữa đường, bắn tại chỗ (`rifle`, `*fire`) cũng là nước đầu. Nhập thành lật Xe. Đổi chỗ (`swap`) lật cả hai.
- Bị đẩy, trôi theo dòng chảy hay bị địa hình dời chỗ thì **không** lật.
- Đổi phe (thu phục, Benedict, Andernach, Tam Quốc) thì lật.
- Quân lật lên ở chỗ loại của nó **bắt buộc** phong cấp (Tốt ở hàng cuối) thì phong ngay thành quân giá trị nhất. Quân còn úp không bao giờ được chọn phong cấp.
- Lật xong là hết nước: không ăn tiếp, không đi thêm bằng kỹ năng của quân vừa lật hay của quân bìa. Lượt nhiều nước (`moves_per_turn`, lũy tiến) thì vẫn đi tiếp các nước còn lại.
- Lây (`infects`) thắng việc lật: quân bị lây thành quân lây.

**Ra khỏi vùng.** Quân đã lật, không royal, mà mọi nước của nó đều bị giữ trong một vùng (`to_zone` ở mọi rule: Sĩ, Tượng của cờ tướng, Sĩ của janggi) thì đi được khắp bàn. Quân royal vẫn ở trong cung. Điều kiện `from_zone` thì giữ nguyên: Tốt cờ tướng vẫn phải qua sông mới được đi ngang.

**Ăn quân úp.** Người ăn xem được đó là quân gì; **chủ của nó không được cho biết**. Quân chết theo đúng loại thật của nó (nổ, chết theo, hồi sinh…). Có `[drops]` thì nó vào tay người ăn dưới dạng quân thật, ai cũng thấy. Quân úp chết trong vụ nổ do một nước đi gây ra thì người đi nước đó được xem, trừ ván có gì bị che (sương, mai phục, rừng). Bị địa hình đẩy tới lúc hết chỗ thì không ai được xem.

**Vua hở vì quân vừa lật.** Không ai biết trước quân lật lên là gì, nên một nước hợp lệ có thể để hở Vua của mình (Pháo úp lật thành Xe thì hết làm ngòi, Tướng đối mặt…). Khi đó đối thủ ăn được Vua và thắng (`royal_captured`), kể cả ở ván chiếu hết.

**Luật khác.** Tuyệt chủng, mất binh chủng, tính điểm, hòa vì thiếu quân đều tính theo quân thật. Đếm nước của makruk chỉ bắt đầu khi không còn quân úp. Janggi úp bỏ bước chọn cách xếp Mã, Tượng. Trên bàn Cờ Tư Lệnh, quân úp không lên xe, không chở quân, không thành anh hùng.

**Cờ úp nửa bàn** (banqi: 32 quân úp trên nửa bàn cờ tướng, lật quân là một nước) là trò khác, có luật riêng từ roadmap 46: [bên dưới](#cờ-nửa-bàn-banqi).

Với cách chơi "Tộc hệ" (roadmap 52, [synergy.md](synergy.md)): mốc tính trên đội quân trước khi xáo, vốn công khai. Quân thật nằm dưới quân bìa có sức mạnh của mốc từ lúc lật; khi còn úp nó đi như quân bìa.

## Ai biết gì

Cách xáo là **bí mật với tất cả mọi người**, kể cả chủ của quân. Nó nằm trong `GameState` (`Piece.face`), không bao giờ nằm trong `Variant`, vì `Variant` được đưa cho bot và giao diện.

`PlayerView.facedown` (`FaceDown`, chỉ có ở ván cờ úp):

| Field | Nội dung |
|---|---|
| `squares` | ô của các quân đang úp mà người đó thấy. `cells` ghi quân bìa |
| `real` | các quân đó thật ra là gì, cùng thứ tự. **Rỗng tới khi hết ván** |
| `pools` | của mỗi bên: những quân có thể còn nằm úp, theo những gì người đó biết |
| `taken` | những quân úp người đó đã ăn, theo từng bên. Chỉ người ăn thấy |

- `pools` ở ván thấy hết bàn: loại thật của các quân còn úp cộng các quân úp bị người khác ăn mất, gộp lại nên không nói quân nào ở đâu. Mất một quân úp thì `pools` của mình không đổi: mình không biết đã mất gì.
- `pools` của địch khi có sương hay mai phục: quân lúc đầu, trừ quân ngửa đang thấy, trừ quân mình đã ăn. Nước lật ngoài tầm nhìn không làm nó đổi.
- `points` rỗng tới khi hết ván, vì điểm sẽ nói quân nào bị ăn. Giao diện cũng không hiện chênh lệch quân khi còn quân úp.
- Bản ghi nước đi viết loại vừa lật trong ngoặc: `Ra4(N)+` là quân úp đi như Xe tới a4, lật ra Mã, chiếu. Chỉ ai thấy nước đó mới có chữ trong ngoặc. Bên mất quân thấy `x` như thường, không thấy đó là quân gì.
- Nước hợp lệ tính bằng quân bìa của mọi quân úp. Danh sách nước không được phụ thuộc quân thật: `movegen::execute` (dùng để thử nước) không lật quân, chỉ `GameState::apply` mới lật.
- Hết ván thì `real` có giá trị và giao diện đánh dấu quân nào còn úp.

Test giữ các điều này: `what_lies_under_a_piece_shows_nowhere` (`crates/core/tests/facedown.rs`) đi cùng một ván trên hai cách xáo chỉ khác nhau ở quân chưa ai biết, và đòi mọi view, kể cả nước hợp lệ và của người xem, giống hệt nhau.

## Xáo theo seed

`GameState::dealt(variant, seed)` xáo bằng luồng ngẫu nhiên riêng (`DEAL_STREAM`): seed của ván cũ vẫn ra đúng bàn cũ. `GameState::new` là `dealt(variant, 0)`.

- Ván đấu bot, ván một máy: xáo bằng seed của ván.
- Phòng online: mỗi ván xáo bằng một số mới do máy chủ phòng bốc (`Source.deal`). Số này không gửi cho khách; seed trong mã phòng không cho biết cách xáo.
- File lưu ghi thêm `deal` khi nó khác seed. PGN xuất ra khi hết ván có header `Seed`; thiếu header thì nhập bị từ chối, vì không dựng lại được cách xáo.
- Ván cờ úp chỉ bắt đầu từ cách xáo của chính nó: không có FEN, không nhận thế cờ xếp tay ([prepare.md](prepare.md)). Phân tích và FEN chỉ mở sau khi hết ván.

## Bot

Xem mục "Cờ úp" của [bots.md](bots-fog.md#cờ-úp-roadmap-44). Mức "Bất công" biết hết mọi quân úp, như nó nhìn xuyên sương. Fairy-Stockfish từ chối mọi ván cờ úp.

## Cờ nửa bàn (`banqi`)

Roadmap 46, `covered = "banqi_covered"` trong file biến thể. Luật đi, ăn, thắng thua: [game.md](game.md#luật). Khác cờ úp ở trên ba điều: quân hai phe xáo **chung**, nên quân úp không có chủ; lật là một nước đi, trước mắt cả hai; không ai ăn được quân úp.

**Phe của mình.** Không ai biết ô nào có quân của ai. Người đi trước luôn cầm Trắng, và quân lật đầu tiên luôn là quân Trắng: host đổi phe của cả bộ bài úp cho khớp (`GameState::apply`). Vì hai bộ quân giống hệt nhau và chưa ai thấy gì, đổi như thế không khác gì luật "lật được phe nào thì cầm phe ấy", mà màu của người chơi, đồng hồ và chỗ ngồi không phải đổi giữa ván.

**Ai biết gì.** Hai người biết như nhau:

- `cells` ghi mọi quân úp là `banqi_covered` với màu `NOBODY` (`Color::Yellow`, màu không ai cầm ở ván hai người). Chủ thật và loại thật chỉ có trong `GameState`.
- `facedown.pools` là các quân còn úp của mỗi phe: ai đếm quân trên bàn cũng tính ra được. `taken` luôn rỗng.
- Hết ván thì `facedown.real` cho biết từng quân. Trước đó không có gì: test `what_is_covered_shows_nowhere` đổi chỗ hai quân úp rồi đòi mọi view giống hệt nhau.
- Vì hai người biết như nhau nên ván một máy không cần màn che, và người xem phòng thấy như người chơi (`Variant::shows_all_the_same`). Phân tích và chép FEN vẫn chỉ mở khi hết ván.

**Bot** chia ngẫu nhiên các quân còn úp rồi tìm như ở cờ úp ([bots.md](bots-fog.md#cờ-nửa-bàn-hai-bàn-roadmap-46)). Fairy-Stockfish không chơi.

Trên giao diện: bấm quân úp là lật (có hỏi lại nếu bật "Xác nhận nước đi"); bảng bên cạnh đếm quân còn úp của mỗi phe.
