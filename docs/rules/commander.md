# Cờ Tư Lệnh

## Cờ Tư Lệnh

Roadmap 23, biến thể `commander-chess` và `commander-fog`; roadmap 25 thêm `commander-total`, `commander-total-fog` (cách chơi "Tổng lực"). Cờ do người Việt sáng tác (tác giả Nguyễn Quí Hải): hải, lục, không quân trên một bàn có biển, bờ biển và sông. Luật lấy từ luật của tác giả và các bản tiếng Anh; nguồn ở [roadmap 23](../roadmap/23-co-tu-lenh.md). Mọi luật dưới đây là **dữ liệu**: field của quân ở [pieces.md](abilities.md#hiệp-đồng-binh-chủng), code ở `crates/core/src/corps.rs`.

- **Bàn** 11 cột x 12 hàng. Biển: cột j, k, **bên phải của Trắng** (Đen ngồi đối diện nên thấy biển bên trái). Bờ biển: cột i và cửa sông g6, h6, g7, h7 (ô thường: tàu và quân bộ đều đứng được). Còn lại là đất liền. **Sông** chảy giữa hàng 6 và 7, có hai **ngầm** ở cột d và f. Tư lệnh đứng ở cột e. Trước [roadmap 38](../roadmap/38-bien-co-tu-lenh-ben-phai.md) cả bàn là ảnh gương trái–phải của bàn này (biển ở cột a, b); ván lưu và PGN cũ vẫn mở với bàn đó.
- **Quân** mỗi bên 19: Tư lệnh (C), 2 Bộ binh (I), Dân quân (M), 2 Công binh (E), 2 Xe tăng (T), 2 Pháo binh (A), 2 Cao xạ (G), Tên lửa (S), 2 Không quân (F), 2 Hải quân (N), 2 Sở chỉ huy (H).

| Quân | Đi | Ăn | Chở |
|---|---|---|---|
| Tư lệnh | ngang dọc, xa bao nhiêu cũng được | 1 ô ngang dọc; hai Tư lệnh nhìn thẳng thấy nhau thì bắt được nhau | |
| Bộ binh | 1 ô ngang dọc | như đi | |
| Dân quân | 1 ô, 8 hướng | như đi | |
| Công binh | 1 ô ngang dọc | như đi | 1 khí tài nặng (Pháo, Cao xạ, Tên lửa) |
| Xe tăng | tới 2 ô ngang dọc, bị chặn | như đi | 1 lính (Bộ binh, Dân quân, Tư lệnh) |
| Pháo binh | tới 3 ô, 8 hướng, bị chặn | tới 3 ô, 8 hướng, **bắn qua đầu** | |
| Cao xạ | 1 ô ngang dọc | như đi; phòng không 1 ô ngang dọc | |
| Tên lửa | tới 2 ô ngang dọc, 1 ô chéo | như đi; phòng không như tầm đó | |
| Không quân | tới 4 ô, 8 hướng, **bay qua mọi thứ** | tới 4 ô: chiếm ô, hoặc ném bom rồi bay về; máy bay địch thì phải chiếm ô | 1 lính hay xe tăng |
| Hải quân | tới 4 ô, 8 hướng trên biển và bờ, chỉ bị tàu chặn | tàu tới 4 ô; quân bộ, máy bay tới 3 ô, bắn qua đầu; phòng không 1 ô ngang dọc | 2 quân (lính, xe tăng, máy bay) |
| Sở chỉ huy | không đi | | Tư lệnh |

- **Khí tài nặng qua sông**: Pháo, Cao xạ, Tên lửa chỉ đi qua sông ở hai ngầm, hoặc nhờ Công binh chở; **ăn** thì qua sông ở đâu cũng được.
- **Bắn không rời chỗ** (`remote`): quân không đứng được ở ô đích thì ăn từ xa và ở yên (quân bộ bắn tàu ngoài biển, tàu bắn vào đất liền). Máy bay được chọn. Nước viết `*fire`.
- **Chở quân**: đi vào ô của quân phe mình mà một trong hai chở được quân kia (tối đa theo `carries`) thì cả hai đứng chung ô và là **một** quân trên bàn: đi cùng nhau, bị ăn cùng nhau, đổi vai khi cần (máy bay lên tàu, tàu chạy tới đón quân trên bờ). Lên xe tốn một nước. Ô của nhóm là ô quân chở đứng được, nên Bộ binh ra biển được khi ở trên tàu.
- **Đổ quân**: một quân của nhóm đi (hay ăn, hay bắn) riêng thì lượt **chưa xong**: các quân còn lại đi được tiếp trong cùng lượt, mỗi quân một lần, tới khi dừng (`*stop`) hay không còn ai đi được. Trong nhóm ba quân, **hai quân cùng rời đi bằng một nước** cũng được (roadmap 25), miễn một quân chở được quân kia: máy bay bế xe tăng rời tàu (`@air_force+tank`), tàu chở bộ binh đi và để máy bay lại bờ. Phần còn lại của nhóm cũng đi cùng nhau hay từng quân tùy ý. Hai quân cùng đi thì đánh theo cách của quân chở và không bắn từ xa. Cả nhóm cùng đi thì lượt xong. Không được bỏ lại quân ở ô nó không đứng được (tàu không bỏ Bộ binh giữa biển).
- **Phòng không** (`flak`): Cao xạ, Tên lửa, Hải quân bắn rơi máy bay địch bay **qua hoặc tới** ô trong tầm. Nếu mọi súng trên đường bay cũng che chính mục tiêu bị đánh thì máy bay đổi mạng: ăn được mục tiêu rồi mất. Gặp súng trước đó thì rơi mà chưa làm gì. Nước biết chắc là rơi vô ích không nằm trong danh sách. Súng đang **được chở** không bắn. Trong sương xem [fog.md](fog.md#cờ-tư-lệnh).
- **Anh hùng**: cuối lượt của mình, quân nào đang ăn được Tư lệnh địch ở nước sau thì thành anh hùng; quân cuối cùng còn lại ngoài Tư lệnh cũng vậy. Anh hùng đi và ăn xa thêm một ô, đủ 8 hướng, giá trị +100; Không quân anh hùng không sợ phòng không; Sở chỉ huy anh hùng đi được 2 ô. Đã là anh hùng thì mãi là anh hùng. Trong một biến thể mỗi quân có một chữ, nên anh hùng dùng chữ khác (I→J, M→L, E→K, T→W, A→B, G→Q, S→R, F→P, N→V, H→O).
- **Thắng** khi bắt Tư lệnh địch, hoặc khi địch không còn Hải quân, không còn Không quân, hay không còn cả Bộ binh, Xe tăng lẫn Pháo binh (`[[losses]]`, lý do `group_lost`; quân đang được chở và anh hùng vẫn tính). Mất hết ở cả hai bên trong một nước thì người vừa đi thắng.
- **Khác hay chưa có so với các bản luật khác**: không có "vùng kiểm soát" cấm Tư lệnh đi vào ô đang bị tấn công (đi vào thì bị bắt).
- **Tổng lực** (roadmap 25, `commander-total`, `commander-total-fog`): mất hết tàu, máy bay hay lục quân vẫn đánh tiếp; **chỉ bắt được Tư lệnh mới thắng**. Chưa ai thắng sau 180 ply (90 lượt mỗi bên) thì **ai nhiều điểm hơn thắng** (lý do `points`), bằng điểm thì hòa (`move_limit`). Hết nước đi cũng tính điểm. Hết giờ thì vẫn thua như mọi ván.
  - Điểm theo bảng của tác giả, tính theo quân bên kia mất: Bộ binh, Dân quân, Công binh, Cao xạ 10; Xe tăng, Tên lửa 20; Pháo binh 30; Không quân 40; Hải quân 80; Tư lệnh 100. Bắt Tư lệnh được cộng thêm 100. Bắn chìm tàu thì tính cả quân trên tàu. Máy bay đổi mạng hay bị bắn rơi cũng tính cho bên kia.
  - Tác giả cho chơi **30 phút**; ở đây dùng số lượt để ván không phụ thuộc đồng hồ (90 lượt ≈ 30 phút khi mỗi lượt 10 giây), ván với bot, ván lưu và ván xem lại cho cùng kết quả. Bảng của tác giả không nêu Sở chỉ huy (tính 0) và không nói anh hùng khác quân gốc (tính như quân gốc).
  - Điểm hiện cạnh tên mỗi bên. Trong sương xem [fog.md](fog.md#cờ-tư-lệnh).
  - **Trận hai lượt đi – về** (roadmap 27, cách đánh giải của tác giả; chọn khi tạo ván hay mở phòng, chỉ ở hai biến thể Tổng lực): xong lượt đi thì hai bên đổi màu đánh lượt về, cộng điểm hai lượt, nhiều hơn là thắng cả trận, bằng nhau là hòa. Đầu hàng, hết giờ hay rời phòng thì đối thủ được 200 điểm như bắt được Tư lệnh, để bỏ ván không có lợi hơn thua; điểm đã ăn trước đó của hai bên vẫn giữ. Đấu với bot, hai người một máy và phòng online đều được. Ván lưu nhớ đang ở lượt nào và điểm mang sang.
- **Ghép với cách chơi khác** (roadmap 30): bàn `commander` trong nhóm "Bàn của cờ khác" ([prepare.md](prepare.md#bàn-của-cờ-khác)) là Cờ Tư Lệnh thêm sương mù, mai phục, rừng, địa hình, vật thể, bẫy, cổng dời chỗ, hết nước là thua, tuyệt chủng, bắt buộc ăn hay chiếu n lần. Thế đầu giữ nguyên; ô của cách chơi chỉ nằm trên đất liền. Luật khi ghép:
  - **Bắt buộc ăn**: có nước ăn (kể cả phát bắn) thì phải ăn.
  - **Tuyệt chủng**: quân đang được chở vẫn tính là còn.
  - **Chiếu n lần**: nước để Tư lệnh địch bị ăn ở nước sau là một lần chiếu.
  - **Ô và cổng**: quân hay nhóm dừng trên ô thì ô có hiệu lực như với quân thường. Bùn giữ quân lại nhưng không giữ phát bắn của nó; bẫy nuốt cả nhóm nhưng không nuốt Tư lệnh; bom nổ diệt các nhóm quanh nó; băng chỉ nứt khi cả nhóm rời đi; thánh địa che nhóm không có Tư lệnh; địa hình đổi thì đẩy nhóm khỏi ô nó không đứng được. Bước vào cổng là dừng và ra ở đầu kia (tàu chở quân qua cổng trên biển được, quân bộ một mình thì không); phát bắn bay qua cổng như qua ô thường; súng phòng không che cả đầu kia của cổng. Ô của cách chơi **nằm trên** đất liền (`over`, [map.md](map.md#ô-nằm-trên-ô-khác)): ai không vào được đất liền thì không vào được ô đó.
  - **Bộ quân, cấm quân, thế cờ** (roadmap 33): xem [prepare.md](prepare.md#bàn-cờ-tư-lệnh).
  - **Quân của cờ khác** (roadmap 37, 40): đánh cạnh quân Cờ Tư Lệnh như quân bộ, luật ở mục dưới.
  - **Mai phục và rừng**: nhóm vào mai phục được trừ nhóm có Tư lệnh; quân rời nhóm ẩn vẫn ẩn, ăn hay bắn trúng thì lộ. Rừng che nhóm không có Tư lệnh. Va chạm với quân ẩn ở [ambush.md](ambush.md#cờ-tư-lệnh).
- Fairy-Stockfish từ chối kèm lý do ([fsf.md](fsf.md)).

### Quân của cờ khác trên bàn Cờ Tư Lệnh

Roadmap 37, 40. Gần như mọi quân đánh được cạnh quân Cờ Tư Lệnh (`PieceDef::may_enlist`): từ roadmap 37 là quân chỉ nhảy và trượt, từ roadmap 40 thêm quân **có cách riêng** (`has_own_ways`): Pháo và Mã cờ tướng, Tốt phong cấp, quân nhảy qua ngòi, quân có kỹ năng. Vẫn không được: quân royal, quân lục giác, quân nhập thành, và quân có kỹ năng truyền bản chất từ quân này sang quân khác (`copies`, `grants`, `converts`, `infects`, `mirrors`), để lại ô (`leaves_tile`), hay vừa bay vừa có cách riêng (phòng không bắn theo đường bay thẳng). File quân không đổi: biến thể ghi id của chúng trong `enlisted`, và `PieceDef::enlisted` cho mỗi quân thêm binh chủng:

| Quân | Trên bàn này là | Đứng ở |
|---|---|---|
| có tag `flying` | máy bay (`aircraft`, `airborne`): phòng không bắn rơi | đất liền, bờ; bay qua biển |
| có tag `swimming` | vừa quân bộ vừa tàu (`land`, `ship`) | mọi nơi, cả biển và sông |
| giá (`cost`) tới 350, không có cách riêng | bộ binh (`land`, `foot`): lên được xe, máy bay, tàu | đất liền, bờ |
| còn lại, và mọi quân có cách riêng | quân bộ nặng (`land`): không ai chở | đất liền, bờ |

- Đi và ăn đúng như ở cờ của nó. Quân địch đứng ở ô nó **không vào được** (tàu ngoài biển) thì nó bắn mà không rời chỗ, như mọi quân bộ. Quân mà việc ăn làm nó đổi khác, chết theo hay đi tiếp (`perishes`, `becomes`, `promotes_on_capture`, `moves_again`, nhiều bước, `again`) thì không bắn được.
- **Quân có cách riêng** (roadmap 40) theo luật của cờ nó, trên cùng bàn:
  - Nhóm quân (xe chở lính…) là **một** quân đối với nó: ăn là ăn cả nhóm, đẩy, kéo, đổi chỗ là cả nhóm; nổ thì diệt cả nhóm. Tổng lực tính điểm mọi quân bị diệt như thế.
  - Kỹ năng của nó tác dụng lên quân Cờ Tư Lệnh: quân bị đóng băng hay tê liệt không đi, không bắn, không đổ quân được; quân được khiên hay được bảo vệ thì phát bắn, bom cũng không ăn được; quân `kills_captor` giết cả nhóm ăn nó tại chỗ, nhưng không giết quân bắn từ xa.
  - Quân giết theo, nổ, hay chết khi ăn làm mất quân cuối của một binh chủng thì `[[losses]]` tính như thường.
  - **Phong cấp** ở hàng cuối của bàn, chọn quân như cờ của nó. Quân nó biến thành hay để lại cũng phải nằm trong `enlisted`.
  - Không ai nhập thành hay bắt tốt qua đường ở đây.
- Không chở ai, không thành anh hùng; quân có cách riêng cũng không lên phương tiện nào. Nhóm quân cho `[[losses]]`: ván ghép tính quân khách vào nhóm có cùng binh chủng, nên mất hết lục quân nghĩa là mất cả quân khách trên đất liền.
- Biến thể viết tay cũng dùng được `enlisted = ["knight", …]` (quân phải có trong `pieces`, cần ít nhất một quân Cờ Tư Lệnh). Quân không hợp bị từ chối kèm lý do.
