# Giao thức host ↔ giao diện

`PROTOCOL_VERSION = 42` (v42: roadmap 49, 26/12/2026: `PuzzleTry`, `TriedMove.reply`. v41: roadmap 48, 26/12/2026, lời nhờ đồng đội ở bughouse: `CallPartner`, `Snapshot.calls` (`PartnerCalls`, `PartnerCall`); câu đố của ván hai đội; FEN của hai bàn. v40: roadmap 47, 26/12/2026: thế cờ không thuộc ván nào `Study`, `StudyLines`, `StudyTry`; `ReadRecords`; `ListOpenings`, `ListEndgames`; `GetPuzzle.gain`, `theme`, `PuzzleView.gain`, `PuzzleSet.gains`, `themes`; nước cờ tướng viết kiểu Việt Nam `MoveRecord.traditional`; bot và máy chấm `pikafish`. v39: roadmap 46, 26/12/2026: hành động `flip` (cờ nửa bàn), `VariantInfo.covered`, `quiet_limit`, `PieceInfo.prey`, lý do không đi được `not_prey`, `covered`; hai đội hai bàn (`bughouse`): `VariantInfo.partners`, `VariantSummary.partners`, `PlayerView.hands` (`PlayerHand`); chấp quân, chấp giờ trong phòng: `OpenRoom.odds`, `RoomView.odds` (`RoomOdds`); câu đố cờ vịt, mỗi lượt hai bước; FEN viết con vịt bằng `*`; file lưu `version` 14 (`room.odds`). v38: roadmap 45, 25/12/2026: `ListLessons`, `StartLesson`, `LessonMove`, `LessonHint`, `Pause`; ván chỉ có bot (`NewGame.people` rỗng); `Preparation.handicap`; `TimeControl` thêm `delay_ms`, `byoyomi_ms`, `periods`, `odds`, `ClockView` thêm `periods`, `delay_ms`, `paused`; `Saves.current` và `SaveInfo.origin`; `VariantInfo` thêm `no_checks`, `kingless`, `stalemate_wins`, `duck`, `GoalInfo.reply`, `Continuation.duck`, hành động `duck`, lý do hòa `both_goals`. v37: roadmap 44, 25/12/2026, cờ úp: `PlayerView.facedown`, `Preview.facedown`, `VariantInfo.facedown`, `VariantSummary.facedown`; danh sách nước viết quân vừa lật trong ngoặc, `Ra4(N)`. v36: roadmap 43, 24/12/2026: hành động `lift` (cờ Byzantine), `VariantInfo.bare_king`, `VariantInfo.blocked_pair`, lý do thắng `bare_king`, lý do hòa `bare_kings`. v35: roadmap 41, 24/12/2026: `Geometry` và `BoardInfo.shape` thêm `round` (bàn tròn: `file` là múi, `rank` là vòng tính từ mép); tên ô có cột tới `v`; bốn bàn, hai biến thể và hai quân mới chỉ là dữ liệu. v34: roadmap 40, 24/12/2026: `Analysis.by`, máy đã chấm; `MapChoices.portal_stops`, `portal_every`; `ModeInfo.portal_stops`, `portal_every` thay `portals_move`; `BoardInfo.shape` thêm `octagon`, `diamond`, `ring`; file lưu `version` 11 (`prepared.legacy_guests`), PGN `Edition` 40; danh sách nước viết quân ăn từ xa bằng ô bị ăn, và nước của quân cờ khác trên bàn Cờ Tư Lệnh như ở cờ của nó (mục "Danh sách nước"); sáu bàn mới, biến thể `scattered-gates`, `scattered-gates-hex` chỉ là dữ liệu. v33: roadmap 39, 24/12/2026: người xem trong phòng: request `WatchRoom`, `WatchFrom`, `ShowWatchers`, `RemoveWatcher`, `RoomView.watching`, `RoomView.watchers` (`RoomWatcher`), `RoomPerson.shows`, `Said.color` thành tùy chọn; `Hint.others` (`HintLine`); `Preparation` nhận bộ quân, cấm quân trên bàn lục giác và thế cờ trên mọi bàn; file lưu `version` 10 (`prepared.legacy_starts`), PGN `Edition` 39: bộ quân bốc theo seed không còn ăn được Vua ngay nước đầu; biến thể `red-cliffs`, sông trên bàn `kingdoms` chỉ là dữ liệu. v32: roadmap 36, 23/12/2026: `Preparation.map` (`MapChoices`: lượng địa hình, vật thể, cổng); `ModeInfo.portals` đổi từ boolean sang số cặp cổng mỗi bên; `ModeInfo.portals_move`; `ModeTile.part`, `ModeTile.needs`; file lưu vẫn `version` 8, `Edition` vẫn 35 (roadmap 38, giao thức không đổi: file lưu `version` 9, `Edition` 38); ba bàn và năm quân mới chỉ là dữ liệu. v31: roadmap 35, 22/12/2026: request `ResumeRoom` mở phòng chơi tiếp ván của phòng đã lưu; `SaveGame` lưu được ván của phòng ở máy mở phòng; `SaveInfo.guests`, `RoomView.awaits`; `ClockView.waits_ms`, đồng hồ đứng lại khi người tới lượt mất mạng; `Hint.chance`; lý do hòa `material`; ván lưu `version` 8 (`room`, `prepared.legacy_rules`), PGN `Edition` 35; bàn `kingdoms` nhận bộ quân và cấm quân cho ba người; các quân lục giác mới chỉ là dữ liệu. v30: roadmap 34, 22/12/2026: `ModeInfo` thêm `arranges`, `front`, `ranks`, `tiles` (`ModeTile`), `portals`, `includes`; `ModeInfo.clashes` đổi từ id thành `ModeClash { id, reason, reason_en }`; `NewGame`, `OpenRoom` từ chối hai phần triệt tiêu nhau; ván lưu `version` 7 (`prepared.legacy_maps`), header PGN `Edition`; bản đồ của ván ghép và của `[scatter]` không còn đối xứng; các cách chơi `ranks3` … `ranks7`, `front` chỉ là dữ liệu. v29: roadmap 33, 22/12/2026: `PlayerView.lineups`, id các cách xếp quân đã chọn (Đen trước), có cả trong sương để bot dựng lại thế đầu; ở ván có gì bị che mà tính điểm quân còn lại (janggi ghép sương, mai phục), `PlayerView.points` rỗng tới khi hết ván; ván lưu `version` 6 (`prepared.legacy_lineups`); cách chơi `river`, `gates`, bàn `kingdoms`, biến thể `scattered`, `scattered-fog` (bản đồ theo seed của `NewGame`) chỉ là dữ liệu. v28: roadmap 32, 22/12/2026: `VariantInfo.fischer_castling`, khi có thì nước nhập thành có `to` là **ô của Xe** (Vua dừng ở ô khác); `Snapshot.analysis`, `AnalyzeGame` và bàn phân tích mở cho ván mấy người cũng được; `ImportGame` nhận nhập thành Chess960 và WXF có từ ba Tốt cùng cột. v27: roadmap 31, 22/12/2026, khách mang bộ quân riêng và cấm quân trong phòng: `OpenRoom` thêm `own_armies`, `ban_turns`; request `BringArmy`, `RoomBan` (khách được gửi); `RoomView.prepare` (`RoomPrepare`), `RoomPerson.ready`; `JoinRoom`, `StartRoom`, `Rematch` có thể trả phòng đang chuẩn bị thay vì ván. v26: roadmap 30, 22/12/2026: `PlayerView.earlier_points`, điểm hai bên mang từ lượt đi ở lượt về của trận hai lượt, cho bot; bàn `commander` và các cách chơi trên đó chỉ là dữ liệu. v25: roadmap 29, 22/12/2026: `WinCondition` thêm `lose_all` (cờ ăn hết để thắng), lý do thắng `gave_away`; cách chơi `giveaway` và biến thể `antichess` chỉ là dữ liệu. v24: roadmap 28, 22/12/2026, chuẩn bị ván và câu đố: `prepare` trong `NewGame`, `OpenRoom` (`Preparation`); request `PreviewGame`, `GetArmyRules`, `DrawArmy`, `DraftBan`, `Explain`, `GameStart`, `ListPuzzles`, `GetPuzzle`, `PuzzleMove`, `PuzzleHint`, `GetFen`, `Say`; sự kiện `Said`; `BoardInfo.base`; header PGN `Prepare`; ván lưu `version` 4. v23: roadmap 27, 22/12/2026, trận hai lượt đi – về của Tổng lực: `NewGame.series`, `OpenRoom.series`, `Snapshot.series` (`SeriesView`), `RoomView.series`, `VariantSummary.points`, `Rematch` dùng được cho ván ở máy này; `Preview.carried`. v22: roadmap 26, 22/12/2026: hành động `arrange`; `PlayerView` thêm `arranging`, `passed`; `VariantInfo.lineups` (`LineupInfo`); `PerpetualInfo` thêm `times`, `by_sight`; `PointsInfo` thêm `counts`, `second_tenths`; `Snapshot.lineups`; header PGN `Lineups`. v21: roadmap 24, 21/12/2026, các luật để lại: hành động `pass`; `PlayerView` thêm `portals`, `facing`; `Continuation.again`; `VariantInfo` thêm `repetition`, `perpetual`, `trade`, `promotes_on_entry`, `pass`, `bikjang`, `portal_cycle`; `RuleInfo` thêm `again`, `shuns`; `TileInfo` thêm `fatal`, `trodden_to`, `crumbles_to`; lý do thắng `perpetual_check`, `perpetual_chase`, lý do hòa `bikjang`, `passes`; `symbol` của quân có thể là chữ có dấu (`É`). v20: roadmap 25, 21/12/2026, Cờ Tư Lệnh: `Move.unit` nêu được hai quân đi cùng nhau (`air_force+tank`); `PlayerView.points`; `VariantInfo.points` (`PointsInfo`); lý do thắng `points`. v19: roadmap 24, 21/12/2026, nhiều người trong một ván: `NewGame` thêm `people`, `bots`; `TakeSeat`; `OpenRoom.guests`, `StartRoom`, `RemoveGuest`; `Joined.game` thành tùy chọn; `RoomView` có `people`, `free` thay `opponent`, `rematch_*`; `ClockView.left_ms` thay `white_ms`, `black_ms`; `Snapshot.takeback_offer` thành `OfferInfo`; `SaveInfo.people`. v18: roadmap 23, 21/12/2026, Cờ Tư Lệnh: `Move.unit`, hành động `fire`; `PlayerView` thêm `carried`, `shot_down`; `Continuation` thêm `deploy`, `spent`; `PieceInfo` thêm `carries`, `carries_tags`, `flak`, `airborne`, `hero`; `RuleInfo` thêm `remote`, `targets`, `blocked_by`; `VariantInfo.losses`; lý do thắng `group_lost`. v17: roadmap 22, 20/12/2026: hành động `drop`; `PlayerView` thêm `hand`, `opponent_hand`, `promoted`, `count`; `Continuation.struck`; `VariantInfo` thêm `drops`, `benedict`, `max_capture`, `counting`; `WinCondition` thêm `capture_all`; lý do thắng `all_captured`, lý do hòa `counting`; hai cách chơi `drops`, `benedict` chỉ là dữ liệu. v16: roadmap 21, 18/12/2026: `PieceInfo` thêm `approaches`, `coordinates`, `pushes`, `cloaks`; `Copies` thêm `victims`; `RuleInfo.multi`; `VariantInfo` thêm `andernach`, `circe`, `moves_by_side`, `progressive`, `checks_to_win`; `PlayerView.checks`; `ModeInfo.clashes`; lý do thắng `checks`; các chế độ mới chỉ là dữ liệu (`ListModes` có thêm loại cờ `legion` và 4 cách chơi). v15: roadmap 20, 18/12/2026: `PieceInfo` thêm `stealth`, `withdraws`, `pinches`, `paralyzes`, `guards`, `converts`, `perishes`; `VariantInfo` thêm `stalemate_loses`, `extinction`, `moves_per_turn`, `rifle`; `Continuation.any_piece`; lý do thắng `stalemate`, `extinction`; các chế độ mới chỉ là dữ liệu (`ListModes` có thêm loại cờ `arcane` và 7 cách chơi). v14: roadmap 17, 18, 19, 17–18/12/2026: `Snapshot.draw_offer` đổi từ `Color` thành `DrawOfferInfo { by, agreed }` (đề nghị hòa khi hơn hai người); `Snapshot.takeback_offer`, `Snapshot.analysis`; `DeclineTakeback` và `Takeback` trong phòng; `AnalyzeGame`, `AnalysisStart`, `AnalysisMove`, `AnalysisUndo`, `AnalysisBest`, `AnalysisStop`, response `Analysis`, `Sandbox`, `Best`; `ImportGame`; `ModeInfo.layer` và chế độ ghép `army+rule+…`; `Geometry` thêm `kingdoms`, `VariantInfo.annex`. v13: roadmap 16, 17/12/2026: những gì một game cờ thường có: `MakeMove.hold_bots`, `PlayBots`, `OfferDraw`, `DeclineDraw`, `Takeback`, `Hint`, `GetPosition`; response `Position`, `Hint`; `Snapshot.draw_offer`; lý do hòa `agreement`. v12: roadmap 15, 17/12/2026: nhiều người chơi và bàn nhiều hình: `Color` thêm `Red`, `Blue`, `Green`, `Yellow`; `Snapshot.players` thay `white`/`black`, `PlayerInfo.color`; `PlayerView.out`; `VariantInfo.players`, `geometry`, `frames`; `VariantSummary.players`, `geometry`; `ZoneInfo.squares` thay `white`/`black`; `ModeInfo.boards`; `BoardInfo.shape`, `players`; `OpenRoom.bot`, `level`; lý do thắng `adjudicated`. v11: roadmap 13, 16/12/2026: thư viện quân và hướng dẫn: `ListPieces`, `PieceSheet`, `ListTiles`, `PreviewVariant`; `PieceInfo` thêm `icon`, `moves`, `promotes_to`, `promotes_in`, `castling`, `castle_partner`, `en_passant`; roadmap 14 cùng đợt, trước khi v11 được commit: `ListModes`, `mode` và `board` trong `NewGame`, `OpenRoom` và file lưu, mức 6. v10: roadmap 10 và 11, 16/12/2026: các field hiệu ứng trong `TileInfo`, `Portal.one_way`, `VariantInfo.goal` và `atomic`, `PieceInfo.leaves_tile`, lý do thắng `goal`; roadmap 12 cùng ngày, trước khi v10 được commit: `VariantInfo.forced_capture` và `chain_captures`, `Continuation.chain`)

Lịch sử: 11 = roadmap 13 và 14 (thư viện, hướng dẫn, chế độ chơi); 10 = roadmap 10, 11, 12; 1 = bootstrap; 2 = roadmap 01 (`checkmate`, `in_check`, lý do thắng/hòa mới); 3 = roadmap 09 (`Move.action`, `ViewCell.hidden`, `collision`, `max_hidden`, `detect`); 4 = roadmap 08 (`tiles`, `next_terrain_change`, `my_last_landing`, bản đồ trong `VariantInfo`, `glyph`/`family`/`tags` của quân, cỡ bàn trong `VariantSummary`); 5 = roadmap 02 (`unmoved`, `en_passant`, `halfmove_clock`); 6 = roadmap 04 (`continuation` và `copying` trong `PlayerView`, các field kỹ năng trong `PieceInfo`, `explodes` trong `TileInfo`, hành động `stop`); 7 = roadmap 03 (`lost`); 8 = roadmap 06 và 07 (`Snapshot` thay cho view trần, danh sách nước, đồng hồ, độ khó, lưu ván, phòng online, sự kiện, `peer`, tên tiếng Anh); 9 = quân hầm ngục (`Continuation.may_stop`, các field kỹ năng mới trong `PieceInfo`, `broken_by` trong `TileInfo`).

Giao thức là hợp đồng giữa `chess-host` (Rust) và app (TypeScript). Type ở hai phía sinh từ cùng một nguồn: các struct Rust trong `crates/host/src/protocol.rs` và `chess-core`, xuất sang `app/src/shared/protocol/` bằng ts-rs.

## Truyền tải

- Mỗi dòng một JSON. Client gửi `RequestEnvelope { id: u32, req, peer?: u32 }`, host trả `ResponseEnvelope { id, res, peer? }` với cùng `id` và cùng `peer`.
- Host xử lý tuần tự, mỗi request đúng một response. Sau response, host có thể ghi thêm vài dòng **sự kiện** `EventEnvelope { event, peer? }` (không có `id`): báo cho người chơi kia những gì vừa đổi (mục "Sự kiện").
- `peer` chỉ có trong phòng online: số của khách mà dòng đó đến từ hoặc đi tới. Giao diện của máy này không bao giờ đặt `peer`; chỉ process main của Electron đặt nó lên dòng của khách, nên khách không giả được người khác (mục "Chơi online"). Dòng ra không có `peer` là cho giao diện của máy này.
- Log ghi ra **stderr**; stdout chỉ dành cho JSON.
- Client đánh `id` từ 1. `id = 0` dành riêng cho dòng hỏng.
- Dòng không đọc được thì host trả `Error` với `id` lấy được từ dòng đó, hoặc 0 nếu không lấy được. Host không thoát và không panic.
- Khi stdin đóng (EOF), host thoát với code 0. Nhờ vậy host không sống sót khi Electron chết.
- Dòng trống bị bỏ qua.

## Request và response

| Request (`type`) | Response (`type`) | Ghi chú |
|---|---|---|
| `Hello` | `Hello { protocol, version }` | UI gọi đầu tiên. `protocol` khác hằng `PROTOCOL_VERSION` phía TS thì UI báo "host cũ, cần build lại" và không cho chơi. Khách online cũng gọi nó: hai máy khác phiên bản thì khách báo lỗi và không vào phòng |
| `ListVariants` | `Variants { variants: VariantSummary[] }` | Theo thứ tự `id`; giao diện tự nhóm theo cỡ bàn |
| `ListBrains` | `Brains { brains: BrainInfo[] }` | `fsf` chỉ có khi host tìm thấy Fairy-Stockfish; `stockfish` (cờ vua, 27/12/2026) rồi `pikafish` (v40) đứng cuối và chỉ có khi người chơi đã cài chúng; `variants` của `stockfish` có cả id của ván ghép là cờ vua (`classic-square-8`, `classic_shuffle-square-8`). App hỏi lại sau khi cài hay gỡ, không phải mở lại host |
| `ListModes` | `Modes { modes: ModeInfo[], boards: BoardInfo[] }` | Roadmap 14, 18: các loại cờ (`layer = "army"`) trước, rồi các cách chơi (`layer = "rule"`), mỗi lớp theo `order`; bàn theo số người, hình, diện tích (mục "Chế độ chơi và bàn" của [rules/game.md](rules/game.md)). `ModeInfo.boards` là id các bàn phần đó chơi được; một tổ hợp chơi được trên giao của các phần |
| `ListPieces` | `Pieces { pieces: PieceEntry[] }` | Thư viện quân (roadmap 13): mọi quân của catalog, theo thứ tự file. `PieceEntry = { card: PieceCard, variants: string[] }`, `variants` là id các biến thể có quân đó |
| `PieceSheet { id }` | `Sheet { sheet: PieceSheet }` | Trang của một quân: thẻ và sơ đồ nước đi. Quân lạ → `Error` "unknown piece '…'" |
| `ListTiles` | `Tiles { tiles: TileInfo[] }` | Mọi loại ô của catalog, cho màn Hướng dẫn (không có ô thường) |
| `PreviewVariant { variant }` | `Preview { info: VariantInfo, cells: ViewCell[], tiles: u8[], carried: Carried[], facedown?: Square[] }` | Thế ban đầu và bản đồ ban đầu của một biến thể, cho trang bản đồ của Hướng dẫn. `carried` (v23): quân được chở ngay từ đầu, như `PlayerView.carried`. `facedown` (v37): các ô có quân úp lúc bắt đầu; vắng ở ván không có cờ úp. Không có `Fog` và không quân nào `hidden`: thế ban đầu giống nhau ở mọi ván của biến thể và đã công khai trong file dữ liệu. Biến thể lạ → `Error` |
| `PreviewGame { mode, board, seed, prepare? }` | `Preview { … }` | v24: ván mà `NewGame` sẽ mở với cùng lựa chọn, để vẽ bàn trống lúc xếp quân và kiểm bộ quân hay thế cờ trước khi vào ván. Sai luật → `Error` như `NewGame` |
| `GetArmyRules { mode, board, budget? }` | `ArmyRules { rules: ArmyRules }` | v24: luật xếp quân của ván đó ([rules/prepare.md](rules/prepare.md)): mức điểm, ô, quân được chọn kèm giá và số con, quân cấm được, quân đặt được vào thế cờ (`placeable`). `budget` là phần trăm, 50 tới 200, vắng = 100. `builds = false`: ván tự bốc hay xáo quân, chỉ cấm được |
| `DrawArmy { mode, board, budget?, bans, seed }` | `Army { army: ArmySlot[] }` | v24: một bộ quân bốc ngẫu nhiên đúng luật, không có quân bị cấm. Cùng seed cùng bộ |
| `DraftBan { mode, board, budget?, bans, seed }` | `Ban { piece? }` | v24: quân bot cấm tiếp, biết danh sách quân và các quân đã cấm (`bans`), không biết bộ quân của người chơi. Không còn gì để cấm → không có `piece` |
| `NewGame { variant, mode?, board?, human: Color, bot, seed: u32, level?, clock?, people?: Color[], bots?: BotSeat[], prepare? }` | `Game { info: VariantInfo, game: Snapshot }` | Thay cho ván hay phòng đang có (khách của phòng cũ nhận `Closed`). Người cầm Đen thì bot đi trước. Seed bot = trộn seed u32 sang u64. Có `mode` và `board` thì host ghép biến thể từ chúng và `seed` (`variant` bỏ qua, giao diện gửi chuỗi rỗng). `mode` là một hay nhiều loại cờ (v19: `classic+eastern`, chơi chung một ván) rồi các cách chơi nối bằng `+` (v14, roadmap 18: `custom+fog+terrain`; thứ tự tùy ý, host xếp lại; thiếu loại cờ thì dùng loại cờ đầu tiên; `chaos` cũ vẫn đọc được: các phần đó nhưng 20% địa hình như ván lưu cũ); `info.id` là các phần nối bằng `_` rồi `-<board>` (`custom_fog_terrain-square-10`). Một phần hai lần, hai phần đụng nhau, phần lạ → `Error`; chỉ có một trong hai → `Error` "mode and board go together…". `level` 1..6, mặc định 4 (bot không có cấp thì bỏ qua mức 1..5); **mức 6 thay bot đã chọn bằng bot mạnh nhất** ([rules/bots.md](rules/bots.md#mức-6-bất-công)), `PlayerInfo` của nó ghi `alphabeta` hoặc `fsf` cấp 6. `clock` vắng = không tính giờ. Biến thể, chế độ, bàn, bot, cấp hay thời gian lạ, hoặc bot không chơi biến thể đó → `Error`, ván đang chơi được giữ nguyên. **Hơn hai người** (roadmap 15): `human` là một màu của ván (màu không chơi → `Error`); bot đi tới khi tới lượt một người. **`people`** (v19): mọi màu do người ở máy này cầm, có cả `human` (thiếu `human`, màu lặp hay lạ → `Error`); vắng = chỉ `human`. Các ghế còn lại là bot: `bots` nói bot và cấp của từng ghế (ghế lạ, ghế của người, ghế nêu hai lần → `Error`), ghế không nêu thì theo `bot`, `level`. Không ghế nào là bot cũng được. `clock` dùng được với mọi số người v38: `people: []` cùng `bots` đủ ghế là ván chỉ có bot: người ngồi trước máy chỉ xem (`human` là phía đang nhìn, đổi bằng `TakeSeat`), snapshot không có nước hợp lệ nào, trong sương thì thấy đúng những gì phía đó thấy |
| `TakeSeat { color }` | `View { game }` | v19, chỉ ván có nhiều người ở máy này: người cầm `color` ngồi vào màn hình, từ đây mọi response là của người đó. Ván có gì bị che (sương, mai phục, rừng): chỉ **người tới lượt** được ngồi vào, và host không tự đổi người sau mỗi lượt; sau khi đi, `perspective` vẫn là người vừa đi cho tới khi giao diện gửi `TakeSeat` (màn che ở giữa). Ván lộ hết: host tự chuyển sang người tới lượt sau mỗi lượt, và `TakeSeat` cho phép ngồi ghế nào của người cũng được. Ghế của bot, màu lạ, trong phòng → `Error` |
| `MakeMove { mv, hold_bots? }` | `View { game }` | Ván ở máy này: đi nước của người đang ngồi (`perspective`); bot đi xong cả lượt (kể cả lượt nhiều nước) mới trả lời. Lượt của người chưa xong (`view.continuation`) thì bot chưa đi. **`hold_bots: true`** (v13): host chỉ đi nước của người rồi trả lời ngay, bot chưa đi (đồng hồ của bot đã chạy); giao diện gửi tiếp `PlayBots`, để nước của người hiện lên (kèm tiếng) trong lúc bot nghĩ. Trong phòng `hold_bots` không có tác dụng. Nước sai → `Error`, ván không đổi. Ván đã kết thúc → `Error`. Trong phòng: người kia nhận sự kiện `View` khi lượt của mình xong |
| `PlayBots` | `View { game }` | v13, chỉ ván đấu bot: các bot đi tới khi tới lượt người hoặc ván kết thúc (không có gì để đi thì trả view như `GetView`). Ván chỉ có bot (v38): mỗi `PlayBots` là **một lượt** của bot tới lượt. Trong phòng → `Error` "the bots of a room answer at once" |
| `Pause { paused }` | `View { game }` | v38, chỉ ván ở máy này có đồng hồ: dừng đồng hồ hay cho chạy tiếp. Đang dừng thì mọi nước đi, kể cả `PlayBots`, trả `Error` |
| `OfferDraw` | `View { game }` | v13; v14 mọi số người. Ván hòa (`agreement`) khi **mọi người còn trong ván** đồng ý. **Đấu bot**: mọi bot trả lời ngay theo view của nó ([rules/bots.md](rules/bots.md), mục "Đề nghị hòa"); một bot từ chối là lời đề nghị mất, view không đổi gì. **Phòng**: lời đề nghị đứng ở `Snapshot.draw_offer` (người kia nhận sự kiện `View`); người kia gửi `OfferDraw` là đồng ý (ghi vào `agreed`; đủ mọi người thì hòa), `DeclineDraw` là từ chối, người chưa đồng ý mà đi một nước là từ chối ngầm (người đã đồng ý đi nước thì lời đề nghị vẫn đứng). Mỗi người một lời đề nghị mỗi lượt của mình: gửi lại khi chưa đi nước nào → `Error` "you already offered a draw…"; lời đề nghị của mình đang chờ hay mình đã đồng ý rồi → `Error`. Ván đã kết thúc → `Error` |
| `DeclineDraw` | `View { game }` | v13: từ chối lời đề nghị hòa của người kia, trong phòng (những người kia nhận sự kiện `View`) hoặc giữa những người cùng máy (v19). Không có lời đề nghị → `Error`. Ván chỉ có một người và bot → `Error` (bot trả lời ngay, không có gì để từ chối) |
| `Takeback` | `View { game }` | v13. **Ván ở máy này**: bỏ lượt cuối của một người cùng mọi nước bot đi sau nó (kể cả khi ván đã kết thúc bằng đầu hàng hay luật hòa). Host chơi lại ván từ đầu tới đó như khi nạp ván lưu (bot nhớ lại qua `observe`), đồng hồ giữ thời gian đang có. Nhiều người cùng máy (v19): chỉ khi ván không che gì. **Phòng** (v14, roadmap 17; v19 mọi số người): là **xin đi lại**; lời xin đứng ở `Snapshot.takeback_offer` (những người kia nhận sự kiện `View`); người khác gửi `Takeback` là đồng ý (ghi vào `agreed`; đủ mọi người còn trong ván thì ván dựng lại tới trước lượt cuối của người xin, bot của phòng tạo lại cùng seed), `DeclineTakeback` là từ chối, có ai đi một lượt là từ chối ngầm. Mỗi lượt của mình xin một lần ("you already asked…"); ván đã kết thúc → `Error`. Chưa đi nước nào → `Error`; ván thua vì hết giờ → `Error` |
| `DeclineTakeback` | `View { game }` | v14, chỉ trong phòng: từ chối lời xin đi lại của người khác. Không có lời xin → `Error`; ván ở máy này → `Error` |
| `AnalyzeGame { from: u32, count: u32 }` | `Analysis { turns: TurnAnalysis[], total: u32, by: string }` | v14 (roadmap 17): chấm `count` lượt từ lượt `from` (1 là lượt đầu) của danh sách nước; `total` là số lượt đã xong. Mỗi thế được tìm kiếm trên **bàn thật** với giới hạn nút (cùng ván cùng kết quả, host nhớ thế đã chấm). `by` (v34) là máy chấm: `fsf` (Fairy-Stockfish, 80 000 nút, khi nó chơi được biến thể) hoặc `alphabeta` (40 000 nút). Chỉ khi `Snapshot.analysis` (ván đã kết thúc, hoặc ván đấu bot không sương, không mai phục) nếu không → `Error`. Hơn hai người (v28): điểm là phần hơn của người đi so với trung bình các đối thủ. Giao diện hỏi từng đợt vài lượt để hiện tiến độ. Khách được gửi |
| `AnalysisStart { turn: u32 }` | `Sandbox { sandbox: SandboxView }` | v14: mở **bàn phân tích** của người gửi từ thế sau `turn` lượt (0 = thế ban đầu), thay bàn đang mở. Bàn lộ hết, nước hợp lệ của bên tới lượt (đi được cho cả hai bên). Cùng điều kiện như `AnalyzeGame`. Ván thật không đổi. Khách được gửi |
| `AnalysisMove { mv }` | `Sandbox { sandbox }` | v14: đi `mv` trên bàn phân tích. Nước sai hay chưa mở bàn → `Error` |
| `AnalysisUndo` | `Sandbox { sandbox }` | v14: lùi một nước trên bàn phân tích. Chưa có nước nào → `Error` |
| `AnalysisBest` | `Best { mv?: Move, notation?: string, score: i32 }` | v14: nước máy chấm (v34: `fsf` khi có, như `AnalyzeGame`) chọn ở thế đang thử và điểm (theo bên tới lượt, centipawn; ±10000 là thắng/thua). Hết nước → không có `mv` |
| `AnalysisStop` | `Done` | v14: đóng bàn phân tích |
| `ImportGame { text, human?: Color, bot, seed: u32, level }` | `Game { info, game }` | v14 (roadmap 17): mở ván từ **FEN** (dòng đầu là các hàng quân `…/…`) hoặc **PGN** (header tùy chọn). PGN chép từ Fog Chess có `VariantId`, và với ván của chế độ thêm `Mode`, `Board`, `Seed`: mở lại đúng biến thể, bàn, seed; từ v30 thêm `Edition` (số roadmap lúc chép, nay là 40: từ 34 bản đồ ở chỗ ngẫu nhiên, từ 35 có luật hòa vì không đủ quân và luật mới của bàn lục giác, từ 38 biển của Cờ Tư Lệnh ở bên phải Trắng, từ 39 bộ quân bốc theo seed không ăn được Vua ngay nước đầu, từ 40 quân có cách riêng được bốc trên bàn Cờ Tư Lệnh; thiếu hay cũ hơn thì cách cũ được thử trước, riêng biển thì PGN thiếu `Edition` thử bàn mới trước); header `Variant` (id hoặc tên) và `FEN` cũng được đọc; không nói biến thể thì là `standard`. Nước so với danh sách nước hợp lệ theo cách danh sách nước viết (chấp nhận `0-0`, `e8Q`, dấu `+ # ! ?`, phân biệt thừa); nước "?" (bị che) → `Error` nêu nước thứ mấy. Roadmap 29, ván của chương trình khác (không đổi kiểu, giao thức giữ v25): header `Variant` hay `Game` nhận cả tên biến thể của chương trình khác ("Chinese Chess", "King of the Hill", "Losing chess"…); FEN có chữ quân lạ (`h`, `e` của cờ tướng) hay quyền nhập thành kiểu Shredder (`HAha`) được đổi sang FEN của biến thể; nước viết bằng ô (`e2e4`, `g1f3`, `f1-c4`) và ký hiệu WXF của cờ tướng (`C2.5`, `+R.2`) được nhận; v28: thế Chess960 nhập thành theo luật Chess960 (`info.fischer_castling`); WXF đánh số Tốt khi có từ ba con cùng cột (`35+1`). Thành ván đấu bot `bot` mức `level`, người cầm `human`, vắng thì bên tới lượt; bot đi nếu tới lượt nó. Thay ván đang có như `NewGame` |
| `Hint` | `Hint { mv: Move, chance?: u32, others: HintLine[] }` | v13, chỉ ván đấu bot, khi tới lượt người: nước một bot `alphabeta` 1 giây chọn cho người, **chỉ từ view của người** (trong sương nó xem lại các view người đã nhận để nhớ quân địch đã thấy). `mv` là một nước trong `view.legal_moves`. `chance` (v31): đi nước đó thì khả năng thắng bao nhiêu phần trăm (hòa tính một nửa), cũng chỉ từ những gì người đó thấy; vắng khi bot không có ý kiến (chỉ một nước hợp lệ, hơn hai người trong sương). `others` (v33): tối đa hai nước khác gần tốt bằng (`HintLine = { mv, chance? }`, thua nước tốt nhất không quá 20 phần trăm), tốt trước kém sau, cũng chỉ từ view của người; rỗng khi không có, hay ván hơn hai người. Không tới lượt, ván đã kết thúc, trong phòng → `Error` |
| `CallPartner { wants: string[], keep: string[] }` | `View { game }` | v41, chỉ ở ván hai đội: nói với đồng đội từ giờ mình cần quân nào trong tay (`wants`) và xin họ đừng để mất quân nào (`keep`); id loại quân, trừ Vua. Thay cho lời trước đó, hai danh sách rỗng là rút lại. Chỉ đồng đội được báo (sự kiện `View`). Ván thường, ván đã xong, id lạ → `Error` |
| `GetPosition { turn: u32 }` | `Position { turn, view: PlayerView }` | v13: thế cờ sau `turn` lượt đầu của `Snapshot.moves` (0 = thế ban đầu), cho việc xem lại ván. Khi ván đang chơi: đúng view người hỏi đã nhận ở cuối lượt đó (`view_for`), bỏ `legal_moves` và `continuation`; khi ván đã kết thúc: bàn thật, không sương (`revealed_view`). `turn` lớn hơn số lượt trong danh sách → `Error`. Khách được gửi |
| `Resign` | `View { game }` | Người gửi đầu hàng (nhiều người cùng máy: người đang ngồi). Ván đã kết thúc → `Error`. Hơn hai người: người gửi bị loại, ván đi tiếp giữa những người còn lại; không còn người thật nào thì host phân xử (`adjudicated`) |
| `GetView` | `View { game }` | Dùng được cả khi ván đã kết thúc. Host xét hết giờ ở đây: giao diện gửi nó khi đồng hồ nó tự đếm chạm 0 |
| `SaveGame { name }` | `Saved { save: SaveInfo }` | Ván ở máy này, hoặc (v31) ván của phòng do máy này mở. Tên rỗng thì lấy tên biến thể; dài quá 80 ký tự thì cắt. Khách gửi → `Error` |
| `ListSaves` | `Saves { saves: SaveInfo[], current?: SaveInfo }` | Mới nhất trước. `current` (v38) là ván dở host tự lưu, không nằm trong `saves`: `LoadGame` nó để chơi tiếp, `DeleteSave` để bỏ. File hỏng hay của phiên bản mới hơn bị bỏ qua (ghi ra stderr) |
| `LoadGame { file }` | `Game { info, game }` | Chơi lại mọi nước từ đầu rồi thay cho ván đang có. `file` là `SaveInfo.file`; tên khác dạng `[A-Za-z0-9_-]+.json` → `Error`. Ván của phòng (`SaveInfo.guests` không rỗng) chưa xong → `Error`: mở nó ở đây là thấy bàn của cả hai bên; ván đã xong thì mở ra xem lại được |
| `ResumeRoom { file, name }` | `Room { room: RoomView }` | v31: mở **phòng mới** để chơi tiếp một ván của phòng đã lưu, thay cho ván hay phòng đang có. `name` là tên chủ phòng. Khách vào bằng `JoinRoom` như mọi phòng: tên trùng một khách của ván cũ (không phân biệt hoa thường) thì được ghế của khách đó, không thì ghế trống đầu tiên. Đủ khách thì ván chạy tiếp (`Joined` có `game`, chủ phòng nhận sự kiện `Game`); `StartRoom` thì bot ngồi vào ghế còn trống. Ván đã xong hay ván ở máy này → `Error`. Khách không được gửi |
| `DeleteSave { file }` | `Saves { saves, current? }` | Danh sách sau khi xóa |
| `OpenRoom { variant, mode?, board?, color?, clock?, name, bot?, level?, guests?, series?, prepare?, own_armies?, ban_turns?, odds? }` | `Room { room: RoomView }` | Mở phòng online trên host này, thay cho ván hay phòng đang có. `odds` (v39, `RoomOdds`): một trong hai người chấp người kia quân, thời gian hay cả hai, ở mọi ván của phòng ([rules/prepare.md](rules/prepare.md#chấp-trong-phòng)); `clock.odds` và `prepare.handicap` trong phòng → `Error`. `own_armies: true`, `ban_turns: n` (v27, cần `mode` + `board`, không đi với `prepare.position`, `prepare.bans` hay bàn lục giác; bàn `commander` từ v29, chỉ với quân Cờ Tư Lệnh; bàn `kingdoms` từ v31): trước mỗi trận mọi người cấm `n` quân theo lượt và khách tự mang bộ quân ([rules/prepare.md](rules/prepare.md#trong-phòng-online)); `ban_turns` tối đa 5, và số người × `ban_turns` không quá `max_bans`. `series: true` (v23): phòng đánh trận hai lượt, điều kiện như ở `NewGame`. `color` của chủ phòng; vắng thì bốc thăm. `mode` + `board` như ở `NewGame`, seed ghép do host bốc. **`guests`** (v19): phòng cho mấy khách, từ 1 tới số người của ván trừ 1; vắng = 1. Khách cầm các màu ngay sau chủ phòng theo thứ tự lượt, ghế còn lại là bot `bot` mức `level` (mặc định `alphabeta` mức 3; mức 1..5, không có `fsf`). Ván bắt đầu khi đủ khách, hoặc khi chủ phòng gửi `StartRoom`. `clock` dùng được với mọi số người |
| `StartRoom` | `Game { info, game }` hoặc `Room { room }` | v19, chỉ chủ phòng: bắt đầu với những khách đang có; ghế khách còn trống thành bot (khách nhận sự kiện `Game`, `Room`). Chưa có khách nào, hoặc ván đang chơi → `Error`. Phòng có cấm quân hay bộ quân riêng (v27): trả `Room`, phòng vào phần chuẩn bị |
| `BringArmy { army: ArmySlot[] }` | `Room { room }` hoặc `Game { info, game }` | v27: bộ quân người gửi chơi ở trận sắp tới, viết theo phía Trắng; rỗng = không mang (chơi bộ của chủ phòng, hay quân thường nếu chủ phòng cũng không mang). Chỉ khi phòng đang chuẩn bị (`RoomPrepare.drafting`) và đã cấm xong; khách chỉ khi `own_armies`. Host kiểm như `NewGame` cùng các quân đã cấm; gửi lại được để đổi cho tới khi ván bắt đầu. Người cuối cùng sẵn sàng nhận `Game`, những người khác nhận sự kiện `Game`; trước đó những người khác nhận sự kiện `Room` (chỉ biết ai đã sẵn sàng). Khách được gửi |
| `RoomBan { piece? }` | `Room { room }` hoặc `Game { info, game }` | v27: quân người gửi cấm ở lượt của mình; không có `piece` là bỏ lượt. Sai lượt, quân không cấm được (vua, quân hàng đầu của bộ thường, đã cấm) → `Error`. Bot của phòng cấm ngay khi tới lượt (như `DraftBan`). Khách được gửi |
| `RemoveGuest { color }` | `Room { room }` | v19, chỉ chủ phòng: cho khách cầm `color` ra khỏi phòng (người mất kết nối mà không quay lại). Ván đang dở tính là người đó đầu hàng. Khách đó nhận `Closed`. Màu không phải của khách → `Error` |
| `JoinRoom { name }` | `Joined { token, room, info, game? }` | Chỉ khách (có `peer`). `game` vắng khi phòng còn chờ khách khác (v19), hay khi phòng vào phần chuẩn bị (v27); `info` khi đó là biến thể trơn của cách chơi, không có bộ quân của ai. Phòng đủ khách → `Error` "the room is full"; ván đang chơi → `Error`. Những người khác nhận sự kiện `Room`, và sự kiện `Game` khi ván bắt đầu |
| `Reconnect { token }` | `Joined { … }` | Khách mất kết nối lấy lại ghế bằng `token` của `Joined`; người xem cũng vậy (v33) |
| `WatchRoom { name }` | `Joined { token, room, info, game? }` | v33, chỉ khách: vào **xem**, kể cả khi ván đang chơi (mục "Người xem"). Đã ở trong phòng, hay đủ 8 người xem → `Error`. Người đang xem gửi `JoinRoom` thì ngồi vào ghế trống như khách mới |
| `WatchFrom { color }` | `View { game }` | v33, chỉ người xem: nhìn từ phía người chơi `color` |
| `ShowWatchers { shown }` | `Room { room }` | v33, người chơi: cho (hay thôi cho) người xem thấy đúng những gì mình thấy, ở ván có gì bị che. Mặc định là không |
| `RemoveWatcher { id }` | `Room { room }` | v33, chỉ chủ phòng: cho một người xem ra khỏi phòng; người đó nhận `Closed` |
| `Rematch` | `Room { room }` hoặc `Game { info, game }` | Sau khi ván kết thúc. Ván ở máy này (v23): chỉ khi lượt đi của trận hai lượt vừa xong, mở lượt về với màu đã đổi; các ván khác → `Error`. Phần dưới đây là của phòng. Khi **mọi người trong phòng** đã xin thì ván mới bắt đầu, mỗi người dịch một màu theo thứ tự lượt (hai người là đổi màu cho nhau): người xin cuối nhận `Game`, những người kia nhận sự kiện `Game`. Trước đó người xin nhận `Room`, những người kia nhận sự kiện `Room`. Phòng có cấm quân hay bộ quân riêng (v27): một trận mới vào phần chuẩn bị (cấm lại, mọi người chốt lại bộ quân) và trả `Room`; lượt về của trận hai lượt giữ nguyên quân cấm và bộ quân |
| `Explain { from, to? }` | `Explained { obstacle?: Obstacle }` | v24: vì sao quân của người hỏi ở `from` không tới được `to`; không có `to` thì vì sao nó không có nước nào. Tính từ những gì người đó thấy ([rules/prepare.md](rules/prepare.md#vì-sao-nước-này-không-đi-được-explain)). Nước hợp lệ, hoặc quân không đi kiểu đó → không có `obstacle`. Khách được gửi |
| `GameStart` | `Preview { … }` | v24: thế ban đầu của ván đang có. Bộ quân lúc đầu là công khai kể cả trong sương; quân bốc được cũng vậy. Khách được gửi |
| `GetFen { turn? }` | `Fen { fen }` | v24: thế sau `turn` lượt (vắng = hiện tại) viết thành FEN. Cùng điều kiện như `AnalyzeGame`. Khách được gửi |
| `ListPuzzles` | `Puzzles { sets: PuzzleSet[] }` | v24: số câu đố của từng biến thể, nhiều nhất trước |
| `GetPuzzle { variant?, rating?, gain?, theme?, skip?, seed }` | `Puzzle { info, puzzle: PuzzleView }` | v24: một câu đố ([rules/club.md](rules/club.md)), gần `rating` nhất, tránh các id trong `skip` khi còn câu khác. v40: `gain` = chỉ (hay không lấy) câu giành ưu thế; `theme` = chỉ câu có chủ đề đó; không có câu nào hợp → `Error`. Chạy bên cạnh ván đang có, không đụng vào ván |
| `PuzzleMove { mv }` | `PuzzleBoard { puzzle }` | v24: nước đúng thì host đi luôn nước đỡ; nước sai thì rút lại (`state = "wrong"`), được đi lại. Nước không hợp lệ, câu đã giải → `Error` |
| `PuzzleHint` | `Best { mv?, notation?, score }` | v24: nước tiếp theo của lời giải |
| `PuzzleTry { mv }` | `Tried { tried: TriedMove, by }` | v42: nước `mv` ở thế đang giải tốt tới đâu và đối phương đáp gì (`reply`). Câu đố đứng yên. Nước không hợp lệ, câu đã giải → `Error` |
| `ListLessons` | `Lessons { lessons: LessonInfo[] }` | v38: các bài học cho người mới ([rules/club.md](rules/club.md#bài-học)), theo thứ tự dạy |
| `StartLesson { id, step }` | `Lesson { info, lesson: LessonView }` | v38: mở một bài ở bước `step` (tính từ 1). Chạy cạnh ván đang chơi như câu đố |
| `LessonMove { mv }` | `LessonBoard { lesson }` | v38: đi một nước trong bài; nước không làm được việc bài yêu cầu thì bàn trở lại như đầu bước (`state = "wrong"`). Nước không hợp lệ → `Error` |
| `LessonHint` | `Best { mv?, notation?, score }` | v38: một nước giúp làm xong bước |
| `ListOpenings` | `Openings { openings: OpeningInfo[] }` | v40: các khai cuộc có tên ([rules/study.md](rules/study.md)), theo thứ tự file |
| `ListEndgames` | `Endgames { endgames: EndgameInfo[] }` | v40: các thế tàn cuộc theo chủ đề ([rules/club.md](rules/club.md#luyện-tập)), dễ trước trong mỗi chủ đề |
| `Study { at: StudyAt }` | `Study { info, study: StudyView }` | v40: thế cờ sau các nước của `at`, không thuộc ván nào; host không giữ gì. Biến thể có gì bị che, không phải hai người, hay rải bản đồ → `Error` |
| `StudyLines { at, count }` | `Lines { lines: StudyLine[], by }` | v40: tối đa `count` (1 tới 5) nước tốt nhất, tốt nhất trước; `by` như của `Analysis`. Ván đã hết ở thế đó → danh sách rỗng |
| `StudyTry { at, mv }` | `Tried { tried: TriedMove, by }` | v40: `mv` tốt tới đâu so với nước tốt nhất. v42: `reply` = ván đi tiếp thế nào sau `mv` |
| `ReadRecords { text, variant }` | `Records { records: GameRecord[] }` | v40: đọc PGN nhiều ván, có biến phụ, ghi chú, dấu nước; tối đa 200 ván một lần, mỗi ván tối đa 20 000 nước kể cả biến phụ. `variant` dùng cho ván không ghi loại cờ. Ván sai ở một nước thì trả tới nước trước đó, lý do ở `problem` |
| `Say { text }` | `Done` | v24, chỉ trong phòng: nói với mọi người; ai cũng nhận sự kiện `Said`, kể cả người nói. Bỏ ký tự điều khiển, tối đa 200 ký tự, 6 câu mỗi 10 giây một người; quá thì `Error`. Host không giữ câu nào. v33: khi ván đang chơi, câu của người xem chỉ tới những người xem khác |
| `LeaveRoom` | `Done` | Chủ phòng đóng phòng hoặc khách rời phòng. Ván đang dở tính là người rời đầu hàng (người khác nhận sự kiện `View` trước). Khách của phòng bị đóng nhận `Closed`. Khách rời khi ván chưa bắt đầu hay đã xong thì ghế trống lại. Không có phòng thì chủ phòng vẫn nhận `Done` |
| `PeerLeft { peer }` | `Done` | Process main báo khách `peer` mất kết nối. Ghế vẫn giữ cho khách, đồng hồ vẫn chạy; những người còn lại nhận sự kiện `Room` |
| lỗi bất kỳ | `Error { message }` | `MakeMove`, `Resign`, `GetView`, `SaveGame` khi chưa có ván cũng trả `Error` |

Khách online chỉ được gửi `Hello`, `JoinRoom`, `WatchRoom`, `WatchFrom`, `ShowWatchers`, `Reconnect`, `MakeMove`, `Resign`, `GetView`, `OfferDraw`, `DeclineDraw`, `Takeback`, `DeclineTakeback`, `CallPartner`, `GetPosition`, `AnalyzeGame`, `AnalysisStart`, `AnalysisMove`, `AnalysisUndo`, `AnalysisBest`, `AnalysisStop`, `GetFen` (phân tích chỉ mở khi ván đã kết thúc: ván trong phòng không phải ván đấu bot), `Explain`, `GameStart`, `Say`, `BringArmy`, `RoomBan`, `Rematch`, `LeaveRoom`. `Hint`, `PlayBots` chỉ có trong ván đấu bot. Request khác từ khách → `Error` "this request is not allowed for a remote player": khách không xem được danh sách ván đã lưu, không mở ván mới, không bắt đầu phòng, mở lại phòng đã lưu hay cho người khác ra khỏi phòng (`StartRoom`, `ResumeRoom`, `RemoveGuest`, `RemoveWatcher`). Thư viện, hướng dẫn và `ListModes` cũng vậy: máy khách hỏi host của chính nó. Main còn chặn `PeerLeft` từ giao diện của chính máy này.

Host chạy với `--saves <dir>`; không có thì mọi request lưu ván trả `Error`.

## Sự kiện

Host ghi sự kiện khi một người chơi cần biết điều xảy ra mà không do chính họ hỏi. Trong ván đấu bot không có sự kiện nào (bot trả lời trong response của `MakeMove`).

| Sự kiện (`type`) | Khi |
|---|---|
| `View { game: Snapshot }` | Ván đổi do người kia: đối thủ đi xong lượt, đầu hàng, đề nghị, nhận hay từ chối hòa, rời phòng giữa ván, hoặc hết giờ (phát hiện khi một trong hai gửi `GetView`) |
| `Game { info, game }` | Ván mới bắt đầu trong phòng: khách cuối cùng vừa vào, chủ phòng bấm bắt đầu, hoặc mọi người đã xin đấu lại |
| `Room { room: RoomView }` | Phòng đổi: khách vào, mất kết nối, quay lại, rời phòng, hoặc ai đó xin đấu lại |
| `Said { color?, name, text }` | v24: ai đó trong phòng vừa nói (`Say`). Gửi cho mọi người, kể cả người nói. `color` vắng khi người nói là người xem (v33) |
| `Closed { reason }` | Chỉ gửi khách: phòng không còn (chủ phòng đóng, mở ván khác), hoặc chủ phòng cho khách này ra. Kết nối bị cắt ngay sau đó |

Mỗi sự kiện chỉ chứa `Snapshot` làm cho người nhận: chủ phòng không bao giờ nhận view của khách và ngược lại, khách này không nhận view của khách kia. Người xem nhận `View` sau mỗi lượt như người chơi, với view làm riêng cho người xem.

## Các kiểu dữ liệu

```
Color          = "White" | "Black" | "Red" | "Blue" | "Green" | "Yellow"   // thứ tự lượt; Red.. chỉ ở ván hơn hai người
Square         = { file: number, rank: number }        // file 0 = cột a, rank 0 = hàng 1
Move           = { from: Square, to: Square, promotion?: string, action?: string, unit?: string }
                 // promotion = id quân; action = "ambush" | "stop" | "drop" | "pass" | "arrange" | "lift" | "duck" | "flip" (khi đó to = from; v39: flip = lật quân úp trên ô đó; v38: duck = dời con vịt tới ô đó; v36: lift = nhấc hai Tốt địch chặn đầu nhau, nêu ô của con đầu, rồi vẫn phải đi một nước; v22: arrange = xếp quân trước ván, promotion = id cách xếp; v21: pass = bỏ lượt, nêu ô quân royal của mình; v17: drop kèm promotion = quân thả xuống ô đó)
                 //          | "fire" (v18: ăn quân ở to mà không rời from; hành động duy nhất có to khác from)
                 // unit (v18) = id quân đi khi nhiều quân chung ô: quân chở đi một mình, hoặc một quân được chở; vắng = cả nhóm
                 //          (v20) hai quân đi cùng nhau, để lại quân thứ ba: hai id nối bằng "+", quân chở trước ("air_force+tank")
ViewCell       = { type: "Fog" } | { type: "Empty" }
               | { type: "Piece", color: Color, kind: string, hidden: boolean }   // hidden = đang mai phục
Outcome        = { type: "Win", winner: Color, reason: "royal_captured" | "checkmate" | "resignation" | "timeout" | "goal" | "adjudicated"
                                                   | "stalemate" | "extinction"    // v15: hết nước là thua; mất hết quân một loại
                                                   | "checks"         // v16: chiếu đủ số lần (checks_to_win)
                                                   | "all_captured"   // v17: ăn hết quân (win = "capture_all")
                                                   | "gave_away"      // v25: bên thắng mất hết quân hoặc hết nước đi (win = "lose_all")
                                                   | "group_lost"     // v18: bên thua mất hết một nhóm quân ([[losses]])
                                                   | "points"         // v20: hết số lượt (v22: hay ván đáng lẽ hòa), bên thắng nhiều điểm hơn ([points])
                                                   | "perpetual_check" | "perpetual_chase"     // v21: bên thua lặp thế bằng cách chiếu mãi, đuổi mãi
                                                   | "bare_king" }    // v36: bên thua chỉ còn Vua
               | { type: "Draw", reason: "no_moves" | "move_limit" | "fifty_moves" | "repetition" | "agreement"   // agreement: v13
                                    | "counting"     // v17: hết số đếm của makruk
                                    | "bikjang" | "passes"   // v21: bỏ lượt khi hai Tướng đối mặt; hai bên bỏ lượt liền nhau
                                    | "material"     // v31: không bên nào còn đủ quân để chiếu hết
                                    | "bare_kings"    // v36: hai bên chỉ còn Vua
                                    | "both_goals" }   // v38: hai bên cùng tới đích ([goal] reply)
Collision      = { landed: Square, blocker: Square }
PlayerView     = { variant, width, height, perspective: Color, to_move: Color, ply,
                   cells: ViewCell[], in_check: boolean, legal_moves: Move[],
                   tiles: number[], next_terrain_change?: number,   // v21: tính cả lần cổng dời chỗ kế tiếp
                   portals?: Portal[],           // v21: cổng đang ở đâu; vắng khi biến thể không có portal_cycle (dùng VariantInfo.portals)
                   facing: boolean,              // v21: hai quân royal đang đối mặt (chỉ ở biến thể bikjang)
                   my_last_move?: Move, my_last_landing?: Square, collision?: Collision,
                   opponent_last_move?: Move, outcome?: Outcome,
                   unmoved: Square[], en_passant?: EnPassant, halfmove_clock?: number,
                   lost: Square[], continuation?: Continuation, copying?: Copying,
                   out: Color[],    // v12: người đã bị loại (chỉ ván hơn hai người), thứ tự lượt
                   checks: number[],    // v16: số lần Trắng, Đen đã chiếu khi biến thể có checks_to_win (công khai: biến thể đó không có sương); rỗng ở biến thể khác
                   hand: HandPiece[],            // v17: tay quân của mình ([drops]), thứ tự quân của biến thể
                   opponent_hand?: HandPiece[],  // v17: tay đối thủ; vắng khi có gì có thể bị che
                   promoted: Promoted[],         // v17: quân đã phong cấp trong cells; của địch chỉ khi không gì bị che
                   count?: Count,                // v17: số đếm makruk đang chạy
                   carried: Carried[],           // v18: quân đang được chở trên các quân có trong cells; rỗng ở biến thể không có luật chở
                   shot_down?: Square,           // v18: máy bay của mình vừa bị phòng không bắn rơi trên ô này (chỉ chủ máy bay biết)
                   points: number[],             // v20: điểm của Trắng, Đen như perspective biết ([points]); counts = "kept": điểm quân còn lại, chưa cộng second_tenths; rỗng ở biến thể không tính điểm; v29: counts = "kept" khi có gì bị che thì rỗng tới khi hết ván
                   arranging: boolean,           // v22: bên tới lượt đang chọn cách xếp quân; ván chưa bắt đầu
                   passed: boolean,              // v22: đối thủ vừa bỏ lượt, bỏ lượt nữa là hết ván; luôn false khi có gì bị che
                   lineups?: string[],           // v29: id các cách xếp quân đã chọn, Đen trước; công khai cả trong sương; vắng khi chưa ai chọn
                   facedown?: FaceDown,          // v37: quân úp; chỉ có ở ván cờ úp (và cờ nửa bàn, v39)
                   hands?: PlayerHand[],         // v39: tay của cả bốn người theo thứ tự lượt; chỉ ở ván hai đội có thả quân, khi đó opponent_hand vắng
                   earlier_points?: u32[] }      // v26: [Trắng, Đen] của ván này: điểm mang từ các ván trước, chỉ ở ván cuối của trận hai lượt
Carried        = { square: Square, pieces: string[] }   // v18: ai thấy quân chở thì thấy quân nó chở
HandPiece      = { kind: string, count: number }
PlayerHand     = { color: Color, pieces: HandPiece[] }   // v39
FaceDown       = { squares: Square[],         // v37: ô các quân đang úp mà mình thấy; cells ghi quân mà nó đi như
                   real: string[],            // các quân đó thật ra là gì, cùng thứ tự; rỗng tới khi hết ván
                   pools: FaceDownPool[],     // mỗi bên còn trong ván: những quân có thể còn nằm úp, theo những gì mình biết
                   taken: FaceDownPool[] }    // những quân úp chính mình đã ăn; chủ của chúng không được báo
FaceDownPool   = { color: Color, pieces: HandPiece[] }
Promoted       = { square: Square, from: string }   // bị ăn thì về tay địch là quân `from`
Count          = { color: Color, count: number, limit: number, bare: boolean }   // color: bên đang đếm; quá limit thì hòa; bare: bên đó chỉ còn vua
Continuation   = { square: Square, moves_left: number, may_stop: boolean, chain: boolean, any_piece: boolean, struck: Square[], deploy: boolean, spent: string[], again?: Square, duck?: boolean }   // v38: duck = đi quân xong, còn phải dời con vịt. v21: again = quân đang ở giữa hai bước (Lion), ô bước đầu bắt đầu. v18: deploy = các quân chung ô square đang xuống từng quân một; spent = quân còn ở square nhưng đã đi trong lượt này. Lượt của mình chưa xong: quân ở square còn đi được; may_stop = có hành động dừng; chain = đang ăn liên tiếp; any_piece (v15) = nhiều nước mỗi lượt: quân nào cũng đi được nước tiếp, square chỉ là ô nước vừa rồi dừng; struck (v17, max_capture) = ô các quân chuỗi này đã ăn, còn chắn đường tới hết chuỗi
Copying        = { last_enemy?: string, enemy_kinds: string[] }   // thứ quân bắt chước của mình đang mượn; tắc kè (copies = "victims", v16) dùng enemy_kinds: loại quân nó ăn được, mỗi loại theo cách của loại đó
EnPassant      = { target: Square, victim: Square }   // target = ô tốt vừa nhảy qua, victim = ô tốt đang đứng
VariantInfo    = { id, name, width, height, fog, win: "capture_royal" | "checkmate" | "capture_all" | "lose_all",   // capture_all: v17, lose_all: v25
                   players: number, geometry: "square" | "hex" | "kingdoms" | "round", frames: FrameInfo[],   // v12; kingdoms: v14; round: v35
                   max_hidden: number, pieces: PieceInfo[],
                   tiles: TileInfo[], portals: Portal[], zones: ZoneInfo[], events: TerrainEvent[],
                   goal?: GoalInfo,      // vắng = không có luật đích
                   atomic: number,       // bán kính nổ của mỗi lần ăn quân; 0 = không
                   forced_capture: boolean,   // có nước ăn thì phải ăn
                   chain_captures: boolean,   // quân vừa nhảy ăn còn ăn được thì phải ăn tiếp
                   annex: boolean,            // v14: ai bắt quân royal cuối của một người thì nhận quân còn lại của người đó
                   stalemate_loses: boolean,  // v15: hết nước mà không bị chiếu là thua
                   extinction: boolean,       // v15: mất hết quân một loại có từ đầu là thua
                   bare_king: boolean,        // v36: chỉ còn Vua là thua, trừ khi ngay lượt sau gỡ hòa được
                   blocked_pair: string[],    // v36: hai loại Tốt; chặn đầu nhau thì đối thủ được nhấc cả hai; [] khi không có luật này
                   facedown: boolean,         // v37: cờ úp: quân xáo và đặt úp lúc đầu
                   no_checks?: boolean,       // v38 (bốn field này vắng khi không có luật): không nước nào được chiếu
                   kingless?: Color,          // v38: bên không có Vua, thua khi mất hết quân
                   stalemate_wins?: boolean,  // v38: hết nước là thắng
                   duck?: boolean,            // v38: cuối mỗi lượt dời con vịt (loại ô `duck`)
                   covered?: string,          // v39: id quân bìa của cờ nửa bàn; vắng = không
                   quiet_limit?: number,      // v39: hòa sau bấy nhiêu ply không ăn, không lật; vắng = 100
                   partners?: Color[],        // v39: đồng đội của từng người, theo thứ tự lượt; vắng = ai chơi một mình
                   moves_per_turn: number,    // v15: số nước mỗi lượt (1 = thường)
                   rifle: boolean,            // v15: ăn quân mà không di chuyển
                   andernach: boolean,        // v16: quân ăn quân thì đổi phe
                   circe: boolean,            // v16: quân bị ăn sống lại ở ô xuất phát
                   moves_by_side: number[],   // v16: [Trắng, Đen] số nước mỗi lượt từ lượt đầu (cờ Quái vật); rỗng = không
                   progressive: number,       // v16: lượt thứ k có min(k, n) nước; 0 = không
                   checks_to_win: number,     // v16: chiếu đủ n lần thì thắng; 0 = không
                   drops?: DropInfo,          // v17: thả quân; vắng = không
                   benedict: boolean,         // v17: không ăn quân, quân bị tấn công đổi phe
                   max_capture: boolean,      // v17: phải chọn chuỗi ăn nhiều quân nhất
                   counting: number,          // v17: giới hạn đếm nước khi hai bên còn quân (makruk: 64); 0 = không
                   losses: string[][],        // v18: mất hết quân của một nhóm là thua; rỗng = không
                   points?: PointsInfo,       // v20: điểm quyết định ván khi hết số lượt; vắng = không
                   repetition: number,        // v21: thế lặp đủ số lần này thì ván hết; 0 = không đếm
                   perpetual?: PerpetualInfo, // v21: bên ép lặp thế thì thua; vắng = lặp thế là hòa
                   trade?: TradeInfo,         // v21: quân không được đổi lấy nhau (Lion); vắng = không
                   promotes_on_entry: boolean,// v21: chỉ phong cấp khi đi vào vùng hay ăn quân ở đó
                   pass: boolean,             // v21: được bỏ lượt khi không bị chiếu
                   bikjang: boolean,          // v21: hai quân royal đối mặt thì phải tránh, hoặc bỏ lượt để hòa
                   portal_cycle?: PortalCycle,   // v21: cổng dời chỗ theo lịch; vắng = cổng đứng yên
                   lineups: LineupInfo[] }       // v22: các cách xếp quân mỗi bên chọn trước ván; rỗng = không chọn gì
PerpetualInfo  = { chase: boolean, free: string[], times: number, by_sight: boolean }   // chase: đuổi mãi cũng thua; free: id quân được đuổi thoải mái; v22: times = lặp mấy lần, by_sight = xét theo cảnh mỗi người thấy (ván có gì bị che)
LineupInfo     = { id: string, name: string, name_en: string, pieces: string[] }   // v22: pieces = id quân, từ trái sang phải khi người chọn nhìn bàn
TradeInfo      = { piece: string, small: string[] }     // small: ăn quân này trước không đủ để được đổi
PortalCycle    = { every: number, stops: Portal[][] }   // cổng ở stops[(ply / every) mod số chặng]; stops[0] = VariantInfo.portals
PointsInfo     = { values: number[], bonus: number, at_ply: number, counts: "taken" | "kept", second_tenths: number }   // values theo thứ tự pieces; taken: điểm bên kia được khi quân đó mất, kept (v22): điểm mỗi bên có khi quân đó còn; second_tenths (v22): Đen được cộng, tính bằng phần mười; bonus cho bên thắng trên bàn; at_ply = ply tính điểm
DropInfo       = { one_per_file: string[], no_mate: string[], not_first_rank: string[] }   // id các quân bị mỗi luật thả hạn chế
GoalInfo       = { zone: string, pieces: string[], reply?: boolean }   // id vùng trong zones; id các quân tính (đã điền quân royal khi file để trống)
PieceInfo      = { id, name, symbol, value, royal, detect, glyph, icon, family, tags: string[],
                   moves: RuleInfo[], promotes_to: string[], promotes_in: string,
                   castling: boolean, castle_partner: boolean, en_passant: boolean,
                   becomes: string, promotes_on_capture: string, only_royal_captures: boolean,
                   infects: boolean, moves_again: boolean, steps: number,
                   copies?: "last_enemy_mover" | "enemy_kinds" | "victims", sight: number, teleports: boolean,   // victims: v16
                   immobile: boolean, spares_royal: boolean, warded: boolean, respawns: boolean,
                   mirrors: boolean, returns: boolean, leaves: string, leaves_tile: string, kills_captor: boolean,
                   explodes: number, bomb_proof: boolean, grants: string, freezes: boolean, shields: number,
                   stealth: boolean, withdraws: boolean, pinches: boolean, paralyzes: boolean,   // v15
                   guards: number, converts: boolean, perishes: boolean,
                   approaches: boolean, coordinates: boolean, pushes: boolean, cloaks: boolean,   // v16
                   carries: number, carries_tags: string[],   // v18: chở tối đa mấy quân, mang tag nào
                   flak: [number, number],    // v18: phòng không: mấy ô ngang dọc, mấy ô chéo; [0, 0] = không
                   airborne: boolean,         // v18: bị phòng không bắn rơi
                   hero: string,              // v18: id quân anh hùng nó trở thành; rỗng = không
                   prey?: string[] }          // v39: chỉ ăn được các loại này; vắng = mọi quân
RuleInfo       = { kind: MoveKind, vectors: [number, number][], mode: "both" | "move" | "capture",
                   max: number, min: number, turn?: Turn, only_unmoved: boolean, lame: boolean,
                   royal_only: boolean, same_color: boolean, multi: boolean, from_zone: string, to_zone: string,   // multi: v16, nhảy dài
                   remote?: "optional" | "when_barred",   // v18: ăn mà không rời chỗ: tùy chọn, hay chỉ khi không đứng được ở ô đích
                   targets: string[], blocked_by: string[],   // v18: chỉ ăn / chỉ bị chặn bởi quân mang một trong các tag; rỗng = mọi quân
                   again?: "any" | "line",   // v21: đi xong bước này được đi thêm một bước; "line" = cùng hướng hoặc quay lại
                   shuns: string[] }          // v21: hop: không nhảy qua và không ăn quân mang tag này
                   // một rule nước đi; vectors theo phía Trắng, đã áp đối xứng
PieceCard      = { info: PieceInfo, related: PieceInfo[], tiles: TileInfo[] }
                   // related: quân nó nhắc tới (phong cấp, biến thành, để lại, ban nước), tiles: ô nó để lại
PieceSheet     = { card: PieceCard, size: number, origin: Square, moves: Square[], first_moves: Square[],
                   captures: Square[], screen_moves: Square[], screen_captures: Square[], landings: Square[] }
Access         = "all" | "none" | "tags"
TileInfo       = { id, name, symbol, enter: Access, enter_tags: string[], pass: Access, pass_tags: string[],
                   explodes: number,    // bán kính nổ; 0 = không phải bom
                   broken_by: string[], // tag của quân phá được ô này khi dừng lên nó
                   sight: number, conceals: boolean, sanctuary: boolean, slows: boolean,
                   drift?: [number, number],   // hướng trôi của dòng chảy; vắng = không trôi
                   transforms_to: string,      // id quân của kho báu; rỗng = không
                   switch: boolean,            // cần gạt
                   flips_to: string,           // id loại ô khi cần gạt được gạt; rỗng = không đổi
                   fatal: boolean,             // v21: bẫy: quân không royal đầu tiên dừng ở đây thì mất, bẫy thành ô thường
                   trodden_to: string,         // v21: id loại ô khi có quân dừng ở đây; rỗng = không đổi
                   crumbles_to: string }       // v21: id loại ô khi quân đứng ở đây rời đi; rỗng = không đổi
Portal         = { a: Square, b: Square, one_way: boolean }   // one_way: chỉ a là lối vào
ModeInfo       = { id, layer: "army" | "rule",   // v14: loại cờ hay cách chơi
                   name, name_en, description, description_en, win: "checkmate" | "capture_royal",
                   fog: boolean, ambush: boolean, custom_pieces: boolean, terrain: boolean, objects: boolean }
                   boards: string[],    // v12: id các bàn chơi được
                   arranges: boolean,   // v30: phần này tự bốc hay xáo quân (shuffle, uneven, front): không ai mang bộ quân hay thế cờ
                   front: boolean,      // v30: hàng Tốt bốc thăm
                   ranks: number,       // v30: số hàng quân mỗi bên; 0 = không nói
                   tiles: ModeTile[],   // v30: các loại ô phần này đặt lên bàn, cho thẻ chọn
                   portals: number,     // v30, v32: số cặp cổng mỗi bên; 0 = không có
                   portal_stops: number,  // v34 (thay portals_move của v32): số chỗ cổng lần lượt đứng, nên phải còn ít nhất một cặp; 0 = đứng yên
                   portal_every: number,  // v34: cứ mấy ply thì cổng dời; 0 = đứng yên
                   clashes: ModeClash[],   // v16, v30: các phần không đi cùng phần này, kèm lý do (giao diện khóa ô của chúng)
                   includes: string[] }    // v30: id các cách chơi đã có sẵn trong phần này (forest gồm fog)
ModeClash      = { id: string, reason: string, reason_en: string }   // v30
ModeTile       = { id: string, name: string, name_en: string, symbol: string,   // v30
                   part: "object" | "terrain" | "river",   // v32: đặt theo số lượng, theo phần trăm, hay là sông
                   needs: "nothing" | "fog" | "flipped" | "lever" }   // v32: thứ phải có cùng nó thì nó mới có tác dụng
                   // roadmap 14: ambush = có mai phục; terrain, objects = có rải địa hình, vật thể
BoardInfo      = { id, name, name_en, width: number, height: number,
                   shape: "rectangle" | "cross" | "hexagon" | "octagon" | "diamond" | "ring" | "round", players: number }   // v12, v34, v35
ZoneInfo       = { id, squares: Square[][] }   // v12: ô của vùng cho từng người, thứ tự lượt
FrameInfo      = { m: [[number, number], [number, number]], t: [number, number] }
                 // v12: ô bàn = m · ô riêng + t của một người; giao diện dùng để xoay bàn
TerrainEvent   = { first: number, every: number, set: TileChange[] }     // every = 0: chỉ một lần
TileChange     = { square: Square, tile: number }
VariantSummary = { id, name, name_en, description, description_en, fog, width, height, players, geometry, win,
                   ambush: boolean, map: boolean,
                   facedown: boolean,         // v37: cờ úp
                   covered?: boolean,         // v39: cờ nửa bàn: quân úp, nhưng lật trước mắt mọi người
                   partners?: Color[],        // v39: như VariantInfo.partners
                   points: boolean }         // v23: tính điểm quân đã ăn ([points] counts = "taken"): đánh được trận hai lượt
BrainInfo      = { id, description, description_en, levels: boolean, variants?: string[] }
                 // levels = bot đổi cách chơi theo độ khó; variants vắng = chơi mọi biến thể

Snapshot       = { view: PlayerView, moves: MoveRecord[], clock?: ClockView,
                   players: PlayerInfo[],    // v12: mọi người chơi, thứ tự lượt
                   draw_offer?: OfferInfo,       // v14 (v13: Color; trước v19 tên DrawOfferInfo): lời đề nghị hòa đang đứng
                   takeback_offer?: OfferInfo,   // v19 (v14: Color): lời xin đi lại đang đứng (phòng)
                   analysis: boolean,            // v14: AnalyzeGame và bàn phân tích mở được
                   series?: SeriesView,          // v23: ván này thuộc một trận hai lượt; vắng = ván lẻ
                   calls?: PartnerCalls }        // v41: ván hai đội: người nhận và đồng đội đang nhờ nhau gì; vắng ở ván khác và với người xem
PartnerCalls   = { own: PartnerCall, partner: PartnerCall }   // v41
PartnerCall    = { wants: string[], keep: string[] }          // v41: id loại quân
SeriesView     = { game: number, games: number,  // v23: đang đánh ván thứ mấy (từ 1) trong games (2)
                   earlier: number[],        // điểm mang từ ván trước, theo màu ở ván này (Trắng, Đen)
                   total: number[],          // earlier cộng điểm ván này, theo phần người nhận biết; ván xong thì đủ
                   decided: boolean,         // ván cuối đã xong
                   winner?: Color }          // người thắng cả trận, theo màu ở ván cuối; vắng khi hòa hay chưa xong
OfferInfo      = { by: Color, agreed: Color[] }  // ai đề nghị, ai đã đồng ý (người còn lại chưa trả lời)
TurnAnalysis   = { turn: number, color: Color, before: number, after: number, verdict: Verdict,
                   best?: string, best_move?: Move }
                 // turn: chỉ số trong danh sách nước, từ 1; before/after: điểm (centipawn) theo người đi
                 // trước và sau lượt; best, best_move: nước tìm kiếm thích, khi người chơi đi nước khác
Verdict        = "best" | "good" | "inaccuracy" | "mistake" | "blunder"
                 // best: đúng nước tìm kiếm chọn; mất ≤ 50: good; ≤ 100: inaccuracy; ≤ 300: mistake; hơn: blunder
StudyAt        = { variant: string, fen?: string, moves?: Move[] }   // v40: biến thể, thế bắt đầu (vắng = của biến thể), các nước từ đó
WrittenMove    = { mv: Move, notation: string, traditional?: string }   // v40
StudyView      = { moves: WrittenMove[], fen: string, view: PlayerView }   // v40: cùng thế thì hai trường đầu của fen giống nhau
StudyLine      = { moves: WrittenMove[], score: number, mate?: number, depth: number }
                 // v40: nước và cách đi tiếp hay nhất; điểm theo bên tới lượt; mate > 0: thắng sau bấy nhiêu nước, < 0: thua
TriedMove      = { mv: WrittenMove, verdict: Verdict, points: number, score: number, best: StudyLine,
                   reply?: StudyLine }   // v40: points 0 tới 100. v42: reply vắng khi mv là nước tốt nhất hay làm hết ván
OpeningInfo    = { id, variant, name, name_en, about, about_en: string, moves: WrittenMove[], mirrored: WrittenMove[] }   // v40
EndgameInfo    = { id, variant, theme: string, goal: "win" | "draw", color: Color, rating: number, position: PositionDef }   // v40
GameRecord     = { tags: { name, value: string }[], variant: string, fen?: string, comment?: string, nodes: RecordNode[], problem?: string }   // v40
RecordNode     = { parent?: number, mv: WrittenMove, comment?: string, mark?: "!" | "?" | "!!" | "??" | "!?" | "?!" }
                 // v40: parent là chỗ của nước trước trong nodes (vắng = nước đầu); con đầu tiên của mỗi nước là biến chính
SandboxView    = { from_turn: number, moves: string[], view: PlayerView }
                 // bàn phân tích: lượt bắt đầu, các nước đã thử (theo cách danh sách nước viết),
                 // view lộ hết của bên tới lượt, có legal_moves
MoveRecord     = { color: Color, notation?: string, piece?: string,   // một lượt; vắng = người nhận không được biết
                   traditional?: string }   // v40: nước cờ tướng viết kiểu Việt Nam ("P2-5"), cạnh notation; chỉ ở ván không che gì (không sương, mai phục, cờ úp)
TimeControl    = { initial_ms: number, increment_ms: number, delay_ms?: number, byoyomi_ms?: number, periods?: number,   // v38
                   odds?: { color: Color, initial_ms: number } }   // v38: chấp giờ, bên này bắt đầu với thời gian khác
ClockView      = { control: TimeControl, left_ms: number[], running?: Color,   // v19: left_ms theo thứ tự players, mọi số người
                   periods?: number[], delay_ms?: number, paused?: boolean,   // v38: số kỳ byoyomi còn lại; trễ còn lại của lượt này; đang tạm dừng
                   waits_ms?: number }   // v31: người tới lượt đang mất mạng; đồng hồ của họ còn đứng lại bấy lâu
PlayerInfo     = { color: Color, name: string, bot?: string, level?: number, you: boolean, connected: boolean }
SaveInfo       = { file, name, variant, variant_name, variant_name_en, human: Color, guests: string[], people: Color[], bot, level,
                   ply, finished: boolean, saved_at: number,               // saved_at: giây từ 1970 (UTC)
                   origin?: GameOrigin }   // v38: ván được bày từ gì; vắng ở ván phòng, ván nhập từ thế cờ, file cũ, ván có bộ quân, cấm quân hay thế cờ riêng
GameOrigin     = { seed: number, mode?: string, board?: string, handicap?: Square[] }
                   // people (v19): mọi màu do người cầm; bot rỗng khi không ghế nào là bot
                   // guests (v31): tên các khách khi là ván của một phòng online; rỗng ở ván của máy này
BotSeat        = { color: Color, bot: string, level: number }                     // v19: bot của một ghế (NewGame.bots)
RoomView       = { variant: VariantSummary, color: Color, clock?: TimeControl,
                   people: RoomPerson[], free: number, playing: boolean,   // v19: people, free thay opponent, rematch_*
                   awaits: string[],   // v31: phòng mở lại từ ván đã lưu: các khách cũ chưa vào
                   series: boolean,    // v23: phòng đánh trận hai lượt
                   watching: boolean,  // v33: người nhận chỉ xem; color khi đó là phía họ đang nhìn
                   watchers: RoomWatcher[],                                // v33: những người đang xem
                   odds?: RoomOdds }                                       // v39: ai chấp ai những gì
RoomOdds       = { creator: boolean,                                      // v39: chủ phòng chấp; không thì khách chấp
                   white?: Square[], black?: Square[],   // ô bỏ quân khi người chấp cầm Trắng, cầm Đen; có cả hai hoặc không
                   initial_ms?: number }                 // thời gian ban đầu của người chấp
RoomPerson     = { color: Color, name: string, you: boolean, connected: boolean, rematch: boolean,
                   shows: boolean }    // v33: cho người xem thấy những gì mình thấy
RoomWatcher    = { id: number, name: string, you: boolean }                       // v33
```

- `PlayerView.cells` đánh chỉ số như bàn cờ: `cells[rank * width + file]`, phần tử đầu là a1.
- `legal_moves` rỗng nếu không phải lượt của `perspective` hoặc ván đã kết thúc. Nước đi thường đứng trước, hành động (mai phục) đứng cuối. Nhập thành là nước của vua sang ngang 2 ô, hoặc vào ô của Xe mình khi `VariantInfo.fischer_castling` (v28); bắt tốt qua đường là nước chéo của tốt vào ô trống: giao diện không cần xử lý riêng, chỉ vẽ lại `cells`.
- Field tùy chọn (`promotion`, `action`, `next_terrain_change`, `goal`, `drift`, `my_last_move`, `my_last_landing`, `collision`, `opponent_last_move`, `outcome`, `en_passant`, `halfmove_clock`, `continuation`, `copying`, `opponent_hand`, `count`, `drops`, `last_enemy`, `copies`, `variants` của `BrainInfo`, `unit`, `shot_down`, `points`, `perpetual`, `trade`, `portal_cycle` của `VariantInfo`, `portals` của `PlayerView`, `again`, `remote`, `peer`, `level`, `clock`, `color`, `people`, `bots`, `guests`, `series` của `Snapshot`, `earlier_points` của `PlayerView`, `winner` của `SeriesView`, `game` của `Joined`, `notation`, `piece`, `running`, `bot`) **bị bỏ hẳn** khỏi JSON khi không có giá trị, không bao giờ là `null`.
- `in_check`: bên tới lượt đang bị chiếu. Chỉ có thể `true` ở biến thể `win = "checkmate"`.
- `hidden`: quân của mình đang mai phục, hoặc quân địch đang mai phục mà mình đã phát hiện. Quân địch ẩn chưa bị phát hiện không có mặt trong `cells`.
- `collision`: nước vừa rồi của mình đụng quân ẩn. `landed` là ô quân mình thật sự dừng (có thể chính là ô xuất phát), `blocker` là ô quân vừa lộ. `my_last_move` vẫn là nước đã yêu cầu.
- `tiles`: loại ô dưới mỗi ô bàn, đánh chỉ số như `cells`; giá trị là chỉ số trong `VariantInfo.tiles` (0 = ô thường `plain`, luôn có). Bản đồ công khai: hai bên nhận cùng một mảng và sương không che nó. Mảng đổi khi tới một sự kiện địa hình.
- `next_terrain_change`: ply của lần đổi địa hình kế tiếp, hoặc lần cổng dời chỗ kế tiếp (v21) nếu nó tới trước; vắng mặt khi không còn gì đổi. `VariantInfo.events` là toàn bộ lịch: sự kiện xảy ra khi ván đạt ply `first`, rồi mỗi `every` ply.
- `portals`: `Move.to` của nước vào cổng là **ô cổng**; quân hạ xuống đầu kia. `my_last_landing` là ô quân mình thật sự đứng sau `my_last_move` (đầu ra của cổng, ô bị quân ẩn chặn, hoặc chính `to`). Giao diện không tự suy ra ô hạ cánh.
- `zones`: các vùng của biến thể với ô của từng người (`squares[i]` là của người thứ i theo thứ tự lượt), chỉ để vẽ (cung, sông, vùng phong cấp, đích). Luật theo vùng do host áp dụng.
- Nhiều người, bàn nhiều hình (v12, roadmap 15): `players` là số người (2..6), màu là 6 màu đầu của `Color` theo thứ tự đó. `frames[i]` nói người thứ i ngồi đâu: giao diện xoay bàn để người nhận ngồi dưới (ván hai người vẫn vẽ như cũ). `geometry = "hex"`: bàn lục giác lưu trong lưới vuông bằng tọa độ trục ([rules/game.md](rules/game.md#nhiều-người-chơi-bàn-nhiều-hình)), giao diện vẽ ô lục giác. Ô ngoài bàn là loại ô `void` trong `tiles` (không vẽ). `out` công khai (lượt bỏ qua họ trước mắt mọi người).
- Cờ Tam Quốc (v14, roadmap 19): `geometry = "kingdoms"`: bàn 9×15 gồm ba nửa bàn 9×5 (hàng 1–5 của Trắng, 6–10 của Đen, 11–15 của Đỏ), giao điểm là ô; nửa bàn của người `h` nối với nửa bàn hai người kia ở hàng 5 qua "bờ sông" ([rules/game.md](rules/game.md#cờ-tam-quốc)). Giao diện vẽ ba nửa bàn quanh tâm (`kingdomsLayout`), giao điểm tròn, đường kẻ và cung; tên các bên là Thục, Ngụy, Ngô. `annex = true`: bắt quân royal cuối cùng của một người thì người bắt nhận mọi quân còn lại của người đó (`out` vẫn ghi người bị loại).
- Bàn tròn (v35, roadmap 41): `geometry = "round"`: `width` là số múi (chẵn, tới 22, cột a–v), `height` là số vòng, hàng 1 ở mép; múi cuối kề múi a. Nước từ vòng trong cùng đi tiếp qua tâm sang múi đối diện ([rules/game.md](rules/game.md#bàn-tròn)). Giao diện vẽ mỗi ô là một mảnh vành khuyên (`roundLayout`), phần của người nhận ở dưới; vòng trong cùng toàn ô `void` thì bàn là vành khăn, không ai qua tâm.
- Giao thức 10 (roadmap 10, 11, 12): các field hiệu ứng của `TileInfo`, `goal`, `atomic`, `forced_capture`, `chain_captures`, `leaves_tile` chỉ để vẽ và chú giải; luật do host áp dụng (khi bắt buộc ăn, `legal_moves` đã chỉ còn nước ăn). Thay đổi bản đồ do quân gây ra (kho báu mất, cửa đóng mở, ô quân để lại) đi trong `PlayerView.tiles`, giống nhau cho hai bên. Quân trong rừng mà mình chưa dò ra không có trong `cells`, như quân ẩn chưa bị phát hiện, nhưng `hidden` không bao giờ đánh dấu nó (nó không mai phục). Quân bị dòng chảy đẩy không được báo: chỉ thấy kết quả qua `cells`.
- `glyph`: thứ vẽ trên quân thay cho `symbol` (rỗng nếu không có). `family`, `tags`: để phân nhóm và chú giải. `icon` (v11): khóa hình đầu quân trong thư viện hình của giao diện (rỗng: giao diện tự đoán từ cách đi).
- `moves`, `promotes_to`, `promotes_in`, `castling`, `castle_partner`, `en_passant` (v11): luật của quân để giao diện viết thành lời (thư viện, chú giải). `RuleInfo.from_zone`, `to_zone` là id vùng; ở thẻ thư viện chúng vẫn giữ dù sơ đồ không có vùng.
- `PieceSheet` (v11): sơ đồ nước đi do host tính bằng chính movegen trên bàn trống `size × size` (lẻ, 9 tới 15: quân nhảy xa có bàn lớn hơn), quân Trắng đứng ở `origin` (giữa bàn), đi lên phía trên. `moves`: ô trống tới được; `first_moves`: chỉ tới được ở nước đầu; `captures`: ô có quân địch thì ăn được; `screen_moves`, `screen_captures`: chỉ đi hoặc ăn được khi có một quân làm ngòi ở ô ngay trước (Pháo); `landings`: ô hạ cánh sau khi nhảy ăn (cờ đam). Vùng (cung, sông) không có trên sơ đồ: giao diện ghi chúng thành lời.
- Phong cấp tùy chọn (quân shogi): `legal_moves` chứa cả nước không có `promotion` lẫn nước có `promotion` giữa cùng hai ô.
- `max_hidden`: số quân mỗi bên được giấu cùng lúc; 0 nghĩa là biến thể không có mai phục. `detect`: tầm dò quân ẩn của loại quân đó.
- Bản đồ là tin công khai, nên bẫy đã sập, băng đã vỡ và chỗ cổng đang đứng (`tiles`, `portals`) hiện cho mọi người kể cả trong sương (xem [rules/map.md](rules/map.md)). Người khác thấy một ô bẫy thành ô thường thì biết có quân vừa mất ở đó, không biết quân nào.
- `opponent_last_move` chỉ xuất hiện khi không có sương hoặc ván đã kết thúc, và không bao giờ là nước của một quân đang ẩn với mình (xem [rules/fog.md](rules/fog.md), [rules/ambush.md](rules/ambush.md)). Nó ghi nước đi thật: nếu đối thủ bị quân ẩn của mình chặn thì `to` là ô nó dừng lại.
- `unmoved`, `en_passant`, `halfmove_clock`: sổ sách để bot dựng lại thế cờ từ view (nhập thành, nước đầu của tốt, bắt tốt qua đường, luật 50 nước). `unmoved` là ô các quân trong `cells` chưa từng đi; `en_passant` là nước bắt qua đường bên tới lượt được đi; `halfmove_clock` là số nửa nước từ lần ăn quân hay đi tốt gần nhất. Ở biến thể có sương hoặc mai phục, `unmoved` chỉ có quân của mình và hai field kia vắng mặt (xem [rules/fog.md](rules/fog.md)). Giao diện hiện không dùng ba field này.
- `lost` (roadmap 03): các ô mà quân của `perspective` vừa bị địch ăn hoặc làm nổ trong lượt gần nhất của địch (tính cả các bước đã đi của lượt địch đang dở), theo thứ tự xảy ra; rỗng khi không mất quân nào. Đang giữa lượt nhiều nước của mình thì vẫn là những gì mất trong lượt trước của địch. Bắt tốt qua đường thì là ô con tốt bị bắt đứng. Đây là tin công khai: chủ quân luôn biết quân mình biến mất ở đâu, kể cả khi ô đó nằm trong sương; view **không** nói quân nào đã ăn, và ô vẫn là `Fog` nếu mình không còn thấy nó. Giao diện tô đỏ các ô này; bot trong sương dùng nó để đoán quân địch đang đứng đâu.
- `continuation` (roadmap 04): chỉ có khi tới lượt mình và lượt chưa xong (quân `steps`, `moves_again` vừa đi, hoặc quân đang ăn liên tiếp: `chain = true`, `may_stop = false`, `legal_moves` chỉ gồm các nước nhảy ăn của nó). `legal_moves` khi đó chỉ gồm nước của quân ở `square`, cộng hành động dừng `{from: square, to: square, action: "stop"}` ở cuối khi `may_stop` (nước thêm sau khi ăn của quân `moves_again` là bắt buộc: `may_stop = false`, không có hành động dừng, gửi `stop` bị trả `Error`); `to_move` và `ply` chưa đổi. Bên kia không nhận `continuation`. `my_last_move` và `opponent_last_move` bỏ qua hành động dừng: chúng là nước đi thật cuối cùng.
- `copying` (roadmap 04): chỉ có ở biến thể có quân bắt chước, và chỉ nói về quân của chính `perspective`. `last_enemy` là id quân địch vừa đi mà mình thấy (vắng mặt khi không thấy hoặc đối thủ chưa đi); `enemy_kinds` là id các loại quân địch mình đang thấy. Quân bắt chước, quân đội lốt hay quân dịch chuyển có thể nằm trong đó nhưng không được bắt chước (quân đó đi theo cách riêng). Xem [rules/pieces.md](rules/pieces.md), mục "Kỹ năng".
- Thả quân (v17, roadmap 22): nước thả là `{from: ô, to: ô, promotion: "knight", action: "drop"}`, nằm trong `legal_moves` như mọi hành động (giao diện lọc theo `promotion`). `hand` luôn là tay của `perspective`. `opponent_hand` chỉ có khi biến thể không có sương, mai phục, rừng, màn khói, hoặc ván đã xong: số quân trong tay địch giảm đi sẽ lộ rằng nó vừa thả ngoài tầm nhìn. Nước thả bị quân che chặn báo bằng `collision` như mọi va chạm; quân đó vẫn ở trong `hand`.
- Cờ nửa bàn (v39, [rules/facedown.md](rules/facedown.md#cờ-nửa-bàn-banqi)): lật là `{from: ô, to: ô, action: "flip"}`, một lượt trọn vẹn. Quân úp trong `cells` có `kind = VariantInfo.covered` và màu `Yellow`, màu không ai cầm: đừng tra màu đó trong `players`. `facedown.squares` là mọi ô còn úp, `pools` là các quân còn úp của mỗi phe, `taken` luôn rỗng.
- Hai đội (v39, `bughouse`): `Outcome.winner` là **một** người của đội thắng; đồng đội cũng thắng, tra ở `partners`. `cells` có cả hai bàn; `legal_moves` chỉ gồm nước ở bàn của người đó, kể cả nước thả.
- Lời nhờ đồng đội (v41): `calls.partner` của người có đồng đội là bot thì host tự tính sau mỗi nước, chỉ gồm quân chắc chắn làm thắng hay thua ở bàn của bot đó ([rules/bots.md](rules/bots.md#phối-hợp-ở-bughouse-roadmap-48)). Một loại quân trong `wants` tự mất khi người nhờ đã nhận được quân đó. Đối thủ và người xem không nhận `calls`, và không có sự kiện nào cho biết có lời nhờ.
- Nhấc Tốt (v36, cờ Byzantine): `{from: ô, to: ô, action: "lift"}` với ô là ô của Tốt địch loại đầu trong `blocked_pair`. Sau đó `to_move` và `ply` không đổi, `continuation` nêu còn một nước phải đi (`may_stop = false`); chủ của hai Tốt thấy hai ô trong `lost`. Danh sách nước và PGN viết `~j2k2` trước nước đi của lượt đó.
- Quân úp (v37, cờ úp, [rules/facedown.md](rules/facedown.md)): `cells` ghi quân mà nó **đi như**, không phải quân thật; ô của nó nằm trong `facedown.squares`. Người chơi, chủ của quân và người xem đều nhận như nhau, trừ `taken` (và `pools`, trừ đi những quân mình đã ăn). `points` rỗng tới khi hết ván.
- Bỏ lượt (v21, janggi): `{from: ô, to: ô, action: "pass"}` với ô là ô quân royal của mình, chỉ có trong `legal_moves` khi được bỏ lượt. Giao diện có nút riêng; danh sách nước và PGN viết `--`.
- Xếp quân (v22, janggi): khi `arranging`, `legal_moves` chỉ có các hành động `{from: ô, to: ô, action: "arrange", promotion: "outer"}` (ô là ô quân royal), mỗi `VariantInfo.lineups` một cái. Gửi bằng `MakeMove`. Đen chọn trước rồi tới Trắng, sau đó `arranging = false` và Trắng đi. Nó không vào `moves`, không tính `ply`, đồng hồ không chạy, `Takeback` không xóa nó; trong lúc chọn thì không có gợi ý và phân tích. Bot chọn ngay trong `NewGame` hoặc trong `PlayBots` như một lượt của nó.
- Hai bước một lượt (v21, Lion): bước đầu là một nước thường, rồi `continuation` có `again` (ô xuất phát), `moves_left = 1`, `may_stop = true`; `legal_moves` là các bước thứ hai cộng `*stop`.
- `perpetual`, `trade`, `repetition`, `promotes_on_entry` chỉ để giao diện viết luật của biến thể ra chữ; nước bị luật đổi quân cấm đã không có trong `legal_moves`.
- Cờ Tư Lệnh (v18, roadmap 23; luật ở [rules/game.md](rules/game.md#cờ-tư-lệnh)):
  - Quân chở và các quân trên nó là **một** phần tử của `cells` (quân chở); `carried` liệt kê phần còn lại. Nước của cả nhóm không có `unit`; nước của một quân trong nhóm có `unit` là id của nó (`c4c5@infantry`). Giữa hai ô có thể có nhiều nước (cả nhóm, từng quân, ăn hay bắn): giao diện hỏi người chơi.
  - `action: "fire"` (`i2i6*fire`) **có ô đích**: code lọc "hành động = nước không có đích" phải loại `fire` ra (giao diện: `hasTarget`; Rust: `Move::is_fire`).
  - Khi một phần nhóm đã đi, `continuation.deploy = true`, `square` là ô nhóm, `spent` là các quân còn ở đó nhưng đã đi (máy bay ném bom rồi bay về); `legal_moves` là nước của các quân còn lại trong nhóm và `*stop`.
  - `my_last_landing` của nước bắn hay nước bị bắn rơi là ô xuất phát. `shot_down` chỉ có trong view của chủ máy bay; đối thủ **không** được báo rằng súng của mình vừa bắn trúng.
  - (v20) Nhóm ba quân: `unit` có thể là hai id nối bằng `+`, quân chở trước (`c4c5@navy+infantry`): hai quân đó đi, quân thứ ba ở lại. Giao diện tách bằng `unitKinds`, không tự ghép: chỉ gửi lại `unit` lấy từ `legal_moves`.
  - (v20) `points` là `[Trắng, Đen]`. Trong sương, điểm của chính `perspective` không gồm máy bay địch bị súng của nó bắn rơi (nó không được báo); hết ván thì đủ. Lý do thắng `points` chỉ có ở biến thể có `VariantInfo.points`; bằng điểm thì là hòa `move_limit`.
  - (v23) Trận hai lượt: `NewGame`, `OpenRoom` có `series: true` (vắng = `false`) chỉ nhận biến thể có `VariantSummary.points` và hai người chơi, còn lại → `Error`. Lượt đi xong thì `Rematch` mở lượt về, hai bên đổi màu; đồng hồ đặt lại từ đầu. Đầu hàng, hết giờ hay rời phòng thì bên kia được cộng điểm như bắt được Tư lệnh (giá trị Tư lệnh + `bonus` = 200): `SeriesView.total` có khoản này, `PlayerView.points` thì không. Trong sương, khi ván đang chơi thì `total` chỉ cộng `points` của chính người nhận; ván xong mới đủ. Trong phòng, `Rematch` sau lượt về mở một trận mới; ghế khách đổi người thì trận bắt đầu lại từ lượt đi.
  - (v26) Ở lượt về, `PlayerView.earlier_points` là điểm `SeriesView.earlier` xếp theo màu của ván này (`[Trắng, Đen]`), giống nhau ở mọi view; ván lẻ và lượt đi không có field này. Host điền nó vào view của ván đó (gửi cho giao diện, cho bot, cho gợi ý); `chess_core::view_for` để trống. Không có gì mới bị lộ: điểm lượt đi đã công khai khi lượt đi xong.
  - Danh sách nước viết mỗi quân một chữ: `Ic5`, `NIFc7` (cả nhóm), `Fxi6` ăn và chiếm ô, `F_i6` bắn không rời chỗ, `I&c4` lên chung ô, `Fe10†` máy bay bị bắn rơi, `^` ở cuối: có quân của mình vừa thành anh hùng (chỉ trong danh sách của chủ quân).
- Các field kỹ năng của `PieceInfo` chỉ để chú giải; luật do host áp dụng. `becomes`, `promotes_on_capture`, `leaves`, `grants` rỗng nghĩa là không có. Nước đổi chỗ (`swap`) là một `Move` thường có `to` là ô quân mình: giao diện vẽ ô đó bằng vòng nét đứt (class `swap`).
- `BrainInfo.variants` (roadmap 05, thêm vào v7 vì là field tùy chọn): id các biến thể bot đó chơi được; vắng mặt nghĩa là chơi mọi biến thể. Hiện chỉ `fsf` có field này. Giao diện làm mờ bot ở biến thể khác và không cho bắt đầu ván; host vẫn tự kiểm khi `NewGame`.
- Mọi số nguyên nằm trong `u32`/`i32`. `u64` qua ts-rs thành `bigint`, không khớp với JSON number.

### Snapshot (v8)

Mọi thứ một người chơi được xem về ván, làm riêng cho người đó. Response `Game`, `View`, `Joined` và sự kiện `View`, `Game` đều mang nó thay cho `PlayerView` trần của v7.

- `lineups` (v22): id các cách xếp quân đã chọn, của Đen trước, của Trắng sau (`["outer", "inner"]`); rỗng khi không có gì để chọn, hay ván dựng từ thế viết sẵn. PGN ghi lại bằng header `[Lineups "outer inner"]`, và `ImportGame` đọc header đó: phải đủ hai bên, id lạ thì trả `Error`; không có header thì dùng thế trong file biến thể.
- `moves`: danh sách nước, mỗi phần tử một **lượt** (lượt nhiều nước gộp các bước bằng " → "), Trắng trước. Ký hiệu đại số: `Nf3`, `exd5`, `O-O`, `e8=Q+`, `(Nb1)` cho hành động mai phục, `N@e4` cho nước thả (Tốt: `P@e4`); chữ cái là `symbol` của quân (tốt không có chữ). Hành động dừng lượt không được ghi.
  - Quân **ăn mà đứng yên** (luật súng trường, Người bắn cung…): từ v34 viết ô bị ăn, `Nxe5`; trước đó viết ô quân đứng (`Nd3`), không biết nó ăn gì. PGN cũ vẫn đọc được khi cách viết cũ chỉ khớp một nước.
  - Quân của cờ khác trên bàn Cờ Tư Lệnh (v34) viết như ở cờ của nó: `Nxe5`, `d12=Q`; quân thành anh hùng, phát bắn và nhóm quân viết như mọi nước hiệp đồng.
  - Quân úp lật lên (v37): chữ của quân thật trong ngoặc, sau ô đến: `Ra4(N)+` là quân úp đi như Xe, lật ra Mã. Bị ăn khi còn úp thì chỉ có `x`, không nói là quân gì. Khi nhập PGN, phần trong ngoặc được bỏ qua: cách xáo lấy từ header `[Seed]`, thiếu nó thì `ImportGame` trả `Error`.
  - Nước của chính mình: ghi theo những gì mình biết lúc đi. Ăn quân chỉ ghi `x` khi mình đã thấy quân đó; nước bị quân ẩn chặn vẫn ghi ô mình chọn.
  - Nước của đối thủ: chỉ có `notation` khi nước đó công khai (cùng quy tắc với `opponent_last_move`: không sương và không phải quân ẩn) hoặc ván đã kết thúc; khi đó ghi nước thật. Không thì `notation` và `piece` vắng mặt, giao diện hiện "?". Lượt đối thủ đang đi dở không có trong danh sách. Xem [rules/fog.md](rules/fog.md), mục "Danh sách nước".
  - `piece`: id quân đi bước đầu, chỉ có cùng `notation`. Giao diện dùng nó để vẽ hình quân cờ vua (♞) thay chữ khi id đúng là quân chuẩn.
- `clock`: vắng khi ván không tính giờ. `left_ms` (v19) là thời gian còn lại của từng người theo thứ tự `players` lúc host làm snapshot; `running` là bên đang chạy giờ (vắng trước nước đầu của Trắng và sau khi ván kết thúc). Giao diện tự đếm lùi từ các số này và gửi `GetView` khi một bên chạm 0: chỉ host quyết định hết giờ (xem [rules/game.md](rules/game.md), mục "Đồng hồ").
  - `waits_ms` (v31, chỉ trong phòng): có khi `running` là người đang mất kết nối và còn được chờ: giờ của họ không trừ trong bấy nhiêu mili giây nữa, rồi mới chạy. Giao diện đếm nó về 0 trước khi đếm `left_ms`.
- `draw_offer` (v14; v13 là `Color`): lời đề nghị hòa đang đứng: `by` là người đề nghị, `agreed` là những người đã đồng ý sau đó (người còn trong ván mà không có mặt ở `by` hay `agreed` là người chưa trả lời). Vắng khi không có, và luôn vắng sau khi ván kết thúc. Lời đề nghị mất đi khi một người chưa đồng ý đi xong một lượt hay từ chối.
- `takeback_offer` (v14; v19 cùng kiểu `draw_offer`): lời xin đi lại đang đứng trong phòng; bot luôn đồng ý. Ván ở máy này không bao giờ có (đi lại ngay).
- `analysis` (v14): `AnalyzeGame` và bàn phân tích (`Analysis*`) mở được: ván đã kết thúc hoặc là ván đấu bot không sương, không mai phục (không có gì bị che). Không có thì giao diện ẩn nút "Phân tích ván" và "Bàn phân tích".
- `players` (v12, thay `white`, `black`): mọi người chơi theo thứ tự lượt, `color` là màu của họ. `you` là bên của người nhận (nhiều người cùng máy: người đang ngồi ở màn hình). Người chơi tại máy khi đấu bot có `name` rỗng. Bot có `bot` (id) và `level` (chỉ khi bot có cấp). `connected = false` khi người chơi ở máy kia đang mất kết nối.

### Chuẩn bị ván (v24)

```
Preparation   = { bans?: string[], budget?: number, armies?: { color: Color, army: ArmySlot[] }[],
                  others?: "same" | "random" | "ordinary", position?: PositionDef,
                  map?: MapChoices,                                // v32
                  handicap?: Square[] }                            // v38: chấp quân, các ô bị bỏ quân
MapChoices    = { terrain?: { [tile: string]: number },            // 0, 50, 100, 200: phần trăm so với thường
                  objects?: { [tile: string]: number },            // 0..3 ô cho mỗi người; 1 là thường
                  portals?: number,                                // 0..3 cặp cho mỗi người; 1 là thường
                  portal_stops?: number,                           // v34: 2, 3, 4, 6 chỗ cổng ghé qua
                  portal_every?: number }                          // v34: dời sau 4, 6, 10, 16, 24 ply; cả hai chỉ khi cổng của ván dời chỗ
ArmySlot      = { square: Square, piece: string }                  // ô viết theo phía Trắng
PositionDef   = { pieces: { square, color, piece }[], to_move: Color, tiles?: { square, tile }[] }
Obstacle      = { kind: "frozen" | "slowed" | "guarded" | "shielded" | "sanctuary" | "royal_only" | "spares_royal" | "not_prey" | "covered"   // hai cái cuối: v39
                        | "check" | "must_capture" | "go_on" | "trade" | "no_move", by?: Square }
PuzzleView    = { id, variant, rating, mate, gain?: boolean, solver: Color, themes: string[], found, state: "solving" | "wrong" | "solved", board: SandboxView }
                // v40: gain = giành ưu thế, không chiếu hết; mate khi đó là số nước phải tìm
LessonInfo    = { id, group: "pieces" | "rules" | "mates" | "xiangqi" | "special", title, title_en, piece, variant, steps: number }   // v38
LessonView    = { id, step, steps, text, text_en, targets: Square[], moves_left?: number, student: Color,   // v38: targets = ô còn phải tới
                  state: "solving" | "wrong" | "solved", board: SandboxView }
```

- `prepare` cần `mode` và `board`; ở biến thể có sẵn → `Error`. `position` đi một mình, trừ `map`.
- `map` (v32) chỉnh lượng của những thứ các cách chơi đặt lên bàn ([rules/map.md](rules/map.md#chỉnh-lượng-từng-thứ)); đi được cùng mọi field khác, trong `NewGame`, `OpenRoom`, `PreviewGame`. Thứ không nêu thì như thường. `Error` khi nêu thứ ván không đặt, lượng không mời, hay một cách chơi không còn đặt gì.
- Trong phòng, bộ quân chủ phòng mang là bộ của mọi người không tự mang. Khách không gửi `NewGame` hay `GetArmyRules` lên phòng: máy khách hỏi luật xếp quân ở host của chính nó (cùng `mode`, `board`, `budget` trong `RoomPrepare`), rồi gửi bộ quân bằng `BringArmy` (v27).

```
RoomPrepare   = { mode, board, budget: number,          // phần trăm của bộ quân thường
                  own_armies: boolean, ban_turns: number,
                  bans: (string | null)[],               // các lượt cấm theo thứ tự; null = bỏ lượt
                  drafting: boolean,                     // phòng đang chờ cấm quân và bộ quân
                  banning?: Color,                       // ai đang tới lượt cấm
                  army: ArmySlot[],                      // bộ quân của chính người nhận
                  problem?: string }                     // vì sao ván vừa rồi chưa bắt đầu được
```
- Header PGN `[Prepare "…"]` là JSON của `Preparation` với bộ quân đã bốc xong; `ImportGame` đọc lại.
- `BoardInfo.base` là id biến thể mà bàn lấy quân và luật ([rules/prepare.md](rules/prepare.md#bàn-của-cờ-khác)); vắng ở bàn của cờ vua.

### Phòng (v8)

- `RoomView.color`: màu của người nhận trong ván hiện tại (hoặc ván đầu khi chưa bắt đầu). Đấu lại thì mỗi người dịch một màu theo thứ tự lượt.
- `people` (v19): những người trong phòng, chủ phòng trước, rồi các khách theo thứ tự ghế. `you` là người nhận; `connected` là khách còn kết nối (chủ phòng luôn `true`: mất chủ phòng là mất phòng); `rematch` là đã xin đấu lại sau ván vừa rồi. Bot không có trong danh sách này (xem `Snapshot.players`; seed của chúng không đi ra ngoài).
- `prepare` (v27): có khi phòng có cấm quân hay bộ quân riêng. Lượt cấm theo thứ tự màu của ván (Trắng trước), bot cũng cấm. Quân cấm là công khai; **bộ quân chỉ người mang biết** cho tới khi ván bắt đầu (`army` là của người nhận, không ai nhận bộ của người khác; `info` trước ván đầu là biến thể trơn). `ready` (v27) của mỗi người: đã chốt bộ quân cho trận sắp tới (luôn `true` khi phòng không chuẩn bị). Ai rời phòng giữa phần chuẩn bị thì phần đó dừng, quân cấm bỏ hết, làm lại khi đủ người.
- `free` (v19): số ghế khách còn trống. Phòng còn ghế trống và chưa có ván thì chủ phòng thấy mã phòng và nút bắt đầu sớm.
- `playing`: phòng đã có ván (có thể đã kết thúc).
- `odds` (v39): đi theo người chứ không theo màu: đấu lại đổi màu thì host bỏ quân ở phía mới của người chấp. `clock` là đồng hồ chung; thời gian thật của mỗi bên xem ở `Snapshot.clock`.
- `awaits` (v31): phòng mở bằng `ResumeRoom` mà chưa đủ người: tên các khách của ván cũ chưa vào. Rỗng ở mọi phòng khác và khi ván đã chạy tiếp.
- Tên người chơi: bỏ khoảng trắng đầu cuối và ký tự điều khiển, tối đa 24 ký tự. Tên rỗng thì giao diện hiện "Bạn" hoặc "Đối thủ".
- `Joined.token`: 32 chữ số hex ngẫu nhiên, chỉ khách đang ngồi biết. Seed ngẫu nhiên của host không bao giờ đi ra ngoài (bot của phòng chỉ chạy trên host).

### Người xem (v33)

- Tối đa 8 người (`MAX_WATCHERS`), không chiếm ghế, không ai phải chờ: vào và ra lúc nào cũng được, mất kết nối thì ván vẫn đi. Họ dùng cùng mã phòng với khách. Người xem không đi được nước nào (`legal_moves` luôn rỗng), không đề nghị hay trả lời gì; họ xem lại được các nước đã đi (`GetPosition`).
- **Ván có gì bị che** (sương, mai phục): người xem chỉ thấy những gì **mọi người chơi đều tự biết** (`chess_core::watched_view`): bản đồ, tới lượt ai, số nước đã đi; ở ván không sương thì thêm các quân không mai phục. Lý do: người xem có thể là bạn của một người chơi và mách nước. Danh sách nước không có tên quân và ký hiệu.
- Người chơi nào bật `ShowWatchers` thì ai đang nhìn từ phía người đó thấy đúng view của người đó, không hơn. Bot không bao giờ cho xem. `RoomPerson.shows` cho mọi người trong phòng biết ai đang cho xem.
- Ván hết thì người xem thấy hết như người chơi. Ván không che gì thì thấy hết từ đầu.
- Người xem nói trong lúc ván đang chơi thì chỉ những người xem khác nghe được; hết ván thì cả phòng nghe.
- Bộ quân của phần chuẩn bị (`RoomPrepare.army`) không bao giờ gửi cho người xem; quân cấm là công khai.

### Thời gian

`TimeControl`: `initial_ms` từ 10 000 (10 giây) tới 10 800 000 (3 giờ), `increment_ms` và `delay_ms` tối đa 60 000. Có byoyomi (`byoyomi_ms` từ 5 000 tới 600 000, `periods` từ 1 tới 10) thì `initial_ms` được bằng 0. Ngoài khoảng đó → `Error`. `odds` chỉ ở ván trên một máy; phòng dùng `RoomOdds` (v39). Cách đồng hồ chạy: [rules/game.md](rules/game.md#đồng-hồ).

## Ví dụ

```
→ {"id":1,"req":{"type":"Hello"}}
← {"id":1,"res":{"type":"Hello","protocol":19,"version":"0.1.0"}}

→ {"id":2,"req":{"type":"NewGame","variant":"fog","human":"White","bot":"alphabeta","seed":42,"level":2,"clock":{"initial_ms":180000,"increment_ms":2000}}}
← {"id":2,"res":{"type":"Game","info":{"id":"fog","name":"Fog of War","width":8,"height":8,"players":2,"geometry":"square","frames":[…],"fog":true,"win":"capture_royal","max_hidden":0,"pieces":[…],"tiles":[{"id":"plain",…}],"portals":[],"zones":[],"events":[]},"game":{"view":{…,"out":[]},"moves":[],"clock":{"control":{…},"left_ms":[180000,180000]},"players":[{"color":"White","name":"","you":true,"connected":true},{"color":"Black","name":"alphabeta","bot":"alphabeta","level":2,"you":false,"connected":true}]}}}

→ {"id":3,"req":{"type":"MakeMove","mv":{"from":{"file":4,"rank":1},"to":{"file":4,"rank":3}}}}
← {"id":3,"res":{"type":"View","game":{"view":{"variant":"fog","perspective":"White",…,"my_last_landing":{"file":4,"rank":3}},"moves":[{"color":"White","notation":"e4","piece":"pawn"},{"color":"Black"}],"clock":{…,"running":"White"},…}}}

→ {"id":4,"req":{"type":"MakeMove","mv":{"from":{"file":1,"rank":0},"to":{"file":1,"rank":0},"action":"ambush"}}}
← {"id":4,"res":{"type":"View","game":{…}}}      (chỉ ở biến thể có mai phục; ô b1 trong view có "hidden":true, danh sách nước ghi "(Nb1)")

Phòng online, nhìn từ stdin/stdout của host chủ phòng (main đặt `peer`):
→ {"id":5,"req":{"type":"OpenRoom","variant":"fog","color":"White","name":"An"}}
← {"id":5,"res":{"type":"Room","room":{"variant":{…},"color":"White","people":[{"color":"White","name":"An","you":true,"connected":true,"rematch":false}],"free":1,"playing":false}}}
→ {"id":1,"req":{"type":"JoinRoom","name":"Bình"},"peer":1}
← {"id":1,"res":{"type":"Joined","token":"…","room":{…,"color":"Black"},"info":{…},"game":{…}},"peer":1}
← {"event":{"type":"Game","info":{…},"game":{…}}}
← {"event":{"type":"Room","room":{…,"people":[{"color":"White","name":"An",…},{"color":"Black","name":"Bình","you":false,"connected":true,"rematch":false}],"free":0,"playing":true}}}
→ {"id":6,"req":{"type":"MakeMove","mv":{…e2e4…}}}
← {"id":6,"res":{"type":"View","game":{…}}}
← {"event":{"type":"View","game":{…}},"peer":1}     (view của Đen: không có e4 trong sương, moves[0] không có notation)

→ this is not json
← {"id":0,"res":{"type":"Error","message":"bad request: expected ident at line 1 column 2"}}
```

## Chạy host

```
chess-host [--data <dir>] [--fsf <file>] [--pikafish <file>]… [--stockfish <file>]… [--saves <dir>]
chess-host --install-pikafish <bản phát hành .7z> --into <dir> [--for <win32|linux|darwin>]
chess-host --install-stockfish <bản phát hành .zip hoặc .tar.gz> --into <dir> [--for <win32|linux|darwin>]
```

Thứ tự tìm thư mục dữ liệu: tham số `--data`; nếu không có thì biến môi trường `CHESS_DATA_DIR`; nếu vẫn không có thì đi ngược từ thư mục hiện tại, rồi từ thư mục chứa file exe, lên trên để tìm thư mục `data/` có `variants/`.

`--fsf`: binary Fairy-Stockfish cho bot `fsf`. Không có thì host thử biến môi trường `FOG_CHESS_FSF`, rồi `engines/fairy-stockfish/` ở thư mục exe, thư mục hiện tại và các thư mục cha của chúng. Không tìm thấy, hoặc binary không chạy được, thì `ListBrains` không có `fsf`; host vẫn chạy bình thường. Xem [rules/fsf.md](rules/fsf.md).

`--pikafish` (v40, nhận nhiều lần): những chỗ có thể có Pikafish. Host tìm lại ở đó mỗi lần cần, nên cài trong lúc app đang mở vẫn dùng được ngay. `--install-pikafish` không chạy giao thức: nó giải nén bản đã tải rồi thoát. Xem [rules/pikafish.md](rules/pikafish.md).

`--stockfish` (27/12/2026, nhận nhiều lần) và `--install-stockfish`: như trên, cho Stockfish chính thức (bot `stockfish`, chỉ cờ vua). Không đổi type nào của giao thức, nên `PROTOCOL_VERSION` giữ nguyên: host cũ chỉ không có bot đó. Xem [rules/stockfish.md](rules/stockfish.md).

`--for` (27/12/2026): lấy chương trình của hệ điều hành khác, để `npm run dist` đưa engine vào gói của hệ điều hành đích. Khi đó chương trình không được chạy thử (máy này không chạy được nó). Thiếu `--for` thì là hệ điều hành đang chạy, có chạy thử. Tên lạ, hay hệ điều hành không có bản phát hành nào được ghi, thì báo lỗi.

`--saves`: thư mục lưu ván. App truyền `<userData>/saves` (biến môi trường `FOG_CHESS_SAVES_DIR` thay được, dùng cho e2e). Không có thì host vẫn chạy, chỉ các request lưu ván trả `Error`. Định dạng file: [rules/game.md](rules/game.md), mục "Lưu ván".

Nếu dữ liệu không nạp được, host **vẫn chạy**: `Hello` và `ListBrains` trả lời bình thường, còn `ListVariants` và `NewGame` trả `Error` kèm lý do, để giao diện hiện được nguyên nhân.

Thử bằng tay: `npm run host:smoke` (build rồi chạy `scripts/host-smoke.mjs`). Không dùng `echo … | chess-host`, vì cách quote khác nhau giữa các shell. Script nhận `--bin <file>` và `--data <dir>` để thử binary đã đóng gói.

## Chơi online

Không có server. **Máy tạo phòng là authority**: chess-host của máy đó giữ `GameState` của ván, ngồi một ghế cho người tại máy, mỗi khách một ghế (v19: tới năm khách), ghế còn lại là bot. Máy khách không chạy ván, chỉ gửi request và nhận `Snapshot` làm cho màu của nó, giống hệt giao diện đấu bot. Vì vậy sương và quân ẩn không bao giờ đi qua mạng (quy tắc bất biến 1).

Hai máy nối thẳng bằng WebRTC. Khi không nối thẳng được (mạng chặn, NAT đối xứng), các dòng của ván đi qua chính các broker MQTT đã chuyển tín hiệu, mã hóa bằng khóa riêng của khách đó: **relay** (mục "Relay qua broker"). Hai đường mang cùng các dòng; host và giao diện không phân biệt.

### Đường đi của một dòng

```
giao diện khách ──IPC──▶ main khách ──▶ cửa sổ net khách ══WebRTC hoặc relay══▶ cửa sổ net chủ ──▶ main chủ ──stdin──▶ chess-host
                                                                                        (đặt peer)
chess-host ──stdout──▶ main chủ ─┬─ dòng không có peer ─▶ giao diện chủ
                                 └─ dòng có peer N ─────▶ cửa sổ net chủ ══▶ khách N (bỏ peer)
```

- Khách gửi `{ id, req }` như giao diện thường. Main của chủ phòng đọc lại dòng đó (id nguyên 1..2³²−1, `req` là object có `type`, tối đa 1 MiB), dựng `RequestEnvelope` mới với `peer` là số nó cấp cho kết nối đó. Field nào khác khách gửi kèm bị bỏ. Dòng hỏng → `{ id: 0, res: Error }` trả cho khách, host không thấy.
- Phòng của ván xếp hạng: dòng `{"ladder": …}` là hai main nói với nhau (chữ ký), main giữ lại, không chuyển cho chess-host. Chủ phòng chưa thấy chữ ký của khách thì chỉ nhận `Hello`.
- Dòng ra của host có `peer` thì chỉ đi tới khách đó (bỏ `peer`); dòng không có `peer` đi tới giao diện của chủ phòng. Giao diện chủ phòng không bao giờ nhận dòng của khách.
- Kết nối của khách đứt (kênh đóng, hoặc không nghe gì 15 giây qua WebRTC, 20 giây qua relay) thì main gửi `PeerLeft { peer }`. Giao diện không gửi được `PeerLeft` (main từ chối).
- Mạng chạy trong một **cửa sổ ẩn riêng** (`net.html`, preload `net.js`), không phải cửa sổ game: WebRTC chỉ có trong Chromium, và cửa sổ game của chủ phòng không bao giờ cầm được dòng gửi cho khách.

### Mã phòng và tín hiệu

- Mã phòng: 6 ký tự trong `23456789ABCDEFGHJKLMNPQRSTUVWXYZ` (bỏ 0, 1, I, O), sinh từ 6 byte ngẫu nhiên của main (30 bit). Hiện dạng `ABC-DEF`; khi nhập, chữ thường, khoảng trắng và gạch ngang đều được chấp nhận.
- Ván xếp hạng (roadmap 42) dùng chính phòng này, chỉ khác là mã do hai app tự trao cho nhau ([rules/ladder.md](rules/ladder.md)). Khi đó `NetConfig.hide` làm offer và answer có `sdp` rỗng: không thử WebRTC, vào thẳng relay. Một bên gửi `sdp` rỗng là đủ.
- Từ mã, PBKDF2-SHA256 (100 000 vòng, salt `fog-chess room v1`) sinh 384 bit: 16 byte đầu (hex) làm tên topic `fogchess/v1/<hex>`, 32 byte sau làm khóa AES-256-GCM. Broker chỉ thấy topic (hash của mã) và bản mã; tin nhắn không giải được bằng khóa của phòng bị bỏ qua.
- Tín hiệu đi qua **MQTT 3.1.1 trên WebSocket bảo mật** tới các broker công khai không cần tài khoản: `wss://broker.emqx.io:8084/mqtt` và `wss://broker.hivemq.com:8884/mqtt`. Hai bên dùng mọi broker cùng lúc, tin trùng (cùng nonce) chỉ xử lý một lần; một broker hỏng không làm hỏng phòng. Chủ phòng thử nối lại broker mất kết nối mỗi 10 giây; mất hết quá 30 giây thì giao diện chủ phòng báo người mới không vào được nữa (người đã vào bằng WebRTC vẫn chơi tiếp; khách đi qua relay thì mất kết nối).
- Chủ phòng nghe ở `<base>/h`. Khách tự đặt id ngẫu nhiên `g` (8 byte hex), nghe ở `<base>/g/<g>`, gửi **offer** WebRTC (`{t:"offer", g, n, sdp, k}`) lên `<base>/h` mỗi 3 giây cho tới khi có **answer** (`{t:"answer", g, n, sdp, k}`), tối đa 20 giây. `k` là khóa công khai cho relay; bản trước khi có relay không gửi `k`, và khi đó chỉ thử nối thẳng. Chủ phòng nhớ answer theo `g` và gửi lại nếu offer tới lần nữa; offer tới trong lúc answer đang làm thì bị bỏ (answer sắp tới).
- Không trickle ICE: mỗi bên đợi gom địa chỉ xong (tối đa 5 giây) rồi mới gửi SDP. STUN: `stun.l.google.com:19302`, `stun.cloudflare.com:3478`. Game không kèm máy chủ TURN nào; người chơi có TURN riêng thì điền trong cài đặt (mục "TURN của người chơi"), không có thì hai máy không nối thẳng được sẽ đi qua relay. Electron tắt việc giấu IP LAN bằng mDNS (`WebRtcHideLocalIpsWithMdns`) để hai máy cùng mạng LAN, kể cả mạng LAN ảo như Radmin VPN, nối thẳng được: địa chỉ của card mạng ảo là một ứng viên ICE như địa chỉ LAN.
- Biến môi trường (cho test): `FOG_CHESS_SIGNAL_URLS` (danh sách URL cách nhau bởi dấu phẩy) thay broker; `FOG_CHESS_ICE` thay STUN (`none` = chỉ địa chỉ trong máy).

### TURN của người chơi

Roadmap 24. TURN là máy chủ chuyển tiếp chuẩn của WebRTC. Không có TURN công cộng nào miễn phí mà ổn định, nên game không kèm sẵn: ai có (tự dựng `coturn`, hay thuê) thì điền **địa chỉ, tên, mật khẩu** ở Cài đặt, mục "Máy chủ TURN". **Chỉ cần một trong hai máy** có TURN.

- `app/src/shared/turn.ts`: `turnUrls` nhận một tới bốn địa chỉ (`turn.vi-du.com:3478`, `turn:…`, `turns:…`), không ghi giao thức thì thử cả UDP lẫn TCP; `turnState` báo `none | ready | bad-address | no-account`. Chỉ `ready` mới được dùng.
- Đường đi của mật khẩu: `localStorage` của cửa sổ game → lệnh `host`/`join` (`turn?`) → main kiểm lại (`isTurnServer`) → cửa sổ net (`NetConfig.turn`) → `iceServers`. Nó **không** được gửi cho người kia, broker hay chess-host, và không ghi vào log. Nó nằm dạng chữ thường trong hồ sơ của app trên máy, như mọi cài đặt khác.
- WebRTC tự ưu tiên nối thẳng, rồi tới TURN; không được cả hai mới tới relay qua broker. `OnlineReply.via` là `"direct" | "turn" | "relay"`: `"turn"` khi cặp ứng viên được chọn có một đầu loại `relay`. Giao diện khách báo đang đi qua TURN.
- Nút **"Thử máy chủ"** (lệnh `check-turn`): cửa sổ net mở một kết nối chỉ dùng TURN và đợi ứng viên `relay` đầu tiên; có là máy chủ nhận tài khoản này. Trả lời `turn-checked`.
- Ván qua TURN vẫn mã hóa đầu cuối (DTLS của WebRTC): máy chủ TURN chỉ thấy bản mã.

### Kênh dữ liệu

- Một DataChannel có thứ tự tên `game`. Mỗi dòng JSON đi thành một hay nhiều khung: `M<dòng>` (cả dòng), `C<phần>` (còn tiếp), `E<phần>` (phần cuối); mỗi khung tối đa 16 000 ký tự; một dòng ghép lại tối đa 4 triệu ký tự. `P` là ping, gửi mỗi 4 giây; 15 giây không nhận gì thì coi kết nối đã đứt.
- Khách gửi `Hello` trước tiên: giao thức khác nhau thì khách báo "máy tạo phòng chạy phiên bản game khác" và rời phòng. Sau đó `JoinRoom`.
- Khách mất kết nối thì giao diện có nút "Kết nối lại": nối lại bằng cùng mã (thử nối thẳng, không được thì relay) rồi gửi `Reconnect { token }`. Trong lúc đó ghế được giữ và đồng hồ vẫn chạy.
- Chủ phòng thoát app hoặc host dừng thì phòng mất: khách nhận `Closed` (nếu kịp) hoặc thấy kết nối đứt. Ván online không lưu được.

### Relay qua broker

Khi nào: khách thử nối thẳng tối đa **15 giây** kể từ khi có answer (dừng sớm nếu WebRTC báo `failed`). Không được, và answer có `k`, thì khách chuyển sang relay. Đo trong e2e (khách không có UDP): khoảng 16 giây từ lúc bấm "Vào phòng" tới khi vào phòng qua relay.

- **Khóa**: mỗi lần vào phòng, hai bên sinh cặp khóa ECDH P-256 mới; `k` là khóa công khai (65 byte dạng không nén, hex). Bí mật chung ECDH (256 bit) qua HKDF-SHA256 (salt `fog-chess relay v1`, info `<g>/up` và `<g>/down`) ra hai khóa AES-256-GCM: `up` cho chiều khách → chủ phòng, `down` cho chiều ngược lại. Người chỉ biết mã phòng đọc được `k` của hai bên nhưng không tính được khóa, nên không đọc hay giả được dòng của ván; tin bị dội ngược chiều, hay tin của khách khác, không mở được.
- **Topic**: khách → chủ phòng `<base>/r/<g>/h`, chủ phòng → khách `<base>/r/<g>/g`. Chủ phòng đăng ký topic của khách **trước** khi gửi answer; khách đăng ký topic của mình trước khi gõ cửa.
- **Tin relay**: JSON `{a, s?, f?, x?}` mã hóa bằng khóa của chiều đó (12 byte IV ngẫu nhiên đứng trước, như tín hiệu). `a`: mọi khung tới số này đã tới. `s`, `f`: khung số `s` (đếm từ 1) là `f`, cắt như kênh dữ liệu (`M`/`C`/`E`, tối đa 16 000 ký tự). `x: true`: bên gửi đóng relay. Tin chỉ có `a` là xác nhận, ping, hoặc gõ cửa.
- **Mở**: khách gõ cửa (`{a: 0}`) mỗi giây, đợi tối đa 15 giây. Chủ phòng coi relay mở khi nhận tin đầu tiên mở được bằng khóa: lúc đó nó đóng kết nối WebRTC còn đang chờ của khách đó, cấp `peer` và trả lời ngay. Nối thẳng được thì relay đã chuẩn bị cho khách đó bị bỏ.
- **Tin cậy**: mỗi tin đi qua mọi broker (nên tới nhiều lần) và broker có thể làm mất tin. Khung được xếp lại theo `s`, khung trùng bị bỏ; khung chưa được xác nhận sau 2,5 giây thì gửi lại; bên nhận xác nhận sau 150 ms nếu không có khung chiều ngược mang theo `a`; không gửi gì 4 giây thì ping; không nghe gì 20 giây thì relay đóng. Khung vượt quá 1024 số so với khung đã giao thì relay đóng.
- Khách đi qua relay giữ kết nối broker như chủ phòng (nối lại broker mất mỗi 10 giây). Rời phòng thì mỗi bên gửi `x` trước khi ngắt broker, để bên kia biết ngay chứ không phải đợi 20 giây.
- Giao diện khách hiện "Hai máy không nối thẳng được nên ván đang đi qua máy chủ trung gian" (`OnlineReply.via = "relay"`). Chủ phòng không biết khách đi đường nào.
- Lỗi: answer không có `k` (máy tạo phòng chạy bản cũ) → `no direct connection could be made between the two computers`; relay không mở → `neither a direct connection nor the relay through the signalling server worked`. Giao diện dịch cả hai và gợi ý Radmin VPN.

### Giới hạn đã biết

- Máy chủ phòng có `GameState` trong bộ nhớ của chess-host: người chủ phòng sửa app hoặc đọc bộ nhớ được thì thấy được sương. Không chống được việc này khi không có server trung lập; ván online coi như chơi giữa người quen.
- Broker công khai có thể đổi chính sách hoặc ngừng chạy; khi đó thêm URL khác bằng cách sửa `DEFAULT_SIGNAL` trong `app/src/main/online.ts`.
- Relay chậm hơn nối thẳng (mỗi dòng đi lên broker rồi xuống) và phụ thuộc broker công khai: EMQX bỏ tin QoS 0 khi một client gửi quá nhanh (giới hạn `messages_rate` của nó); relay gửi lại nên chỉ chậm thêm. Mọi tin đi qua cả hai broker nên tốn gấp đôi băng thông. Đã thử qua EMQX và HiveMQ thật (`online.mjs --public`).
- Muốn nối thẳng khi mạng chặn mà không có TURN: hai người vào chung một mạng LAN ảo (Radmin VPN, ZeroTier, Tailscale). Hướng dẫn từng bước cho Radmin VPN nằm trong app (mục "Không vào được phòng?" ở màn "Chơi online") và ở `README.md`, mục "Chơi online".

## Khi sửa giao thức

1. Sửa type Rust.
2. Chạy `npm run gen:types`, rồi sửa code TypeScript cho khớp. `npm run check` fail nếu quên bước này.
3. Thay đổi không tương thích thì tăng `PROTOCOL_VERSION` ở **cả hai phía cùng lúc**: `crates/host/src/protocol.rs` và `app/src/shared/protocol-version.ts`. ts-rs không xuất hằng số, nên hằng phía TS viết tay, đặt ngoài thư mục sinh tự động (thư mục đó bị xóa mỗi lần gen).
4. Cập nhật tài liệu này.
5. Thêm bất cứ thứ gì vào `PlayerView` hay `Response` đều phải kèm test chứng minh không rò rỉ thông tin trong sương hay về quân đang mai phục.
6. Sửa hằng `PROTOCOL_VERSION` trong `scripts/host-smoke.mjs`. `crates/host/tests/host.rs` dùng chính hằng của Rust nên không phải sửa.

Lưu ý với ts-rs: field `Option` có `skip_serializing_if` phải kèm `#[cfg_attr(feature = "ts", ts(optional))]`. Thiếu thì TS ra `T | null`, không khớp với JSON (field bị bỏ hẳn).
