# Sương mù: chống rò rỉ

## Chống rò rỉ

Đây là quy tắc bất biến số 1 của dự án (AGENTS.md, mục "Quy tắc bất biến"):

- Chỉ host giữ `GameState` (sự thật đầy đủ). Mọi thứ gửi ra giao diện, gửi cho bot hay lên mạng đều là `PlayerView` tạo bởi `chess_core::view_for`, gói trong `Snapshot` làm cho đúng một màu (`Match::snapshot`).
- **Online** (roadmap 07): ván chạy trong chess-host của máy tạo phòng. Khách chỉ nhận `Snapshot` của màu mình; chủ phòng chỉ nhận của màu mình. Dòng gửi cho khách không bao giờ đi qua cửa sổ game của chủ phòng (main chuyển thẳng sang cửa sổ mạng). Giới hạn: người chạy máy chủ phòng mà sửa app hay đọc bộ nhớ thì thấy được sương; xem [protocol-online.md](../protocol-online.md), mục "Chơi online".
- `PlayerView` không chứa: vị trí quân không nhìn thấy, quân địch đang mai phục chưa bị phát hiện, lịch sử nước đi (danh sách nước trong `Snapshot` theo mục "Danh sách nước" ở trên), `MoveEvent` (quân nào đã ăn, đi từ đâu, quân địch nào bị ăn), seed của bot. Từ `MoveEvent` chỉ có ô quân của chính mình bị mất (`lost`).
- Sổ sách của ván (dùng để bot dựng lại thế cờ, roadmap 02) chỉ gửi phần công khai. Khi biến thể **không sương và không mai phục**: `unmoved` liệt kê mọi quân chưa đi, có `en_passant` và `halfmove_clock`. Khi **có sương hoặc mai phục**: `unmoved` chỉ liệt kê quân của mình (cờ `moved` của quân địch cho biết nó từng rời ô lúc mình không thấy), không có `en_passant` (lộ một bước đôi ngoài tầm nhìn) và không có `halfmove_clock` (lộ việc có ăn quân hay đi tốt ở đâu đó). Hết ván thì `unmoved` đủ cả hai bên, như phần bàn cờ.
- `legal_moves` tính trên bàn người chơi tin, không phải bàn thật: danh sách nước không bao giờ phụ thuộc vào quân mà người đó không được biết.
- **Vật phẩm** (roadmap 51, [quest.md](quest.md#vật-phẩm-trong-ván-core)): `PlayerView.items` chỉ là túi của người xem; ô dùng được chỉ gồm ô họ đang thấy trên bàn họ tin, nên thứ đứng trong sương không đổi danh sách. Hành trình (`QuestView`) chỉ nêu **loại** quân địch của trận, không nêu số lượng hay chỗ đứng. Test: `crates/core/tests/items.rs`, `crates/data/tests/quest.rs`, `quest_rules.rs`.
- **Kỹ năng** (roadmap 04): nước dịch chuyển coi mọi ô mình không thấy là trống, nên danh sách nước không lộ quân trong sương; dịch chuyển trúng quân royal, quân bất tử hay quân `warded` đang khuất thì bị chặn (như va chạm). `continuation` (lượt nhiều nước) chỉ gửi cho bên đang đi; bên kia chỉ biết lượt chưa xong vì `to_move` chưa đổi. `copying` chỉ gửi cho chính bên đó và chỉ nêu quân mà view của bên đó cho thấy. Bom nổ là công khai (ô bom thành ô thường trên bản đồ), còn quân bị nổ ở lại trong `MoveEvent.destroyed`. Ô đá bị phá cũng là thay đổi bản đồ công khai.
- **Kỹ năng của quân hầm ngục** (15/12/2026):
  - Dịch chuyển để ăn (Wraith) chỉ nhắm quân bên mình thấy: quân trong sương không làm đổi danh sách nước.
  - **Đóng băng, tê liệt, che chắn và hộ vệ từ trong sương**: danh sách nước tính trên bàn bên mình tin và chỉ xét Basilisk, quân `paralyzes` (Warden, Immobilizer…), Heir và quân `guards` (Guardian…) của địch mà bên mình **thấy**. Những quân đó đứng trong sương (hoặc đang ẩn, ẩn thân) vẫn có hiệu lực thật: khi nước được gửi, `apply` thấy nó và **chặn** nước như va chạm (quân đứng yên, lượt mất, quân chặn lộ ra qua `revealed`/`collision`). Như vậy danh sách nước không lộ gì, và nước bị chặn chỉ lộ đúng quân đã chặn.
  - **Hồi sinh**: ô hồi sinh tính trên bàn bên đó tin. Quân địch bên đó không thấy đứng ở ô ấy thì bị đè chết (`MoveEvent.destroyed`), nên chỗ quân hồi sinh không phụ thuộc vào thứ trong sương.
  - Nổ, chết theo: quân của mình chết thì có trong `lost` như mọi quân bị mất; quân địch chết trong sương thì không biết.
  - Đổi chỗ không bao giờ dùng quân đang mai phục ([ambush.md](ambush.md)).
- **Quân úp** (roadmap 44): loại thật của quân úp là bí mật với mọi người, kể cả chủ của nó, ở cả ván không sương. `cells` ghi quân bìa, `facedown.real` rỗng tới khi hết ván, và nước hợp lệ tính bằng quân bìa. Ăn một quân úp thì chỉ người ăn biết nó là gì (`facedown.taken`); chủ của nó không được báo. Chi tiết: [facedown.md](facedown.md#ai-biết-gì). Vì vậy một ván "không sương" vẫn có thể có bí mật: hỏi `Variant::has_secrets()`, đừng hỏi `hides()`, khi quyết định có được cho xem bàn thật không.
- **Thả quân** (roadmap 22): khi có gì đó có thể bị che (sương, mai phục, rừng, màn khói), `opponent_hand` vắng mặt và `promoted` chỉ có quân của mình: tay địch vơi đi sẽ lộ nước thả ngoài tầm nhìn. Người chơi vẫn tự suy ra được tay địch từ quân mình đã mất, như ngoài đời. Nước thả của địch trong sương là "?" như mọi nước. Thả vào ô trông trống mà có quân bị che thì nước không xảy ra và quân đó lộ ra.
- `in_check` chỉ có ở biến thể `checkmate`, vốn không có sương. Có mai phục (roadmap 50) thì nó nói về bàn **người nhận view** tin: quân ẩn đang chiếu không làm nó thành `true` ở bên bị chiếu ([ambush.md](ambush.md#cùng-luật-chiếu-hết)).
- `MoveEvent` không derive `Serialize`, nên không thể vô tình đưa nó vào giao thức.
- Giao diện không tự tính tầm nhìn hay nước hợp lệ: nó chỉ vẽ `view.cells` và lọc `view.legal_moves`.

Những gì người chơi vẫn biết trong sương, vì là thông tin công khai: tới lượt ai, số ply, kết quả ván, bản đồ và lịch đổi địa hình, và việc quân của chính mình biến mất khỏi bàn khi bị ăn (kèm ô nó bị ăn, `lost`) hay bị địa hình đẩy sang ô khác.

Các test chứng minh không rò rỉ:

| Test | File | Kiểm gì |
|---|---|---|
| `what_lies_under_a_piece_shows_nowhere` | `crates/core/tests/facedown.rs` | cờ úp (roadmap 44): cùng một ván trên hai cách xáo chỉ khác ở quân chưa ai biết thì mọi view, nước hợp lệ và view của người xem giống hệt nhau |
| `watching_bots_in_the_fog_shows_one_side_only` | `crates/host/tests/extras.rs` | hai bot đấu nhau trong sương (roadmap 45): người xem chỉ thấy phần phía đang nhìn thấy, không nhận nước hợp lệ nào |
| `opening_fog_hides_half_the_board` | `crates/core/tests/fog.rs` | 32 ô sương, 0 quân địch nhìn thấy |
| `fog_hides_the_opponents_last_move` | `crates/core/tests/fog.rs` | sau `g1f3 b8c6` không bên nào thấy nước của bên kia |
| `hidden_moves_do_not_change_the_view` | `crates/core/tests/fog.rs` | ba nước đáp khác nhau trong sương cho ra view giống hệt nhau |
| `enemy_piece_appears_when_it_can_be_reached` | `crates/core/tests/fog.rs` | thấy quân chặn đường, không thấy ô phía sau |
| `pawn_vision_follows_its_moves` | `crates/core/tests/fog.rs` | tầm nhìn của tốt |
| `en_passant_under_fog_shows_both_squares` | `crates/core/tests/standard.rs` | chỉ thấy tốt bên cạnh khi thật sự bắt được qua đường |
| `finished_game_reveals_the_whole_board` | `crates/core/tests/fog.rs` | hết ván thì không còn sương |
| `fogged_views_never_carry_hidden_information` | `crates/host/tests/host.rs` | chơi trọn một ván qua host, kiểm mọi view trả về |
| `response_json_shape_is_fixed` | `crates/host/tests/host.rs` | JSON không có field thừa hay `null` |
| `greedy_cannot_use_what_the_fog_hides` | `crates/brain/tests/brains.rs` | bot không dùng được thông tin trong sương |
| `the_bookkeeping_of_the_enemy_stays_in_the_fog` | `crates/core/tests/fog.rs` | trong sương, ba nước đáp `c7c6`, `c7c5` (có ô bắt qua đường), `g8f6` (đổi đếm 50 nước) cho view giống hệt; `unmoved` chỉ có quân mình; ở biến thể mai phục không sương cũng không lộ sổ sách |
| `the_view_carries_the_public_bookkeeping` | `crates/core/tests/standard.rs` | không sương: `unmoved`, `en_passant`, `halfmove_clock` đúng với ván thật |
| `a_view_with_the_enemy_royal_in_the_fog_cannot_be_searched` | `crates/brain/tests/alphabeta.rs` | bot `alphabeta` không dựng được thế thật khi vua địch trong sương, nên chơi bằng các lần đoán |
| `alphabeta_in_the_fog_only_knows_what_its_views_tell` | `crates/brain/tests/alphabeta.rs` | hai ván khác nhau ngoài tầm nhìn cho cùng chuỗi view: bot (cùng seed) đi cùng nước, chấm điểm giống hệt |
| `a_loss_does_not_tell_what_took_the_piece_in_the_fog` | `crates/core/tests/losses.rs` | Xe hay Tượng ăn quân trong sương cho view giống hệt, `lost` chỉ nêu ô |
| `the_view_says_where_your_pieces_were_taken`, `a_pawn_taken_en_passant_is_lost_on_its_own_square`, `a_turn_of_several_moves_lists_every_loss_in_order`, `pieces_blown_up_by_the_enemy_are_lost_too` | `crates/core/tests/losses.rs` | `lost` đúng ô, đúng thứ tự, chỉ cho bên bị mất, hết hiệu lực sau lượt kế |
| `fogged_views_never_carry_hidden_information` (phần `lost`) | `crates/host/tests/host.rs` | qua host, mỗi ô trong `lost` là ô quân mình vừa đứng và giờ không còn quân mình |
| `fog_shows_both_ends_of_a_portal_and_never_hides_the_map` | `crates/core/tests/map.rs` | thấy đúng hai đầu cổng, không thấy quanh ô ra; lưới ô giống nhau cho hai bên |
| `hidden_moves_do_not_change_the_view_on_a_map` | `crates/core/tests/map.rs` | ba nước đáp khác nhau trong sương trên bàn có đá và cổng cho ra view giống hệt |
| `random_games_keep_the_map_and_the_secrets_intact` | `crates/core/tests/map.rs` | ván ngẫu nhiên trên 6 biến thể có bản đồ và `mythic-fog`: không lộ nước đối thủ, không lộ quân ẩn, `legal_moves` của view đúng bằng nước host chấp nhận |
| `imported_pieces_keep_the_fog_rules` | `crates/core/tests/pieces.rs` | Pháo trong sương: thấy quân sau ngòi, không thấy ngòi |
| `the_fog_of_the_mythic_variant_does_not_leak` | `crates/core/tests/bestiary.rs` | `mythic-fog`: lúc đầu chỉ thấy đúng một quân địch; bốn nước đáp khác nhau ngoài tầm nhìn (kể cả mai phục) cho view giống hệt |
| `the_sentinel_only_moves_to_capture` | `crates/core/tests/bestiary.rs` | quân chỉ ăn thấy quân nó ăn được, không thấy ô trên đường |
| `terrain_changes_reach_the_player_without_leaking_moves`, `a_big_map_with_ambush_plays_through_the_host` | `crates/host/tests/host.rs` | chơi qua host trên `quake-fog` và `wild-12` |
| `an_undying_piece_is_seen_by_the_ray_it_stops` | `crates/core/tests/abilities.rs` | quân bất tử chặn tia thì được thấy, ô sau nó là sương |
| `the_mimic_does_not_tell_which_piece_moved_in_the_fog` | `crates/core/tests/abilities.rs` | hai nước đáp khác quân trong sương cho view giống hệt; nước vào tầm nhìn thì được bắt chước |
| `the_doppel_only_copies_the_enemy_pieces_it_sees` | `crates/core/tests/abilities.rs` | ba loại quân địch khác nhau trong sương cho view giống hệt |
| `a_teleport_into_the_fog_takes_what_it_finds` | `crates/core/tests/abilities.rs` | quân địch đứng ở hai ô sương khác nhau cho view và `legal_moves` giống hệt; dịch chuyển vào ô đó thì ăn |
| `a_teleport_onto_a_piece_it_may_not_take_does_not_happen` | `crates/core/tests/abilities.rs` | dịch chuyển trúng Vua, quân bất tử hay quân `warded` (Doppel) khuất: không xảy ra, lộ ra qua `collision` |
| `only_the_side_to_move_sees_a_turn_in_progress` | `crates/core/tests/abilities.rs` | giữa lượt nhiều nước, bên kia không có `continuation` và `legal_moves` |
| `the_fog_hides_the_opponents_moves_from_the_list` | `crates/host/tests/play.rs` | ba nước đáp khác nhau trong sương cho snapshot giống hệt (nước đó là "?", không có `piece`); hết ván thì lộ cả danh sách |
| `an_ambush_is_written_down_for_its_owner_only` | `crates/host/tests/play.rs` | `(Nb1)` chỉ có trong danh sách của chủ quân |
| `a_turn_of_several_moves_is_one_entry_and_waits_for_its_end` | `crates/host/tests/play.rs` | lượt đi dở của đối thủ không có trong danh sách |
| `random_fog_games_never_show_an_unseen_move` | `crates/host/tests/play.rs` | ván ngẫu nhiên trong phòng trên `fog`, `fantasy-fog`, `ambush-fog`, `chaos-fog`, `commander-fog`: tới hết ván, danh sách của mỗi bên chỉ có ký hiệu cho nước của chính mình |
| `going_over_a_game_shows_nothing_the_player_was_not_shown` | `crates/host/tests/basics.rs` | phòng `fog`, `ambush-fog`, `forest-fog`: mỗi thế xem lại khi ván còn chơi giống hệt view người đó đã nhận ở cuối lượt ấy (cả hai bên); hỏi quá số lượt mình thấy thì bị từ chối |
| `a_revealed_view_lifts_the_fog_and_has_no_moves` | `crates/core/tests/fog.rs` | `revealed_view` chỉ dùng cho ván đã kết thúc: không sương, không nước hợp lệ |
| `a_room_never_shows_one_player_the_other_players_secrets` | `crates/host/tests/online.rs` | phòng `ambush-fog`: khách giấu quân nào thì snapshot của chủ phòng cũng giống hệt; snapshot của khách không có quân ẩn hay `(Nb1)` của chủ phòng |
| `moves_go_to_the_other_player_as_their_own_view`, `lines_carry_the_peer_both_ways` | `crates/host/tests/online.rs` | sự kiện gửi khách mang view Đen; dòng có `peer` chỉ đi tới khách đó |
| `the_wraith_only_takes_what_its_side_sees` | `crates/core/tests/rogue.rs` | quân địch ở hai ô sương khác nhau cho view giống hệt; Wraith không nhắm được nó |
| `a_basilisk_in_the_fog_freezes_without_warning` | `crates/core/tests/rogue.rs` | Basilisk ở hai ô sương cho view giống hệt; nước của quân kề nó bị chặn và lộ đúng Basilisk |
| `an_heir_in_the_fog_stops_the_capture_and_shows_itself` | `crates/core/tests/rogue.rs` | Heir ở hai ô sương cho view giống hệt; nước ăn vua bị chặn khi Heir ở gần, thắng khi ở xa |
| `a_paralyzing_piece_in_the_fog_stops_a_move_without_warning`, `a_guardian_in_the_fog_stops_the_capture_and_shows_itself` | `crates/core/tests/arcane.rs` | Roadmap 20: Warden, Guardian ở hai ô sương cho view giống hệt; nước bị chặn lộ đúng quân đã chặn |
| `a_stealthy_piece_is_hidden_until_a_piece_stands_next_to_it`, `random_games_with_stealthy_pieces_keep_the_secrets` | `crates/core/tests/arcane.rs` | Quân ẩn thân ở ô mình thấy hay ở xa cho view giống hệt; đụng phải thì dừng cạnh nó và dò ra nó; ván ngẫu nhiên `shadows-fog` không lộ quân ẩn thân chưa bị dò |
| `a_piece_next_to_a_friendly_smoke_caster_is_hidden_in_the_fog`, `random_smoke_games_keep_the_secrets` | `crates/core/tests/legion.rs` | Quân đứng cạnh quân tung khói, ở ô mình thấy hay ở xa, cho view giống hệt; đụng phải thì dừng cạnh nó và dò ra nó; Vua và quân của bên kia không được che; ván ngẫu nhiên `smoke-fog` không lộ quân bị che |
| `random_games_of_the_composed_fog_modes_keep_the_secrets` (thêm `legion+fog`, `legion+fog+ambush+progressive+circe`) | `crates/core/tests/compose.rs` | Ván ghép có quân đoàn, màn khói, tái sinh và lũy tiến trong sương không lộ quân bị che |
| `random_games_of_the_composed_fog_modes_keep_the_secrets` (`arcane+fog`, `arcane+fog+ambush+double`) | `crates/core/tests/compose.rs` | Ván ghép với quân huyền thuật, mai phục và hai nước mỗi lượt không lộ quân ẩn |
| `a_piece_coming_back_crushes_what_its_side_cannot_see` | `crates/core/tests/rogue.rs` | Mã địch ở góc hay cạnh góc (trong sương) cho view giống hệt sau khi Ember hồi sinh ở a1 |
| `random_dungeon_games_keep_the_secrets` | `crates/core/tests/rogue.rs` | ván ngẫu nhiên `dungeon-fog`: bản đồ (cả đá bị phá) công khai, không lộ quân ẩn, `legal_moves` của view đúng bằng nước host chấp nhận |
| `the_fog_hides_the_opponents_hand_and_their_drops` | `crates/core/tests/drops.rs` | Roadmap 22: thế khác nhau ở tay địch, và địch thả quân hay đi quân ngoài tầm nhìn, cho view giống hệt |
| `random_fog_games_with_drops_keep_the_secrets`, `once_the_game_is_over_both_hands_are_shown` | `crates/core/tests/drops.rs` | ván ngẫu nhiên `crazyhouse-fog` không bao giờ gửi tay địch; mọi nước thả được mời đều vào ô đang thấy; hết ván thì lộ cả hai tay |
| `a_drop_on_a_piece_in_ambush_fails_and_shows_it` | `crates/core/tests/drops.rs` | danh sách nước thả giống hệt dù có quân ẩn hay không; thả trúng thì nước hỏng, quân ẩn lộ, quân còn trong tay |
| `a_bot_cannot_tell_an_unseen_drop_from_an_unseen_move` | `crates/brain/tests/new_rules.rs` | bot `alphabeta` chọn cùng một nước dù địch vừa thả hay vừa đi trong sương |
| `guns_out_of_sight_change_nothing_until_they_fire` | `crates/core/tests/corps.rs` | Roadmap 23: tên lửa ở hai ô sương cho view và `legal_moves` giống hệt; nó vẫn bắn rơi máy bay; chỉ chủ máy bay có `shot_down` |
| `a_hidden_gun_neither_makes_nor_prevents_a_hero` | `crates/core/tests/corps.rs` | súng trong sương che đường bay hay không thì máy bay vẫn thành anh hùng như nhau |
| `the_view_shows_the_load_of_the_stacks_in_sight_only`, `random_fog_games_keep_the_secrets_of_the_stacks` | `crates/core/tests/corps.rs` | `carried` chỉ có nhóm đang thấy; tàu trong sương chở gì cũng cho view giống hệt; ván ngẫu nhiên `commander-fog` giữ bí mật từ đầu tới cuối |
| `the_fog_hides_the_points_of_an_unseen_shot` | `crates/core/tests/corps.rs` | Roadmap 25: máy bay rơi trong sương thì view của chủ súng giống hệt view khi không có gì xảy ra, kể cả `points`; chủ máy bay thấy điểm địch tăng; hết ván hai bên thấy đủ |
| `a_room_in_the_fog_keeps_moves_loads_and_losses_to_their_owner` | `crates/host/tests/corps.rs` | qua phòng online: nước, quân được chở và máy bay rơi chỉ tới chủ của chúng |
| `random_chaos_games_keep_the_secrets` | `crates/core/tests/abilities.rs` | ván ngẫu nhiên `chaos-fog`: không lộ nước đối thủ, quân ẩn; `continuation` chỉ cho bên đi; `copying` chỉ nêu quân đang thấy; `legal_moves` của view đúng bằng nước host chấp nhận |
| `perpetual_chase_in_the_fog_goes_by_what_the_hunter_sees`, `moves_out_of_sight_do_not_put_the_end_off`, `a_repetition_nobody_forces_means_nothing_in_the_fog` | `crates/core/tests/perpetual.rs` | Roadmap 26: có quân ẩn canh con mồi hay không, đối thủ đi gì ngoài tầm nhìn, thì người đuổi vẫn bị xử vào cùng một nước; thế thật lặp lại không làm hòa |
| `in_the_fog_a_lion_is_protected_by_what_its_hunter_sees`, `in_the_fog_a_lion_lost_out_of_sight_holds_nothing_back` | `crates/core/tests/lion.rs` | danh sách nước của Lion giống hệt dù trong sương có quân canh hay không; mất Lion ngoài tầm nhìn của đối thủ thì đối thủ không bị cấm gì |
| `a_pass_is_public_only_where_nothing_is_hidden` | `crates/core/tests/janggi.rs` | `passed` chỉ bật ở ván không che gì |
| `both_sides_know_the_lineups_and_nothing_else_of_the_other_side`, `random_games_of_janggi_in_the_fog_keep_the_points_until_the_end`, `the_points_are_told_when_both_sides_pass` | `crates/data/tests/janggi_fog.rs` | Roadmap 33: janggi ghép sương, mai phục: Đen xếp `inner` hay `outer` thì `cells` của Trắng trong sương giống hệt, chỉ `lineups` khác; ván ngẫu nhiên: `lineups` đúng những gì đã chọn, `points` rỗng tới khi hết ván; bỏ lượt trong sương không báo `passed` |
| `the_ghosts_stand_where_the_other_side_set_its_pieces_out` | `crates/brain/tests/janggi_fog.rs` | bot trong sương đặt quân ma theo cách xếp công khai của đối thủ, không theo thế thật |
| `random_games_of_three_kingdoms_with_rules_play_on_and_keep_the_fog` | `crates/data/tests/kingdoms_board.rs` | Roadmap 33, 35: bàn Tam Quốc ghép sương với địa hình, cửa, rừng, vật thể, mai phục và quân bốc thăm: không ai thấy quân nước khác ngoài tầm nhìn (`visible_squares`), bản đồ công khai, chỉ người tới lượt có nước |
| `random_games_on_drawn_maps_play_on` | `crates/data/tests/scatter.rs` | Roadmap 33: `scattered-fog`, bản đồ rải theo seed: bản đồ giống nhau cho hai bên, không lộ nước đối thủ; roadmap 37: thêm `scattered-quake` (sự kiện, cổng dời chỗ) và `scattered-cross` (bốn người) |
| `random_fog_games_keep_the_secrets_of_guests` | `crates/core/tests/corps.rs` | Roadmap 37: `commander-fog` có quân của cờ khác ở hai bên, có quân ở trên tàu, xe: đổi quân, đổi hàng chở, đổi chỗ những gì ngoài tầm nhìn thì view không đổi |

Test không rò rỉ của mai phục liệt kê ở [ambush.md](ambush.md). Mỗi thay đổi liên quan tới view phải kèm test loại này.
