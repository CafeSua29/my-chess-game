# API của `chess-core`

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

**Đường ngắn cho quân thường** (`quick.rs`, roadmap 50; test `tests/quick.rs` so với đường đầy đủ trên mọi biến thể có quân đi đường này). `movegen::walk` hỏi mọi luật ở mỗi ô; quân của cờ vua, cờ tướng, shogi… không cần gần hết các câu hỏi đó. `Variant::build` đánh dấu (`quick_kinds`) loại quân chỉ có rule `leap`, `slide`, `hop` trên bàn không có đường nối, cổng, hào quang, quân ban nước, ô làm chậm hay che chở, quân chở quân; `walk` chuyển các quân đó sang `quick::walk`, ra đúng các nước cũ theo đúng thứ tự cũ. Kèm theo:

- `Board` giữ tập ô có quân của mỗi bên (`Squares`, cập nhật trong `Board::set`): `pieces_of(color)`, `standing_of(color)` không phải duyệt cả bàn.
- `Ways`: mỗi loại quân, mỗi hướng ngồi có một bảng bit "đứng cách bao nhiêu cột, hàng thì có thể ăn tới trên bàn trống". Phần lớn câu "quân này có chiếu Vua không" kết thúc ở một lần tra bảng.
- `quick::leaves_royals_safe` hỏi nước có để Vua bị chiếu không trên bàn thật cộng một lớp phủ (`After`: ô vừa rời, ô vừa tới), không chép bàn. Nước nào cần nhiều hơn (nhập thành, bắt qua đường, địa hình đổi, hiệu ứng khi dừng) thì trả `None` và đi đường đầy đủ.

Ba chỗ khác cũng chỉ để chạy nhanh, không đổi kết quả (16/12/2026, test so với cách tính chậm ở `crates/core/tests/movegen.rs`):

- Mặt nạ `unseen` là `movegen::Unseen`, chỉ tính tầm nhìn khi một nước thật sự hỏi tới một ô sương (dịch chuyển, Basilisk/Heir địch đứng cạnh). Trước đó mỗi `apply` ở biến thể sương có quân dịch chuyển hay hào quang tính tầm nhìn hai lần.
- `Variant` giữ **tầm ăn** của mỗi loại quân (`capture_reaches`: khoảng cách vua tối đa mà rule ăn quân tới được; không giới hạn với slide không `max`, `bent`, `hop`, dịch chuyển, `edge`, quân bắt chước, và mọi quân khi bản đồ có cổng). `is_attacked` bỏ qua quân ở xa hơn tầm đó, tính cả rule quân kề bên ban cho.
- `threats` đi một lượt mọi quân của `by` về phía `target`, đánh dấu các ô nằm trên đường có thể dẫn tới đích (`Walk.crossed`: ô đi qua của tia chứa đích, màn của `hop`, cả đường `path`, mép bàn khi đích ở mép, ô cổng). Quân không đứng trên các ô đó, không đóng băng hay ban nước, thì nhấc lên đặt xuống không đổi việc quân khác có tấn công đích hay không, nên khỏi gọi lại `is_attacked`. `to` là ô người chơi nêu, `landing` là ô quân hạ xuống (khác nhau khi qua cổng).
- **Kỹ năng sau nước đi nằm trong `GameState::apply`**: `movegen::execute(variant, board, candidate, promotion)` đi quân (cả đổi chỗ, quay về sau khi ăn, để lại quân, phá ô), `final_square` cho ô quân dừng; rồi biến đổi quân (`transform`, cả `mirrors`), `settle` xử lý mọi cái chết (quân bị ăn, chết theo, nổ dây chuyền, bom, hồi sinh, quân bị hồi sinh đè), rồi `next_step` quyết định lượt còn tiếp không. Lượt chưa xong thì `end_step` chỉ ghi `MoveEvent` vào lịch sử, không gọi `finish` (không đổi bên, ply, địa hình). `finish` cập nhật `Board::borrowed` cho biến thể có quân bắt chước.
- **Bản đồ nằm trên `Board`** (`tiles`), nên bàn mỗi bên tin và bàn thật mang cùng lưới ô, và `terrain::advance` đổi lưới ô ngay trong `GameState::finish` sau mỗi nước (cả dòng chảy của bên vừa đi). Ô tác động khi quân dừng (kho báu, cần gạt) chạy trong `apply`, sau biến đổi quân và trước `settle` (`tile_effects`); nổ của ô bom và của `atomic` cùng vào `settle`. Đích (`[goal]`) xét trong `outcome` sau mỗi lượt.
- **Sinh nước đi có ba tầng.** `movegen` sinh nước pseudo-legal trên một `Board`. `GameState` thêm bắt tốt qua đường, và ở `checkmate` lọc bỏ nước để quân royal bị tấn công. Khi biến thể có mai phục, `GameState` chạy `movegen` và lọc chiếu trên **bàn bên tới lượt tin** (`ambush::believed_board`), rồi `apply` đối chiếu nước đã chọn với bàn thật (`ambush::collision`). Biến thể không có mai phục thì bàn tin chính là bàn thật, không tốn thêm gì.
- `legal_moves` vì thế là "nước bên tới lượt được phép thử": mọi nước trong đó đều được `apply` chấp nhận, nhưng kết quả có thể bị cắt ngắn bởi quân ẩn.
- Lượt nhiều nước: `MoveEvent` của mỗi bước nằm trong `history`, hành động `stop` cũng vậy. Ai đọc `history` để biết "nước cuối của một bên" phải bỏ qua `stop` (`view_for` đã làm).
- Tốc độ: `perft` trên `standard` nhanh gấp đôi từ roadmap 50 (d4 = 197.281 nút: 0,56 giây thay vì 1,09 giây, đo lúc máy đang bận). Bot `alphabeta` dùng thẳng `GameState` của core (không có bitboard riêng, nên luật không thể lệch với perft); kèm lượng giá, nó tìm được 30 000–120 000 nút/giây tùy biến thể. Số đo ở [rules/bots.md](rules/bots.md).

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

### Mốc tộc, hệ (roadmap 52, 56; `synergy.rs`, `ground.rs`)

```rust
pub struct TraitDef { id, axis: TraitAxis /* Race | Class */, order, name, name_en, description, description_en, icon, tiers: Vec<TierDef>, hexagon, kingdoms, commander: Vec<TierDef> }
    impl TraitDef { pub fn tiers_on(&self, Ground) -> &[TierDef]; info_on(&self, Ground) -> TraitInfo; info(&self) -> TraitInfo /* mọi bàn, cho thư viện */; }
pub enum Ground { Square, Hexagon, Kingdoms, Commander }   // loại bàn theo thứ một mốc cho được; `Sources::ground(board)`, `Ground::has(piece)`
pub struct TierDef { count: u8, description, description_en, to: Recipients /* Members | Army */, max_cost: u32, boon: Boon }
pub struct Boon { sight, detect, bomb_proof, …, moves: Vec<MoveRule>, moves_of, revives_as, after_capture: Option<Box<Boon>>, value }
    impl Boon { pub fn given_to(&self, &PieceDef, Ground, find) -> PieceDef; }   // phần không hợp với quân thì bỏ
pub fn add_synergy(def: &mut VariantDef, sources: &Sources) -> Result<(), CoreError>;   // đếm, làm VariantDef.made, viết lại hàng quân, ghi VariantDef.synergy
pub fn add_synergy_to(def, sources, counts: impl Fn(usize) -> bool) -> Result<(), CoreError>;   // chỉ vài bên có mốc, để đo
impl PieceKind { pub fn source_id(&self) -> &str; }   // id quân gốc của `knight__s1`; PieceKind.letter: chữ viết trong nước đi
impl Variant { pub fn synergy(&self) -> Option<&Synergy>; }   // Synergy { traits: Vec<TraitInfo>, armies: Vec<Vec<TraitCount>> }, công khai
```

Mốc là **loại quân khác**, không phải luật chạy trong ván: sau `add_synergy` không chỗ nào của movegen, view hay bot biết tới tộc hệ. Quân lão luyện (`after_capture`) là thêm một loại quân, tới bằng `promotes_on_capture`. Luật và dữ liệu: [rules/synergy.md](rules/synergy.md).

### Vật phẩm dùng trong ván (roadmap 51, `items.rs`)

```rust
pub const USE_ACTION: &str = "use";            // hành động; viết `e4e4=lightning*use`
pub const MAX_ITEMS: usize = 64;               // số vật phẩm một biến thể khai được
pub const MAX_SATCHEL: usize = 16;             // số món một bên mang được
pub struct ItemDef { id, name, name_en, description, description_en, icon, effect: ItemEffect }   // `[[items]]` của VariantDef
pub enum ItemEffect { Summon { piece }, Strike { max_value }, Tile { tile }, Transform { piece, max_value }, Charm { max_value } }
impl Move { pub fn item(square, item: &str) -> Move; pub fn is_use(&self) -> bool; }   // from == to == ô dùng, promotion = id
impl Variant { pub fn items(&self) -> &[ItemDef]; pub fn has_items(&self) -> bool; }
impl GameState {
    pub fn equip(&mut self, &Variant, Color, ids: &[S]) -> Result<(), CoreError>;   // authority trao túi; id lạ hay quá MAX_SATCHEL thì lỗi
    pub fn unequip(&mut self, Color);
    pub fn satchel(&self, &Variant, Color) -> Vec<String>; }                         // các id còn lại, theo thứ tự biến thể khai
```

Ai mang gì không nằm trong `Variant` (bot và khách nhận nó): chỉ `GameState` giữ, và `view_for` chỉ ghi túi của người xem vào `PlayerView.items`. Nước `use` nằm trong `legal_moves` sau các hành động khác, ô đích tính trên bàn bên đi tin và phần họ thấy; `apply` đối chiếu bàn thật (ô có quân ẩn thì quân đó lộ ra, vật phẩm còn, lượt mất). `Variant::build` chỉ nhận vật phẩm ở ván `capture_royal` hai người, không thả quân, cờ úp, cờ nửa bàn, vịt, hai bàn, Cờ Tư Lệnh, xếp quân. Bot không dùng vật phẩm: host đưa cho bot view đã bỏ túi và các nước `use` (`without_items` trong `crates/host/src/game.rs`); `search::is_plain` sai khi có vật phẩm, `chess_fsf` từ chối. Luật: [rules/quest.md](rules/quest.md#vật-phẩm-trong-ván-core).
