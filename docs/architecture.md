# Kiến trúc

## Tổng quan

```
┌──────────── Electron ────────────┐   stdin/stdout JSON lines   ┌──────── chess-host (Rust) ────────┐
│ renderer (React)                 │                             │ Host (authority)                  │
│   chỉ thấy Snapshot ──IPC──► main ── spawn ─────────────────────►│   Match: GameState = sự thật      │
│   window.chess.request(req)      │   HostClient: id → Promise  │   Brain(bot) ← view_for(bot)      │
│                                  │   dòng có peer ⇄ cửa sổ net │   trả về Snapshot(view_for(màu))  │
│ cửa sổ net ẩn (WebRTC, MQTT) ◄───┘                             │   Room: chủ phòng và khách        │
└──────────┬───────────────────────┘                             └───────────────────────────────────┘
           │ WebRTC DataChannel (tín hiệu qua MQTT công khai, mã hóa bằng mã phòng)
           ▼
   app của khách (không chạy ván, chỉ gửi request và nhận Snapshot của màu mình)
```

Vì sao thiết kế như vậy:

- **Process riêng thay cho WASM hay napi**: bot chạy native và đa luồng, không phải build addon cho từng phiên bản Electron, debug bằng cách pipe JSON, server sau này dùng lại `Host`. Đổi lại, phải build `chess-host` trên đúng hệ điều hành đích.
- **Board kiểu mailbox** (`Vec<Option<Piece>>`, bàn tới 16x16): ưu tiên rõ ràng và đúng. Engine nhanh (bitboard) làm riêng ở roadmap 02 và phải so khớp perft với core.
- **Type TypeScript sinh từ Rust bằng ts-rs** để hai phía không bao giờ lệch nhau.
- **Authority + PlayerView có ngay từ bản offline**: lên online (roadmap 07) chỉ thêm lớp truyền tải. Không có server: chess-host của máy tạo phòng là authority, khách nối thẳng vào bằng WebRTC. Chi tiết: [protocol.md](protocol.md), mục "Chơi online".

## Các crate

| Crate | Thư mục | Vai trò | Phụ thuộc |
|---|---|---|---|
| `chess-core` | `crates/core` | Luật thuần: quân, ô địa hình, biến thể, movegen, địa hình động, trạng thái ván, view. Không I/O | `serde`, `toml`, `ts-rs` (tùy chọn) |
| `chess-data` | `crates/data` | Đọc `data/` thành `Catalog` đã validate | `chess-core` |
| `chess-brain` | `crates/brain` | `trait Brain`, bot `random`, `greedy`, `alphabeta` (dựng thế từ view, tìm kiếm, lượng giá), trọng tài `arena` | `chess-core` |
| `chess-fsf` | `crates/fsf` | Bot `fsf` (roadmap 05): dịch biến thể sang `variants.ini` của Fairy-Stockfish, view sang FEN, chạy engine như process UCI riêng | core, brain |
| `chess-pikafish` | `crates/pikafish` | Bot `pikafish` (roadmap 47): nhận ra đúng luật cờ tướng, chạy Pikafish như process UCI riêng, giải nén bản phát hành | core, brain, fsf (lớp `Engine`), `sevenz-rust2` |
| `chess-stockfish` | `crates/stockfish` | Bot `stockfish` (27/12/2026): nhận ra đúng luật cờ vua và Chess960, chạy Stockfish chính thức như process UCI riêng, giải nén bản phát hành (`.zip`, `.tar.gz`) | core, brain, fsf (lớp `Engine`), `flate2` |
| `chess-host` | `crates/host` | `Host` (authority: ván đấu bot hoặc phòng online), giao thức, danh sách nước, đồng hồ, lưu ván, vòng lặp stdio | core, data, brain, fsf, pikafish, stockfish, `serde_json` |
| `chess-cli` | `crates/cli` | `list`, `show`, `play`, `selfplay`, `perft`, `fsf`, `elo`, `puzzles`, `finds`, `retag`, `appraise` | các crate trên, `clap` |

`chess-core` không đọc file, không in ra stdout, không dùng thread, đồng hồ hay random toàn cục. Dữ liệu vào dạng `&str`, ngẫu nhiên dùng `Rng` với seed truyền vào. Cùng seed thì cùng kết quả.

## API của `chess-core`

```rust
pub enum Color { White, Black, Red, Blue, Green, Yellow }   // index() 0..5, name(); opposite() chỉ cho ván hai người
pub const COLORS: [Color; 6];                       // thứ tự lượt; người chơi của biến thể là COLORS[..players]
pub struct Square { pub file: u8, pub rank: u8 }    // Display "e4"; parse("e4"); offset(df, dr, w, h)
pub struct Move { pub from: Square, pub to: Square, pub promotion: Option<String>, pub action: Option<String>, pub unit: Option<String> }
    // roadmap 23: "c4c5@infantry" (unit), "i2i6*fire" (is_fire(): hành động có ô đích), "c4g4@air_force+tank" (roadmap 25, hai quân: unit_ids()); is_in_place() = hành động không có ô đích
    // "e2e4", "e7e8=queen", "d1d1*ambush", "d5d5*stop"; Move::new(from, to), Move::action(square, AMBUSH_ACTION)
pub struct KindId(pub u16);
pub struct Piece { pub color: Color, pub kind: KindId, pub moved: bool, pub hidden: bool, pub cargo: Cargo, .. }   // hidden = đang mai phục; cargo = quân nó chở (tối đa MAX_CARGO = 2), members() = nó và quân nó chở
pub struct Board { /* width, height, cells: Vec<Option<Piece>>, tiles: Vec<u8>, borrowed: [Borrowed; 6] */ }   // index = rank*width + file
    impl Board { fn empty(w, h); fn get(sq); fn set(sq, Option<Piece>); fn squares(); fn pieces(); fn index(sq); fn area();
        fn tile(sq) -> u8; fn set_tile(sq, u8); fn tiles() -> &[u8]; fn set_tiles(Vec<u8>);
        fn borrowed(Color) -> &Borrowed; fn set_borrowed(Color, Borrowed) }   // 0 = ô thường
pub struct Borrowed { pub last_enemy: LastEnemy, pub enemy_kinds: Vec<KindId> }   // thứ quân bắt chước của một bên được mượn
pub enum LastEnemy { NotYet, Unseen, Kind(KindId) }

pub struct PieceDef { …, castling, castle_partner, en_passant: bool, detect: u8,
    glyph, icon, family: String, tags: Vec<String>, promotes_in: String,
    becomes, promotes_on_capture: String, only_royal_captures, infects, moves_again: bool, steps: u8,
    copies: Option<Copies>, sight: u8,   // kỹ năng, roadmap 04
    immobile, spares_royal, warded, respawns, mirrors, returns: bool, leaves: String, kills_captor: bool,
    explodes: u8, bomb_proof: bool, grants: String, freezes: bool, shields: u8,   // quân hầm ngục, 15/12/2026
    stealth, withdraws, pinches, paralyzes: bool, guards: u8, converts, perishes: bool,   // roadmap 20
    approaches, coordinates, pushes, cloaks: bool }   // roadmap 21; needs_fog() -> bool (stealth, cloaks); MoveRule.multi (nhảy dài)
pub enum Copies { LastEnemyMover, EnemyKinds, Victims }   // Victims: tắc kè, roadmap 21
// sheet.rs (roadmap 13): thư viện quân. Dựng một biến thể nhỏ quanh quân (quân nó nhắc tới, ô nó để lại,
// hai vua neo), bỏ vùng; sơ đồ hỏi chính movegen: mỗi ô thử bàn trống, rồi đặt quân địch, rồi thêm ngòi.
pub fn piece_card(pieces: &[PieceDef], tiles: &[TileDef], id) -> Result<PieceCard, CoreError>    // info, related, tiles
pub fn piece_sheet(pieces: &[PieceDef], tiles: &[TileDef], id) -> Result<PieceSheet, CoreError>  // size 9..15, origin, moves, captures…
// PieceInfo (variant.rs) mang luật dạng RuleInfo (Variant::rule_info) để giao diện viết thành lời; TileInfo::from_def(&TileDef).
// compose.rs (roadmap 14): chế độ × bàn × seed → biến thể. ModeDef, BoardDef đọc TOML (from_toml, validate, info()).
pub fn compose(mode: &ModeDef, board: &BoardDef, pieces: &[PieceDef], tiles: &[TileDef], seed: u64) -> Result<VariantDef, CoreError>;
pub fn compose_variant(..same..) -> Result<Variant, CoreError>;   // compose rồi Variant::build
pub struct ModeInfo { id, layer, name, name_en, description, description_en, win, fog, ambush, custom_pieces, terrain, objects, arranges, front, ranks, tiles, portals, portal_stops, portal_every, boards, clashes, includes }   // tiles, boards, clashes, includes: điền bởi chess-data (roadmap 21, 34)
// amounts.rs (roadmap 36): MapChoices { terrain, objects, portals } trong Choices.map; check(mode, parts, tiles), trimmed(mode), laid_by(mode, tiles)
// trả ModeDef với lượng đã chọn (thứ thêm vào nằm ở ModeDef.more). Catalog::check_map(choice, &map) kiểm từng phần của chuỗi chế độ.
pub struct Clash { reason, reason_en, hard }   // ModeDef::clash(&other): cứng = combine từ chối; mềm = chỉ ván mới bị từ chối (Catalog::check_offered)
// Roadmap 20: ModeDef có families (họ quân của loại cờ tùy biến; rỗng = mọi họ cũ trừ arcane), shuffle (hàng sau kiểu Chess960,
// luồng Rng riêng SHUFFLE_STREAM nên bản đồ và quân không đổi), extinction, moves_per_turn, rifle, stalemate_loses (chép sang VariantDef).
// Roadmap 18: ModeLayer { Army, Rule } (field `layer` của file); ModeDef::combine(&[&ModeDef]) -> Result<ModeDef, CoreError>
// ghép một hay nhiều loại cờ (roadmap 24: ModeDef.mix = Vec<ArmyShare>) và các cách chơi thành một ModeDef (id nối bằng COMBINE = '+'; id biến thể thay '+' bằng '_').
pub struct BoardInfo { id, name, name_en, width, height, shape, players }   // BoardShape { Rectangle, Cross, Hexagon }
// Roadmap 21: ModeDef có andernach, circe, progressive, checks_to_win; ModeDef::clash(&other) -> Option<String> (hai phần cùng nói số nước
// mỗi lượt, hoặc đếm chiếu cùng sương/mai phục); combine từ chối tổ hợp có clash. Roadmap 22: ModeDef có drops, benedict (drops với circe, benedict với mọi luật ăn quân: clash).
// ModeDef::supports(board) -> Result<(), String>: chế độ chơi được trên bàn không (mai phục chơi được với mọi số người từ roadmap 24; bàn lục giác và bàn Tam Quốc: mọi loại cờ từ roadmap 35, với quân qua được bàn đó)
// corps.rs (roadmap 23, Cờ Tư Lệnh): bộ đi bàn cờ của biến thể có quân chở quân, bắn không rời chỗ, phòng không, anh hùng.
//   Roadmap 30: cổng, bùn, ô hiệu ứng, mai phục và rừng; GameState::meet_truth đối chiếu nước với bàn thật.
// Variant::has_combined_arms() thì movegen::walk, tầm nhìn, tấn công và apply đều đi qua đây: walk(), execute(), apply_unit_move(),
// award_heroes(), lost_group(); công khai: Variant::stack, piece_value, flak_covers.
// Roadmap 25: một nước đi là của cả nhóm, một quân, hay hai trong ba quân (Unit::Pair). Tổng lực: Variant.points (PointRules { values, bonus },
// worth(piece)), GameState.points: [u32; 2]; PlayerView.points là phần mỗi bên biết.
// Roadmap 26: PointRules thêm counts (PointsCount::{Taken, Kept}), second_tenths; GameState::points_lead(variant) -> Option<i64>: Trắng hơn Đen
// bao nhiêu phần mười điểm; mọi kết quả hòa (trừ hòa thỏa thuận) đi qua on_points.

// players.rs (roadmap 15): hướng của từng người chơi.
pub enum Geometry { Square, Hex, Kingdoms, Round }   // Kingdoms: bàn Cờ Tam Quốc (roadmap 19); Round: bàn tròn, file = múi, rank = vòng (41)
// Geometry::has_seams(): bàn có chỗ đi tiếp không theo lưới (Kingdoms, Round).
pub fn round_step(…);   // một bước trên bàn tròn: vòng qua múi cuối, qua tâm thì đổi hướng (rules/game.md, mục "Bàn tròn")
pub fn grid_apart(geometry, a, b, width, height) -> u8;           // khoảng cách theo bước vua; Variant::apart dùng nó, Variant::nearness cho bot
pub fn kingdom_half(square, height) -> (u8, u8);                  // nửa bàn của ô (chủ, hàng trong nửa)
pub fn kingdom_step(square, df, dr, width, height) -> [Option<(Square, bool)>; 2];  // một bước, có thể qua sông (tới 2 ô)
pub fn unit_steps(df, dr) -> Vec<(i8, i8)>;                       // nước dài tách thành bước đơn: thẳng trước, chéo sau
// Variant (roadmap 19): annex, step(sq, df, dr) (mọi bước đi qua đây trên bàn có đường nối), abroad(color, sq),
// orient_at(color, sq, df, dr) (hướng của quân ở nửa bàn người khác), own(color, sq).
// Variant (roadmap 43, nội bộ crate): stride(sq, (df, dr), turned) -> Option<(Square, bool)>: bước tiếp theo của một nước nhiều bước; `turned` nhớ hướng đã lật khi qua tâm bàn tròn.
pub struct Frame { m: [[i8; 2]; 2], t: [i16; 2] }   // ô bàn = m·ô riêng + t; IDENTITY, mirror(h), orient(v), place, carry, own, compose
pub fn frames(players: u8, geometry: Geometry, width: u8, height: u8) -> Result<Vec<Frame>, String>;
pub fn on_hexagon(square: Square, size: u8) -> bool;
// Variant (roadmap 15): players() -> &[Color], plays(c), geometry(), next_player(c), frame(c), orient(c, v),
// is_hole(sq) (ô void), at_far_end(color, sq) (phong cấp). VOID_TILE = "void".
// GameState (roadmap 15): active_players, in_game, resign(variant, c), time_out(variant, c),
// adjudicate(variant, reason) (người còn trong ván nhiều quân nhất thắng).
// GameState (roadmap 16): agree_draw(variant) (hòa thỏa thuận, chỉ ván hai người; lời đề nghị do host giữ).
// PieceDef::capture_royal_only() -> Option<&'static str>: lý do quân chỉ chơi được với luật bắt vua (compose và Variant::build dùng chung)
pub const MAX_STEPS: u8 = 8; pub const MAX_PATH: u8 = 8;
    // MoveRule: kind (Leap | Slide | Hop | Bent | Teleport | Path | Edge | Swap | Jump), vectors, symmetry, mode, max, min,
    //           turn: Option<Turn>, only_unmoved, lame, royal_only, same_color, from_zone, to_zone
    impl PieceDef { fn from_toml(&str) -> Result<_, CoreError>; fn validate() }
pub enum Symmetry { None, Mirror, Rotate4, All8 }   // expand(&[[i8; 2]]) -> Vec<[i8; 2]>, đã bỏ trùng
pub enum Turn { Orthogonal, Diagonal, Fan }   // steps(df, dr): một hoặc hai hướng đi tiếp của nước bent; fan(df, dr): ba bước tiếp theo của nước path
pub struct VariantDef { …, win: String, ambush: Option<AmbushRules>, symbols: BTreeMap<String, String>,
    tiles: Vec<String>, map: Vec<String>, portals: Vec<[String; 2]>, one_way_portals: Vec<[String; 2]>, zones: Vec<ZoneDef>,
    events: Vec<EventDef>, goal: Option<GoalDef>, atomic: u8, forced_capture: bool, chain_captures: bool,
    stalemate_loses, extinction: bool, moves_per_turn: u8 /* 0..=3, 0 và 1 là một */, rifle: bool,   // roadmap 20, cũng có trong VariantInfo
    andernach, circe: bool, moves_by_side: Vec<u8> /* [] hoặc [w, b] */, progressive: u8, checks_to_win: u8,   // roadmap 21
    drops: Option<DropDef>, benedict, max_capture: bool, counting: Option<CountingDef> }   // roadmap 22; Variant có DropRules, CountingRules đã tra id
    // roadmap 24: repetition: Option<u8> (mặc định 3; Variant: u8, 0 = không đếm), perpetual: Option<PerpetualDef { chase, free, prized, times (26) }>,
    // roadmap 26: lineups: Vec<LineupDef { id, name, name_en, squares }>; Variant::lineups(), Lineup::places(color),
    // trade: Option<TradeDef { piece, small }>, promotions: Option<PromotionsDef { zone, on_entry, pieces }>, pass, bikjang: bool,
    // portal_cycle: Option<PortalCycleDef { every, stops }>. MoveRule có thêm again: Option<Again { Any, Line }>, shuns: Vec<String>;
    // TileDef có thêm fatal: bool, trodden_to, crumbles_to: String (is_deadly(): bom hay bẫy, không ai bị đẩy hay đặt lên đó).
// zatrikion.rs (roadmap 43): hai luật của cờ Byzantine: bare_king (chỉ còn Vua là thua), blocked_pair (hành động LIFT_ACTION nhấc hai Tốt chặn đầu nhau)
// facedown.rs (roadmap 44): cờ úp. Piece.face: Face::Up | Down(quân thật) | Fallen(quân bìa); piece.kind của quân úp là quân bìa, piece.real() là quân thật.
//   GameState::dealt(variant, seed) xáo quân (new = dealt(.., 0)); deal_under(variant, board, color, pool, rng) đặt một túi quân xuống dưới các quân úp (bot đoán bằng nó)
//   variant.dealt_squares(color), share_ground, is_let_out; variant.has_secrets() = hides() || facedown; state.hides_kinds()
//   MoveEvent.turned_up; PlayerView.facedown: Option<FaceDown>. Cách xáo KHÔNG BAO GIỜ nằm trong Variant
// Cờ nửa bàn (roadmap 46): VariantDef.covered (id quân bìa), FLIP_ACTION, NOBODY; PieceDef.prey; quiet_limit. variant.shows_all_the_same(): không ai biết hơn ai
// Hai đội hai bàn (roadmap 46): VariantDef.tables; variant.partner, rival, same_side; Hands = [Vec<u8>; 6]; PlayerView.hands: Vec<PlayerHand>;
//   GameState::at_its_table(variant): bàn của người tới lượt như một ván hai người (bot nghĩ trên đó); at_table(variant, bàn): của bàn nêu tên (roadmap 48)
//   variant.at_the_table(bàn): (người ngồi dưới, người ngồi trên); on_its_table, square_at_table: đổi ô giữa cả bàn 18 cột và bàn của mình
//   chess_brain::partner (roadmap 48): Call { wants, keep }, Brain::hear(&Call); needs(variant, view): thứ chắc chắn quyết định bàn của mình;
//   win_together: đòn thắng cần nước của cả hai người. chess_brain::mate: left_out(variant), MateSolver::decided cho ván hai đội
// repetition.rs (roadmap 24, 26): by_position(…): thế lặp đủ số lần ở ván không che gì, cho mọi số người; by_sight(variant, trail): ván có gì
// bị che, mỗi người xét trên bàn mình thấy (view::seen_board); trail là các bàn từ lần ăn quân cuối. Kết quả là Ruling { Draw, Lose(người, lý do) }.
// GameState (roadmap 26): new(variant) bắt đầu bằng việc xếp quân khi có [[lineups]] (is_arranging(), hành động ARRANGE_ACTION, Đen trước);
// lined_up(variant) là thế viết trong file, vào ván ngay (perft, FEN, test dùng nó). after_pass(): đối thủ vừa bỏ lượt.
// Variant (roadmap 24): portals_move(), portal_stop(ply) -> u8, portals_at(stop) -> &[Portal]; chặng hiện tại nằm trên Board (portal_stop()),
// nên movegen, view và bot cùng dùng một bàn. GameState::finish đổi chặng cuối mỗi lượt.
// Variant::moves_in_turn(color, ply) -> u8 (số nước của lượt đó), has_long_turns() -> bool (roadmap 21)
// WinCondition (win của biến thể): CaptureRoyal, Checkmate, CaptureAll (roadmap 22), LoseAll (roadmap 29, ăn hết để thắng;
// Variant::has_no_royal(): capture_all hay lose_all, build bỏ royal và nhập thành của mọi quân, từ chối sương, drops, circe, extinction, checks_to_win)
pub struct GoalDef { zone: String, pieces: Vec<String> }   pub struct Goal { zone: usize, kinds: Vec<bool> }   // GoalInfo { zone, pieces } trong VariantInfo
    impl VariantDef { fn from_toml(&str) }     // derive Default
pub const PLAIN_TILE: &str = "plain";
pub enum Access { All, None, Tags }
pub struct TileDef { id, name, symbol, enter: Access, enter_tags, pass: Access, pass_tags, explodes: u8, broken_by: Vec<String>,
    sight: u8, conceals, sanctuary, slows: bool, drift: Option<[i8; 2]>, transforms_to: String, switch: bool, flips_to: String }   impl TileDef { fn from_toml(&str); fn validate() }
pub struct TileKind { … }   impl TileKind { fn lets_in(&[String]) -> bool; fn lets_through(&[String]) -> bool }
pub struct Portal { pub a: Square, pub b: Square, pub one_way: bool }   // một chiều: chỉ a là lối vào
pub struct TerrainEvent { pub first: u32, pub every: u32, pub set: Vec<TileChange> }   // is_due(ply), next_after(ply)
pub struct Push { pub piece: Piece, pub from: Square, pub to: Option<Square> }       // quân bị địa hình đẩy
pub struct AmbushRules { pub max_hidden: u8 }
pub const AMBUSH_ACTION: &str = "ambush";   // và STOP_ACTION = "stop", DROP_ACTION = "drop" (roadmap 22; Move::is_drop())
    // module ambush là riêng tư của crate: believed_board(&Variant, &Board, viewer) -> Cow<Board>,
    // is_concealed, collision(variant, truth, believed, candidate) -> Reality { AsPlanned, Diverted(Candidate), Blocked(..) }
    // is_covered / is_secretive: quân trong rừng (ô conceals) được xử lý như quân ẩn
    // module terrain cũng riêng tư: advance(&Variant, &mut Board, ply, mover) -> Vec<Push> (sự kiện, đẩy quân, dòng chảy);
    // flip(&Variant, &mut Board) -> Vec<Push> (cần gạt)
pub struct Variant { …, pub atomic: u8, pub forced_capture: bool, pub chain_captures: bool }       impl Variant { fn build(&VariantDef, &[PieceDef], &[TileDef]) -> Result<Variant, CoreError>;
    fn kind(KindId); fn kinds(); fn kind_by_id(&str); fn initial_board(); fn info() -> VariantInfo; fn summary() -> VariantSummary;
    fn tile_kinds(); fn tile_kind(u8); fn tile_by_id(&str) -> Option<u8>; fn portals(); fn portal_exit(stop: u8, Square) -> Option<Square>;
    fn zones(); fn in_zone(zone, Color, Square) -> bool; fn events(); fn has_map() -> bool;
    fn tiles_at(ply) -> Vec<u8>; fn next_terrain_change(ply) -> Option<u32>;
    fn has_copiers(); fn has_teleporters(); fn has_bombs(); fn has_auras(); fn has_granters(); fn has_breakers() -> bool;
    fn has_cover(); fn has_sanctuaries(); fn has_slow_tiles(); fn has_drift() -> bool; fn goal() -> Option<&Goal>;
    fn is_portal_end(Square) -> bool; fn map_changes_with_moves(); fn map_may_change() -> bool }   // map_may_change: hash lặp thế và khóa bot tính lưới ô
    // PieceKind có becomes, promotes_on_capture, leaves, grants: Option<KindId>, leaves_tile: Option<u8>, steps, copies, sight, teleports,
    // các cờ kỹ năng, breaks: Vec<bool> (theo chỉ số loại ô); may_be_copied(), granted_moves_only()

pub mod movegen {
    fn moves_for(&Variant, &Board, Color) -> Vec<Move>;
    fn captures_for(&Variant, &Board, Color) -> Vec<Move>;           // phần ăn quân hoặc phong cấp của moves_for, cùng thứ tự; cho quiescence của bot
    fn moves_from(&Variant, &Board, Square) -> Vec<Move>;
    fn destinations_from(&Variant, &Board, Square) -> Vec<Square>;   // không nhân theo lựa chọn phong cấp
    fn has_any_move(&Variant, &Board, Color) -> bool;
    fn is_attacked(&Variant, &Board, Square, by: Color) -> bool;     // dùng cho chiếu và nhập thành; bỏ qua quân ở quá xa (tầm ăn của loại quân)
    fn mobility(&Variant, &Board, Color) -> usize;                   // số nước thô (không loại trùng), cho lượng giá của bot
    fn play(&Variant, &mut Board, &Move) -> Result<Option<Piece>, CoreError>;  // đi một nước trên bàn trần (không luật của ván), trả quân bị ăn
    fn takeable(&Variant, &Board, by: Color) -> Vec<bool>;   // roadmap 35: ô nào có quân mà `by` ăn được; mỗi quân của `by` chỉ đi một lần, khớp `is_attacked`
    fn threats(&Variant, &Board, by: Color, target: Square) -> (usize, Vec<(Square, Square)>);  // số nước của `by`, và các nước (từ, tới) sau đó `by` tấn công `target`; cho bot trong sương
    fn jump_over(&Variant, &Piece, from: Square, to: Square) -> Option<Square>;  // ô quân bị nhảy qua nếu (from, to) là một nước jump; cho xếp nước của bot
    pub struct EnPassant { pub target: Square, pub victim: Square }
}   // các hàm trên làm việc trên một Board trần: có nhập thành, không có bắt tốt qua đường (cần lịch sử ván)

pub struct GameState { pub board, pub to_move, pub ply: u32, pub outcome: Option<Outcome>, pub history: Vec<MoveEvent>,
    pub en_passant: Option<EnPassant>, pub halfmove_clock: u32, pub pending: Option<Pending>,
    pub checks: [u8; 2] /* roadmap 21: số lần Trắng, Đen đã chiếu khi checks_to_win > 0 */, /* hash các thế cờ, riêng tư */ }
pub struct Pending { pub square: Square, pub moves_left: u8, pub may_stop: bool, pub chain: bool, pub any_piece: bool }   // lượt nhiều nước chưa xong; may_stop = false: nước thêm bắt buộc của moves_again hoặc chuỗi ăn; chain = ăn liên tiếp, chỉ còn nước jump; any_piece (roadmap 20, moves_per_turn): nước tiếp theo đi quân nào cũng được, square bỏ qua
pub const STOP_ACTION: &str = "stop";
    // roadmap 24: Pending.again: Option<Square> (giữa hai bước của Lion: ô bước đầu bắt đầu); PASS_ACTION = "pass" (Move::action tại ô quân royal của mình);
    // GameState::faces() (hai quân royal đối mặt, chỉ khi bikjang), trade_allows (riêng tư: luật đổi Lion lọc trong legal_moves)
    // roadmap 23: Pending có thêm deploy, spent (đổ quân từng quân một); MoveEvent có thêm cargo, boarded, shot_down, heroes; FIRE_ACTION = "fire"
    // roadmap 22: hands: [Vec<u8>; 2] (theo KindId, chỉ khi có [drops]), struck: Vec<Square> (max_capture), count: Option<Count> ([counting])
    impl GameState { fn new(&Variant); fn from_fen(&Variant, &str) -> Result<GameState, CoreError>;
        fn from_setup(&Variant, Setup) -> Result<GameState, CoreError>;   // roadmap 22: Setup { board, to_move, en_passant, halfmove_clock, ply, pending, struck, hands, checks, count }; Setup::new(board, to_move)
        fn side_victims(&Variant, &Move) -> Vec<Piece>;   // roadmap 22: quân chết hay đổi phe ngoài quân bị ăn ở ô đích, cho bot
        fn from_board(&Variant, Board, to_move, Option<EnPassant>, halfmove_clock, ply, Option<Pending>) -> Result<GameState, CoreError>;  // validate cỡ bàn, ô, id quân, mỗi bên có quân royal
        fn legal_moves(&Variant); fn in_check(&Variant) -> bool;
        fn moves_to_try(&Variant) -> Vec<Move>;   // cho tìm kiếm của bot: legal_moves chưa lọc nước để Vua bị chiếu (apply từ chối các nước đó); bắt buộc ăn thì vẫn là legal_moves
        fn apply(&mut self, &Variant, &Move) -> Result<MoveEvent, CoreError>; fn resign(Color); fn time_out(Color) }
pub struct MoveEvent { mv, color, piece: KindId, captured: Option<Piece>, captured_on: Option<Square>, promoted_to: Option<KindId>,
    landed: Square, revealed: Option<Square>, secret: bool, pushed: Vec<Push>,
    transformed: Option<KindId>, destroyed: Vec<(Square, Piece)> }   // không Serialize, không rời authority
pub fn perft(&Variant, &GameState, depth: u32) -> u64;

pub enum Outcome { Win { winner: Color, reason: WinReason }, Draw { reason: DrawReason } }  // serde tag = "type"
pub enum WinReason { RoyalCaptured, Checkmate, Resignation, Timeout, Goal, Stalemate, Extinction, Checks, AllCaptured, GroupLost, Points, PerpetualCheck, PerpetualChase, GaveAway }   // serde snake_case; GaveAway (lose_all, mất hết quân hay hết nước): roadmap 29; Timeout qua GameState::time_out(Color); Stalemate (stalemate_loses), Extinction: roadmap 20; Checks (checks_to_win): roadmap 21; AllCaptured (capture_all): roadmap 22; Perpetual…: roadmap 24
pub enum DrawReason { NoMoves, MoveLimit, FiftyMoves, Repetition, Agreement, Counting, Bikjang, Passes }  // serde snake_case; Agreement: roadmap 16; Counting: roadmap 22; Bikjang, Passes: roadmap 24

pub enum ViewCell { Fog, Empty, Piece { color: Color, kind: String, hidden: bool } }  // serde tag = "type"
pub struct Collision { pub landed: Square, pub blocker: Square }
pub struct PlayerView { variant, width, height, perspective, to_move, ply, cells: Vec<ViewCell>, in_check: bool,
    legal_moves: Vec<Move> /* rỗng nếu không phải lượt mình */, tiles: Vec<u8>, next_terrain_change: Option<u32>,
    my_last_move: Option<Move>, my_last_landing: Option<Square>, collision: Option<Collision>, opponent_last_move: Option<Move>, outcome: Option<Outcome>,
    unmoved: Vec<Square>, en_passant: Option<EnPassant>, halfmove_clock: Option<u32>,   // sổ sách công khai, xem rules/fog.md
    lost: Vec<Square>,   // roadmap 03: ô quân mình vừa bị ăn/nổ trong lượt gần nhất của địch
    continuation: Option<Continuation>, copying: Option<Copying>,   // roadmap 04
    carried: Vec<Carried>, shot_down: Option<Square>,   // roadmap 23: quân trên các quân chở trong cells; ô máy bay mình vừa bị bắn rơi
    portals: Option<Vec<Portal>>, facing: bool,   // roadmap 24: chỗ cổng đang đứng khi cổng dời chỗ; hai quân royal đối mặt
    checks: Vec<u8>,   // roadmap 21: GameState.checks khi checks_to_win > 0, không thì rỗng
    hand: Vec<HandPiece>, opponent_hand: Option<Vec<HandPiece>>, promoted: Vec<Promoted>, count: Option<Count> }   // roadmap 22
pub struct Continuation { pub square: Square, pub moves_left: u8, pub may_stop: bool, pub chain: bool, pub any_piece: bool, pub again: Option<Square> /* roadmap 24 */ }
pub struct Copying { pub last_enemy: Option<String>, pub enemy_kinds: Vec<String> }
pub fn view_for(&Variant, &GameState, perspective: Color) -> PlayerView;
pub fn revealed_view(&Variant, &GameState, perspective: Color) -> PlayerView;   // roadmap 16: bàn thật, không sương, không nước; chỉ cho ván đã kết thúc (xem lại ván)
pub fn visible_squares(&Variant, &Board, Color) -> Vec<bool>;

pub struct Rng;  // SplitMix64: new(seed), next_u64, below(n), index(len), fork()
pub enum CoreError { Parse{what, message}, InvalidData(String), IllegalMove(String), GameOver, NotAllowed(String) }  // impl Display + Error
```

Ghi chú:

- Type nào đi qua giao thức mang `#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]`. Field `Option` thêm `#[serde(default, skip_serializing_if = "Option::is_none")]` và `#[cfg_attr(feature = "ts", ts(optional))]`.
- `PlayerView.cells` đánh chỉ số giống `Board`: `cells[rank * width + file]`, phần tử đầu là a1.
- `Board::empty` và `Board::set` cho phép dựng thế cờ mà biến thể không chấp nhận (bàn chỉ có một Dragon, không có vua) để test movegen. `Variant::build` thì vẫn validate đầy đủ.
- `GameState::apply` không đổi trạng thái khi trả lỗi.
- `MoveEvent` (quân nào đi, ăn quân gì) ở lại trong authority: không có `Serialize`, không nằm trong view. `captured_on` là ô quân bị ăn đứng (khác ô đích khi bắt tốt qua đường); `view_for` chỉ lấy ra ô quân của người nhận bị ăn hay bị nổ (`lost`).
- **Một bộ đi bàn cờ cho mọi thứ.** Trong `movegen`, hàm `walk` sinh `Candidate { from, piece, to, landing, how }` cho chín kiểu nước (`leap`, `slide`, `hop`, `bent`, `teleport`, `path`, `edge`, `swap`, `jump`; `slide` và `bent` có thể có `min`), xét ô địa hình, cổng và vùng ở từng bước; quân đứng trong bùn chỉ giữ các nước tới ô kề bên. `Candidate::taken_on()` là ô của quân bị ăn (khác `landing` khi bắt tốt qua đường và khi nhảy kiểu cờ đam: `How::Jump { victim }`); chiếu, tầm ăn và va chạm đều xét ô đó. `How::Path` mang chuỗi bước (`PathSteps`) để `ambush::collision` đi lại đúng đường; `How::Edge` mang chiều chạy. `walk` cũng áp các kỹ năng ảnh hưởng tới nước đi: quân bất tử và quân royal (trước quân `spares_royal` hay khi được che chắn) không bị ăn, quân `warded` không bị dịch chuyển ăn, quân bị đóng băng không có nước, quân kề quân `grants` có thêm bộ rule được ban, quân bắt chước dùng rule mượn từ `Board::borrowed`, nước dịch chuyển coi ô trong mặt nạ `unseen` (ô bên đi không thấy) là trống, và Basilisk/Heir địch đứng trong mặt nạ đó bị bỏ qua (`apply` xét lại trên bàn thật: `aura_blocker`). Tầm nhìn dùng chế độ `vision`: không có dịch chuyển hay đổi chỗ, không đóng băng, mọi luật bảo vệ bị bỏ qua, quân bắt chước thấy cả rule riêng lẫn rule mượn. Danh sách nước, `is_attacked`, `has_any_move` và tầm nhìn đều dựng trên nó, nên một kiểu nước mới chỉ cần cài một chỗ.

Ba chỗ chỉ để chạy nhanh, không đổi kết quả (16/12/2026, test so với cách tính chậm ở `crates/core/tests/movegen.rs`):

- Mặt nạ `unseen` là `movegen::Unseen`, chỉ tính tầm nhìn khi một nước thật sự hỏi tới một ô sương (dịch chuyển, Basilisk/Heir địch đứng cạnh). Trước đó mỗi `apply` ở biến thể sương có quân dịch chuyển hay hào quang tính tầm nhìn hai lần.
- `Variant` giữ **tầm ăn** của mỗi loại quân (`capture_reaches`: khoảng cách vua tối đa mà rule ăn quân tới được; không giới hạn với slide không `max`, `bent`, `hop`, dịch chuyển, `edge`, quân bắt chước, và mọi quân khi bản đồ có cổng). `is_attacked` bỏ qua quân ở xa hơn tầm đó, tính cả rule quân kề bên ban cho.
- `threats` đi một lượt mọi quân của `by` về phía `target`, đánh dấu các ô nằm trên đường có thể dẫn tới đích (`Walk.crossed`: ô đi qua của tia chứa đích, màn của `hop`, cả đường `path`, mép bàn khi đích ở mép, ô cổng). Quân không đứng trên các ô đó, không đóng băng hay ban nước, thì nhấc lên đặt xuống không đổi việc quân khác có tấn công đích hay không, nên khỏi gọi lại `is_attacked`. `to` là ô người chơi nêu, `landing` là ô quân hạ xuống (khác nhau khi qua cổng).
- **Kỹ năng sau nước đi nằm trong `GameState::apply`**: `movegen::execute(variant, board, candidate, promotion)` đi quân (cả đổi chỗ, quay về sau khi ăn, để lại quân, phá ô), `final_square` cho ô quân dừng; rồi biến đổi quân (`transform`, cả `mirrors`), `settle` xử lý mọi cái chết (quân bị ăn, chết theo, nổ dây chuyền, bom, hồi sinh, quân bị hồi sinh đè), rồi `next_step` quyết định lượt còn tiếp không. Lượt chưa xong thì `end_step` chỉ ghi `MoveEvent` vào lịch sử, không gọi `finish` (không đổi bên, ply, địa hình). `finish` cập nhật `Board::borrowed` cho biến thể có quân bắt chước.
- **Bản đồ nằm trên `Board`** (`tiles`), nên bàn mỗi bên tin và bàn thật mang cùng lưới ô, và `terrain::advance` đổi lưới ô ngay trong `GameState::finish` sau mỗi nước (cả dòng chảy của bên vừa đi). Ô tác động khi quân dừng (kho báu, cần gạt) chạy trong `apply`, sau biến đổi quân và trước `settle` (`tile_effects`); nổ của ô bom và của `atomic` cùng vào `settle`. Đích (`[goal]`) xét trong `outcome` sau mỗi lượt.
- **Sinh nước đi có ba tầng.** `movegen` sinh nước pseudo-legal trên một `Board`. `GameState` thêm bắt tốt qua đường, và ở `checkmate` lọc bỏ nước để quân royal bị tấn công. Khi biến thể có mai phục, `GameState` chạy `movegen` trên **bàn bên tới lượt tin** (`ambush::believed_board`), rồi `apply` đối chiếu nước đã chọn với bàn thật (`ambush::collision`). Biến thể không có mai phục thì bàn tin chính là bàn thật, không tốn thêm gì.
- `legal_moves` vì thế là "nước bên tới lượt được phép thử": mọi nước trong đó đều được `apply` chấp nhận, nhưng kết quả có thể bị cắt ngắn bởi quân ẩn.
- Lượt nhiều nước: `MoveEvent` của mỗi bước nằm trong `history`, hành động `stop` cũng vậy. Ai đọc `history` để biết "nước cuối của một bên" phải bỏ qua `stop` (`view_for` đã làm).
- Tốc độ: `perft` trên `standard` đạt khoảng 0,5 triệu nút/giây ở bản release (d5 = 4.865.609 trong 9 giây). Bot `alphabeta` dùng thẳng `GameState` của core (không có bitboard riêng, nên luật không thể lệch với perft); kèm lượng giá, nó tìm được 30 000–120 000 nút/giây tùy biến thể. Số đo ở [rules/bots.md](rules/bots.md).

### Chuẩn bị ván, lý do không đi được (roadmap 28)

```rust
pub mod compose { pub struct Sources<'a> { pieces, tiles, variants }   // walkers(board): quân đi được trên bàn đó (lục giác, Tam Quốc; roadmap 35); fights_together(board): quân Cờ Tư Lệnh (roadmap 33)
    pub fn compose_with(&ModeDef, &BoardDef, &Sources, seed: u64, &Choices) -> Result<VariantDef, CoreError>;   // compose() = không chọn gì
    pub fn compose_game(..same..) -> Result<Variant, CoreError>;   // compose_with + Variant::build, chỉ dựng một lần (roadmap 34)
    pub fn muster(&ModeDef, &BoardDef, &Sources, percent: u32) -> Result<Muster, CoreError>;                   // luật xếp quân
    pub fn placeable(&ModeDef, &BoardDef, &Sources) -> Result<Vec<&PieceDef>, CoreError>; }                    // quân đặt được vào thế cờ
pub mod choices { struct Choices { bans, armies, position, legacy_portals, legacy_castling, fischer_castling, legacy_lineups, legacy_maps, legacy_rules, legacy_sea, legacy_starts, legacy_guests, map }  struct Muster { …, barred }   // barred: ô xuất phát không nhận quân nào (roadmap 33)
    fn check(army, bans); fn draw(bans, rng); fn ban(bans, rng); fn ordinary(bans)
    fn piece_cost(&PieceDef) -> u32; fn copy_limit(cost) -> Option<usize>;
    fn check_start(&Variant, &GameState, both: bool); fn position_start(&Variant, &PositionDef, home: &Variant) -> Result<GameState, CoreError> }
pub fn GameState::obstacle(&self, &Variant, from, to: Option<Square>) -> Option<Obstacle>;   // explain.rs, tính trên bàn người hỏi tin
pub fn GameState::to_fen(&self, &Variant) -> Option<String>;   // đọc lại được bằng from_fen; None khi FEN không diễn được
pub fn GameState::lineups(&self, &Variant) -> Vec<&Lineup>;      // roadmap 33: cách xếp quân đã chọn, Đen trước (PlayerView.lineups)
pub mod scatter { pub struct ScatterDef { terrain, percent, objects, portals, portal_stops, portal_every, events: Vec<ScatterEvent> }   // roadmap 33: bảng [scatter] của biến thể; roadmap 40: cổng và ô biến đổi
    pub fn scattered(&VariantDef, pieces, tiles, seed: u64) -> Result<Variant, CoreError>; }   // biến thể với bản đồ rải theo seed, mọi số người và mọi hình bàn (roadmap 37); không có [scatter] thì như Variant::build
    // mirrored(..): bản đồ đối xứng của ván lưu trước roadmap 34
mod lay;   // roadmap 34, nội bộ: đặt ô và cổng ở chỗ ngẫu nhiên: Floor (ô trống, ô dưới quân, ô kề vua, phần bàn của từng người) + Load (vật thể, địa hình, số cổng) -> Laid
```

Ngoài core: `chess_data::Puzzle` và `Catalog::{puzzles, compose_with, muster, placeable, sources}`; roadmap 34: `Catalog::check_offered(choice)` (hai phần triệt tiêu nhau thì ván mới bị từ chối, ván lưu thì không), `Catalog::mirrored_variant_for(id, seed)`; `chess_brain::mate::MateSolver` (`solutions`, `lost`, `best_defence`: duyệt hết trong giới hạn nút).

## Các crate còn lại

**`chess-data`**: `Catalog::load(dir)` đọc `pieces/*.toml`, `tiles/*.toml` (thư mục này tùy chọn), `modes/*.toml` và `boards/*.toml` (tùy chọn, roadmap 14; ghép thử mọi chế độ × bàn với seed 0 khi nạp, chia cho mọi nhân CPU bằng `side_by_side`) rồi `variants/*.toml` theo thứ tự tên file không tính đuôi, và validate mọi file (id quân và id ô phải trùng tên file, tag của ô phải có quân khai báo, id biến thể không trùng, phải có ít nhất một biến thể). `Catalog::tiles()` trả các loại ô. `Catalog::load_default(Option<&Path>)` chọn thư mục theo thứ tự: tham số, `CHESS_DATA_DIR`, `find_data_dir()`. `summaries()` trả danh sách cho giao diện. `modes()`/`boards()` (loại cờ rồi cách chơi, mỗi lớp theo `order`; bàn theo diện tích), `mode_infos()`, `board_infos()`, `mode(choice) -> Result<ModeDef, String>` (roadmap 18: đọc `army+rule+…` theo thứ tự bất kỳ, xếp cách chơi theo danh sách, thiếu loại cờ thì lấy loại cờ đầu; `LEGACY_MODES` giữ `chaos` của roadmap 14 đúng như cũ), `compose(mode, board, seed) -> Result<Variant, String>` (nhận chuỗi như `mode`). `variant(id)` là biến thể viết tay như file ghi; `variant_for(id, seed)` (roadmap 33) là biến thể của ván có seed đó, với bản đồ `[scatter]` đã rải (host dùng nó cho mọi ván của biến thể viết tay); biến thể có `[scatter]` được thử với seed `0, 1, 2, u64::MAX` khi nạp.

**`chess-brain`**:

```rust
pub trait Brain: Send {
    fn id(&self) -> &'static str;
    fn choose_move(&mut self, &Variant, &PlayerView) -> Option<Move>;
}
// trait Brain còn có fn observe(&Variant, &PlayerView, played: &Move): nạp ván lưu thì bot nhớ lại như lúc chơi
pub const AVAILABLE: &[(&str, &str)];        // (id, mô tả tiếng Việt); DESCRIPTIONS_EN cùng thứ tự
pub fn create(id: &str, seed: u64) -> Option<Box<dyn Brain>>;
pub const LEVELS: u32 = 5; pub const DEFAULT_LEVEL: u32 = 4;   // roadmap 06
pub fn create_level(id, seed, level) -> Option<Box<dyn Brain>>; pub fn has_levels(id) -> bool;
pub fn alphabeta_level(level) -> (Limits, blunders_per_thousand);
pub mod arena { fn play_game(..); fn play_match(..);   // trọng tài cho bot đấu bot; roadmap 29: hơn hai người thì A ngồi ghế i % số người, B mọi ghế khác
    fn performance(games: &[(f64, f64)]) -> Option<(f64, f64)> }   // roadmap 24: Elo và sai số 95% từ (Elo đối thủ, điểm)
pub struct AlphaBetaBrain;  // new(seed): 500 ms/nước (PLAYER_TIME); with_limits(seed, Limits); with_level(seed, level); last_search(); last_fog(); belief(); with_judges(Vec<Box<dyn Judge>>) (roadmap 41)
pub mod position {          // dựng GameState chỉ từ PlayerView
    struct Position { state: GameState }  fn Position::from_view(&Variant, &PlayerView) -> Result<Position, PositionError>;
    fn Position::from_view_and_board(&Variant, &PlayerView, Board) -> Result<Position, PositionError>;  // view + một bàn đoán
    fn view_board(&Variant, &PlayerView) -> Result<Board, PositionError>;   // bàn chỉ có quân nhìn thấy
    enum PositionError { NoRoyalInSight(Color), Mismatch(String) }
    fn position_key(&Variant, &GameState) -> u64;   // khóa Zobrist cho bảng chuyển vị và lặp thế; tính cả pending, borrowed, ô bom
}
pub mod search {            // roadmap 03 dùng lại
    struct Limits { nodes: u64, depth: u32, time: Option<Duration> }  // Limits::nodes(n): tất định; Limits::time(d)
    struct SearchResult { best: Option<Move>, score: i32, depth: u32, nodes: u64 }   // score gần MATE = thắng/thua chắc
    fn search(&Variant, root: &GameState, moves: &[Move], history: &[u64], Limits) -> SearchResult;
    // nước mà sau đó cùng một bên đi tiếp (lượt nhiều nước) không đổi dấu điểm; mỗi bước tốn một ply độ sâu
    enum Eval { Full, Fog }   // lượng giá dùng trong cây
    fn score_moves(&Variant, root: &GameState, moves: &[Move], depth: u32, Eval, Limits) -> Option<Vec<Option<i32>>>;  // điểm từng nước, cửa sổ đầy
}
pub mod eval { fn evaluate(&Variant, &GameState) -> i32; fn evaluate_board(&Variant, &Board, to_move) -> i32;   // điểm của bên tới lượt
    fn evaluate_fog(&Variant, &GameState) -> i32; const ROYAL_THREAT: i32 }   // vật chất ± quân royal bị tấn công, cho các lần đoán
pub mod belief {            // roadmap 03: bot nhớ gì về quân địch trong sương
    struct Ghost { kind, square, seen_at, in_sight, gone, unmoved }
    struct Beliefs { … }   // roadmap 35: một Belief cho mỗi đối thủ (ván sương hơn hai người); fn update, chose, draw(.., count, &mut Rng) -> Vec<Board>
    struct Belief  fn update(&Variant, &PlayerView); fn chose(.., &Move); fn ghosts() -> &[Ghost]; fn sampler(.., &Board) -> Sampler
    struct Sampler  fn draw(&Variant, &mut Rng) -> Board   // một lần đoán bàn thật
}
pub mod fog {               // roadmap 03: chọn nước trên nhiều lần đoán, chạy trên vài thread, gộp theo thứ tự đoán
    struct FogChoice { best: Move, guesses: usize, judged: usize, scores: Vec<(Move, Option<i64>)> }   // scores: kỳ vọng thắng trung bình trừ phạt lặp, phần triệu
    fn choose(&Variant, &PlayerView, &Belief, moves: &[Move], repeats: &[u32], Limits, &mut Rng, judges: &mut [Box<dyn Judge>]) -> Option<FogChoice>;
    trait Judge: Send { fn judge(&mut self, &Variant, guess: &GameState, moves: &[Move]) -> Option<Vec<Option<i32>>>; }   // roadmap 41: chỉ nhận bàn đoán
    fn threads() -> usize;   // số bàn đoán chấm cùng lúc, tối đa 4
    // repeats[i]: số lần bot đã đi moves[i] từ đúng cảnh này (AlphaBetaBrain nhớ theo khóa cảnh của view)
}
// mod sight (riêng): dự phòng khi không đoán được thế nào, tìm nước ăn quân qua lại trên bàn nhìn thấy
```

```rust
pub const UNFAIR_LEVEL: u32 = LEVELS + 1; pub const UNFAIR_TIME: Duration;   // roadmap 14: mức 6
pub mod seer {              // bot nhìn xuyên sương, chỉ host dùng, chỉ ván offline
    trait Seer: Send { fn id(&self) -> &'static str; fn choose_move(&mut self, &Variant, &GameState) -> Option<Move>; }
    struct SeeingSearch;    // new(seed): SEER_TIME 1,5 s/nước; with_limits(seed, Limits); id() = "alphabeta"
}
```

`trait Brain` không bao giờ nhận `GameState`. Bot nhìn xuyên sương là trait riêng `Seer` (trên), không bao giờ là `Brain`. `fog` là chỗ duy nhất của `chess-brain` dùng thread (`std::thread::scope`); kết quả gộp theo thứ tự lần đoán nên giới hạn theo số nút vẫn tất định.

**`chess-fsf`** (roadmap 05, chi tiết ở [rules/fsf.md](rules/fsf.md)):

```rust
pub fn fsf_variant(&Variant) -> Result<FsfVariant, Vec<String>>;   // một mục [fc-<id>] của variants.ini, hoặc mọi lý do không dịch được (tiếng Việt)
pub fn fsf_section(&Variant) -> Result<FsfVariant, Vec<String>>;   // như trên nhưng luôn là mục ini, kể cả khi fsf_variant chọn `xiangqi` có sẵn của engine
pub fn is_xiangqi(&Variant) -> bool;   // bản dịch trùng hẳn cờ tướng của engine (Pikafish hỏi hàm này)
pub fn is_chess(&Variant) -> bool;     // bản dịch trùng các dòng của cờ vua, không kể chỗ quân đứng (Stockfish hỏi hàm này; Chess960 cũng là cờ vua)
pub struct FsfVariant { name, ini, builtin: bool, … }  fn letter(KindId) -> char; fn promotion_style(KindId) -> PromotionStyle
    // builtin (roadmap 29): name là biến thể có sẵn của engine (janggi, xiangqi…), ini rỗng, chỉ cần select_variant
pub fn view_fen(&FsfVariant, &Variant, &PlayerView) -> Result<String, String>;   // từ chối view có sương hoặc quân ẩn
pub fn before_the_pass(&FsfVariant, &Variant, &PlayerView) -> Result<Option<(String, String)>, String>;   // roadmap 29: đối thủ vừa bỏ lượt → (FEN trước đó, nước bỏ lượt)
pub fn uci_move(&FsfVariant, &Variant, &PlayerView, &Move) -> Result<String, String>;
pub fn find_move(&FsfVariant, &Variant, &PlayerView, uci: &str) -> Option<Move>;    // tìm trong view.legal_moves
pub mod betza { struct Moves; fn from_betza(&str) -> Moves; fn to_betza(&Moves) -> Result<String, String> }  // chép đúng bộ đọc của FSF 14
pub mod engine { enum Budget { Time(Duration), Nodes(u64) }
    struct Engine  fn start(binary, work_dir); fn load_variants(file_name); fn select_variant(name);
        fn set_option(..); fn legal_moves(fen) -> Vec<String> /* go perft 1 */; fn best_move(fen, Budget) -> Option<String>;
        fn best_move_after(fen, played: &[String], Budget, only) /* position fen … moves …, roadmap 29 */ }
pub struct FsfSetup { pub binary: PathBuf, pub work_dir: PathBuf }
pub struct Session;   // start(&FsfSetup, &Variant): nạp biến thể và so perft 1 ở thế ban đầu với core; choose(..)
pub struct FsfBrain;  // impl Brain; trong sương là AlphaBetaBrain có FsfJudge (guesser()); new(setup, seed): 500 ms/nước; with_budget(..); with_level(setup, seed, level); with_rating(setup, seed, elo, time) (UCI_Elo trong RATINGS = 500..=2850, thước đo Elo); prepare(&Variant); fell_back()
pub fn fsf_level(level) -> (Duration, skill_level);   // roadmap 06
pub struct FsfJudge;  // impl Judge (roadmap 41); start(&FsfSetup, &Variant); start_all(..): một cho mỗi thread
pub fn plays(&Variant) -> Result<(), Vec<String>>;   // bot fsf chơi được không: fsf_variant, hoặc trong sương là chấm bàn đoán
pub const FSF_ID: &str = "fsf"; pub const FSF_DESCRIPTION: &str; pub const FSF_DESCRIPTION_EN: &str; pub const BINARY_ENV: &str = "FOG_CHESS_FSF";
pub fn find_binary() -> Option<PathBuf>;
```

Chỉ `engine.rs` chạy process và thread (một thread đọc stdout của engine). `FsfBrain` không nằm trong `chess_brain::AVAILABLE`: host thêm nó khi có binary, vì `chess-brain` không biết gì về process ngoài.

**`chess-pikafish`** (roadmap 47, chi tiết ở [rules/pikafish.md](rules/pikafish.md)):

```rust
pub fn plays(&Variant) -> Result<(), String>;   // đúng luật cờ tướng, không sương
pub struct PikafishSetup { pub binary: PathBuf }
pub struct Strength { budget, lines, chance, careless }  fn pikafish_level(level) -> Strength;
pub struct PikafishBrain;   // impl Brain; with_level(setup, seed, level), prepare(&Variant)
pub struct Session;         // start(&PikafishSetup, &Variant); judge(view, nodes, count): cùng thế cùng điểm; glance(..): nhanh, còn nhớ bộ đệm
pub fn view_fen(&PlayerView) -> Result<String, String>;  fn uci_move(&Move);  fn find_move(&PlayerView, uci)
pub fn install(archive: &Path, into: &Path) -> Result<PathBuf, String>;   // .7z đã kiểm SHA-256 → năm file cần dùng
pub fn find_binary() -> Option<PathBuf>;   pub const BINARY_ENV: &str = "FOG_CHESS_PIKAFISH";
```

**`chess-stockfish`** (chi tiết ở [rules/stockfish.md](rules/stockfish.md)):

```rust
pub fn plays(&Variant) -> Result<(), String>;   // đúng luật cờ vua (cả Chess960), không sương
pub struct StockfishSetup { pub binary: PathBuf }
pub struct Strength { budget, rating: Option<u32> }  fn stockfish_level(level) -> Strength;   // RATINGS = 1320..=3190 (UCI_Elo)
pub struct StockfishBrain;  // impl Brain; with_level(setup, seed, level), prepare(&Variant), fell_back()
pub struct Session;         // start(&StockfishSetup, &Variant); choose(view, budget); judge(view, nodes, count): cùng thế cùng điểm; glance(..)
pub fn view_fen(&Variant, &PlayerView) -> Result<String, String>;  fn uci_move(&Move);  fn find_move(&PlayerView, uci)
    // FEN của cờ vua; quyền nhập thành kiểu Shredder khi fischer_castling; từ chối thế mà cờ vua không có
pub fn install(archive: &Path, into: &Path) -> Result<PathBuf, String>;   // .zip hay .tar.gz đã kiểm SHA-256 → ba file cần dùng
pub fn find_binary() -> Option<PathBuf>;   pub const BINARY_ENV: &str = "FOG_CHESS_STOCKFISH";
```

**`chess-host`**: không phụ thuộc kiểu truyền tải.

- `lib.rs`: `Host::new(catalog)`, `with_fsf(FsfSetup)`, `with_saves(dir)`, `with_time(now)` (đồng hồ giả cho test); `handle(Request) -> Response` (giao diện của máy này), `handle_from(Client, Request) -> (Response, Vec<(Client, Event)>)` với `Client::Local | Client::Peer(u32)`, `handle_line(&str) -> Vec<String>` (một response rồi các dòng sự kiện). Phiên hiện tại là `Session::Idle | Solo { game, setup } | Room(Room)` (`Setup` có `mode`, `board` khi ván là một chế độ: `resolve_variant` ghép biến thể từ chúng và seed); `Room` giữ biến thể, đồng hồ, màu và tên chủ phòng, các ghế khách (`Vec<Option<Guest>>`: `name`, `token`, `peer`), ván và ai đã xin đấu lại. Roadmap 24: `Setup.people` (người ở máy này; `human` là người đang ngồi, `seat_next` tự đổi người khi ván không che gì), `Setup.bots`; `take_seat`, `start_room`, `remove_guest`.
- `game.rs`: `Match` = một ván, mỗi màu một ghế (`Seat::Local | Bot { mind, id, level } | Remote`; `Mind::Brain(Box<dyn Brain>) | Seer(Box<dyn Seer>)`, `Seer` chỉ ở mức 6 của ván offline), giữ `GameState`, đồng hồ, danh sách lượt (mỗi nước ghi hai bản: người đi biết và sự thật) và mọi nước đã đi (để lưu). `snapshot(color, now)` là thứ duy nhất đi ra ngoài.
- `notation.rs` (ký hiệu đại số), `clock.rs` (đồng hồ của mọi người chơi, giới hạn thời gian; roadmap 35: chờ người mất kết nối tối đa `MAX_AWAY_MS`), `saves.rs` (file lưu, tên file an toàn; `fen` cho ván nhập từ FEN; roadmap 35: `room` cho ván của phòng online, mở lại bằng `ResumeRoom`), `series.rs` (roadmap 27: trận hai lượt đi – về, `Series { game, earlier }`: `check`, `next` đổi màu, `view` theo phần người nhận biết; điểm của ván đã xong là `GameState::match_points`; roadmap 30: `earlier_points` cho `PlayerView` ở ván cuối, để bot chơi cho tổng điểm).
- Roadmap 17: `analysis.rs` (`judge`: tìm kiếm `ANALYSIS_NODES` nút trên thế thật; roadmap 40: `Analyst` chọn Fairy-Stockfish hay tìm kiếm của mình, một lần cho cả ván, `Host::offer_analyst` đưa engine cho ván trước khi chấm; `verdict`; `Sandbox`: bàn phân tích của một người, `view` lộ hết, `play`, `undo`, `best`), `import.rs` (`read(text) -> ImportText`: FEN hay PGN và các header (`Variant`, `VariantId`, `Game`…); `play(variant, start, moves)`: so từng nước với ký hiệu của nước hợp lệ, rồi với nước viết bằng ô (`e2e4`, `g1f3`, `f1-c4`), rồi ký hiệu WXF trên bàn 9×10; roadmap 29: `other_name(name)` tra tên biến thể của chương trình khác ("Chinese Chess", "King of the Hill"…), `plain_fen(variant, fen)` đổi chữ quân lạ (`h e` của cờ tướng) và quyền nhập thành kiểu Shredder sang FEN của biến thể). `Match` giữ thêm lời đề nghị hòa (`by` và những người đã đồng ý), lời xin đi lại, các thế đã chấm (`judged`, theo số nước) và bàn phân tích của từng người (`sandboxes`); `analysis_open()` quyết định khi nào phân tích được. Roadmap 32: `judge` chấm cho mấy người cũng được (`search::weigh`, `eval::standing`); `import::is_chess960` nhận ra thế Chess960 và `Variant::with_fischer_castling` dựng biến thể cho nó; nhập thành Chess960 nằm ở `movegen::fischer_castle`, `castle_path`, quyền nhập thành trong FEN ở `fen::grant_castling`, `fischer_rights`.
- Roadmap 40, `notation.rs`: quân ăn mà đứng yên viết ô bị ăn (`in_place`, cách cũ là `old_shot`, chỉ để đọc PGN cũ); quân của cờ khác trên bàn Cờ Tư Lệnh (`!Variant::moves_as_a_unit`) viết như ở cờ của nó.
- Roadmap 28: `prepare.rs` (`Preparation` → `Choices`: bốc quân, kiểm luật, `rules`, `draw`, `ban`), `puzzles.rs` (câu đang giải, chạy bên cạnh ván). Câu chuyện trong phòng (`Say`) nằm ở `lib.rs`.
- Roadmap 39: `watch.rs` (`Watchers`: người xem của phòng, không có ghế; `watch_room`, `watch_from`, `show_watchers`, `remove_watcher`; `Room::tell_watchers` gửi view sau mỗi lần ván đổi). View của họ là `chess_core::watched_view`, danh sách nước là `Match::watched_records`.
- Roadmap 31: `room_draft.rs` (`RoomDraft`: phần chuẩn bị của phòng, lượt cấm theo thứ tự màu, `preparation` ghép bộ quân của từng người thành `Preparation`, `view` chỉ có bộ quân của người nhận). Luồng (`open_match`, `bot_bans`, `try_start`, `bring_army`, `room_ban`) nằm ở `lib.rs`.
- Roadmap 46: `RoomOdds` (ai chấp ai những gì trong phòng) nằm ở `Room.odds`; `settle_odds` bỏ quân và đặt giờ cho đúng màu của người chấp trước mỗi ván.
- Roadmap 45: `lessons.rs` (bài học đang mở, chạy cạnh ván như câu đố; bài đọc từ `data/lessons`, `Catalog::lessons`); ván dở tự lưu (`Host::keep_current` sau mỗi request làm ván đổi, `saves.rs`); ván chỉ có bot (`Match.watched`, mỗi `PlayBots` một lượt); `clock.rs` có trễ, byoyomi, chấp giờ, tạm dừng.
- Roadmap 47: `engines.rs` (tìm Pikafish, và từ 27/12/2026 cả Stockfish, lại mỗi lần cần, vì người chơi có thể cài trong lúc app chạy: `Installed`), `study.rs` (thế cờ không thuộc ván nào: nước tốt nhất, so một nước, khai cuộc và tàn cuộc), `records.rs` (đọc PGN nhiều ván có biến phụ, ghi chú), `wxf.rs` (đọc, viết nước cờ tướng kiểu WXF, Việt Nam, chữ Hán). Chi tiết: [rules/study.md](rules/study.md).
- Engine của `fsf` được thử một lần, lúc `ListBrains` hay `NewGame` đầu tiên cần tới (`Fsf::Unchecked` → `Ready { variants }` hoặc `Broken`).
- `main.rs` đọc `--data`, `--fsf`, `--saves` rồi chạy vòng lặp stdio: đọc từng dòng, gọi `handle_line`, ghi các dòng trả về, flush; thoát êm khi stdin hoặc stdout đóng. Chi tiết: [protocol.md](protocol.md).

**`chess-cli`**: `play` chạy qua chính `Host` và chỉ in `PlayerView` của người chơi (`?` = sương, `.` = trống, chữ HOA = Trắng; lệnh phụ `moves`, `resign`, `quit`). `selfplay --a --b --games --seed --variant --verbose [--movetime <ms> | --nodes <n>] [--level-a <1..5>] [--level-b <1..5>]` đổi màu luân phiên (`--movetime`, `--nodes` chỉ áp cho `alphabeta`; `--level-a/-b` đặt độ khó của bot có cấp, thay cho hai tham số kia), in `+thắng -thua =hòa`, tỉ lệ điểm và số ply trung bình. `perft --variant --depth [--fen "<fen>"]`. `fsf [--variant <id>]`: bảng biến thể Fairy-Stockfish chơi được kèm lý do, hoặc mục `variants.ini` của một biến thể. `elo --bot <id> --level <n> --games N [--start R] [--movetime ms] [--seed S] [--variant standard]` (roadmap 24): đấu bot với Fairy-Stockfish ở các mức `UCI_Elo` bám theo kết quả, in Elo và sai số. `selfplay` nhận `fsf` làm bot (`--movetime` hoặc `--fsf-nodes <n>`); `list` ghi đường dẫn Fairy-Stockfish hay "not installed". Trong `play`, hành động mai phục gõ `d1d1*ambush`, dừng lượt nhiều nước gõ `d5d5*stop`; quân đang mai phục và va chạm được in dưới bàn cờ. Ô trống hiện ký hiệu loại ô (`#`, `~`…) và số của cổng (hai đầu cùng số); dưới bàn có chú giải bản đồ, ô ra của nước vừa vào cổng và ply đổi địa hình kế tiếp. `show` in thêm kỹ năng của quân, loại ô (kể cả bán kính nổ của bom), cổng, vùng, lịch địa hình; `list` ghi cỡ bàn và các đặc điểm (`fog`, `ambush`, `map`).

## App Electron

Thư mục `app/`:

```
electron.vite.config.ts   cấu hình build (main; preload index + net, isolatedEntries; renderer index.html + net.html)
electron-builder.yml      cấu hình đóng gói
tsconfig.node.json        main, preload, shared, file config   (types: ["node"])
tsconfig.web.json         renderer, shared, preload/api.d.ts   (types: [], lib có DOM)
vitest.config.mts
src/main/index.ts         cửa sổ game, cửa sổ net ẩn, IPC
src/main/host.ts          HostClient (spawn chess-host, id → Promise, chuyển dòng có peer)
src/main/online.ts        lớp online phía main: chủ phòng (đặt peer) và khách (request tới phòng)
src/main/ladder/          tài khoản, xếp hạng, ghép trận (roadmap 42, docs/rules/ladder.md): keys.ts (khóa, chữ ký, niêm phong, sao lưu), proof.ts (ván nào tính, thẻ nào đúng), book.ts (sổ của tài khoản và những người đã gặp), matchmaker.ts (tìm và hẹn đối thủ, hay mở ván đã hẹn bằng thách đấu), challenge.ts (ai đang nhận thách đấu, gửi và nhận lời thách; roadmap 43), friends.ts (danh sách bạn, lời mời vào phòng; roadmap 46), rated.ts (một ván tính điểm), board.ts (bảng xếp hạng theo mùa hay mọi lúc), files.ts (file JSON, safeStorage), service.ts (gom lại: lệnh vào, sự kiện ra), testing.ts và testing-world.ts (chỉ cho test: người chơi trên giấy, broker và phòng giả)
src/main/pikafish.ts      `EngineInstaller`: biết bản engine kèm trong gói (`bundled`: không tải, không gỡ); bản không có sẵn thì tải, kiểm, cài và gỡ khi người chơi yêu cầu; main tạo một cái cho Pikafish (roadmap 47), một cái cho Stockfish
src/main/paths.ts         tìm binary, data, Fairy-Stockfish, Stockfish và Pikafish kèm trong gói (`bundledStockfish`, `bundledPikafish`), thư mục lưu ván; copy binary khi dev
src/preload/index.ts      expose window.chess cho cửa sổ game
src/preload/net.ts        expose window.net cho cửa sổ net
src/preload/api.d.ts      kiểu của window.chess, window.net
src/shared/protocol/      type SINH TỰ ĐỘNG từ Rust (đừng sửa tay)
src/shared/protocol-version.ts   hằng PROTOCOL_VERSION phía TS (viết tay)
src/shared/ipc.ts         tên các kênh IPC
src/shared/online.ts      type của lớp online (lệnh, sự kiện, NetCommand/NetMessage)
src/shared/ladder.ts      loại cờ, thời gian, công thức điểm, mùa giải, kiểu và phép kiểm tin của người lạ, lệnh và sự kiện của trang Xếp hạng
src/shared/engine.ts      lệnh và trạng thái của việc cài engine (`EngineId`: `pikafish`, `stockfish`); pikafish.json, stockfish.json: phiên bản, địa chỉ, SHA-256 (script cũng đọc)
src/shared/room-code.ts   bảng chữ của mã phòng, chuẩn hóa, định dạng
src/shared/turn.ts        máy chủ TURN của người chơi: đọc địa chỉ, kiểm đủ tài khoản chưa (roadmap 24)
src/renderer/index.html   trang game, có CSP
src/renderer/net.html     trang mạng ẩn, CSP chỉ cho connect-src wss: và ws://127.0.0.1/localhost
src/renderer/net/         mqtt.ts (client MQTT 3.1.1 tự viết), signal.ts (khóa từ mã phòng, AES-GCM, topic của phòng), peer.ts (WebRTC, khung dòng), relay.ts (khóa ECDH, dòng của ván qua broker khi không nối thẳng được), bus.ts (đường tới broker cho ghép trận và bảng xếp hạng), main.ts
src/renderer/src/         App.tsx và các thành phần (xem dưới), logic.ts, art.ts, pieces.ts, strings.ts, settings.ts, sound.ts, transport.ts, styles.css
e2e/smoke.mjs             e2e giao diện một máy (Playwright)
e2e/club.mjs              e2e bộ quân, cấm quân, thế cờ, bàn của cờ khác, câu đố, luyện tập, thống kê (roadmap 28)
e2e/boards.mjs            e2e thế cờ, bộ quân trên bàn lục giác và Tam Quốc, sông, con nước, gợi ý nhiều nước (roadmap 39), bàn hình khác (40), bàn tròn (41)
e2e/study.mjs             e2e phòng học cờ tướng, tàn cuộc theo chủ đề, câu giành ưu thế, soi gương, Pikafish (roadmap 47)
e2e/learn.mjs             e2e phòng học cờ vua, ôn theo lịch, vì sao sai, chấp nước, máy giúp, đường dài, cách nhìn bàn (roadmap 49)
e2e/online.mjs            e2e hai app chơi qua WebRTC, qua TURN rồi qua relay, tín hiệu qua broker giả
e2e/ladder.mjs            e2e hai tài khoản tự ghép, chơi tới chiếu hết, bỏ ván, mất broker giữa ván, đóng app giữa ván, bảng xếp hạng, sao lưu (roadmap 42), thách đấu, mùa giải (43)
e2e/broker.mjs            broker MQTT tối thiểu trên ws (`+`, retained tùy chọn), chỉ cho e2e
e2e/turn.mjs              máy chủ TURN tối thiểu qua TCP (cấp phát, quyền, kênh), chỉ cho e2e
e2e/launch.mjs            mở app với hồ sơ riêng (userData, thư mục lưu) dưới e2e/out/<tên>
e2e/packaged.mjs          mở bản đã đóng gói (thư mục *-unpacked): menu, host, alphabeta, Fairy-Stockfish, Stockfish và Pikafish mỗi bot đi một nước, file giấy phép của hai engine sau có đủ, thẻ của chúng ghi "Có sẵn trong app"; `npm run dist` gọi
```

- **electron-vite**. `package.json` **không** có `"type": "module"`, để main và preload build ra CommonJS. Preload dùng với `sandbox: true` bắt buộc phải là CJS, và **mỗi preload phải là một file đứng riêng** (`build.isolatedEntries: true`): preload trong sandbox không `require` được chunk dùng chung.
- `BrowserWindow`: `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`, `autoHideMenuBar: true`. Có CSP trong cả hai trang. Cửa sổ không mở được cửa sổ con và không điều hướng ra khỏi trang của app. Cửa sổ game 1320×860 (tối thiểu 1000×640).
- **Cửa sổ net** (roadmap 07): một `BrowserWindow` ẩn, tạo khi cần lần đầu, đóng theo cửa sổ game. Nó chạy WebRTC và MQTT (chỉ Chromium có WebRTC). main xếp hàng lệnh cho nó tới khi trang nạp xong. Electron tắt `WebRtcHideLocalIpsWithMdns` để hai máy cùng LAN (kể cả LAN ảo như Radmin VPN) thấy địa chỉ của nhau. Mỗi khách là một `PeerChannel` (`peer.ts`): `LineChannel` (WebRTC) hoặc `RelayChannel` (`relay.ts`, qua broker); `main.ts` thử nối thẳng 15 giây rồi mới chuyển sang relay, và báo đường đi trong `joined { via }`.
- **`HostClient`** (`main/host.ts`): spawn binary với `--data`, `--saves` (và `--fsf` nếu có), `windowsHide: true`, không qua shell. Đọc từng dòng stdout bằng `readline`: dòng có `peer` → `onPeerLine(peer, dòng bỏ peer)`; dòng có `event` → `onEvent`; còn lại khớp `id` với Promise đang chờ. `forward(peer, id, req)` ghi request của khách kèm `peer`. stderr được chuyển sang console. Khi process có `error` hoặc `exit` thì reject mọi request đang chờ và gọi `onGone` (phòng đang mở thì mất). Có `dispose()`. Sau khi host thoát, request kế tiếp spawn lại host.
- **`Online`** (`main/online.ts`, có vitest): chủ phòng sinh mã phòng bằng `crypto.randomBytes`, gửi lệnh `host` cho cửa sổ net, đợi `listening` (20 giây). Dòng của khách được kiểm (`parseGuestLine`) rồi `forward` với `peer` do main cấp; dòng hỏng trả `Error` id 0 cho khách. Khách: lệnh `join`, đợi `joined` (75 giây; trả `via: "direct" | "relay"` cho giao diện), rồi `remoteRequest` gửi `{id, req}` qua kênh và đợi response tối đa 30 giây. `netConfig(env)` đọc `FOG_CHESS_SIGNAL_URLS`, `FOG_CHESS_ICE`.
- **Đường dẫn** (`main/paths.ts`):
  - Khi đóng gói: `process.resourcesPath/bin/chess-host[.exe]`, `process.resourcesPath/data` và `process.resourcesPath/engines/fairy-stockfish/fairy-stockfish[.exe]` (truyền cho host bằng `--fsf` nếu file có). Từ 27/12/2026 gói còn có `engines/stockfish/stockfish[.exe]` và `engines/pikafish/pikafish[.exe]` (cùng mạng và giấy phép): chúng đứng đầu danh sách `--stockfish`, `--pikafish`, trước bản người chơi tự tải ở `userData/engines/`.
  - Khi dev: thư mục gốc repo = `path.resolve(app.getAppPath(), '..')`. Binary ở `target/<debug|release>/…` (chọn theo env `CHESS_HOST_PROFILE`), có thể ghi đè bằng `CHESS_HOST_BIN` và `CHESS_DATA_DIR`. Fairy-Stockfish: `FOG_CHESS_FSF`, rồi `<repo>/engines/fairy-stockfish/`.
  - Thư mục lưu ván: `FOG_CHESS_SAVES_DIR`, không có thì `<userData>/saves`. `FOG_CHESS_USER_DATA` đổi chính `userData` (e2e mở hai app cùng lúc với hai hồ sơ).
  - Dev **copy binary trước khi spawn** sang `app/out/.host/chess-host-<pid>-<timestamp>.exe`, vì Windows khóa file `.exe` đang chạy và sẽ không build lại được host khi app đang mở. Khi khởi động, bản copy cũ được dọn, trừ bản của một process Electron khác còn sống (pid trong tên file): hai app dev chạy cùng lúc (e2e online) không xóa host của nhau.
- **IPC** (`shared/ipc.ts`). Cửa sổ game: `host:request` (request tới host của máy này), `remote:request` (request tới phòng đã vào), `online:command` (`host`, `join`, `leave`), `ladder:command` (tài khoản, tìm trận, thách đấu, bạn bè, bảng xếp hạng: `LadderCommand`), `window:copy-image` (roadmap 45: chép ảnh một khung của cửa sổ vào clipboard; khung kiểm bằng `readRect`), `window:take-image` (roadmap 47: cũng khung đó, trả PNG cho cửa sổ để làm video), `engine:command` (roadmap 47: `status`, `install`, `cancel`, `remove` cho Pikafish; địa chỉ tải nằm trong main, giao diện không chọn được), và `app:event` (main → giao diện: sự kiện của host, sự kiện của phòng, mất kết nối, broker không còn). Cửa sổ net: `net:command` (main → net) và `net:message` (net → main). main kiểm tra **người gửi** (`event.sender`) của mỗi kênh, kiểm request là object có `type` dạng string, chặn `PeerLeft` từ giao diện, và trả mọi lỗi dưới dạng `{ type: "Error", message }`. Preload game expose `window.chess.request`, `remote`, `online`, `engine`, `takeImage`, `onEvent(listener) → hủy`; preload net expose `window.net.onCommand`, `send`.
- **Renderer** (giao diện kiểu chess.com):
  - **Menu chính** (roadmap 18, `MainMenu.tsx`): mở app là một trang thẻ lớn (`nav = 'home'`, `main.page.home`): Tiếp tục (khi có ván), Chơi với máy, Chơi online, Đấu xếp hạng, Nhập PGN/FEN, Ván đã lưu, Thư viện quân, Hướng dẫn, Cài đặt (`button.menu-card[data-menu]`). Trang menu, thư viện, hướng dẫn và mọi màn khi chưa có ván chiếm cả bề rộng (`.app.wide`); màn không có bàn cờ (Chơi khi chưa có ván, Online khi chưa có phòng, Ván đã lưu, Cài đặt khi chưa có ván) hiện ở giữa trang (`div.page-panel[data-panel]`), có ván thì về bố cục ba cột. Thanh trái có thêm mục "Trang chủ".
  - `logic.ts` chứa hàm thuần có vitest: bàn cờ (`displayRows` lật bàn khi cầm Đen, `movesFrom`, `movesBetween`, `actionFrom`, `isOwnPiece`, `cellAt`, `squareName`, `moveName`, `myLastSquares`, `checkedSquare`, `promotionPlacement`), bản đồ (`tileAt`, `portalIndexAt`, `portalExit`, `portalLandings`, `upcomingChanges`, `pliesToTerrainChange`, `zonesAt`, `zoneEdgeAbove`, `tileRule`), chú giải (`pieceLabel`, `pieceTraits`, `lostLine`, `copyingLines`), danh sách (`groupVariants`, `variantTraits`, `brainSupports`), chế độ và mức (`modeTraits`, `modeIsShuffled`, `PRESET_MODE`, `setupVariantId`, `LEVEL_COUNT`, `UNFAIR_LEVEL`, `requestedLevel`, `levelElo`), kết quả (`outcomeText`, `resultScore`), đồng hồ (`clockLeft`, `formatClock`, `TIME_CONTROLS`, `timeControl`), danh sách nước (`moveRows`, `figurine`), `formatDateTime`, thư viện quân (`directionWords`, `shapeWords`, `ruleLine`, `moveLines`, `filterPieces`, `libraryFamilies`, `guideMaps`), roadmap 16 (`soundFor`, `materialVisible`, `materialDiff`, `pgnText`, `pgnResult`, `bestPromotion`, `pickMove`, `premoveView`, `markFor`, `toggleArrow`, `toggleHighlight`, `boardGeometry`, `arrowPoints`, `flightsBetween`, `ownTurns`), roadmap 17 (`drawOfferState`, `verdictMark`, `verdictCounts`, `scoreText`, `analysisBatches`, `looksLikeFen`), roadmap 18 (`parseCombo`, `comboId`, `comboKnown`, `comboBoards`, `setupKind`, `setupRequest`, `setupPlayers`, `KINGDOMS_MODE`, `FOG_RULE`, `COMBINE`), roadmap 19 (`kingdomsLayout`, `kingdomGlyph`, `namingOf`/`setNaming`: tên Thục, Ngụy, Ngô thay tên màu khi `geometry = "kingdoms"`), roadmap 20 (`specialRuleLines`: luật đặc biệt của biến thể thành lời, dùng chung cho chú giải và hướng dẫn), roadmap 21 (`checksBadge`: số lần chiếu trên thanh người chơi; `ruleClash`: cách chơi đã chọn làm khóa một cách chơi khác).
  - Giao diện không tự tính nước hợp lệ hay tầm nhìn: chỉ lọc `view.legal_moves` và vẽ `view.cells`. Host luôn validate lại.
  - `Boundary.tsx` (roadmap 42): bọc cả trang trong `main.tsx`; giao diện ném lỗi lúc vẽ thì hiện lời báo và nút mở lại (rời phòng rồi tải lại trang), không phải cửa sổ trắng.
  - `App.tsx`: trạng thái chung (chế độ `solo`/`host`/`guest`, ván, phòng, đồng hồ, lỗi); thanh trái (logo, "Chơi với máy", "Chơi online", "Ván đã lưu", "Thư viện quân", "Hướng dẫn", "Cài đặt", chọn VI/EN); cột giữa là bàn cờ giữa hai `PlayerBar` (tên, avatar chữ cái, đồng hồ sáng khi đang chạy); cột phải có tab "Ván mới" (`SetupForm`, roadmap 14, theo lớp từ roadmap 18, 24: Loại cờ → Cách chơi → Người chơi → Bàn cờ → Độ khó; bước 1 là các ô đánh dấu loại cờ của `ListModes` (`layer = "army"`, `ArmyChecks`, `.army-list [data-army]`), chọn nhiều được, còn "Cờ Tam Quốc" và "Biến thể có sẵn" chọn một mình, bước 2 là các cách chơi bật tắt được (`.rule-card[data-rule]`; Rừng kéo theo Sương mù; Tam Quốc chỉ có Sương mù; biến thể có sẵn thì là ô chọn biến thể), bước 3 là số bên và số người (`PlayersStep`, `CountField[data-count-field]`, `[data-person-seat]`, dòng tóm tắt `.seats-summary[data-people][data-bots]`), bước 4 là thẻ các bàn mọi phần chơi được với số bên đó (`comboBoards`), bước 5 là bot, 6 thẻ mức độ khó có Elo ước lượng (hoặc bot riêng từng ghế: `SeatBots`, `.seat-row[data-seat]`), thời gian, seed trong mục nâng cao, nút Chơi; `setupRequest` dựng `NewGame`; bước đang mở giữ trong `App`; dưới form có link "Nhập PGN/FEN"), "Nước đi" (`MoveList`, thanh xem lại ván và nút xoay bàn, các nút Đầu hàng bấm hai lần, Đề nghị hòa, Đi lại, Gợi ý, Lưu ván, Chép PGN, Ván mới), "Quân cờ" (`Legend`). Màn "Cài đặt" là `SettingsPanel` ở cột phải (bàn cờ vẫn hiện để thấy ngay màu bàn). Màn "Ván đã lưu" là `SavesPanel`; "Chơi online" là `OnlinePanel` (tên, nhập mã, tạo phòng, mục trợ giúp có hướng dẫn Radmin VPN; ván của phòng đã lưu mở lại từ `SavesPanel` bằng `ResumeRoom`, roadmap 35) và `RoomHeader` (mã phòng, sao chép, cảnh báo, ghi chú khi khách đi qua relay, nút kết nối lại).
  - Đồng hồ: giao diện đếm lùi từ `ClockView` (dừng đồng hồ của mình khi đang chờ bot trả lời) và gửi `GetView` khi một bên chạm 0.
  - **Những gì một game cờ thường có** (roadmap 16):
    - Nước đi với bot đi hai bước: `MakeMove { hold_bots: true }` rồi `PlayBots`, để nước của người hiện ngay (kèm tiếng, hiệu ứng) trong lúc bot nghĩ. Dòng trạng thái có `data-waiting` khi còn request đang chờ (e2e đợi nó).
    - **Premove** (bật trong Cài đặt, ván hai người): trong lượt đối thủ, chọn quân rồi ô đích (bấm hoặc kéo); các ô của mọi nước đi trước tô xanh (`.square.premove`). **Xếp hàng nhiều nước như chess.com** (17/12/2026): bàn vẽ quân ở chỗ các nước đi trước đặt nó (`premoveView`, chỉ dời quân để vẽ và chọn quân, không xét luật), nên nước sau đi tiếp từ đó được. Mỗi lượt đi nước đầu hàng: `pickMove` tìm nước hợp lệ giữa hai ô (phong cấp thì quân giá trị nhất); không có thì bỏ cả hàng. Mỗi view chỉ đi một nước đi trước (`premovedIn`), để nước sau không bị gửi khi view cũ còn trên màn hình. Esc, chuột phải, hay bấm ô không phải quân mình khi chưa chọn quân thì hủy cả hàng (chuột phải khi đang có nước đi trước chỉ hủy, không vẽ).
    - **Xem lại ván**: bấm một nước trong danh sách, các nút ⏮ ◀ ▶ ⏭ dưới danh sách hoặc phím ←/→/Home/End; giao diện hỏi `GetPosition` và vẽ view nhận được (bàn không bấm được, có dòng "Đang xem lại"). Có nước mới, đi lại hay hết ván thì về thế hiện tại.
    - **Xoay bàn** (nút, phím F; ván hai người): `Board` nhận `orientation` (người ngồi dưới), mọi chỗ trước đây dùng `view.perspective` để xếp ô, mũi tên dòng chảy, sông, lật quân shogi nay dùng nó; hai thanh người chơi đổi chỗ.
    - **Mũi tên và ô tô màu** bằng chuột phải, như chess.com (17/12/2026; trước đó là vòng tròn như lichess): kéo = mũi tên (cam), bấm = tô cả ô (đỏ, `<span class="highlight mark-…">` trong ô, trên sương, dưới quân); Shift xanh lá, Alt xanh dương, Ctrl đổi đỏ ↔ cam (`markFor(phím, 'square' | 'arrow')`); vẽ lại cùng màu thì xóa; bấm chuột trái thì xóa hết. Mũi tên vẽ trong một `<svg class="board-marks">` phủ bàn, tọa độ từ `boardGeometry` (cả bàn lục giác). Gợi ý là mũi tên màu riêng (`mark-hint`, tím hay màu chọn trong Cài đặt), gợi ý một hành động tại chỗ là vòng tròn cùng màu.
    - **Ô có quân ăn được tô đỏ** (17/12/2026): khi chọn quân, ô đích có quân địch (class `capture`) có thêm `<span class="capture-tint">` đỏ dưới vòng tròn; tắt "Hiện ô đi được" thì ẩn cùng các chấm.
    - **Hiệu ứng quân trượt**: mỗi snapshot mới, `flightsBetween` tìm nước của mình và nước đối thủ mà view cho thấy; `Board` trượt quân ở ô đích từ ô đi bằng Web Animations (`translate`, 180 ms). Không có gì để trượt khi nước bị che.
    - **Âm thanh** (`sound.ts`): tự tổng hợp bằng Web Audio (không có file âm thanh): đi quân, ăn quân, nhập thành, chiếu, hết ván, bắt đầu, lời đề nghị hòa, cảnh báo còn dưới 10 giây. `soundFor` chọn tiếng từ hai snapshot liên tiếp. Roadmap 29: mọi tiếng đi qua một `GainNode` chung (`setVolume(percent)`, thanh trượt "Âm lượng" trong Cài đặt, `Settings.volume` 0..100); âm lượng 0 thì không phát gì.
    - **Chênh lệch vật chất** trên thanh người chơi (quân hơn và "+N" tính theo `value`/100), chỉ khi view thấy mọi quân (`materialVisible`: không sương, không mai phục, không rừng, hoặc ván đã kết thúc).
    - **Hộp thoại hết ván** trên bàn (kết quả, lý do, Ván mới hoặc Đấu lại, Xem lại ván, Chép PGN). **PGN**: `pgnText` từ danh sách nước người đó thấy (nước bị che là "?", lượt nhiều nước nối bằng "→"); chép bằng `navigator.clipboard`, không được thì `execCommand('copy')`.
    - **Đề nghị hòa**: nút "Đề nghị hòa" (mờ sau khi đã đề nghị trong lượt này); trong phòng người kia thấy dòng "Đối thủ đề nghị hòa" với nút Đồng ý/Từ chối. **Đi lại**, **Gợi ý**: chỉ ván đấu bot.
    - **Tự phong cấp quân mạnh nhất** (tắt mặc định): `bestPromotion` thay cho bảng chọn.
  - **Roadmap 17**:
    - **Đề nghị hòa nhiều người**: `offerState(snap.draw_offer, …)` (cũng dùng cho lời xin đi lại) cho biết ai đề nghị, mình đã đồng ý chưa, còn chờ ai; dải `.draw-offer[data-draw-by]` (Đồng ý/Từ chối), `.draw-pending` (đang chờ người khác).
    - **Xin đi lại trong phòng**: nút `.ask-takeback`; người kia thấy dải `.takeback-offer` với `.accept-takeback`/`.decline-takeback`.
    - **Phân tích ván** (`snap.analysis`): nút `.analyze-game` (và trong hộp thoại hết ván) hỏi `AnalyzeGame` từng đợt 4 lượt (`analysisBatches`), dải tiến độ, rồi `.analysis-panel` tổng kết theo người chơi (`verdictCounts`) và nhận xét lượt đang xem (`.analysis-turn[data-verdict]`, nước nên đi); `MoveList` tô nước theo `verdicts` (`?!`, `?`, `??`). Phân tích bị bỏ khi ván có nước mới.
    - **Bàn phân tích**: nút `.open-sandbox` mở từ thế đang xem; `App` giữ `sandbox` và vẽ `sandbox.view.view` thay ván (`active`, `boardView`): bấm/kéo quân gửi `AnalysisMove` thay `MakeMove` (`submit`), ← lùi (`AnalysisUndo`), "Nước hay nhất" vẽ mũi tên gợi ý, Esc đóng (`AnalysisStop`). Premove tắt khi bàn phân tích mở.
    - **Nhập PGN/FEN** (`ImportDialog.tsx`): hộp thoại `.modal.import-dialog` (ô dán, nhận ra FEN hay PGN, chọn bên cầm), gửi `ImportGame` với bot, mức trong cài đặt và seed ngẫu nhiên; lỗi của host hiện ngay trong hộp thoại. PGN chép ra có thêm `VariantId`, `Mode`, `Board`, `Seed`, `Edition` (roadmap 34).
  - **Roadmap 28**, mỗi trang một file, chữ ở `setupStrings.ts` (chuẩn bị ván) và `clubStrings.ts` (câu đố, thống kê, nhắn tin), CSS ở `setup.css`, `club.css`:
    - **Chọn ván**: `GamePicker.tsx` (thẻ các loại cờ, bấm là chơi được; danh sách ở `games.ts`), `PrepareStep.tsx` (bước Quân cờ: quân của ván, bộ quân tự xếp, thế cờ), `ArmyBuilder.tsx`, `PositionEditor.tsx`, `Draft.tsx` (lượt cấm), `RoomDraft.tsx` (roadmap 31: cấm quân và chốt bộ quân trong phòng online), `Watchers.tsx` (roadmap 39: người xem của phòng, nút cho xem, chọn nhìn từ phía ai). `prepare.ts` đếm điểm và tìm lỗi trong lúc xếp; host kiểm lại.
    - **Vì sao không đi được**: bấm ô mà quân đang chọn không tới được thì gửi `Explain`; `obstacle.ts` viết câu, `.board-toast[data-obstacle]` hiện nó, ô của quân gây ra được tô đỏ.
    - **Bàn truyền thống**: `nativeBoard(info)` cho bàn đường kẻ (`BoardLines.tsx`, quân đứng trên giao điểm) ở cờ tướng, janggi và bàn gỗ ở shogi; `setGlyph` cho chữ đúng của từng bên (帥/將…). Tắt được trong Cài đặt (`nativeBoards`).
    - **Trang quanh ván cờ**: `PuzzlePage.tsx` (bàn riêng `TrialBoard.tsx`), `PracticePage.tsx` (`drills.ts`), `StatsPage.tsx`, `GameReview.tsx` (`review.ts`), `RoomChat.tsx`, nhân vật của bot (`personas.ts`). `progress.ts` giữ ván, hạng, thành tích trong `localStorage`. Luật và số: [rules/club.md](rules/club.md).
  - **Roadmap 45**, chữ ở `playStrings.ts`, CSS ở `play.css`:
    - **Ván dở**: `Saves.current` hiện ở menu chính (`[data-menu="resume"]`) và đầu trang Ván đã lưu.
    - **Xem máy đấu máy**: số người bằng 0 ở bước chọn người chơi; `WatchBots.tsx` gửi `PlayBots` theo nhịp người xem chọn, dừng, đi từng nước, đổi phía nhìn.
    - **Chấp quân, chấp giờ**: `HandicapField.tsx`, `handicaps.ts`. **Tạm dừng**: `.pause-game`, màn `.pause-cover` che bàn.
    - **Gõ nước đi**: `TypeMove.tsx`, `typed.ts` (đọc `Nf3`, `e2e4`, `O-O`, `N@f3`, `&e5`, chữ quân như trong danh sách nước; chỉ tìm trong `legal_moves`). **Đọc nước đi**: `speech.ts` (Web Speech của máy). **Xác nhận nước đi**: `submit` giữ nước lại, thanh `.confirm-move`.
    - **Học từ nước sai**: `retry.ts`, `RetryPanel.tsx`. **Bài học**: `LessonsPage.tsx`. **Bộ quân**: `pieceSets.ts` (năm kiểu; `App` đặt bằng `setPieceSet`, `PieceIcon` đọc).
    - **Chép ảnh bàn cờ**: `copyBoard` trong `transport.ts` → `window:copy-image`; main chụp đúng khung bàn (`capturePage`) rồi đưa vào clipboard.
    - **Con vịt**: `duckMoves(view.legal_moves)` là các ô đặt được; `Board` có class `placing-duck` khi còn phải dời vịt.
  - **Roadmap 48**: `PartnerPanel.tsx` (nhờ đồng đội ở bughouse, gửi `CallPartner`, đọc `Snapshot.calls`); `PuzzlePage.tsx` lọc theo chủ đề ở mọi trò có chủ đề; `TrialBoard.tsx` vẽ được câu đố hai bàn.
  - **Roadmap 46**: cờ nửa bàn (lật bằng một lần bấm; `FaceDownPanel` đếm quân còn úp của mỗi phe), hai bàn cạnh nhau của bughouse (`Hand.tsx` vẽ tay của bốn người), chấp trong phòng (`HandicapField.tsx` dùng lại trong `OnlinePanel.tsx`), bạn bè (`Friends.tsx`: nút thêm bạn, danh sách, lời mời; `App` gửi `watch`, `uninvite`).
  - **Roadmap 47**, chữ ở `studyStrings.ts`, CSS ở `study.css`:
    - **Phòng học** (`StudyPage.tsx`, bốn thẻ): `StudyExplorer.tsx` (cây biến, máy gợi ý, đồ thị, ghi chú, dấu nước), `StudyTrain.tsx`, `StudyQuiz.tsx`, `StudyGuess.tsx`, `StudyImport.tsx`, `StudyExport.tsx`; `StudyBoard.tsx` là bàn chung. Hàm thuần ở `study.ts`. Lưu bằng IndexedDB qua `store.ts` (kho lớn, `localStorage` không đủ chỗ). Roadmap 49: `StudyReview.tsx` (ôn theo lịch), `StudyPosition.tsx` (sách từ một thế cờ), `GameFilters.tsx` với `gameStats.ts` (lọc, thống kê), `boardFiles.ts` (XQF, CBR, CBL), `WhyWrong.tsx` (dùng cả ở trang Câu đố).
    - **Ngoài phòng học** (roadmap 49): `tempo.ts` với `TempoDialog.tsx` (chấp nước), `HelperField.tsx` (máy giúp cả ván), `music.ts` (nhạc nền), `filmSound.ts` (tiếng của video), `ranks.ts` (danh hiệu). Tên thế chiếu hết tính ở Rust: `chess_brain::patterns`.
    - **Video** (`VideoButton.tsx`, `mp4.ts`): chụp khung bàn bằng `window:take-image`, nén bằng WebCodecs, tự viết khung MP4 (không thêm gói npm).
    - **Pikafish, Stockfish** (`PikafishCard.tsx`: `PikafishCard`, `StockfishCard` trên cùng một `EngineCard`): thẻ ở Cài đặt và ở bước Đối thủ khi chơi cờ tướng (Pikafish) hay cờ vua (Stockfish, `isChessForStockfish`); sự kiện `engine` của main (có `engine: EngineId`) làm `App` hỏi lại `ListBrains`.
    - **Tàn cuộc theo chủ đề** (`PracticePage.tsx`, `drills.ts`), **soi gương** (`setMirrored`), **ghi nước kiểu Việt Nam** (`recordText`).
  - **Thông tin quân trong ván** (roadmap 18, `PieceInfo.tsx`): rê chuột lên quân (`Board` `onHover`) hiện `PieceInspector` ở cột phải (hình, tên, chủ, 3 dòng luật đầu, kỹ năng, nút "Chi tiết"); phím `i` hay nút "Chi tiết" hay bấm quân trong chú giải mở `PieceModal` (sơ đồ nước đi `MoveDiagram` qua `PieceSheet`, mọi dòng luật), Esc đóng.
  - **Giải thích ô và vật thể** (roadmap 34, `Ground.tsx`, `ground.css`): rê chuột (hay chạm giữ) lên ô có loại ô, đầu cổng thì sau 450 ms hiện `.square-tip[data-tip]` (tên, tác dụng, cổng thì nói đầu kia và sáng cả hai đầu; tắt được trong Cài đặt, `tileTips`); cột phải có `<details class="map-notes">` "Trên bàn có gì" liệt kê từng loại ô đang có trên bàn kèm tác dụng và số ô (`mapNotes` trong `logic.ts`); thông tin quân có phần "đang đứng trên" (`groundNotes`); chú giải đặt bản đồ lên đầu kèm mẹo; thẻ cách chơi kể các loại ô nó đặt (`ModeInfo.tiles`). Cổng dưới chân quân có nhãn số `.portal-tag`. Chữ của luật ô: `tileRule`; mẹo: `strings.tileTip`.
  - **Chọn cách chơi không đụng nhau** (roadmap 34, `logic.ts`): `ruleStanding` cho mỗi thẻ biết nó bật được, bị khóa vì cách chơi nào và lý do, hay đã có sẵn trong cách chơi khác; `fittingRules`, `repairCombo` bỏ phần đụng nhau (cả của lựa chọn đã lưu từ bản trước); số hàng quân là một thẻ có các nút `[data-ranks]`.
  - **Chỉnh lượng địa hình** (roadmap 36, `mapAmounts.ts`, `RuleTiles.tsx`): dưới thẻ của cách chơi đang bật có khung `[data-rule-amounts]`, mỗi loại ô một hàng nút `[data-amount]`; nút mà host sẽ từ chối thì khóa kèm lý do (`mapFault`). Lưu trong `Prepare.map`, gửi trong `Preparation.map` khi bắt đầu ván (`startSolo`) hay mở phòng (`createRoom`).
  - **Xếp quân trước ván** (roadmap 26, janggi): khi `view.legal_moves` có hành động `arrange`, cột phải hiện khung `.lineups` với một nút `.lineup[data-lineup="<id>"]` cho mỗi cách (`arrangements` trong `logic.ts`); bấm nút là gửi hành động đó như một nước đi. Huy hiệu điểm (`pointsBadge`) ở janggi là điểm quân còn lại, đã cộng phần của bên đi sau.
  - **Cờ Tư Lệnh** (roadmap 23): quân được chở là các đĩa nhỏ `.cargo-piece[data-cargo]` trên quân chở (mờ đi khi đã đi trong lượt); ô chỉ bắn được có `.crosshair`. Giữa hai ô có nhiều nước, hoặc bấm vào quân mình (lên xe hay chọn quân đó?), thì `Board` mở hộp `.unit-chooser` (`.unit-option[data-unit="<nước>"]`, `.reselect`, `.unit-cancel`); kéo thả lên quân mình là lên xe luôn. Hai quân đi cùng nhau (roadmap 25) là một lựa chọn trong hộp đó, `data-unit` có `+`; chữ và thứ tự lựa chọn ở `unitOptions`, `unitOptionText` (`logic.ts`). **Tổng lực**: `PlayerBar` có huy hiệu điểm `[data-points]`, dòng `[data-points-in]` báo còn bao nhiêu lượt tới lúc tính điểm. Lượt đổ quân dùng nút "Dừng lượt" như mọi lượt nhiều nước. Hình binh chủng ở `PieceArt.tsx` (`EMBLEMS`, `Roundel`; anh hùng có vòng và sao vàng). Sông là lớp `.river-line` riêng, để highlight của ô không xóa nó.
  - **Tay quân** (roadmap 22, `Hand.tsx`): biến thể có `drops` thì mỗi `PlayerBar` có khung `[data-hand]` (quân, số lượng; "?" khi `opponent_hand` không có). Bấm một quân trong tay (`holdPiece`) rồi bấm ô, hoặc kéo nó xuống bàn (`dropOn`, bóng quân `.hand-ghost`); ô thả được lấy từ các hành động `drop` trong `view.legal_moves`. `PlayerBar` của bên đang đếm nước (`view.count`) hiện số đếm.
  - **Cờ Tam Quốc** (roadmap 19): `Board` dùng `kingdomsLayout(info, bottom)`: ba nửa bàn quanh tâm, nửa của mình ở dưới; giao điểm là ô tròn đặt tuyệt đối (`.board.kingdoms`), đường kẻ, cung và sông vẽ trong `svg.board-lines` dưới quân. Quân hiện chữ Hán theo nước (`kingdomGlyph`: 蜀 魏 吳 cho Chúa công, 火 旗 風 cho Cờ hiệu); `.app[data-naming="kingdoms"]` đổi màu Thục đỏ, Ngụy xanh dương, Ngô xanh lá.
    - **Cài đặt** (`settings.ts`, `SettingsPanel.tsx`): màu bàn (`BOARD_THEMES`: xanh lá, nâu, xanh dương, xám, tím; `.app[data-board-theme]` đổi `--sq-light`/`--sq-dark` cho mọi bàn), tọa độ (`.board-frame.no-coords`), ô đi được (`.board-frame.no-legal`), hiệu ứng, âm thanh, premove, tự phong cấp; bảng phím tắt.
  - `transport.ts`: `ask` (host của máy này), `askRemote` (phòng đã vào), `askFor(mode)`, `online(command)`.
  - `settings.ts`: lựa chọn của người chơi (ngôn ngữ, biến thể, bot, cấp, màu, thời gian, tên, lựa chọn online, và từ roadmap 16 các mục của màn Cài đặt) trong `localStorage` khóa `fog-chess.settings`.
  - `Board.tsx`: kéo thả bằng pointer event (bóng quân đi theo chuột, ô gốc mờ đi), bấm chuột chọn ô đích; bàn phím vẫn chọn được (`click` có `detail = 0`). Ô màu kem–xanh (#ebecd0/#739552), tô ô của nước vừa đi bằng `background-image`. Sương là một `<span class="fog-layer">` mỗi ô với vân mây SVG trải trên cả bàn (biến CSS `--c`, `--r`, `--files`, `--ranks`), tan dần bằng transition opacity/scale/blur khi ô được thấy. Phong cấp: cột lựa chọn mở ngay trên cột của ô đích (`.promotion.from-top|from-bottom`, `[data-promotion]`, nút hủy). Mỗi ô có `data-square="e2"`. Roadmap 29: lưới đặt cả số cột lẫn số hàng (`gridTemplateRows`) và ô giãn hết phần lưới của nó (`align-self: stretch`), để bàn có chiều cao lẻ pixel (9×10) không hở khe 1 px giữa các hàng; chạm giữ một quân 550 ms (`LONG_PRESS_MS`, pointer không phải chuột, không kéo quá `DRAG_THRESHOLD`) gọi `onLongPress`, `App` mở thẻ quân như chuột phải.
  - `PieceIcon.tsx`: 6 quân cờ vua chuẩn là SVG tự vẽ (gradient `#piece-white`, `#piece-black` định nghĩa một lần trong `App.tsx`). Quân cờ tướng, janggi, shogi giữ hình quân của game gốc: đĩa tròn và quân shogi hình ngũ giác (lật ngược cho đối thủ), vẽ `glyph`. Quân khác là **tượng** (roadmap 13): thân kiểu Staunton (`PieceArt.tsx`: `BODIES` nhỏ, vừa, lớn, vua; quân đam là đĩa) cùng một hình đầu trong thư viện `HEADS` (77 hình, khóa = `icon` của file quân) và một hoặc hai chữ trên thân để phân biệt các quân chung hình đầu. `art.ts` chọn hình: `icon` của file, không có thì đoán từ cách đi (`guessIcon`); cỡ thân theo giá trị (`bodyFor`). `PieceImage` vẽ một quân từ `PieceInfo` (thư viện dùng nó không cần biến thể). Hình quân của The Ouroboros King không được dùng (bản quyền): mọi hình tự vẽ.
  - `Library.tsx` (roadmap 13): màn "Thư viện quân": lưới mọi quân (`ListPieces`, hỏi một lần khi mở), tìm theo tên, lọc theo họ; trang một quân có hình Trắng/Đen, sơ đồ nước đi (`PieceSheet` từ host, `MoveDiagram`: chấm = đi, vòng đỏ = ăn, vòng rỗng = chỉ nước đầu, góc cam = cần ngòi, vòng xanh = ô hạ cánh), luật viết thành lời (`moveLines`), kỹ năng (`pieceTraits`), tag và các biến thể có quân đó. Chú giải trong ván có nút "Xem trong thư viện".
  - `Guide.tsx` (roadmap 13): màn "Hướng dẫn" ba tab: luật chung (thắng ván, sương, mai phục, lượt nhiều nước, cổng, địa hình động, vùng và đích, nổ và ăn bắt buộc), mọi loại ô (`ListTiles`, `tileRule` cùng mẹo viết tay trong `strings.tileTip`, và các bản đồ có ô đó), và từng bản đồ (`PreviewVariant`: bàn ban đầu vẽ bằng chính class của bàn cờ, ô và cổng, lịch đổi địa hình, luật riêng, quân trong ván bấm vào mở thư viện, nút "Chơi bản đồ này"). Thư viện và hướng dẫn chiếm cả bề rộng (`.app.wide`, `main.page`): bàn cờ và cột phải ẩn đi, ván đang chơi vẫn giữ.
  - **Bản đồ**: ô có loại ô mang class `has-tile tile-<id>` và `data-tile`; các loại ô có sẵn được vẽ bằng CSS, loại ô lạ hiện `symbol` của nó, dòng chảy hiện mũi tên hướng trôi xoay theo bên nhìn (`driftArrow`). Đầu ra của cổng một chiều có vòng nét đứt (`portal-out`). Ô trong vùng đích có class `goal-mine` (đích của mình, viền vàng đậm) hoặc `goal-theirs`. Ô địa hình vẫn hiện (mờ) dưới sương. Đầu cổng có `data-portal="<số>"` và một vòng tròn cùng màu, cùng số với đầu kia. Khi chọn quân, ô ra của cổng mà quân vào được có class `landing`. Ô sắp đổi loại ở sự kiện kế tiếp có viền cam đứt nét (`shifting`). Vùng: `zone-<id>`; sông cờ tướng là mép trên của `home_side` (`river-top`/`river-bottom`).
  - **Bàn nhiều cỡ**: khung bàn nhận `--ratio = width / height` và chiếm phần lớn nhất vừa cột giữa; cỡ quân tính theo bề rộng một ô (`--files`). Bàn có `data-variant`.
  - **Nhiều người, bàn nhiều hình** (roadmap 15): `boardRows(info, perspective)` xoay bàn vuông theo `info.frames` để người nhận ngồi dưới (hai người vẫn là `displayRows`); ô `void` vẽ thành `.square.hole` (ẩn). Bàn lục giác (`geometry = "hex"`, class `.board.hex`): `hexLayout` đặt từng ô bằng `left`/`top` phần trăm (ô lục giác đầu bằng, `clip-path`), tô ba màu, không có tọa độ. Thanh người chơi: hơn hai người thì một hàng `.player-row` các đối thủ ở trên (người bị loại mờ đi, nhãn "đã bị loại"), mình ở dưới. Danh sách nước theo vòng (`moveRounds`) có chấm màu. Quân `hex_*` vẽ bằng hình quân cờ vua tương ứng (`standardShape`). Màu quân, đĩa, huy hiệu cho Đỏ, Lam, Lục, Vàng. Bước "Bàn" của tab Ván mới tách nhóm "Nhiều người và bàn khác hình", làm mờ bàn chế độ không chơi được (`ModeInfo.boards`); chọn màu theo số người (`ColorField players`).
  - **Nhiều người một máy** (roadmap 24): `App` biết ván có nhiều người qua `peopleOf(snap)`; ván không che gì (`hidesThings` sai) thì mỗi view mới là của người tới lượt và bàn xoay theo (`settings.turnBoard`); ván có gì bị che thì sau lượt của mình hiện `.hand-over`, bấm vào thì màn che `.curtain` phủ bàn (không vẽ quân nào), nút `.take-seat` gửi `TakeSeat`. Phòng: `RoomHeader` liệt kê người trong phòng, mã phòng khi còn ghế, nút `start-room`, `remove-guest`.
  - **Hai ngôn ngữ**: `strings.ts` có từ điển `vi` và `en` cùng kiểu; `strings` là binding đổi theo `setLanguage`. Tên và mô tả biến thể, quân, ô, bot lấy bản tiếng Anh (`name_en`, `description_en`) qua `localName`, `localDescription`; thiếu thì dùng bản tiếng Việt.
- **Đóng gói** (`electron-builder.yml`): `extraResources` đưa `../target/release/chess-host[.exe]` vào `bin/`, `../data` vào `data`, và `../engines/fairy-stockfish` (binary, `Copying.txt`, `SOURCE.txt`) vào `engines/fairy-stockfish`; từ 27/12/2026 thêm `target/dist-stage/${os}/stockfish` và `…/pikafish` (do `scripts/dist.mjs` đặt vào: chương trình của hệ điều hành đích, mạng, giấy phép, `SOURCE.txt`) vào `engines/stockfish`, `engines/pikafish`. Windows ra bản cài đặt `nsis` (hỏi cài cho ai và thư mục cài; trước 27/12/2026 là `portable`), Linux ra `AppImage`. `files` gồm `out/**/*` (trừ `out/.host`) và `package.json`.
- **Mọi package của app (kể cả `react`, `react-dom`) nằm trong `devDependencies`.** Vite đã bundle hết vào `out/`; còn electron-builder chép các gói trong `dependencies` vào bản đóng gói, làm file ra nặng thêm vô ích. `ws` chỉ dùng cho broker giả của e2e.
- Nếu Electron chưa tải được binary của nó thì chạy `node app/node_modules/electron/install.js` từ thư mục gốc (`npm run setup`, `dev` và `e2e` tự làm việc này). Typecheck và build không cần binary đó.

## Script

Mọi script là Node (`.mjs`), chạy được trên cả Windows và Linux. Chỉ `npm`/`npx` đi qua shell; `cargo`, `node` và binary của project được spawn trực tiếp với tham số dạng mảng.

| File | Lệnh npm | Việc |
|---|---|---|
| `scripts/doctor.mjs` | `doctor` | Kiểm tra môi trường, in bảng ✓/✗ |
| `scripts/setup.mjs` | `setup` | `npm ci` (có lockfile) hoặc `npm install` cho `app/` |
| `scripts/check.mjs` | `check` | Cổng "xong": fmt, clippy, test, type đồng bộ, tsc, vitest |
| `scripts/gen-types.mjs` | `gen:types` | Xóa và sinh lại `app/src/shared/protocol/` |
| `scripts/build-engine.mjs` | `build:engine` | `cargo build -p chess-host` (`--release` nếu truyền) |
| `scripts/host-smoke.mjs` | `host:smoke` | Nói chuyện với host thật qua stdin/stdout |
| `scripts/dev.mjs` | `dev` | Build host debug rồi `electron-vite dev` (không tự kết thúc) |
| `scripts/e2e.mjs` | `e2e` | Build host và app rồi chạy `app/e2e/smoke.mjs`, `club.mjs`, `boards.mjs`, `play.mjs`, `study.mjs`, `learn.mjs`, `online.mjs`, `ladder.mjs` (mỗi file tối đa 360 giây); `npm run e2e -- club` chỉ chạy file được nêu |
| `scripts/dist.mjs` | `dist` | Build release, lấy Stockfish và Pikafish của hệ điều hành đích (`stageStockfish`, `stagePikafish`; gói tải một lần vào `target/downloads/`), đóng gói cho hệ điều hành đang chạy rồi mở thử gói bằng `app/e2e/packaged.mjs`; `-- --linux` trên Windows làm bản AppImage bằng build chéo, `-- --win --linux` làm cả hai (`docs/dev/environment.md`, mục "Đóng gói") |
| `scripts/lib/cross.mjs` | — | Bản Linux build từ Windows: tải Zig, cargo-zigbuild, squashfs-tools-ng vào `target/tools/`, biên dịch `chess-host` cho Linux |
| `scripts/lib/appimage.mjs` | — | Ghép file AppImage trên Windows từ thư mục `linux-unpacked` (đặt quyền file, viết squashfs, đọc lại để kiểm) |
| `scripts/lib/download.mjs` | — | Tải file kèm kiểm SHA-256, giải nén zip (dùng bởi `fsf.mjs`, `cross.mjs`) |
| `scripts/lib/proc.mjs` | — | Hàm chạy lệnh dùng chung |
| `scripts/lib/electron.mjs` | — | Tải binary Electron khi thiếu (dùng bởi `setup`, `dev`, `e2e`) |
| `scripts/setup-pikafish.mjs` | `setup:pikafish` | Tải Pikafish cho repo (để phát triển; `-- --archive <file>` dùng gói đã tải); `scripts/lib/pikafish.mjs` là phần dùng chung |
| `scripts/setup-stockfish.mjs` | `setup:stockfish` | Tải Stockfish 19 cho repo (để phát triển; `-- --archive <file>` dùng gói đã tải); `scripts/lib/stockfish.mjs` là phần dùng chung |
| `scripts/lib/fsf.mjs` | — | Tải Fairy-Stockfish 14.0.1 XQ (kiểm SHA-256) cùng giấy phép vào `engines/fairy-stockfish/` (dùng bởi `setup`, `check`, `e2e`, `dist`, `doctor`, `host:smoke`) |
