//! The host <-> UI contract: one JSON document per line. Changing anything here means running
//! `npm run gen:types`; an incompatible change also bumps [`PROTOCOL_VERSION`] on both sides.
//!
//! The same messages travel between two apps in an online room (roadmap 07): the guest's app sends
//! [`RequestEnvelope`]s to the room creator's host and gets [`ResponseEnvelope`]s and
//! [`EventEnvelope`]s back. Only the Electron main process of the creator writes to the host's
//! stdin, and it sets `peer` on what a guest sent, so a guest cannot speak as someone else.
//!
//! Integers stay within `u32`/`i32`: larger types become `bigint` in TypeScript.

use chess_core::{
    ArmySlot, BoardInfo, Carried, Color, Ground, MapChoices, ModeInfo, Move, Obstacle, PieceCard, PieceSheet,
    PlayerView, PositionDef, Square, TileInfo, TraitInfo, VariantInfo, VariantSummary, ViewCell,
};
use serde::{Deserialize, Serialize};

/// Must match `PROTOCOL_VERSION` in `app/src/shared/protocol-version.ts`.
pub const PROTOCOL_VERSION: u32 = 53;

/// A request. Clients number their requests from 1; id 0 is reserved for replies to lines that
/// could not be read. `peer` is set by the creator's app on what a guest sent; the local UI never
/// sets it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RequestEnvelope {
    pub id: u32,
    pub req: Request,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub peer: Option<u32>,
}

fn default_level() -> u32 {
    chess_brain::DEFAULT_LEVEL
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde passes the field by reference
fn is_false(value: &bool) -> bool {
    !*value
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde passes the field by reference
fn is_zero_u8(value: &u8) -> bool {
    *value == 0
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde passes the field by reference
fn is_zero(value: &u32) -> bool {
    *value == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Request {
    /// First call of a client: checks that both sides speak the same protocol.
    Hello,
    ListVariants,
    ListBrains,
    /// The game modes and the boards they are played on (roadmap 14).
    ListModes,
    /// Every piece of the catalog, for the piece library (roadmap 13).
    ListPieces,
    /// The library page of one piece: its card and where it moves.
    PieceSheet {
        id: String,
    },
    /// Every tile of the catalog, for the guide.
    ListTiles,
    /// A variant and its starting position, for the guide's map pages. The starting position is
    /// public: it is the same in every game of the variant.
    PreviewVariant {
        variant: String,
    },
    /// Roadmap 28: the game `NewGame` would start with the same choices, as `PreviewVariant` shows a
    /// variant: the board an army is built on, or a position set up by hand, checked as for a game.
    PreviewGame {
        mode: String,
        board: String,
        seed: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        prepare: Option<Preparation>,
    },
    /// Starts a game on this computer, replacing the current game or room: one person or several
    /// (roadmap 24), and bots on the other seats. Bots whose turn comes first move at once.
    NewGame {
        variant: String,
        /// Roadmap 14: a game of this mode on this board (both or neither). `variant` is then
        /// ignored and may be empty; the custom pieces and the map are drawn from the seed.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        mode: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        board: Option<String>,
        /// The person the first view is for.
        human: Color,
        /// The bot of every seat without a person that `bots` does not name.
        bot: String,
        seed: u32,
        /// Difficulty, 1..=5 (`chess_brain::LEVELS`). Bots without levels ignore it.
        #[serde(default = "default_level")]
        level: u32,
        /// No clock when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        clock: Option<TimeControl>,
        /// Roadmap 24: every colour a person at this computer plays, `human` among them. Absent:
        /// `human` alone. The people take turns at the screen, see [`Request::TakeSeat`]. Empty
        /// (roadmap 45): only bots play, a turn for each [`Request::PlayBots`], and `human` is the
        /// side they are watched from, which `TakeSeat` changes.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        people: Option<Vec<Color>>,
        /// Roadmap 24: the bot of single seats, when it is not `bot` at `level`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        bots: Option<Vec<BotSeat>>,
        /// Roadmap 27: the first game of a match of two for points, only where the variant counts
        /// them (`VariantSummary::points`). [`Request::Rematch`] starts the second one.
        #[serde(default, skip_serializing_if = "is_false")]
        #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
        series: bool,
        /// Roadmap 28: what was chosen before the game: bans, armies, a position. Needs a mode.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        prepare: Option<Preparation>,
    },
    /// Roadmap 28: the rules for building an army for a game of `mode` on `board`, and the pieces
    /// that may stand in a position there. `budget`: percent of the ordinary army, 100 when absent.
    GetArmyRules {
        mode: String,
        board: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        budget: Option<u32>,
    },
    /// Roadmap 28: an army drawn within the budget, without the banned pieces.
    DrawArmy {
        mode: String,
        board: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        budget: Option<u32>,
        bans: Vec<String>,
        seed: u32,
    },
    /// Roadmap 28: the piece a bot bans next, given the bans so far (its own and the player's).
    DraftBan {
        mode: String,
        board: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        budget: Option<u32>,
        bans: Vec<String>,
        seed: u32,
    },
    /// Roadmap 28: why the player's piece on `from` cannot go to `to`, or, without `to`, why it has
    /// no move at all. Worked out from what the player sees.
    Explain {
        from: Square,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        to: Option<Square>,
    },
    /// Roadmap 64: the squares the enemy pieces the player sees attack; with `of`, where the piece
    /// in sight on that square can go. Worked out from the player's view, with the fog taken to be
    /// empty.
    Threats {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        of: Option<Square>,
    },
    /// Roadmap 64: what `mv` would show, hide and put at risk, as far as the player's view tells.
    Foresee {
        mv: Move,
    },
    /// Roadmap 28: the position the current game started from, as in [`Request::PreviewVariant`]:
    /// the armies a game starts with are known to everybody, whatever is hidden later.
    GameStart,
    /// Roadmap 24, several people at this computer: `color` sits down at the screen, and every
    /// reply is for that person from now on. Where something is hidden only the person to move
    /// may sit down (the others would look into a game that is not theirs to see); where nothing
    /// is, the host seats the person to move by itself after every turn.
    TakeSeat {
        color: Color,
    },
    /// Plays a move of the player who sends it. Against a bot the reply comes after the bot has
    /// answered, unless `hold_bots`: then the reply shows the move at once and the bots wait for
    /// [`Request::PlayBots`] (roadmap 16). In a room the bots always answer at once.
    MakeMove {
        mv: Move,
        #[serde(default, skip_serializing_if = "is_false")]
        #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
        hold_bots: bool,
    },
    /// Against a bot: the bots play while it is their turn (after `MakeMove` with `hold_bots`). In a
    /// game without people (roadmap 45) one bot plays one turn.
    PlayBots,
    /// Roadmap 45: stops the clock of the game on this computer, or lets it go on. Nobody moves while
    /// it is stopped.
    Pause {
        paused: bool,
    },
    /// The player who sends it resigns.
    Resign,
    GetView,
    /// Offers a draw, or agrees to the draw another player offered. Every player still in the
    /// game must agree (roadmap 17: games of more than two too). Bots answer at once; one bot
    /// saying no ends the offer. In a room the offer stands until the other person agrees, declines
    /// or makes a move. One offer per own turn.
    OfferDraw,
    /// Declines the draw another player offered (in a room, or another person at this computer).
    DeclineDraw,
    /// On this computer: takes back the last turn a person played, and every bot turn after it.
    /// With several people at this computer (roadmap 24) only where nothing is hidden. In a room
    /// (roadmap 17): asks the other people to let you take your last turn back, or agrees to such a
    /// request; every person still in the game must agree. The request stands until somebody says
    /// no or a turn is played.
    Takeback,
    /// Says no to another person's request to take back (room).
    DeclineTakeback,
    /// Roadmap 48, where two teams play: tells the partner what the sender asks for from now on, in
    /// place of what it asked before; two empty lists take it all back. Ids of kinds of piece.
    CallPartner {
        /// Pieces the sender needs in hand.
        wants: Vec<String>,
        /// Pieces the partner had better not lose: they would go to the sender's opponent.
        keep: Vec<String>,
    },
    /// Against a bot: the move a bot would play in the player's place, from the player's view.
    Hint,
    /// The position after the first `turn` turns of the move list, as the player saw it (0 = the
    /// start). Once the game is over nothing is hidden any more; then, with `eyes`, what that
    /// player saw at the time instead (roadmap 64).
    GetPosition {
        turn: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        eyes: Option<Color>,
    },
    /// Roadmap 17: judges `count` turns of the move list from turn `from` (1 = the first turn)
    /// with a search on the real position, by Fairy-Stockfish where it plays the variant (roadmap 40).
    /// Only when nothing is hidden any more: a finished game,
    /// or a game against a bot without fog or ambush (`Snapshot::analysis`).
    AnalyzeGame {
        from: u32,
        count: u32,
    },
    /// Roadmap 17: opens the analysis board on the position after `turn` turns: any move of the
    /// side to move may be tried, nothing is hidden. Same condition as `AnalyzeGame`.
    AnalysisStart {
        turn: u32,
    },
    /// Plays a move on the analysis board.
    AnalysisMove {
        mv: Move,
    },
    /// Takes the last move of the analysis board back.
    AnalysisUndo,
    /// The best move on the analysis board and its score, by the same search as `AnalyzeGame`.
    AnalysisBest,
    /// Closes the analysis board.
    AnalysisStop,
    /// Roadmap 28: how many puzzles there are for each variant.
    ListPuzzles,
    /// Roadmap 28: a puzzle to solve, drawn from `seed`: of `variant` (of any when absent), one of the
    /// closest to `rating` when there is one, and none of `skip` while there are others. It runs
    /// beside the game going on.
    GetPuzzle {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        variant: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        rating: Option<u32>,
        /// Roadmap 47: only the puzzles that win something without ending the game, or none of them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        gain: Option<bool>,
        /// Only puzzles about this (`PuzzleView.themes`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        theme: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[cfg_attr(feature = "ts", ts(as = "Option<Vec<String>>", optional))]
        skip: Vec<String>,
        seed: u32,
    },
    /// Roadmap 65: the puzzle `id`, to solve it again. Answered like `GetPuzzle`.
    OpenPuzzle {
        id: String,
    },
    /// Plays a move in the puzzle. A right one is answered by the best defence, a wrong one is taken
    /// back (`PuzzleState::Wrong`) and may be tried again.
    PuzzleMove {
        mv: Move,
    },
    /// The next move of the solution, as `Best`.
    PuzzleHint,
    /// Roadmap 49: what a move in the puzzle is worth and what the other side answers, as `Tried`:
    /// why it was wrong. The puzzle stays where it is.
    PuzzleTry {
        mv: Move,
    },
    /// Roadmap 45: the lessons for beginners.
    ListLessons,
    /// Roadmap 45: opens a lesson at a step, counted from 1. Like a puzzle it runs beside the game.
    StartLesson {
        id: String,
        step: u32,
    },
    /// Plays a move in the lesson. One that does not do what the step asks for is taken back.
    LessonMove {
        mv: Move,
    },
    /// A move that helps in the lesson, as `Best`.
    LessonHint,
    /// Roadmap 47: the named openings of the variants that have them in `data/openings`.
    ListOpenings,
    /// Roadmap 47: the endings to practise in `data/endgames`.
    ListEndgames,
    /// Roadmap 47: a position of no game, for the opening book and the records: the board after the
    /// moves of `at`. The host keeps nothing of it.
    Study {
        at: StudyAt,
    },
    /// The best moves in that position, at most `count` (1..=5) of them, the best first.
    StudyLines {
        at: StudyAt,
        count: u32,
    },
    /// How good `mv` is in that position, against the best move there.
    StudyTry {
        at: StudyAt,
        mv: Move,
    },
    /// Reads game records in PGN, with their variations, comments and marks. `variant` is what a
    /// game is played in that does not say so. A game that cannot be read is given up to the move
    /// that is wrong.
    ReadRecords {
        text: String,
        variant: String,
    },
    /// Roadmap 61: the games shipped with the app for a kind of chess, without their moves; none
    /// where it has no games.
    Library {
        variant: String,
    },
    /// One of them, played through: `index` is its place in the reply to `Library`.
    LibraryGame {
        variant: String,
        index: u32,
    },
    /// Roadmap 28: the position after `turn` turns (the current one when absent) as a FEN. Only when
    /// nothing is hidden any more, as for `AnalyzeGame`.
    GetFen {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        turn: Option<u32>,
    },
    /// Roadmap 17: starts a game against a bot from a FEN position or a PGN game (its moves are
    /// played, then the bot takes over). `human` absent: the side to move after the import.
    ImportGame {
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        human: Option<Color>,
        bot: String,
        seed: u32,
        #[serde(default = "default_level")]
        level: u32,
    },
    /// What the runs of the PvE modes are played with (roadmap 51): modes, warbands, relics,
    /// potions, gear, events, foes, arenas and the pieces a run may enlist.
    QuestCodex,
    /// The run in progress, the one kept in the save folder included.
    QuestState,
    /// Starts a run, in place of the one in progress. With `endless` it has no last act: it goes on
    /// until its last life is lost (roadmap 55). `level` is how many curses it bears, the first of
    /// `QuestCodex::curses`, and `perks` what the player brings (roadmap 60): the interface keeps
    /// what a player has unlocked and bought, the host only checks that they exist.
    QuestBegin {
        mode: String,
        warband: String,
        seed: u32,
        #[serde(default, skip_serializing_if = "is_false")]
        #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
        endless: bool,
        #[serde(default, skip_serializing_if = "is_zero_u8")]
        #[cfg_attr(feature = "ts", ts(as = "Option<u8>", optional))]
        level: u8,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[cfg_attr(feature = "ts", ts(as = "Option<Vec<String>>", optional))]
        perks: Vec<String>,
    },
    /// One step of the run outside a battle: a way taken, a reward, a purchase, a unit moved.
    QuestAct {
        action: chess_quest::Action,
    },
    /// Starts the battle the run stands at, or goes on with it: the reply is a game like the one of
    /// `NewGame`, played with the usual requests. When it is over the run has moved on.
    QuestFight,
    /// Roadmap 63: puts the puzzle the run stands at on the board, as `Puzzle`. It is played with
    /// `PuzzleMove`, and the run hears of the move that solves it and of every wrong one; there is
    /// no hint for it.
    QuestPuzzle,
    /// Gives the run up.
    QuestAbandon,
    /// Saves the game against the bot in the host's save folder.
    SaveGame {
        name: String,
    },
    ListSaves,
    /// Replays a saved game and makes it the current one. `file` comes from [`SaveInfo::file`].
    LoadGame {
        file: String,
    },
    /// Opens a room to play a game saved in an online room on (roadmap 35), replacing the current
    /// game or room. The guests join as in any room; whoever has the name of a guest of the saved
    /// game gets that guest's seat. The game goes on once every seat is taken, or when the creator
    /// starts it ([`Request::StartRoom`]) with bots on the empty ones.
    ResumeRoom {
        file: String,
        /// The creator's name.
        name: String,
    },
    DeleteSave {
        file: String,
    },
    /// Opens an online room on this host, replacing the current game or room. `color` is the
    /// creator's; absent means drawn at random. The game starts when every guest seat is taken, or
    /// when the creator starts it ([`Request::StartRoom`]).
    OpenRoom {
        variant: String,
        /// Roadmap 14: a game of this mode on this board (both or neither). `variant` is then
        /// ignored and may be empty; the custom pieces and the map are drawn from the seed.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        mode: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        board: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        color: Option<Color>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        clock: Option<TimeControl>,
        name: String,
        /// Roadmap 15: with more than two players the seats nobody takes are bots: this bot at
        /// this level (default `alphabeta`, level 3). Ignored with two players.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        bot: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        level: Option<u32>,
        /// Roadmap 24: how many guests the room is for, at most one less than the players of the
        /// variant; the seats left are bots. Absent: one. The guests get the colours after the
        /// creator's, in turn order; where two teams play (roadmap 46) the first is the creator's
        /// partner, the second sits across from the creator.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        guests: Option<u32>,
        /// Roadmap 27: the games of the room are matches of two for points, as in
        /// [`Request::NewGame`].
        #[serde(default, skip_serializing_if = "is_false")]
        #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
        series: bool,
        /// Roadmap 28, as for `NewGame`. The army the creator brings is the army of everybody
        /// who brings none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        prepare: Option<Preparation>,
        /// Roadmap 31: the guests bring armies of their own ([`Request::BringArmy`]) before every
        /// match, within the creator's budget.
        #[serde(default, skip_serializing_if = "is_false")]
        #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
        own_armies: bool,
        /// Roadmap 31: before every match each player bans this many pieces, in turns
        /// ([`Request::RoomBan`]). Absent: none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        ban_turns: Option<u32>,
        /// Roadmap 46: pieces or time one of the two people gives the other, in a room for one guest.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        odds: Option<RoomOdds>,
    },
    /// Roadmap 31: the army the sender plays in the coming game of the room, written from White's
    /// side; empty for none (the creator's army, or the ordinary one). Allowed while no game is
    /// being played, in a room whose guests bring armies (the creator: in any room with bans).
    BringArmy {
        army: Vec<ArmySlot>,
    },
    /// Roadmap 31: the sender's ban in the ban phase of the room, on their turn; `None` lets the
    /// turn go.
    RoomBan {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        piece: Option<String>,
    },
    /// Roadmap 24: the creator starts the game with the guests that are here; bots take the guest
    /// seats still free (creator only, at least one guest, no game in progress).
    StartRoom,
    /// Roadmap 24: the creator puts a guest out of the room, for one whose connection does not
    /// come back. A game in progress counts as resigned by that guest (creator only).
    RemoveGuest {
        color: Color,
    },
    /// A guest takes a free seat of the room (guest only).
    JoinRoom {
        name: String,
    },
    /// Roadmap 39: somebody comes in to watch, also while a game is on; answered with `Joined`. One
    /// who watches may still take a free seat with `JoinRoom` (guest only).
    WatchRoom {
        name: String,
    },
    /// Roadmap 39: one who watches looks from the side of `color` (guest only).
    WatchFrom {
        color: Color,
    },
    /// Roadmap 39: a player lets those who watch see what this player sees, in a game that hides
    /// something. Without it they only see what every player knows.
    ShowWatchers {
        shown: bool,
    },
    /// Roadmap 39: the creator puts somebody who watches out of the room (creator only).
    RemoveWatcher {
        id: u32,
    },
    /// A guest whose connection dropped takes its seat back (guest only).
    Reconnect {
        token: String,
    },
    /// After a game in a room: asks for another one, everybody one colour further (with two
    /// players the colours are swapped). It starts when every person asked. In a match of two games
    /// (roadmap 27) it is the second one after the first, else a new match. On this computer it
    /// starts the second game of a match, and nothing else.
    Rematch,
    /// Roadmap 28: something to say to the others in the room. Everybody there gets it as
    /// [`Event::Said`], the one who said it included. While a game is on, what somebody who watches
    /// says only reaches those who watch.
    Say {
        text: String,
    },
    /// The creator closes the room, or a guest leaves it. A game in progress counts as resigned.
    LeaveRoom,
    /// The connection of a guest dropped (sent by the creator's app, never by a guest).
    PeerLeft {
        peer: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ResponseEnvelope {
    pub id: u32,
    pub res: Response,
    /// The guest the reply goes to; absent for the local UI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub peer: Option<u32>,
}

/// A move `Hint` names beside the best one, with how likely the player then wins, in percent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct HintLine {
    pub mv: Move,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub chance: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Response {
    Hello {
        protocol: u32,
        version: String,
    },
    Variants {
        variants: Vec<VariantSummary>,
    },
    Brains {
        brains: Vec<BrainInfo>,
    },
    Modes {
        modes: Vec<ModeInfo>,
        boards: Vec<BoardInfo>,
    },
    Pieces {
        pieces: Vec<PieceEntry>,
        /// The races and classes the pieces are sorted into, with their tiers (roadmap 52).
        traits: Vec<TraitInfo>,
    },
    Sheet {
        sheet: PieceSheet,
    },
    Tiles {
        tiles: Vec<TileInfo>,
    },
    Preview {
        info: VariantInfo,
        /// The starting position, indexed like `PlayerView::cells`; never `Fog`.
        cells: Vec<ViewCell>,
        /// The tiles at the start, indexed like the cells.
        tiles: Vec<u8>,
        /// The pieces that start on board of others (roadmap 23), as in `PlayerView::carried`.
        carried: Vec<Carried>,
        /// The squares whose pieces start face down (roadmap 44): `cells` has what they move like.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[cfg_attr(feature = "ts", ts(as = "Option<Vec<Square>>", optional))]
        facedown: Vec<Square>,
    },
    /// A game started: `NewGame`, `LoadGame`, or the second `Rematch` of a room.
    Game {
        info: VariantInfo,
        game: Snapshot,
    },
    View {
        game: Snapshot,
    },
    /// A position of the game (`GetPosition`). `view` has no legal moves.
    Position {
        turn: u32,
        view: PlayerView,
    },
    /// The move suggested by `Hint`.
    Hint {
        mv: Move,
        /// Roadmap 35: how likely the player then wins, in percent, judged from what they see alone.
        /// Absent when the bot has no opinion: a single legal move, or several opponents.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        chance: Option<u32>,
        /// Roadmap 39: up to two other moves that do nearly as well, the better first, judged the same
        /// way from the same view.
        #[serde(default)]
        others: Vec<HintLine>,
    },
    /// `GetArmyRules`.
    ArmyRules {
        rules: ArmyRules,
    },
    /// `DrawArmy`.
    Army {
        army: Vec<ArmySlot>,
    },
    /// `DraftBan`: the piece the bot bans; none when there is nothing left it would ban.
    Ban {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        piece: Option<String>,
    },
    /// `Explain`: what is in the way; none when the move is legal or the piece does not move so.
    Explained {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        obstacle: Option<Obstacle>,
    },
    /// `Threats`: the squares asked for, in board order.
    Threats {
        squares: Vec<Square>,
    },
    /// `Foresee`: the squares in the fog the move would show if nothing in the fog stands in the
    /// way, the squares in sight it would give up, and the enemy pieces in sight that could then
    /// take a royal piece of the player.
    Foresight {
        gains: Vec<Square>,
        losses: Vec<Square>,
        exposed: Vec<Square>,
    },
    /// Turns judged by `AnalyzeGame`, how many turns the move list has, and the bot that judged them
    /// (roadmap 40): `fsf` in the variants Fairy-Stockfish plays, else `alphabeta`.
    Analysis {
        turns: Vec<TurnAnalysis>,
        total: u32,
        by: String,
    },
    /// The analysis board after `AnalysisStart`, `AnalysisMove` or `AnalysisUndo`.
    Sandbox {
        sandbox: SandboxView,
    },
    /// `ListPuzzles`, the variant with the most puzzles first.
    Puzzles {
        sets: Vec<PuzzleSet>,
    },
    /// `GetPuzzle`: the puzzle with the variant it is played in.
    Puzzle {
        info: VariantInfo,
        puzzle: PuzzleView,
    },
    /// `PuzzleMove`.
    PuzzleBoard {
        puzzle: PuzzleView,
    },
    /// `ListLessons`, in the order they are taught.
    Lessons {
        lessons: Vec<LessonInfo>,
    },
    /// `StartLesson`: the step with the variant it is played in.
    Lesson {
        info: VariantInfo,
        lesson: LessonView,
    },
    /// `LessonMove`.
    LessonBoard {
        lesson: LessonView,
    },
    /// `ListOpenings`, in the order of the files.
    Openings {
        openings: Vec<OpeningInfo>,
    },
    /// `ListEndgames`, the easiest of each theme first.
    Endgames {
        endgames: Vec<EndgameInfo>,
    },
    /// `Study`.
    Study {
        info: VariantInfo,
        study: StudyView,
    },
    /// `StudyLines`, and the bot that judged them, as in `Analysis`.
    Lines {
        lines: Vec<StudyLine>,
        by: String,
    },
    /// `StudyTry`.
    Tried {
        tried: TriedMove,
        by: String,
    },
    /// `ReadRecords`, and `LibraryGame` with its one game.
    Records {
        records: Vec<GameRecord>,
    },
    /// `Library`.
    Library {
        games: Vec<LibraryHead>,
    },
    /// `GetFen`.
    Fen {
        fen: String,
    },
    /// `AnalysisBest`: the best move (none when the side to move has none or the game there is
    /// over) and the score of the position for the side to move, in centipawns.
    Best {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        mv: Option<Move>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        notation: Option<String>,
        /// The move in the Vietnamese way, as [`MoveRecord::traditional`].
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        traditional: Option<String>,
        score: i32,
    },
    Saved {
        save: SaveInfo,
    },
    Saves {
        saves: Vec<SaveInfo>,
        /// Roadmap 45: the last game on this computer that was not played to its end. The host
        /// keeps it by itself; `LoadGame` goes on with it, `DeleteSave` forgets it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        current: Option<SaveInfo>,
    },
    Room {
        room: RoomView,
    },
    /// The guest is seated. `token` lets it take the seat back with `Reconnect`. No `game` while
    /// the room still waits for other guests (roadmap 24). The room is boxed to keep the response
    /// small; the JSON is the same.
    Joined {
        token: String,
        room: Box<RoomView>,
        info: VariantInfo,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        game: Option<Snapshot>,
    },
    /// What runs are played with (`QuestCodex`). Boxed to keep the response small; the JSON is
    /// the same.
    QuestCodex {
        codex: Box<chess_quest::QuestCodex>,
    },
    /// The run as it stands; none when no run is in progress.
    Quest {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        quest: Option<Box<chess_quest::QuestView>>,
    },
    /// Done, nothing to show (`LeaveRoom`, `PeerLeft`).
    Done,
    Error {
        message: String,
    },
}

/// Something that happened without a request of the player who receives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct EventEnvelope {
    pub event: Event,
    /// The guest it goes to; absent for the local UI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub peer: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Event {
    /// The game changed: another player moved or resigned, or a clock ran out.
    View { game: Snapshot },
    /// A new game started in the room (the last guest joined, or all asked for a rematch). Boxed to
    /// keep the event small; the JSON is the same.
    Game { info: Box<VariantInfo>, game: Snapshot },
    /// The room changed: a player arrived, dropped, came back, left or asked for a rematch.
    Room { room: RoomView },
    /// Roadmap 28: somebody in the room said something. The host keeps none of it.
    /// `color` is absent for somebody who watches.
    Said {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        color: Option<Color>,
        name: String,
        text: String,
    },
    /// The room is gone (guest only); the connection is closed after this event.
    Closed { reason: String },
}

/// Everything a player is shown about the current game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Snapshot {
    pub view: PlayerView,
    /// One entry per turn, White's first. Moves the player may not know have no notation.
    pub moves: Vec<MoveRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub clock: Option<ClockView>,
    /// Who plays each colour, in turn order (White, Black, then Red, Blue… in games of more).
    pub players: Vec<PlayerInfo>,
    /// The draw offer that stands, waiting for the answer of the people who have not agreed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub draw_offer: Option<OfferInfo>,
    /// The request to take a move back that stands (rooms), waiting for the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub takeback_offer: Option<OfferInfo>,
    /// `AnalyzeGame` and the analysis board are open: the game is over, or nothing in it is
    /// hidden and it is played against bots on this computer.
    pub analysis: bool,
    /// How the sides have set their pieces out so far (`VariantInfo.lineups`, roadmap 26): the ids,
    /// Black's before White's. Those moves are not in `moves`.
    pub lineups: Vec<String>,
    /// The match of two games this game belongs to (roadmap 27).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub series: Option<SeriesView>,
    /// While two teams play (roadmap 48): what the receiver and its partner ask each other for. Nobody
    /// else is told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub calls: Option<PartnerCalls>,
}

/// What two partners ask each other for (`CallPartner`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PartnerCalls {
    pub own: PartnerCall,
    /// A bot says what wins or loses its game for certain, and so may change its mind with every move.
    pub partner: PartnerCall,
}

/// What a player asks its partner for, by the ids of kinds of piece.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PartnerCall {
    pub wants: Vec<String>,
    pub keep: Vec<String>,
}

/// A match of two games for points (roadmap 27): the colours are swapped in between, and the points
/// of both games decide. The lists are in turn order of the colours of the current game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SeriesView {
    /// The game being played, from 1, of `games`.
    pub game: u32,
    pub games: u32,
    /// What each player brings from the games before.
    pub earlier: Vec<u32>,
    /// `earlier` with the points of this game, as far as the receiver knows them. Once the game is
    /// over: also what a player gets when the other one gave up or ran out of time.
    pub total: Vec<u32>,
    /// The last game is over: the match is decided.
    pub decided: bool,
    /// The colour in the last game of the player who won the match; absent when it is drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub winner: Option<Color>,
}

/// A draw offer, or a request to take a move back, that stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct OfferInfo {
    pub by: Color,
    /// The players who agreed so far (bots answer at once).
    pub agreed: Vec<Color>,
}

/// What the analysis says of a played turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Verdict {
    /// The move the search prefers.
    Best,
    /// Loses at most 50 centipawns.
    Good,
    /// Loses up to 100.
    Inaccuracy,
    /// Loses up to 300.
    Mistake,
    /// Loses more.
    Blunder,
}

/// Roadmap 65: what stands out about a turn of a game of two, beside its verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TurnMark {
    /// The best move, and it gives a piece up where any other move leaves the game open.
    Brilliant,
    /// The best move, and the only one that holds the position.
    Great,
    /// The other side had just gone wrong, and this turn gave back what that offered.
    Miss,
}

/// Roadmap 65: the part of a game a turn belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Phase {
    /// The first turns, while most of the armies still stand.
    Opening,
    Middlegame,
    /// Little is left on the board beside the royal pieces.
    Endgame,
}

/// One turn of the move list, judged (roadmap 17).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TurnAnalysis {
    /// Place in the move list, 1 for the first turn.
    pub turn: u32,
    pub color: Color,
    /// The position before the turn, for the player who moved, in centipawns (mate near ±10000).
    /// With more than two players: against the average of the others (roadmap 32).
    pub before: i32,
    /// The position after the turn, for the same player.
    pub after: i32,
    pub verdict: Verdict,
    /// The move the search prefers, when the player chose another one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub best: Option<String>,
    /// The same in the Vietnamese way, as [`MoveRecord::traditional`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub best_traditional: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub best_move: Option<Move>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub mark: Option<TurnMark>,
    pub phase: Phase,
}

/// The puzzles of one variant (roadmap 28).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PuzzleSet {
    pub variant: String,
    pub name: String,
    pub name_en: String,
    pub count: u32,
    /// Ratings of the easiest and the hardest one.
    pub easiest: u32,
    pub hardest: u32,
    /// How many of them win something without ending the game (`PuzzleView.gain`, roadmap 47).
    pub gains: u32,
    /// What its puzzles are about, as in `PuzzleView.themes`.
    pub themes: Vec<String>,
}

/// How far the solver of a puzzle got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum PuzzleState {
    Solving,
    /// The last move was not the way to win; it was taken back.
    Wrong,
    Solved,
}

/// A puzzle being solved: win in `mate` moves against the best defence (roadmap 28).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PuzzleView {
    pub id: String,
    pub variant: String,
    /// How hard it is, on the scale of players' ratings.
    pub rating: u32,
    /// The moves it takes to win, or with `gain` how many there are to find.
    pub mate: u32,
    /// Roadmap 47: the moves do not end the game, they win something.
    #[serde(default, skip_serializing_if = "is_false")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub gain: bool,
    /// The side the player has.
    pub solver: Color,
    /// What it is about: `sacrifice`, `quiet`, `promotion`, `drop`, `check`, `capture`.
    pub themes: Vec<String>,
    /// Roadmap 61: the game the position was found in, who played and where.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub source: Option<String>,
    /// How many of the solver's moves have been found.
    pub found: u32,
    pub state: PuzzleState,
    /// The board, seen by the side to move.
    pub board: SandboxView,
}

/// A lesson for beginners (roadmap 45), as listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LessonInfo {
    pub id: String,
    /// `pieces`, `rules`, `mates`, `xiangqi`, `special`.
    pub group: String,
    pub title: String,
    pub title_en: String,
    /// The piece it is about.
    pub piece: String,
    pub variant: String,
    pub steps: u32,
}

/// The step of a lesson the student is at (roadmap 45).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LessonView {
    pub id: String,
    /// Counted from 1, of `steps`.
    pub step: u32,
    pub steps: u32,
    /// What to know and to do.
    pub text: String,
    pub text_en: String,
    /// The squares still to reach.
    pub targets: Vec<Square>,
    /// The moves left to reach them in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub moves_left: Option<u32>,
    pub student: Color,
    /// `Wrong`: the last move did not do it, and the board is as it was at the start.
    pub state: PuzzleState,
    /// The board as the student sees it.
    pub board: SandboxView,
}

/// The analysis board: a position of the game where any move may be tried, nothing hidden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SandboxView {
    /// The turn of the game it started from.
    pub from_turn: u32,
    /// The moves tried since, in notation.
    pub moves: Vec<String>,
    /// The same moves in the Vietnamese way, as [`MoveRecord::traditional`]; empty where there is none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<String>>", optional))]
    pub traditional: Vec<String>,
    /// The whole board, with the moves of the side to move.
    pub view: PlayerView,
}

/// A position that belongs to no game (roadmap 47): a variant without anything hidden, a start and
/// the moves played from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StudyAt {
    /// Id of a catalog variant.
    pub variant: String,
    /// The start; the one of the variant when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub fen: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<Move>>", optional))]
    pub moves: Vec<Move>,
}

/// A move as it is written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct WrittenMove {
    pub mv: Move,
    pub notation: String,
    /// As [`MoveRecord::traditional`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub traditional: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StudyView {
    pub moves: Vec<WrittenMove>,
    /// The position as a FEN. The same position always has the same first two fields.
    pub fen: String,
    /// The whole board, with the moves of the side to move.
    pub view: PlayerView,
}

/// One of the best moves of a position, and how it goes on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StudyLine {
    /// The move and the best play after it, a few moves long.
    pub moves: Vec<WrittenMove>,
    /// For the side to move, in centipawns (±10000 for a forced win or loss).
    pub score: i32,
    /// The side to move wins in this many moves; when negative, it loses in as many.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub mate: Option<i32>,
    pub depth: u32,
}

/// A move somebody chose, compared with the best one (roadmap 47).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TriedMove {
    pub mv: WrittenMove,
    pub verdict: Verdict,
    /// How close it comes to the best move: 100 for that one, 0 for a blunder.
    pub points: u32,
    /// What it is worth to the side that played it, on the scale of [`StudyLine::score`].
    pub score: i32,
    pub best: StudyLine,
    /// Roadmap 49: how the game goes on after the move, with the best answer first. Absent for the best
    /// move, whose line says it, and where the move ends the game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub reply: Option<StudyLine>,
}

/// A named opening.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct OpeningInfo {
    pub id: String,
    pub variant: String,
    pub name: String,
    pub name_en: String,
    /// What it aims at, in a sentence.
    pub about: String,
    pub about_en: String,
    /// The line that shows it.
    pub moves: Vec<WrittenMove>,
    /// The same line on the other wing, when the board looks the same in a mirror.
    pub mirrored: Vec<WrittenMove>,
}

/// An ending to play out against the bot, checked by an engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct EndgameInfo {
    pub id: String,
    pub variant: String,
    /// The attacking pieces: `chariot`, `horse`, `cannon`, `soldier`, `two_horses`…
    pub theme: String,
    pub goal: EndgameGoal,
    /// The side of the player, who moves first.
    pub color: Color,
    /// How hard it is, on the scale of players' ratings.
    pub rating: u32,
    /// The pieces, as `NewGame.prepare` takes them.
    pub position: PositionDef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum EndgameGoal {
    Win,
    /// The other side is stronger: hold the draw.
    Draw,
}

/// A game shipped with the app as the lists show it (roadmap 61).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LibraryHead {
    /// Who had the first side, and who the other; empty when it is not told, as the next three.
    pub white: String,
    pub black: String,
    pub event: String,
    /// As the record writes it: `1997.??.??`.
    pub date: String,
    /// `1-0`, `0-1`, `1/2-1/2` or `*`.
    pub result: String,
    /// Moves of the game.
    pub moves: u32,
    /// Its first moves as the record writes them, with a space between: what names its opening.
    pub start: String,
    /// Roadmap 66: the ratings of the two players, where the record tells them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub white_elo: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub black_elo: Option<u32>,
}

/// A game read from a record (roadmap 47).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GameRecord {
    /// The headers, in order.
    pub tags: Vec<RecordTag>,
    /// The variant it was read in.
    pub variant: String,
    /// The start, when it is not that of the variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub fen: Option<String>,
    /// What is said before the first move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub comment: Option<String>,
    /// The moves; the first child of each is the main line.
    pub nodes: Vec<RecordNode>,
    /// Why the record was not read to its end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub problem: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RecordTag {
    pub name: String,
    pub value: String,
}

/// A move of a record. Its parent comes before it in the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RecordNode {
    /// The place in the list of the move before it; none for a first move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub parent: Option<u32>,
    pub mv: WrittenMove,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub comment: Option<String>,
    /// `!`, `?`, `!!`, `??`, `!?` or `?!`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub mark: Option<String>,
}

impl Snapshot {
    /// Who plays `color`, if that colour plays.
    pub fn player(&self, color: Color) -> Option<&PlayerInfo> {
        self.players.iter().find(|player| player.color == color)
    }
}

/// One turn of the move list as the receiving player may know it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct MoveRecord {
    pub color: Color,
    /// Algebraic notation ("Nf3", "exd5", "O-O", "e8=Q+", "(Nb1)" for an ambush; the steps of a
    /// turn of several moves are joined by " → "). Absent when the player may not know the move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub notation: Option<String>,
    /// Id of the piece that moved first in the turn, with the notation only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub piece: Option<String>,
    /// Roadmap 47: the move as players of xiangqi write it in Vietnam (`P2-5`), beside `notation`.
    /// Absent in other games, where something may be hidden, and when it would not say which piece moves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub traditional: Option<String>,
}

/// Time control of a game: starting time and the time added after each turn.
/// Since roadmap 45 a delay or byoyomi in place of the increment, and odds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TimeControl {
    pub initial_ms: u32,
    pub increment_ms: u32,
    /// The clock of a turn only runs after this long.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "ts", ts(as = "Option<u32>", optional))]
    pub delay_ms: u32,
    /// Byoyomi: once its time is used up a side has `periods` periods this long, and loses one for
    /// each it uses up in a turn.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "ts", ts(as = "Option<u32>", optional))]
    pub byoyomi_ms: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "ts", ts(as = "Option<u32>", optional))]
    pub periods: u32,
    /// One side starts with another time. A room is opened without: there [`RoomOdds`] say who gives
    /// time, and this is worked out for every game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub odds: Option<TimeOdds>,
}

/// The starting time of the one side that does not have `TimeControl::initial_ms`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TimeOdds {
    pub color: Color,
    pub initial_ms: u32,
}

impl TimeControl {
    /// A starting time with an increment, the same for everybody.
    pub const fn plain(initial_ms: u32, increment_ms: u32) -> TimeControl {
        TimeControl {
            initial_ms,
            increment_ms,
            delay_ms: 0,
            byoyomi_ms: 0,
            periods: 0,
            odds: None,
        }
    }

    /// The time `color` starts with.
    pub fn initial_for(&self, color: Color) -> u32 {
        self.odds
            .filter(|odds| odds.color == color)
            .map_or(self.initial_ms, |odds| odds.initial_ms)
    }
}

/// The clocks when the snapshot was made. The UI counts down from these numbers on its own and
/// asks again (`GetView`) when one reaches zero: the host decides whether time ran out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ClockView {
    pub control: TimeControl,
    /// Time left of every player, in turn order (as [`Snapshot::players`]): of the main time, or of
    /// the period of byoyomi they are in.
    pub left_ms: Vec<u32>,
    /// With byoyomi: the periods every player has left after that. Fewer than `control.periods`: the
    /// main time is used up.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<u32>>", optional))]
    pub periods: Vec<u32>,
    /// With a delay: how much longer the running clock stands still.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub delay_ms: Option<u32>,
    /// The game is paused ([`Request::Pause`]): nothing runs, and nobody moves.
    #[serde(default, skip_serializing_if = "is_false")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub paused: bool,
    /// The side whose time is running; absent before White's first move and after the game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub running: Option<Color>,
    /// The connection of the player to move is down (roadmap 35): their clock stands still for this
    /// much longer, then it runs. Absent when it runs already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub waits_ms: Option<u32>,
}

/// Who plays one side, as the receiving player sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlayerInfo {
    pub color: Color,
    /// The player's name; empty for a person in a game on this computer.
    pub name: String,
    /// Id of the bot playing this side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub bot: Option<String>,
    /// Difficulty of the bot, when it has levels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub level: Option<u32>,
    /// This side is the player who receives the snapshot.
    pub you: bool,
    /// False while the remote player of this side is disconnected.
    pub connected: bool,
}

/// One piece of the catalog as the library lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PieceEntry {
    pub card: PieceCard,
    /// Ids of the catalog variants that have it.
    pub variants: Vec<String>,
    /// The boards it may stand on, by the tiers its race and class have there; none without them.
    pub grounds: Vec<Ground>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BrainInfo {
    pub id: String,
    pub description: String,
    pub description_en: String,
    /// The bot plays differently at each difficulty level.
    pub levels: bool,
    /// The variant ids this bot can play. Absent when it plays every variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub variants: Option<Vec<String>>,
}

/// A saved game, as listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SaveInfo {
    /// File name inside the save folder: what `LoadGame` and `DeleteSave` take.
    pub file: String,
    pub name: String,
    pub variant: String,
    pub variant_name: String,
    pub variant_name_en: String,
    /// The person who sat at the screen when the game was saved.
    pub human: Color,
    /// Roadmap 35: the names of the guests, for a game of an online room; empty for a game played
    /// on this computer. Unless it is finished it goes on with `ResumeRoom`.
    pub guests: Vec<String>,
    /// Every person of the game, in turn order (roadmap 24); none when only bots play (roadmap 45).
    pub people: Vec<Color>,
    /// The bot of the seats without a person; the first one's when they differ.
    pub bot: String,
    pub level: u32,
    pub ply: u32,
    pub finished: bool,
    /// Seconds since 1970-01-01 UTC.
    pub saved_at: u32,
    /// What the headers of its PGN have to say (roadmap 45). Absent when they cannot: the game came
    /// from a room or a text, is of an older version, or began with an army, bans or a position.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub origin: Option<GameOrigin>,
}

/// What a game on this computer was laid out from, as `NewGame` was told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GameOrigin {
    pub seed: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub board: Option<String>,
    /// The squares that were left empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<Square>>", optional))]
    pub handicap: Vec<Square>,
}

/// The bot of one seat (roadmap 24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BotSeat {
    pub color: Color,
    pub bot: String,
    /// As `NewGame::level`.
    #[serde(default = "default_level")]
    pub level: u32,
}

/// What one of the two people of a room gives the other in every game of it (roadmap 46). It stays with
/// the person while the colours change hands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RoomOdds {
    /// The creator gives it; otherwise the guest does.
    pub creator: bool,
    /// The squares whose pieces are left out when the giver has White, as in
    /// [`Preparation::handicap`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<Square>>", optional))]
    pub white: Vec<Square>,
    /// The same when the giver has Black.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<Square>>", optional))]
    pub black: Vec<Square>,
    /// The time the giver starts with, in place of that of the clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub initial_ms: Option<u32>,
}

/// An online room as one of the people in it sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RoomView {
    pub variant: VariantSummary,
    /// The colour of the receiving player in the current (or first) game; for somebody who watches,
    /// the player from whose side they look.
    pub color: Color,
    /// Roadmap 39: the receiver only watches.
    pub watching: bool,
    /// Those who watch.
    pub watchers: Vec<RoomWatcher>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub clock: Option<TimeControl>,
    /// The people in the room: the creator, then the guests in the order of their seats.
    pub people: Vec<RoomPerson>,
    /// Guest seats still free (roadmap 24).
    pub free: u32,
    /// A game was started in this room (it may be over).
    pub playing: bool,
    /// Roadmap 35: the room was opened to play a saved game on; these guests of it are not here yet.
    pub awaits: Vec<String>,
    /// The games of the room are matches of two for points (roadmap 27).
    pub series: bool,
    /// Roadmap 46: what one of the two people gives the other in every game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub odds: Option<RoomOdds>,
    /// Roadmap 31: armies and bans chosen in the room; absent when it has neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub prepare: Option<RoomPrepare>,
}

/// What is chosen in a room before its matches (roadmap 31), as one of its people sees it: the
/// bans are public, an army is known only to whoever brings it until the game starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RoomPrepare {
    pub mode: String,
    pub board: String,
    /// The budget of the armies, in percent of the ordinary one.
    pub budget: u32,
    /// The guests bring armies of their own.
    pub own_armies: bool,
    /// How many pieces each player bans before a match.
    pub ban_turns: u32,
    /// The turns of the ban phase so far, in order: the piece banned, `null` for a turn let go.
    /// The players ban in the turn order of their colours, starting with the first.
    pub bans: Vec<Option<String>>,
    /// The room waits for bans and armies before its next game.
    pub drafting: bool,
    /// Whose turn it is to ban; absent when nobody bans now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub banning: Option<Color>,
    /// The army the receiving person brings; empty for none. Nobody else's.
    pub army: Vec<ArmySlot>,
    /// Why the last game could not start with the armies brought: everybody confirms an army
    /// again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub problem: Option<String>,
}

/// One person of a room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RoomPerson {
    /// The person's colour in the current (or first) game.
    pub color: Color,
    pub name: String,
    /// This is the person who receives the view.
    pub you: bool,
    pub connected: bool,
    /// The person asked for a rematch after the last game.
    pub rematch: bool,
    /// Roadmap 31: the person's army for the coming game is settled (always, in a room without
    /// armies and bans).
    pub ready: bool,
    /// Roadmap 39: the person lets those who watch see what they see.
    pub shows: bool,
}

/// Somebody who watches the games of a room (roadmap 39).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RoomWatcher {
    pub id: u32,
    pub name: String,
    /// This is the one who receives the view.
    pub you: bool,
}

/// What is chosen before a game of a mode (roadmap 28).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Preparation {
    /// Pieces nobody may bring; drawn armies leave them out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<String>>", optional))]
    pub bans: Vec<String>,
    /// The budget of the armies, in percent of the ordinary one; 100 when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub budget: Option<u32>,
    /// The armies people bring.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<BroughtArmy>>", optional))]
    pub armies: Vec<BroughtArmy>,
    /// What the players who bring none get. Absent with armies: the first one of them; absent
    /// without: the pieces of the mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub others: Option<ArmySource>,
    /// A position to play on from, instead of armies and bans.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub position: Option<PositionDef>,
    /// How much of what its rules lay the game has on its map (roadmap 36), with any of the above.
    #[serde(default, skip_serializing_if = "MapChoices::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<MapChoices>", optional))]
    pub map: MapChoices,
    /// Pieces left out of the start position, by the squares they would stand on (roadmap 45): what
    /// a stronger player gives away. In any variant, a ready-made one too, but not with armies or a
    /// position, and not in a room.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<Square>>", optional))]
    pub handicap: Vec<Square>,
}

/// The army one player brings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BroughtArmy {
    pub color: Color,
    /// Written from White's side, whatever the colour.
    pub army: Vec<ArmySlot>,
}

/// Where the army of a player who brings none comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ArmySource {
    /// The same as the first army brought.
    Same,
    /// Drawn within the budget, another one for every player.
    Random,
    /// The ordinary army of the board.
    Ordinary,
}

/// The rules an army is built under (`GetArmyRules`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ArmyRules {
    /// What an army may cost, in hundredths of a pawn.
    pub budget: u32,
    /// The budgets to offer, in percent.
    pub budgets: Vec<u32>,
    /// The ordinary army of the board, from White's side.
    pub home: Vec<ArmySlot>,
    /// The squares a piece may start on.
    pub squares: Vec<Square>,
    /// The squares the royal piece may start on.
    pub royal_squares: Vec<Square>,
    /// The squares of the front, one rank or the cells of a hexagon's pawns: pieces dearer than
    /// `front_cost` may not start there, except where the ordinary army has them.
    pub front: Vec<Square>,
    pub front_cost: u32,
    pub max_pieces: u32,
    pub max_bans: u32,
    /// The pieces to choose from, besides the royal one.
    pub pool: Vec<PoolPiece>,
    /// Whether armies may be brought: not with a rule that shuffles or draws the pieces. Pieces
    /// may still be banned.
    pub builds: bool,
    /// Ids of the pieces that may stand in a position set up by hand; empty where none can be.
    pub placeable: Vec<String>,
    /// The races and classes that count in this mode, in their usual order (roadmap 52); empty when
    /// it does not count them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<TraitInfo>>", optional))]
    pub traits: Vec<TraitInfo>,
}

/// A piece an army may have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PoolPiece {
    pub id: String,
    /// In hundredths of a pawn.
    pub cost: u32,
    /// How many of it an army may have; absent: as many as fit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub limit: Option<u32>,
    pub may_ban: bool,
}
