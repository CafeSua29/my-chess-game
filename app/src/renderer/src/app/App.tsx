import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { CSSProperties, PointerEvent as ReactPointerEvent } from 'react';
import {
  type CalledOff,
  type LadderCommand,
  type LadderEvent,
  type LadderReply,
  type LadderState,
  type MatchInfo,
  type PastGame,
  ABANDONED,
  PROVISIONAL_RD,
} from '../../../shared/ladder';
import type { AppEvent } from '../../../shared/online';
import type {
  ArmyRules,
  BoardInfo,
  BrainInfo,
  ClockView,
  Color,
  HintLine,
  MapChoices,
  ModeInfo,
  Move,
  MoveRecord,
  OpeningInfo,
  PartnerCall,
  PieceEntry,
  PlayerInfo,
  PlayerView,
  Preparation,
  Request,
  Response,
  SandboxView,
  SaveInfo,
  Snapshot,
  Square,
  TraitInfo,
  TurnAnalysis,
  VariantInfo,
  VariantSummary,
} from '../../../shared/protocol/index';
import { PROTOCOL_VERSION } from '../../../shared/protocol-version';
import { normalizeRoomCode } from '../../../shared/room-code';
import { type TurnServer, turnState } from '../../../shared/turn';
import { clockLeft, clockTotal, timeControl, withOdds } from '../shared/lib/clocks';
import type { BoardAids } from '../shared/board/Aids';
import { Board, DRAG_THRESHOLD, type PromotionChoice, squareAt } from '../shared/board/Board';
import { Guide } from '../features/library/Guide';
import { chosenHandicap, chosenRoomOdds } from '../features/setup/HandicapField';
import { startsTheSame } from '../features/setup/handicaps';
import { FaceDownPanel } from '../features/match/FaceDownPanel';
import { ghostAge } from '../features/match/fogAids';
import { FogNotes } from '../features/match/FogNotes';
import { guardsRoyals, useFogAids } from '../features/match/useFogAids';
import { InviteFriends } from '../features/ladder/Friends';
import { Hand } from '../shared/board/Hand';
import { ImportDialog } from '../features/match/ImportDialog';
import { DuelBox, type DuelOver } from '../features/ladder/Duels';
import { CallOff, LadderOff, LadderPage, LadderResult, ladderError } from '../features/ladder/LadderPage';
import { Legend } from '../features/library/Legend';
import { LessonsPage } from '../features/club/LessonsPage';
import { Library } from '../features/library/Library';
import {
  AMBUSH,
  type Arrow,
  DRAWING_EDITION,
  savedOrigin,
  DROP,
  FIRE,
  FLIP,
  type Flight,
  type GroundNote,
  type Highlight,
  type Mark,
  type Premove,
  PRESET_MODE,
  PASS,
  STOP,
  DUCK,
  duckMove,
  duckMoves,
  flipMove,
  moveName,
  chooseColor,
  liftsOf,
  passMove,
  type SoundKind,
  actionFrom,
  analysisBatches,
  arrangements,
  bestPromotion,
  boardGeometry,
  brainSupports,
  carriedAt,
  cellAt,
  checksBadge,
  colorIndex,
  colorName,
  comboKnown,
  copyingLines,
  countBadge,
  deployable,
  dropsOf,
  formatDateTime,
  hexLayout,
  flightsBetween,
  groundNotes,
  handOf,
  hasCombinedArms,
  hasSecrets,
  liesDown,
  mayLieUnder,
  isOwnPiece,
  kindNames,
  kingdomsLayout,
  lostLine,
  mapNotes,
  materialDiff,
  movesBetween,
  movesFrom,
  namingOf,
  nextPlayer,
  offerState,
  outcomeText,
  ownTurns,
  peopleOf,
  pgnOrigin,
  pgnText,
  portalUsed,
  pickMove,
  playerColors,
  pliesToTerrainChange,
  pointsBadge,
  pointsTitle,
  countsPoints,
  rematchLabel,
  repairCombo,
  seriesText,
  premoveView,
  requestedLevel,
  resultScore,
  roomColor,
  recordText,
  sameSquare,
  setMirrored,
  scoreText,
  seatBots,
  setNaming,
  setupKind,
  setupPeople,
  setupPlayers,
  setupRequest,
  setupVariantId,
  sameSide,
  sharedOutcomeText,
  sideName,
  soundFor,
  squareName,
  tableSeats,
  toggleArrow,
  turnKind,
  toggleHighlight,
  turnsToPoints,
  unitKinds,
  satchelOf,
  usesOf,
} from '../shared/lib/logic';
import { Draft, type DraftArmy, type DraftSide } from '../features/setup/Draft';
import { type Drill, HOLD_MOVES, drillTitle } from '../features/club/drills';
import { EvalBar, GameReview } from '../features/match/GameReview';
import { gameOfVariant } from '../features/setup/games';
import { GroupPage, MainMenu, WELCOME_LEVELS } from './MainMenu';
import { Rail } from './Rail';
import { type Nav, isGroup, standsBesideBoard } from './navigation';
import { MoveList } from '../features/match/MoveList';
import { kindName, obstacleText } from '../features/match/obstacle';
import { OnlineLobby, type OnlineRoom, RoomHeader } from '../features/online/OnlinePanel';
import { Watchers } from '../features/online/Watchers';
import { RoomDraft } from '../features/online/RoomDraft';
import { CHAT_KEPT, type ChatLine, RoomChat } from '../features/online/RoomChat';
import { opponentRating } from '../shared/lib/personas';
import { copyText } from '../shared/lib/files';
import { MapNotes } from '../shared/board/Ground';
import { type Inspected, PieceInspector, PieceModal } from '../features/library/PieceInfo';
import { PieceIcon } from '../shared/board/PieceIcon';
import { colorClass } from '../shared/board/pieces';
import { setBoardOptions } from '../shared/board/boardOptions';
import { setPieceSet } from '../shared/board/pieceSets';
import { PartnerPanel } from '../features/match/PartnerPanel';
import { PlayerBar, playerName } from '../features/match/PlayerBar';
import { type Ground, loadGround, usableKind } from '../features/setup/PrepareStep';
import { chosenRules, usableMap } from '../shared/lib/mapAmounts';
import {
  type Prepare,
  boardView as viewOfBoard,
  buildKey,
  loadPrepare,
  positionKey,
  positionOf,
  preparation,
  savePrepare,
  usableArmy,
} from '../shared/lib/prepare';
import { PracticePage } from '../features/club/PracticePage';
import {
  type GameRecord,
  type GameResult,
  type Progress,
  type QuestFeats,
  START_RATING,
  addDrill,
  addEndgame,
  addGame,
  helpInRun,
  loadProgress,
  newlyEarned,
  saveProgress,
  withQuestFeats,
} from '../shared/lib/progress';
import { PuzzlePage } from '../features/club/PuzzlePage';
import { type TrialBrief, battleSound, noteText, turnNumber } from '../features/quest/quest';
import { type ItemFlash, itemSound, itemUsed } from '../shared/lib/itemUse';
import { QuestIcon } from '../shared/board/QuestIcon';
import { QuestPage } from '../features/quest/QuestPage';
import { SavesPanel } from '../features/match/SavesPanel';
import { LanguageSwitch } from '../features/settings/LanguageSwitch';
import { SettingsPanel } from '../features/settings/SettingsPanel';
import { SetupForm, type SetupStep } from '../features/setup/SetupForm';
import { type Mistake, type RetryState, asGood, mistakesOf } from '../features/match/retry';
import { RetryPanel } from '../features/match/RetryPanel';
import { useWheelSteps } from '../features/match/wheel';
import { advantage } from '../features/match/review';
import { type Settings, inWindowMode, loadSettings, saveSettings, turnOf } from '../shared/lib/settings';
import { nextZoom } from '../../../shared/window';
import { redrawWindow, useWholeScreen, windowCommand } from '../features/window/appWindow';
import { GameMenu, QuitDialog } from '../features/window/GameMenu';
import { ShortcutsDialog } from '../features/window/Shortcuts';
import { playMusic } from '../shared/lib/music';
import { playSound, setVolume } from '../shared/lib/sound';
import { say as speak, spokenMove } from '../features/match/speech';
import { StatsPage } from '../features/club/StatsPage';
import { withOpening } from '../features/study/gameStats';
import { saveDocs } from '../features/study/store';
import { type StudyVariant, docOfRecord, namedOpening, openingPgn, studiedAs } from '../shared/lib/study';
import { StudyPage } from '../features/study/StudyPage';
import { localDescription, localName, setLanguage, strings } from '../shared/i18n/strings';
import { armyTraits } from '../shared/lib/synergy';
import { TraitChips } from '../shared/board/SynergyPanel';
import { type Mode, ask, askFor, askLadder, askRemote, copyBoard, online } from '../shared/lib/transport';
import { type Help, HelperField } from '../features/match/HelperField';
import { MoveFeedback } from '../features/match/MoveFeedback';
import { Fanfare } from '../features/match/Fanfare';
import { useBotTalk } from '../features/match/useBotTalk';
import {
  HEIGHT,
  TEMPO_BOARD,
  type Tempo,
  acrossBoard,
  tempoCount,
  tempoStart,
  usualMoves,
} from '../features/setup/tempo';
import { TempoDialog } from '../features/setup/TempoDialog';
import { TypeMove } from '../features/match/TypeMove';
import { WATCH_DELAY, WatchBots } from '../features/match/WatchBots';

type Boot =
  | { status: 'loading' }
  | { status: 'ready'; variants: VariantSummary[]; modes: ModeInfo[]; boards: BoardInfo[]; brains: BrainInfo[] }
  | { status: 'failed'; message: string };

type NewGameRequest = Extract<Request, { type: 'NewGame' }>;
type Tab = 'setup' | 'moves' | 'pieces';

interface Game {
  mode: Mode;
  info: VariantInfo;
  snap: Snapshot;
  /** `performance.now()` when the snapshot arrived: the clocks count down from there. */
  receivedAt: number;
  /** Seed the bot was created with; shown so the game can be replayed. */
  seed?: number;
  /** Which way of drawing a game from its seed it was drawn with, for the PGN headers (roadmap 34). */
  edition?: number;
  /** The mode and board a game of a mode was laid out from, for the PGN headers (roadmap 17). */
  setup?: { mode?: string; board?: string; prepare?: Preparation };
  /** The last snapshot came with a different map than the one before it. */
  terrainChanged: boolean;
  portalsMoved: boolean;
  /** The moves to slide on the board, from the snapshot before this one. */
  flights: Flight[];
  /** The item the last snapshot shows being used (roadmap 57): its square flashes. */
  flash: ItemFlash | null;
  /** The sound of what the last snapshot brought, played once. */
  sound: SoundKind | null;
  /** The last snapshot ended the game (not a game loaded already finished). */
  justEnded: boolean;
}

/** The handicap a game was asked for with (roadmap 45): who gives which pieces away. */
interface Given {
  choice: { mode: string; board: string; variant: string };
  id: string;
  by: 'me' | 'them';
  /** Moves made before the game instead of pieces (roadmap 49). */
  tempo?: Tempo;
}

/** A game that waits for the moves its weaker side makes first. */
interface PendingTempo {
  seed: number;
  seats: Color[];
  given: Given;
  variant: StudyVariant;
  receiver: Color;
  count: number;
}

/** What a game was drawn from: what its PGN has to say to be laid out again. */
type Origin = Pick<Game, 'seed' | 'edition' | 'setup'>;

/** A position of the game gone over with the move list: the view after `turn` turns. */
interface Review {
  turn: number;
  view: PlayerView;
}

/** A game about to start, with everything chosen but the bans (roadmap 28). */
interface PendingGame {
  seed: number;
  seats: Color[];
  ground: Ground & { rules: ArmyRules };
  sides: DraftSide[];
  each: number;
  armies: DraftArmy[];
}

/** The analysis of the game (roadmap 17): the turns judged so far, by their number (1 for the first). */
interface Analysis {
  info: VariantInfo;
  turns: Map<number, TurnAnalysis>;
  total: number;
  running: boolean;
  /** The bot that judged them (roadmap 40): `fsf` where Fairy-Stockfish plays the variant. */
  by?: string;
}

/** The analysis board: positions of the game where any move may be tried, and the bot's choice. */
interface Sandbox {
  info: VariantInfo;
  view: SandboxView;
  best: { mv?: Move; notation?: string; score: number } | null;
}

/** Fewer turns than this are not a game to remember. */
const MIN_RECORDED_TURNS = 2;
/** The guest of a rated game tries to come back this long after it lost the room. */
const RECONNECT_AFTER_MS = 3000;
/** How long the words of a player stay beside their name, in milliseconds. */
const BUBBLE_MS = 7000;

/** The bot of the practice endings: the strongest one that plays every kind of chess. */
const DRILL_BOT = { bot: 'alphabeta', level: 5 };

/** How many turns one `AnalyzeGame` judges: small enough that the progress moves. */
const ANALYSIS_BATCH = 4;

/** How long a player's clock may run before the low-time tick sounds, in milliseconds. */
const LOW_TIME_MS = 10_000;

/** How long quitting waits for the others in a room to be told, in milliseconds. */
const FAREWELL_MS = 2_000;

/** Nothing to slide (one array, so the board does not slide its pieces again). */
const NO_FLIGHTS: Flight[] = [];
const NO_PREMOVES: Premove[] = [];
const NO_SQUARES: Square[] = [];
const NO_MOVES: MoveRecord[] = [];

/** How long a position stays while the game is played through, in milliseconds. */
const AUTOPLAY_MS = 1100;

/** A mistake of the game being tried again (roadmap 45). */
interface Retry {
  info: VariantInfo;
  list: Mistake[];
  at: number;
  state: RetryState;
}

/** Icons of the buttons under the move list, 24×24. */
const ICONS = {
  first: 'M6 5v14M18 5l-9 7l9 7z',
  previous: 'M16 5l-9 7l9 7z',
  next: 'M8 5l9 7l-9 7z',
  last: 'M18 5v14M6 5l9 7l-9 7z',
  play: 'M7 4l12 8l-12 8z',
  pause: 'M8 5v14M16 5v14',
  flip: 'M7 4v15M7 19l-3-3M7 19l3-3M17 20V5M17 5l-3 3M17 5l3 3',
};

function Icon({ path }: { path: string }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d={path} />
    </svg>
  );
}

/** A move to be confirmed, in words. */
function moveText(move: Move, info: VariantInfo): string {
  if (move.action === PASS) return strings.passTurn;
  if (move.action === STOP) return strings.stopTurn;
  if (move.action === AMBUSH) return strings.ambushAt(squareName(move.from));
  if (move.action === DUCK) return `🦆 ${squareName(move.to)}`;
  return hintText(move, info);
}

/** A move in words for the hint line: "e2 → e4", with the promotion. */
function hintText(move: Move, info: VariantInfo): string {
  if (move.action === DROP && move.promotion) {
    const piece = info.pieces.find((entry) => entry.id === move.promotion);
    return strings.hintDrop(piece ? localName(piece) : move.promotion, squareName(move.to));
  }
  const from = squareName(move.from);
  const to = sameSquare(move.from, move.to) ? '' : ` → ${squareName(move.to)}`;
  const text = `${from}${to}${move.promotion ? ` = ${move.promotion}` : ''}`;
  // Roadmap 23: which of the pieces on the square goes, and whether it stays there.
  const shot = move.action === FIRE ? strings.hintFire(text) : text;
  return move.unit ? strings.hintUnit(kindNames(info, unitKinds(move)), shot) : shot;
}

/** A fresh 32-bit seed. The UI picks it and shows it, so it is not a secret in the offline game. */
function randomSeed(): number {
  return crypto.getRandomValues(new Uint32Array(1))[0];
}

/** Parses the seed field: empty means "pick one", anything else must be a 32-bit unsigned integer. */
function parseSeed(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === '') return randomSeed();
  if (!/^\d{1,10}$/.test(trimmed)) return null;
  const value = Number(trimmed);
  return value <= 0xffff_ffff ? value : null;
}

/** The part of an online command that names the player's TURN server; null when it cannot be used
 * as it was entered. */
function turnPart(settings: Settings): { turn?: TurnServer } | null {
  const turn = turnOf(settings);
  const state = turnState(turn);
  if (state === 'none') return {};
  return state === 'ready' ? { turn } : null;
}

/** The messages of the online layer that a player can act on, in the player's language. */
function onlineError(message: string): string {
  if (message.includes('no signalling server')) return strings.onlineErrorNoServer;
  if (message.includes('the room did not answer')) return strings.onlineErrorNoAnswer;
  if (message.includes('the relay through the signalling server')) return strings.onlineErrorNoRelay;
  if (message.includes('no direct connection') || message.includes('could not be set up'))
    return strings.onlineErrorNoDirect;
  if (message === 'invalid room code') return strings.invalidRoomCode;
  if (message === 'the room is full') return strings.onlineErrorRoomFull;
  if (message.includes('a game is being played in this room')) return strings.onlineErrorRoomPlaying;
  if (message.includes('too many people are watching')) return strings.onlineErrorManyWatch;
  if (message === 'this seat is not yours any more' || message === 'no room is open')
    return strings.onlineErrorSeatLost;
  return message;
}

async function loadCatalog(): Promise<Boot> {
  const hello = await ask({ type: 'Hello' });
  if (hello.type === 'Error') return { status: 'failed', message: hello.message };
  if (hello.type !== 'Hello') return { status: 'failed', message: strings.errorUnexpectedReply };
  if (hello.protocol !== PROTOCOL_VERSION) {
    return { status: 'failed', message: strings.errorHostOutdated(hello.protocol, PROTOCOL_VERSION) };
  }
  const variants = await ask({ type: 'ListVariants' });
  if (variants.type === 'Error') return { status: 'failed', message: variants.message };
  if (variants.type !== 'Variants') return { status: 'failed', message: strings.errorUnexpectedReply };
  const modes = await ask({ type: 'ListModes' });
  if (modes.type === 'Error') return { status: 'failed', message: modes.message };
  if (modes.type !== 'Modes') return { status: 'failed', message: strings.errorUnexpectedReply };
  const brains = await ask({ type: 'ListBrains' });
  if (brains.type === 'Error') return { status: 'failed', message: brains.message };
  if (brains.type !== 'Brains') return { status: 'failed', message: strings.errorUnexpectedReply };
  return {
    status: 'ready',
    variants: variants.variants,
    modes: modes.modes,
    boards: modes.boards,
    brains: brains.brains,
  };
}

/**
 * The clock to draw and how long it has been running. While a move is on its way to a bot, the
 * player's time is stopped and the next player's runs, until the host's reply says how it really
 * went.
 */
function shownClock(game: Game, waitingSince: number | null, now: number): { clock?: ClockView; elapsed: number } {
  const clock = game.snap.clock;
  if (!clock) return { elapsed: 0 };
  const me = game.snap.view.perspective;
  if (waitingSince !== null && game.mode === 'solo' && clock.running === me && !game.snap.view.outcome) {
    const mine = clockLeft(clock, me, waitingSince - game.receivedAt);
    const stopped: ClockView = {
      ...clock,
      left_ms: clock.left_ms.map((left, index) => (index === colorIndex(me) ? mine : left)),
      running: nextPlayer(game.snap.players, game.snap.view.out, me),
    };
    return { clock: stopped, elapsed: Math.max(0, now - waitingSince) };
  }
  return { clock, elapsed: Math.max(0, now - game.receivedAt) };
}

export function App() {
  const [settings, setSettings] = useState<Settings>(loadSettings);
  setLanguage(settings.language);
  setPieceSet(settings.pieceSet);
  setBoardOptions({ flightSpeed: settings.flightSpeed, lastMove: settings.showLastMove });
  setMirrored(settings.mirror);
  const [boot, setBoot] = useState<Boot>({ status: 'loading' });
  const [nav, setNav] = useState<Nav>('home');
  const wholeScreen = useWholeScreen();
  const [tab, setTab] = useState<Tab>('setup');
  /** The named openings (roadmaps 47 and 49), once the host has told them. */
  const [openings, setOpenings] = useState<readonly OpeningInfo[]>([]);
  /** The step of the new-game setup, kept while the player looks at other tabs. */
  const [setupStep, setSetupStep] = useState<SetupStep>('game');
  /** The armies, bans and positions of new games (roadmap 28). */
  const [prepare, setPrepare] = useState<Prepare>(loadPrepare);
  /** The ban phase before a game, and the game that starts after it. */
  const [draft, setDraft] = useState<PendingGame | null>(null);
  const [tempo, setTempo] = useState<PendingTempo | null>(null);
  /** Why the piece just tried cannot go there, and the piece in its way. */
  const [obstacle, setObstacle] = useState<{ text: string; by?: Square } | null>(null);
  /** The enemy pawns that the button under the pointer lifts off the board (Byzantine chess). */
  const [lifting, setLifting] = useState<Square[]>(NO_SQUARES);
  /** The position the game started from, shown over the board. */
  const [firstBoard, setFirstBoard] = useState<{ info: VariantInfo; view: PlayerView } | null>(null);
  const [game, setGame] = useState<Game | null>(null);
  const [room, setRoom] = useState<OnlineRoom | null>(null);
  /** What the people of the room said, the latest last (roadmap 28). */
  const [chat, setChat] = useState<ChatLine[]>([]);
  /** The words shown beside whoever said them, for a moment. */
  const [bubble, setBubble] = useState<ChatLine | null>(null);
  useEffect(() => {
    if (!bubble) return undefined;
    const timer = setTimeout(() => setBubble(null), BUBBLE_MS);
    return () => clearTimeout(timer);
  }, [bubble]);
  /** Accounts, rated games and the leaderboard (roadmap 42), as main told last. */
  const [ladder, setLadder] = useState<LadderState | null>(null);
  /** The rated game being set up. */
  const [match, setMatch] = useState<MatchInfo | null>(null);
  const [ladderNotice, setLadderNotice] = useState<string | null>(null);
  /** What became of the last challenge, until the player has read it (roadmap 43). */
  const [duelOver, setDuelOver] = useState<DuelOver | null>(null);
  /** The rated game that was counted last. */
  const [counted, setCounted] = useState<PastGame | null>(null);
  /** The rated game that ended last without counting. */
  const [calledOff, setCalledOff] = useState<{ match: string; why: CalledOff } | null>(null);
  const [confirmLeave, setConfirmLeave] = useState(false);
  const [lobbyBusy, setLobbyBusy] = useState<'idle' | 'creating' | 'joining'>('idle');
  /** A request about the game is on its way; when it was sent. */
  const boardFrame = useRef<HTMLDivElement>(null);
  const [waitingSince, setWaitingSince] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [selected, setSelected] = useState<Square | null>(null);
  // The kind of piece picked up from the hand (roadmap 22), and where it is drawn while dragged.
  const [held, setHeld] = useState<string | null>(null);
  const [heldGhost, setHeldGhost] = useState<{ x: number; y: number } | null>(null);
  // The item of the satchel that waits for its square (roadmap 51).
  const [using, setUsing] = useState<string | null>(null);
  const [promotion, setPromotion] = useState<PromotionChoice | null>(null);
  const [now, setNow] = useState(() => performance.now());
  const [seedText, setSeedText] = useState('');
  const [saves, setSaves] = useState<SaveInfo[] | null>(null);
  /** The game the app was closed in, or the one going on: the host keeps it by itself (roadmap 45). */
  const [unfinished, setUnfinished] = useState<SaveInfo | null>(null);
  const [saveName, setSaveName] = useState<string | null>(null);
  const [confirmResign, setConfirmResign] = useState(false);
  const resignAsked = useRef<ReturnType<typeof setTimeout>>(undefined);
  /** Every piece of the catalog, asked for the first time the library or the guide opens. */
  const [pieces, setPieces] = useState<PieceEntry[] | null>(null);
  /** The races and classes the pieces are sorted into (roadmap 52): they come with the pieces. */
  const [traits, setTraits] = useState<TraitInfo[]>([]);
  /** The piece page open in the library, or null for the grid. */
  const [libraryPiece, setLibraryPiece] = useState<string | null>(null);
  /** The board is shown from the other side. */
  const [flipped, setFlipped] = useState(false);
  const [arrows, setArrows] = useState<Arrow[]>([]);
  const [highlights, setHighlights] = useState<Highlight[]>([]);
  /** The move the hint button suggested, until the next snapshot. */
  const [hint, setHint] = useState<{ mv: Move; chance?: number; others: HintLine[] } | null>(null);
  const [hintPending, setHintPending] = useState(false);
  /** Help for the whole of a game (roadmap 49); `plays` moves for `color` only. */
  const [helper, setHelper] = useState<{ info: VariantInfo; kind: Exclude<Help, 'none'>; color: Color } | null>(null);
  /** Moves set up during the opponent's turns: the first is played as soon as it is the player's
   * turn, the next one on the turn after, and so on. */
  const [premoves, setPremoves] = useState<Premove[]>([]);
  /** The position the last premove was played in: one premove a position, even before the reply. */
  const premovedIn = useRef<PlayerView | null>(null);
  /** A position of the game gone over with the move list; null shows the game as it stands. */
  const [review, setReview] = useState<Review | null>(null);
  /** Counts the positions asked for: a reply to an older question is dropped. */
  const reviewAsked = useRef(0);
  /** The turn last asked for, so that keys pressed quickly step on from it. */
  const reviewTarget = useRef<number | null>(null);
  /** The dialog at the end of a game. */
  const [endDialog, setEndDialog] = useState(false);
  /** When the player last offered a draw: the game and how many turns the player had played. */
  const [drawAsked, setDrawAsked] = useState<{ info: VariantInfo; turns: number } | null>(null);
  /** The same for a request to take back, in a room. */
  const [takebackAsked, setTakebackAsked] = useState<{ info: VariantInfo; turns: number } | null>(null);
  /** The PGN/FEN dialog is open, and what the host said about the last text. */
  const [importOpen, setImportOpen] = useState(false);
  const [importError, setImportError] = useState<string | null>(null);
  /** The piece last pointed at on the board, and the piece whose card is open over it. */
  const [inspected, setInspected] = useState<Inspected | null>(null);
  /** The square last pointed at that has something to tell: a piece, a tile or a portal. */
  const [pointed, setPointed] = useState<Square | null>(null);
  const [pieceModal, setPieceModal] = useState<Inspected | null>(null);
  const [analysis, setAnalysis] = useState<Analysis | null>(null);
  /** Counts the analyses started: the batches of an older one are dropped. */
  const analysisRun = useRef(0);
  const [sandbox, setSandbox] = useState<Sandbox | null>(null);
  const [sandboxBusy, setSandboxBusy] = useState(false);
  /** The mistakes of the game being tried again on the analysis board (roadmap 45). */
  const [retry, setRetry] = useState<Retry | null>(null);
  /** The game is played through from the move list. */
  const [autoplay, setAutoplay] = useState(false);
  /** Bots that play each other go on by themselves. */
  const [watchPlaying, setWatchPlaying] = useState(true);
  /** A move to be confirmed before it is played, and the position it is for. */
  const [pendingMove, setPendingMove] = useState<{ mv: Move; view: PlayerView; exposed: Square[] } | null>(null);
  /** A move is being looked ahead of before it is played (roadmap 64): no other is taken meanwhile. */
  const guarding = useRef(false);
  /** The player whose eyes a finished game is gone over through (roadmap 64); null shows everything. */
  const [eyes, setEyes] = useState<Color | null>(null);
  /** Several people at this computer: the screen is covered until the next one sits down. */
  const [curtain, setCurtain] = useState(false);

  /** What the player has done so far: finished games, ratings, puzzles (roadmap 28). */
  const [progress, setProgress] = useState<Progress>(loadProgress);
  const progressRef = useRef(progress);
  /** News of a finished game under its result: the rating, an achievement, a completed ending. */
  const [news, setNews] = useState<string[]>([]);
  /** Achievements reached, shown for a moment wherever the player is. */
  const [earned, setEarned] = useState<string[]>([]);
  /** The games that do not count for the rating: a hint, a move taken back, opened from a file. */
  const unrated = useRef(new WeakSet<VariantInfo>());
  /** How often a hint or a move taken back helped in each game: such a game is not rated either. */
  const helps = useRef(new WeakMap<VariantInfo, number>());
  const countHelp = (info: VariantInfo): void => void helps.current.set(info, (helps.current.get(info) ?? 0) + 1);
  const offTheBooks = (info: VariantInfo): boolean => unrated.current.has(info) || helps.current.has(info);
  /** The game as it was asked for, to play it again. */
  const [asked, setAsked] = useState<{
    info: VariantInfo;
    request: NewGameRequest;
    setup: Game['setup'];
    given?: Given;
  } | null>(null);
  /** The ending being practised in the game on the board. */
  const [drill, setDrill] = useState<{ info: VariantInfo; drill: Drill } | null>(null);
  /** The battle of a run in the game on the board (roadmap 51), how often a relic still lets the
   * player take a move back in it, and the trial it is (roadmap 63). */
  const [battle, setBattle] = useState<{ info: VariantInfo; takebacks: number; trial?: TrialBrief } | null>(null);

  /** The menu of the Esc key (roadmap 53), and the question before a game with others is left. */
  const [gameMenu, setGameMenu] = useState(false);
  const [quitAsked, setQuitAsked] = useState(false);
  /** The list of keys is open (the ? key); only the board, the players and the clocks are shown (Z). */
  const [keysOpen, setKeysOpen] = useState(false);
  const [focus, setFocus] = useState(false);

  const busy = waitingSince !== null;
  const roomRef = useRef(room);
  roomRef.current = room;
  const gameRef = useRef(game);
  gameRef.current = game;

  const update = useCallback((patch: Partial<Settings>) => {
    setSettings((current) => {
      const next = { ...current, ...patch };
      saveSettings(next);
      return next;
    });
  }, []);

  /** Writes down what the player did, and says so when it earned an achievement. */
  const record = useCallback((change: (progress: Progress) => Progress): string[] => {
    const before = progressRef.current;
    const after = change(before);
    if (after === before) return [];
    progressRef.current = after;
    setProgress(after);
    saveProgress(after);
    const fresh = newlyEarned(before, after);
    if (fresh.length > 0) setEarned(fresh);
    return fresh;
  }, []);
  /** What the runs of the Adventure add up to (roadmap 57): the achievements read it. */
  const noteFeats = useCallback(
    (feats: QuestFeats) => void record((progress) => withQuestFeats(progress, feats, Date.now())),
    [record],
  );
  useEffect(() => {
    if (earned.length === 0) return undefined;
    const timer = setTimeout(() => setEarned([]), 6000);
    return () => clearTimeout(timer);
  }, [earned]);

  const updatePrepare = useCallback((patch: Partial<Prepare>) => {
    setPrepare((current) => {
      const next = { ...current, ...patch };
      savePrepare(next);
      return next;
    });
  }, []);

  useEffect(() => {
    document.documentElement.lang = settings.language;
    redrawWindow();
  }, [settings.language]);

  // The window follows the settings; it is shown once it knows its mode, so the zoom goes first.
  useEffect(() => void windowCommand({ type: 'zoom', percent: settings.zoom }), [settings.zoom]);
  useEffect(() => void windowCommand({ type: 'mode', mode: settings.windowMode }), [settings.windowMode]);

  useEffect(() => {
    let cancelled = false;
    void loadCatalog().then((result) => {
      if (cancelled) return;
      setBoot(result);
      if (result.status !== 'ready') return;
      setSettings((current) => {
        const has = (id: string): boolean => result.variants.some((entry) => entry.id === id);
        const hasMode = (id: string): boolean => comboKnown(id, result.modes);
        const firstMode = result.modes.find((entry) => entry.layer === 'army')?.id ?? PRESET_MODE;
        const hasBoard = (id: string): boolean => result.boards.some((entry) => entry.id === id);
        const firstBoard = result.boards[0]?.id ?? '';
        const next = {
          ...current,
          // Rules that no longer go together, chosen before they were told apart, are left out.
          mode: hasMode(current.mode) ? repairCombo(current.mode, result.modes) : firstMode,
          board: hasBoard(current.board) ? current.board : firstBoard,
          onlineMode: hasMode(current.onlineMode) ? repairCombo(current.onlineMode, result.modes) : PRESET_MODE,
          onlineBoard: hasBoard(current.onlineBoard) ? current.onlineBoard : firstBoard,
          variant: has(current.variant) ? current.variant : (result.variants[0]?.id ?? ''),
          onlineVariant: has(current.onlineVariant) ? current.onlineVariant : (result.variants[0]?.id ?? ''),
          onlineBot: result.brains.some((entry) => entry.id === current.onlineBot)
            ? current.onlineBot
            : (result.brains[0]?.id ?? ''),
          bot: result.brains.some((entry) => entry.id === current.bot) ? current.bot : (result.brains[0]?.id ?? ''),
        };
        saveSettings(next);
        return next;
      });
    });
    return () => {
      cancelled = true;
    };
  }, []);

  /** Shows a snapshot; with `info` it starts a new game. */
  const receive = useCallback((mode: Mode, snap: Snapshot, info?: VariantInfo, origin: Origin = {}) => {
    const at = performance.now();
    setGame((current) => {
      if (info)
        return {
          mode,
          info,
          snap,
          receivedAt: at,
          ...origin,
          terrainChanged: false,
          portalsMoved: false,
          flights: [],
          flash: null,
          sound: 'start',
          justEnded: false,
        };
      if (!current || current.mode !== mode) return current;
      // Not the duck: the players move it themselves.
      const terrainChanged =
        !current.info.duck && snap.view.tiles.some((tile, index) => tile !== current.snap.view.tiles[index]);
      const portalsMoved = JSON.stringify(snap.view.portals) !== JSON.stringify(current.snap.view.portals);
      const flash = itemUsed(current.info, current.snap.view, snap.view);
      const sound = soundFor(current.snap, snap);
      return {
        ...current,
        snap,
        receivedAt: at,
        terrainChanged,
        portalsMoved,
        flights: flightsBetween(current.snap.view, snap.view),
        flash,
        // The end of the game and a check are louder news than the item that brought them.
        sound: flash && sound !== 'end' && sound !== 'check' ? itemSound(flash.effect) : sound,
        justEnded: !current.snap.view.outcome && snap.view.outcome !== undefined,
      };
    });
    setNow(at);
    setPromotion(null);
    // In the middle of a turn only one piece may go on: pick it up. A turn of several moves
    // (roadmap 20) goes on with any piece, so nothing is picked.
    const mine =
      snap.view.to_move === snap.view.perspective && !snap.view.outcome && snap.players.some((player) => player.you);
    const goesOn = snap.view.continuation;
    setSelected(mine && goesOn && !goesOn.any_piece && !goesOn.duck ? goesOn.square : null);
  }, []);

  /** A new game in a room. The colours and the rematch flags come with the room itself. */
  const roomGameStarted = useCallback((snap: Snapshot) => {
    setRoom((current) =>
      current ? { ...current, view: { ...current.view, playing: true, color: snap.view.perspective } } : current,
    );
  }, []);

  /** Applies a reply about the game played in `mode`. Returns true when the host accepted it. */
  const apply = useCallback(
    (mode: Mode, res: Response, origin?: Origin): boolean => {
      switch (res.type) {
        case 'Game':
          receive(mode, res.game, res.info, origin);
          if (mode !== 'solo') roomGameStarted(res.game);
          return true;
        case 'View':
          receive(mode, res.game);
          return true;
        case 'Room':
          setRoom((current) => (current ? { ...current, view: res.room } : current));
          return true;
        case 'Done':
          return true;
        case 'Error':
          setError(res.message);
          return false;
        default:
          setError(strings.errorUnexpectedReply);
          return false;
      }
    },
    [receive, roomGameStarted],
  );

  /** Sends a request about the current game to whichever host holds it. */
  const send = useCallback(
    async (req: Request): Promise<boolean> => {
      if (!game) return false;
      const mode = game.mode;
      setWaitingSince(performance.now());
      setError(null);
      setSelected(null);
      setPromotion(null);
      const res = await askFor(mode, req);
      setWaitingSince(null);
      return apply(mode, res);
    },
    [game, apply],
  );

  /**
   * Plays a move. Against a bot the bot answers in a second request, so that the move is on the
   * board (with its sound) while the bot thinks.
   */
  const sendMove = useCallback(
    async (mv: Move): Promise<void> => {
      if (!game) return;
      if (game.mode !== 'solo') {
        await send({ type: 'MakeMove', mv });
        return;
      }
      setWaitingSince(performance.now());
      setError(null);
      setSelected(null);
      setPromotion(null);
      const res = await askFor('solo', { type: 'MakeMove', mv, hold_bots: true });
      if (apply('solo', res) && res.type === 'View') {
        const { view: next, players } = res.game;
        // Another person at this computer has a turn of their own; only a bot is asked to play.
        const botMoves = players.some((player) => player.color === next.to_move && player.bot);
        if (!next.outcome && botMoves) apply('solo', await askFor('solo', { type: 'PlayBots' }));
      }
      setWaitingSince(null);
    },
    [game, send, apply],
  );

  const catalogReady = boot.status === 'ready';
  useEffect(() => {
    if (!catalogReady) return;
    void ask({ type: 'ListOpenings' }).then((res) => {
      if (res.type === 'Openings') setOpenings(res.openings);
    });
  }, [catalogReady]);
  const refreshBrains = async (): Promise<void> => {
    const res = await ask({ type: 'ListBrains' });
    if (res.type === 'Brains')
      setBoot((current) => (current.status === 'ready' ? { ...current, brains: res.brains } : current));
  };

  const onLadder = useRef<(event: LadderEvent) => void>(() => {});
  // Events: moves of the online opponent, room changes, a lost connection.
  const onEvent = useRef<(event: AppEvent) => void>(() => {});
  onEvent.current = (event: AppEvent) => {
    if (event.type === 'disconnected') {
      setRoom((current) => (current?.role === 'guest' ? { ...current, connection: 'lost' } : current));
      return;
    }
    if (event.type === 'ladder') {
      onLadder.current(event.event);
      return;
    }
    if (event.type === 'unreachable') {
      setRoom((current) => (current?.role === 'host' ? { ...current, warning: strings.roomUnreachable } : current));
      return;
    }
    if (event.type === 'window') {
      // (Its state is for appWindow.ts.) The system put the window in another mode: the settings follow.
      if (event.event.type === 'mode') update(inWindowMode(event.event.mode));
      // Asks, or quits after all: the game may have ended in the meantime.
      else if (event.event.type === 'closing') quit();
      return;
    }
    if (event.type === 'engine') {
      // Pikafish or Stockfish came or went: the host knows which bots there are now.
      if (event.status.state === 'ready' || event.status.state === 'absent') void refreshBrains();
      return;
    }
    const mode: Mode = event.type === 'remote' ? 'guest' : 'host';
    // The local host only sends events while it holds a room.
    if (roomRef.current?.role !== mode) return;
    const inner = event.event;
    switch (inner.type) {
      case 'View':
        receive(mode, inner.game);
        break;
      case 'Game':
        receive(mode, inner.game, inner.info);
        roomGameStarted(inner.game);
        setTab('moves');
        // A rated game begins while the player waits on another page.
        if (roomRef.current.match) setNav('online');
        break;
      case 'Room':
        setRoom((current) => (current ? { ...current, view: inner.room } : current));
        break;
      case 'Said': {
        // Whose words they are is settled now: a rematch changes the colours.
        const { people: seated, watchers } = roomRef.current.view;
        const mine = inner.color
          ? seated.some((person) => person.you && person.color === inner.color)
          : watchers.some((watcher) => watcher.you && watcher.name === inner.name);
        const line: ChatLine = {
          id: performance.now() + Math.random(),
          name: inner.name,
          text: inner.text,
          mine,
          ...(inner.color ? { color: inner.color } : {}),
        };
        setChat((lines) => [...lines, line].slice(-CHAT_KEPT));
        setBubble(line);
        break;
      }
      case 'Closed':
        setRoom((current) =>
          current ? { ...current, closed: true, removed: inner.reason.includes('put out') } : current,
        );
        if (mode === 'guest') void online({ type: 'leave' });
        break;
    }
  };
  useEffect(() => {
    if (!window.chess?.onEvent) return undefined;
    return window.chess.onEvent((event) => onEvent.current(event));
  }, []);

  const keyHandler = useRef<(event: KeyboardEvent) => void>(() => {});
  useEffect(() => {
    const listener = (event: KeyboardEvent): void => keyHandler.current(event);
    window.addEventListener('keydown', listener);
    return () => window.removeEventListener('keydown', listener);
  }, []);

  // Keys of the window itself work everywhere, in a text field too.
  const windowKeys = useRef<(event: KeyboardEvent) => void>(() => {});
  windowKeys.current = (event) => {
    if (event.key === 'F11' || (event.key === 'Enter' && event.altKey && !event.ctrlKey)) {
      if (!event.repeat) switchScreen();
    } else if ((event.ctrlKey || event.metaKey) && !event.altKey && ['+', '=', '-', '0'].includes(event.key)) {
      update({ zoom: event.key === '0' ? 100 : nextZoom(settings.zoom, event.key === '-' ? -1 : 1) });
    } else return;
    event.preventDefault();
  };
  useEffect(() => {
    const listener = (event: KeyboardEvent): void => windowKeys.current(event);
    window.addEventListener('keydown', listener);
    return () => window.removeEventListener('keydown', listener);
  }, []);
  /** From a window to the whole screen, the way it was covered last, and back. */
  const switchScreen = (): void =>
    update(inWindowMode(settings.windowMode === 'windowed' ? settings.coverMode : 'windowed'));

  // The clocks tick while one runs; at zero the host is asked, and decides.
  const view = game?.snap.view ?? null;
  const gameOver = view?.outcome !== undefined;
  const clockRunning = game?.snap.clock !== undefined && !gameOver && (game.snap.clock.running !== undefined || busy);
  useEffect(() => {
    if (!clockRunning) return undefined;
    const timer = setInterval(() => setNow(performance.now()), 100);
    return () => clearInterval(timer);
  }, [clockRunning]);
  const flagAsked = useRef<Snapshot | null>(null);
  useEffect(() => {
    if (!game || busy || gameOver) return;
    const clock = game.snap.clock;
    if (!clock?.running) return;
    if (clockTotal(clock, clock.running, now - game.receivedAt) > 0 || flagAsked.current === game.snap) return;
    flagAsked.current = game.snap;
    void send({ type: 'GetView' });
  }, [now, game, busy, gameOver, send]);

  const leaveRoom = useCallback(async (): Promise<void> => {
    const current = roomRef.current;
    if (!current) return;
    if (!current.closed) {
      // Leaving a rated game gives it up.
      const over = gameRef.current?.snap.view.outcome !== undefined;
      if (current.match && current.view.playing && !over && current.connection === 'open')
        await askFor(current.role, { type: 'Resign' });
      if (current.role === 'host') await ask({ type: 'LeaveRoom' });
      else if (current.connection === 'open') await askRemote({ type: 'LeaveRoom' });
    }
    await online({ type: 'leave' });
    setMatch(null);
    setRoom(null);
    setChat([]);
    setBubble(null);
    setGame((existing) => (existing && existing.mode !== 'solo' ? null : existing));
  }, []);

  const ready = boot.status === 'ready';
  /** Somebody else's game: nobody at this computer plays in it (roadmap 39). */
  const watching = game !== null && !game.snap.players.some((player) => player.you);
  const myTurn = view !== null && !gameOver && !watching && view.to_move === view.perspective;
  const waitingForGuest = room !== null && !room.closed && !room.view.playing;
  const roomDown = room !== null && (room.closed || room.connection !== 'open');
  const paused = game?.snap.clock?.paused === true && !gameOver;
  const canMove = myTurn && !busy && !hintPending && review === null && !roomDown && !paused;
  const ownGame = game !== null && (game.mode === 'solo' || (room !== null && game.mode === room.role));
  /** The people who play at this computer: one, or several who take turns (roadmap 24). */
  const people = game?.mode === 'solo' ? peopleOf(game.snap.players) : [];
  const shared = people.length > 1;
  const secret = game !== null && hasSecrets(game.info);
  /** The turn went to another person at this computer, and something is hidden: the screen has to
   * change hands. In open games the host seats them by itself. */
  const handOver =
    shared && view !== null && !gameOver && view.to_move !== view.perspective && people.includes(view.to_move)
      ? view.to_move
      : null;
  /** The screen is covered. Whoever has the turn by now opens it: a flag may fall meanwhile. */
  const covered = curtain && shared && view !== null && !gameOver;
  /** Bots play each other at this computer (roadmap 45): each turn is asked for. */
  const botsOnly = watching && game?.mode === 'solo';
  /** The analysis board of this game, when it is open: the board shows it instead of the game. */
  const sandboxOpen = sandbox !== null && game !== null && sandbox.info === game.info ? sandbox : null;
  /** The help of roadmap 64 is drawn: the board shows the game as it stands, to one who plays in it. */
  const aidsLive = !watching && !covered && !gameOver && !paused && review === null && sandboxOpen === null;
  const aids = useFogAids(
    game && view && !watching ? { mode: game.mode, info: game.info, view } : null,
    aidsLive,
    settings.foresight,
  );
  /** During the opponent's turn the player may set up a move. */
  const canPremove =
    settings.premove &&
    !shared &&
    !watching &&
    view !== null &&
    !view.arranging &&
    !gameOver &&
    !myTurn &&
    review === null &&
    sandboxOpen === null &&
    ownGame &&
    game?.info.players === 2 &&
    !roomDown;

  // A new game starts with the board the right way up and nothing drawn on it.
  const gameInfo = game?.info;
  const lowTimeWarned = useRef(false);
  useEffect(() => {
    setFlipped(false);
    setEndDialog(false);
    setDrawAsked(null);
    setTakebackAsked(null);
    setPremoves([]);
    setSandbox(null);
    setInspected(null);
    setPointed(null);
    setPieceModal(null);
    setFirstBoard(null);
    setCurtain(false);
    setRetry(null);
    setPendingMove(null);
    setEyes(null);
    lowTimeWarned.current = false;
  }, [gameInfo]);

  /** The ending whose draw has been held long enough (roadmap 47). */
  const drawHeld = useRef<VariantInfo | null>(null);
  /** Writes a finished game down; returns what to say about it. */
  const finished = useRef<(ended: Game) => string[]>(() => []);
  finished.current = (ended) => {
    const { snap, info, mode, setup } = ended;
    const { outcome } = snap.view;
    // Several people at one computer, or a game that was only watched: nobody's result.
    if (
      !outcome ||
      !snap.players.some((player) => player.you) ||
      (mode === 'solo' && peopleOf(snap.players).length > 1)
    )
      return [];
    const me = snap.view.perspective;
    const at = Date.now();
    const result: GameResult = outcome.type === 'Draw' ? 'draw' : sameSide(info, outcome.winner, me) ? 'win' : 'loss';
    const said: string[] = [];
    const practised = drill?.info === info ? drill.drill : null;
    if (practised) {
      const { id, theme, rating: difficulty } = practised;
      const { run: before } = progressRef.current.endgames;
      const running = before?.current === id ? before : null;
      const passed = result === 'win' || (practised.goal === 'draw' && result === 'draw') || drawHeld.current === info;
      // One that was held long enough has been counted by then.
      if (theme !== undefined && difficulty !== undefined && drawHeld.current !== info)
        record((before) => addEndgame(before, id, difficulty, passed, at, offTheBooks(info)));
      else if (passed) record((before) => addDrill(before, id, at));
      const name = drillTitle(practised);
      const told = [passed ? strings.drillPassed(name) : strings.drillFailed(name)];
      const { run } = progressRef.current.endgames;
      if (run?.met.includes(id)) told.push(strings.runGoesOn(run.passed, run.strength));
      else if (running) told.push(strings.runOver(running.passed));
      return told;
    }
    if (snap.moves.length < MIN_RECORDED_TURNS) return [];
    const boards = boot.status === 'ready' ? boot.boards : [];
    const prepared = setup?.prepare;
    const own = prepared?.position ? 'position' : prepared?.armies?.length ? 'army' : undefined;
    const kind = prepared ? null : gameOfVariant(info.id, boards);
    const bots = snap.players.filter((player) => player.bot);
    const bot = mode === 'solo' && bots.length === 1 && snap.players.length === 2 ? bots[0] : null;
    const strength = bot?.bot ? opponentRating(bot.bot, bot.level, info.fog) : null;
    const fair = bot !== null && kind !== null && strength !== null && !unrated.current.has(info);
    const helped = helps.current.get(info);
    const rated = fair && helped === undefined;
    const known = snap.players.length === 2 && snap.moves.every((move) => move.notation !== undefined);
    const begun = prepared ? null : namedOpening(openings, info.id, snap.moves, settings.language);
    const entry: GameRecord = {
      at,
      game: kind?.id ?? 'other',
      title: localName(info),
      opponent: mode === 'solo' ? 'bot' : 'online',
      ...(bot?.bot ? { bot: bot.bot, ...(bot.level !== undefined ? { level: bot.level } : {}) } : {}),
      color: me,
      result,
      reason: outcome.reason,
      turns: snap.moves.length,
      rated,
      ...(fair && helped !== undefined ? { helps: helped } : {}),
      ...(known ? { pgn: pgnOf(ended) } : {}),
      ...(own ? { prepared: own } : {}),
      ...(info.fog ? { fog: true } : {}),
      ...(begun ? { opening: begun.name } : {}),
      ...(rated && progressRef.current.human ? { human: progressRef.current.human } : {}),
    };
    const old = progressRef.current.ratings[entry.game]?.value;
    record((before) => addGame(before, entry, strength));
    const rating = progressRef.current.ratings[entry.game]?.value;
    if (rated && rating !== undefined) {
      const change = rating - (old ?? START_RATING);
      said.push(strings.ratingChanged(rating, `${change >= 0 ? '+' : '−'}${Math.abs(change)}`));
    }
    return said;
  };

  // What a new snapshot brings: its sound and the end-of-game dialog; a hint is for one position.
  const [away, setAway] = useState(false);
  useEffect(() => {
    const look = (): void => setAway(!document.hasFocus());
    window.addEventListener('blur', look);
    window.addEventListener('focus', look);
    return () => {
      window.removeEventListener('blur', look);
      window.removeEventListener('focus', look);
    };
  }, []);
  useEffect(
    () => setVolume(settings.muteAway && away ? 0 : settings.volume),
    [settings.volume, settings.muteAway, away],
  );
  useEffect(() => playMusic(settings.music, settings.musicVolume), [settings.music, settings.musicVolume]);
  const lastSnap = useRef<Snapshot | null>(null);
  useEffect(() => {
    if (!game || game.snap === lastSnap.current) return;
    lastSnap.current = game.snap;
    const fought = game.justEnded && battle?.info === game.info;
    const sound = fought ? battleSound(game.snap.view.outcome, game.snap.view.perspective) : game.sound;
    if (sound && settings.sound) playSound(sound);
    // The task bar tells a player who is elsewhere: it is their turn, or the game is over. (A game that
    // just started was asked for here, except in a room.)
    const mine =
      game.snap.view.to_move === game.snap.view.perspective && game.snap.players.some((player) => player.you);
    if (settings.attention && !document.hasFocus() && (game.justEnded || mine || game.mode !== 'solo'))
      void windowCommand({ type: 'attention' });
    if (game.justEnded) {
      setEndDialog(true);
      // A battle of a run is no game of the lists: the run says what came of it.
      if (battle?.info === game.info) {
        setNews([]);
        void ask({ type: 'QuestState' }).then((res) => {
          if (res.type === 'Quest' && res.quest) setNews(res.quest.notes.map(noteText));
        });
      } else setNews(finished.current(game));
    }
    setHint(null);
  }, [game, settings.sound, settings.attention, battle]);

  // A move played or taken back, or the end of the game: back to the game as it stands.
  const moveCount = game?.snap.moves.length ?? 0;
  useEffect(() => {
    reviewAsked.current += 1;
    reviewTarget.current = null;
    setReview(null);
    setAutoplay(false);
    setArrows([]);
    setHighlights([]);
    setNotice(null);
  }, [moveCount, gameOver, gameInfo]);

  // A draw held long enough is a draw: the ending is passed, and may still be played on.
  const holding =
    drill !== null && drill.info === gameInfo && drill.drill.theme !== undefined && drill.drill.goal === 'draw'
      ? drill.drill
      : null;
  useEffect(() => {
    if (!holding || !game || gameOver || drawHeld.current === game.info) return;
    if (ownTurns(game.snap.moves, holding.color) < HOLD_MOVES || game.snap.view.to_move !== holding.color) return;
    drawHeld.current = game.info;
    record((before) =>
      addEndgame(before, holding.id, holding.rating ?? START_RATING, true, Date.now(), offTheBooks(game.info)),
    );
    setNotice(strings.endgameHeld);
  }, [holding, game, gameOver, record]);

  // A piece picked up from the hand is put back when the position changes.
  const sandboxView = sandboxOpen?.view;
  useEffect(() => {
    setHeld(null);
    setHeldGhost(null);
    setUsing(null);
  }, [view, sandboxView, review]);

  // The analysis is of one move list: a move played or taken back starts it over.
  useEffect(() => {
    analysisRun.current += 1;
    setAnalysis(null);
  }, [moveCount, gameInfo]);

  useEffect(() => {
    if (gameOver) setPremoves([]);
  }, [gameOver]);

  // The first premove is played as soon as it is the player's turn, if it is legal then; the rest
  // wait for the turns after. One that is not legal any more drops the whole queue (as on chess.com).
  useEffect(() => {
    if (premoves.length === 0 || !game || !view || !canMove || premovedIn.current === view) return;
    const [first, ...rest] = premoves;
    const mv = pickMove(view.legal_moves, first.from, first.to, game.info);
    if (!mv) {
      setPremoves([]);
      return;
    }
    premovedIn.current = view;
    setPremoves(rest);
    void sendMove(mv);
  }, [premoves, canMove, game, view, sendMove]);

  // A tick when the player's clock runs low, once a game.
  useEffect(() => {
    if (!game || !view || gameOver || lowTimeWarned.current) return;
    const clock = game.snap.clock;
    if (!clock || clock.running !== view.perspective || busy) return;
    if (clockTotal(clock, view.perspective, now - game.receivedAt) >= LOW_TIME_MS) return;
    lowTimeWarned.current = true;
    if (settings.sound) playSound('lowtime');
  }, [now, game, view, gameOver, busy, settings.sound]);

  // Bots that play each other: the next turn is asked for once the position has been seen, while the
  // board is on the screen (roadmap 45).
  const boardShown = standsBesideBoard(nav);
  useEffect(() => {
    if (!botsOnly || !watchPlaying || gameOver || busy || !boardShown || review !== null || sandboxOpen !== null)
      return undefined;
    const timer = setTimeout(() => {
      void send({ type: 'PlayBots' }).then((played) => {
        if (!played) setWatchPlaying(false);
      });
    }, WATCH_DELAY[settings.watchSpeed]);
    return () => clearTimeout(timer);
  }, [botsOnly, watchPlaying, gameOver, busy, boardShown, review, sandboxOpen, settings.watchSpeed, send]);

  // The turns that came with the last snapshot, read aloud. Not where people share the screen of a
  // game that hides something: everybody in the room would hear it.
  const heard = useRef<{ info: VariantInfo; turns: number } | null>(null);
  useEffect(() => {
    if (!game) return;
    const { info, snap } = game;
    const before = heard.current?.info === info ? heard.current.turns : snap.moves.length;
    heard.current = { info, turns: snap.moves.length };
    if (!settings.speakMoves || (shared && secret)) return;
    speak(
      snap.moves
        .slice(before)
        .map((record) => spokenMove(record, info))
        .filter((text) => text !== '')
        .join('. '),
      settings.language,
      settings.volume,
    );
  }, [game, shared, secret, settings.speakMoves, settings.language, settings.volume]);

  /** Shows the position after `turn` turns of the move list; the last turn is the game itself.
   * `through` a player's eyes (a finished game, roadmap 64) every position is asked for. */
  const goTo = async (turn: number, through: Color | null = eyes): Promise<void> => {
    if (!game) return;
    const total = game.snap.moves.length;
    const target = Math.max(0, Math.min(total, turn));
    reviewAsked.current += 1;
    const asked = reviewAsked.current;
    if (target === total && through === null) {
      reviewTarget.current = null;
      setReview(null);
      return;
    }
    reviewTarget.current = target;
    const res = await askFor(game.mode, { type: 'GetPosition', turn: target, ...(through ? { eyes: through } : {}) });
    if (asked !== reviewAsked.current) return;
    if (res.type === 'Position') {
      setReview({ turn: res.turn, view: res.view });
      setSelected(null);
      setPromotion(null);
    } else {
      reviewTarget.current = null;
      setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    }
  };
  const shownTurn = review?.turn ?? moveCount;
  /** Goes over the finished game as `color` saw it, or with everything shown (roadmap 64). */
  const lookThrough = (color: Color | null): void => {
    setEyes(color);
    void goTo(review?.turn ?? moveCount, color);
  };
  const step = (delta: number): void => {
    const from = reviewTarget.current ?? review?.turn ?? moveCount;
    void goTo(from + delta);
  };
  // The game played through from the move list, a turn at a time, up to its end.
  const stepOn = useRef(step);
  stepOn.current = step;
  useEffect(() => {
    if (!autoplay) return undefined;
    if (review === null) {
      if (reviewTarget.current === null) setAutoplay(false);
      return undefined;
    }
    const timer = setTimeout(() => stepOn.current(1), AUTOPLAY_MS);
    return () => clearTimeout(timer);
  }, [autoplay, review]);
  const playThrough = (): void => {
    if (autoplay) {
      setAutoplay(false);
      return;
    }
    setAutoplay(true);
    if (review === null) void goTo(0);
  };

  const catalogBoards = boot.status === 'ready' ? boot.boards : [];
  const catalogVariants = boot.status === 'ready' ? boot.variants : [];
  /** The amounts of the map chosen for the rules of `mode` (roadmap 36). */
  const mapOf = (mode: string): MapChoices =>
    usableMap(prepare.map, boot.status === 'ready' ? chosenRules(mode, boot.modes) : []);

  /** What was prepared, with the squares left empty that the handicap `given` names. `me` is the player,
   * or the first of two people at this computer. */
  const withHandicap = async (
    prepared: Preparation | undefined,
    given: Given | undefined,
    me: Color,
  ): Promise<Preparation | undefined> => {
    if (!given) return prepared;
    const other: Color = me === 'White' ? 'Black' : 'White';
    const squares = await chosenHandicap(given.choice, given.id, given.by === 'me' ? me : other);
    return squares.length > 0 ? { ...prepared, handicap: squares } : prepared;
  };

  /** Starts the game of the setup; before a ban phase, opens that first. */
  const startSolo = async (): Promise<void> => {
    const seed = parseSeed(seedText);
    if (seed === null) {
      setError(strings.seedHint);
      return;
    }
    setError(null);
    const choice = { mode: settings.mode, board: settings.board, variant: settings.variant };
    const players = setupPlayers(choice, catalogBoards, catalogVariants);
    const seats = setupPeople(
      settings.color,
      Math.min(settings.people, players),
      settings.personSeats,
      players,
      randomSeed(),
    );
    const map = mapOf(choice.mode);
    // Nobody brings an army to a game that only bots play.
    const wanted = seats.length === 0 && prepare.kind === 'army' ? 'usual' : prepare.kind;
    if (setupKind(choice.mode) !== 'mode' || (wanted === 'usual' && prepare.bans === 0)) {
      const gives =
        players === 2 &&
        seats.length > 0 &&
        settings.handicap !== '' &&
        boot.status === 'ready' &&
        startsTheSame(choice.mode, boot.modes, prepare);
      const given: Given | undefined = gives ? { choice, id: settings.handicap, by: settings.handicapBy } : undefined;
      const count = tempoCount(settings.handicap);
      const variant = studiedAs(setupVariantId(choice, catalogBoards));
      if (given && count > 0 && variant) {
        const receiver: Color = (given.by === 'them') === (seats[0] === 'White') ? 'White' : 'Black';
        const pending: PendingTempo = { seed, seats, given, variant, receiver, count };
        if (seats.includes(receiver)) setTempo(pending);
        else await startTempo(pending, usualMoves(variant, receiver, count, seed));
        return;
      }
      const prepared = await withHandicap(
        preparation({ ...prepare, kind: 'usual' }, { bans: [], armies: [], map }),
        given,
        seats[0],
      );
      await startGame(seed, seats, prepared, prepared?.handicap ? given : undefined);
      return;
    }
    const ground = await loadGround(choice.mode, choice.board, prepare.budget);
    if (typeof ground === 'string') {
      setError(ground);
      return;
    }
    const kind = usableKind(wanted, ground);
    const { rules } = ground;
    const armies: DraftArmy[] =
      kind === 'army' && rules
        ? seats.map((color, index) => ({
            color,
            army: usableArmy(rules, prepare.builds[buildKey(choice.mode, choice.board, index)]),
          }))
        : [];
    if (kind !== 'position' && prepare.bans > 0 && rules) {
      const each = Math.min(prepare.bans, Math.floor(rules.max_bans / players));
      // The person bans first against a bot; people at one computer ban in the order they move.
      const sides = playerColors(players)
        .map((color) => ({ color, person: seats.includes(color) }))
        .sort((a, b) => (seats.length === 1 ? Number(b.person) - Number(a.person) : 0));
      setDraft({ seed, seats, ground: { ...ground, rules }, sides, each, armies });
      return;
    }
    const position = prepare.positions[positionKey(choice.mode, choice.board)] ?? ground.usual;
    await startGame(seed, seats, preparation({ ...prepare, kind }, { bans: [], armies, position, map }));
  };

  /** Starts a game from where the moves of its weaker side lead. */
  const startTempo = async (
    { seed, seats, given, variant, receiver }: PendingTempo,
    moves: readonly Move[],
  ): Promise<void> => {
    const tempo: Tempo = { variant, receiver, moves };
    const position = await tempoStart(tempo);
    if ('error' in position) setError(position.error);
    else if (await startGame(seed, seats, { position }, { ...given, tempo })) setTempo(null);
  };

  /** Starts the game of the setup, with the seats, bans and armies settled. */
  const startGame = async (seed: number, seats: Color[], prepared?: Preparation, given?: Given): Promise<boolean> => {
    const bot = boot.status === 'ready' ? boot.brains.find((entry) => entry.id === settings.bot) : undefined;
    const choice = given?.tempo
      ? { mode: 'classic', board: TEMPO_BOARD[given.tempo.variant], variant: '' }
      : { mode: settings.mode, board: settings.board, variant: settings.variant };
    const players = setupPlayers(choice, catalogBoards, catalogVariants);
    const request = setupRequest(choice);
    // Bots among themselves play without a clock: it would run while they are stopped.
    const picked = seats.length > 0 ? timeControl(settings.clock) : undefined;
    const control =
      picked && players === 2
        ? withOdds(picked, settings.timeOdds, seats[0], seats[0] === 'White' ? 'Black' : 'White')
        : picked;
    // Pieces left out leave the game what it is; other pieces or another map do not.
    const changed = prepared !== undefined && Object.keys(prepared).some((key) => key !== 'handicap');
    const variantId = changed ? '' : setupVariantId(choice, catalogBoards);
    const bots = boot.status === 'ready' ? seatBots(settings.seatBots, seats, players, boot.brains, variantId) : [];
    const setup =
      request.mode !== undefined && request.board !== undefined
        ? { mode: request.mode, board: request.board, ...(prepared ? { prepare: prepared } : {}) }
        : prepared
          ? { prepare: prepared }
          : undefined;
    return newGame(
      {
        type: 'NewGame',
        ...request,
        human: seats[0] ?? chooseColor(settings.color, players, 0),
        bot: settings.bot,
        seed,
        level: requestedLevel(bot, settings.level),
        ...(control ? { clock: control } : {}),
        ...(seats.length !== 1 ? { people: seats } : {}),
        ...(bots.length > 0 ? { bots } : {}),
        ...(prepared ? { prepare: prepared } : {}),
        ...(settings.series && countsPoints(choice, catalogVariants) ? { series: true } : {}),
      },
      setup,
      undefined,
      given,
    );
  };

  /** Asks the host for a game on this computer and shows it. */
  const newGame = async (
    request: NewGameRequest,
    setup: Game['setup'],
    practised?: Drill,
    given?: Given,
  ): Promise<boolean> => {
    if (roomRef.current) await leaveRoom();
    setWaitingSince(performance.now());
    setError(null);
    setNotice(null);
    const res = await ask(request);
    setWaitingSince(null);
    if (!apply('solo', res, { seed: request.seed, edition: DRAWING_EDITION, setup }) || res.type !== 'Game')
      return false;
    // With less time on one side it is no measure of strength.
    if (request.clock?.odds) unrated.current.add(res.info);
    setWatchPlaying(true);
    setAsked({ info: res.info, request, setup, ...(given ? { given } : {}) });
    setDrill(practised ? { info: res.info, drill: practised } : null);
    setDraft(null);
    setNav('play');
    setTab('moves');
    return true;
  };

  /** The same game again from a new seed; with `swap` the player takes the other side, and an army
   * brought along changes sides with them. */
  const playAgain = async (swap: boolean): Promise<void> => {
    if (!asked) return;
    const { request, setup } = asked;
    let { given } = asked;
    const other = (color: Color): Color => (color === 'White' ? 'Black' : 'White');
    const armies = request.prepare?.armies;
    const me = swap ? other(request.human) : request.human;
    const turned =
      swap && request.prepare && armies
        ? { ...request.prepare, armies: armies.map((brought) => ({ ...brought, color: other(brought.color) })) }
        : request.prepare;
    // The pieces given away are those of the same player, who has the other colour now.
    let prepared = swap ? await withHandicap(turned, given, me) : turned;
    if (swap && given?.tempo) {
      const { variant, receiver, moves } = given.tempo;
      const tempo: Tempo = {
        variant,
        receiver: other(receiver),
        moves: moves.map((mv) => acrossBoard(mv, HEIGHT[variant])),
      };
      const position = await tempoStart(tempo);
      if ('error' in position) {
        setError(position.error);
        return;
      }
      given = { ...given, tempo };
      prepared = { position };
    }
    const odds = request.clock?.odds;
    const clock =
      swap && request.clock && odds ? { ...request.clock, odds: { ...odds, color: other(odds.color) } } : request.clock;
    await newGame(
      {
        ...request,
        seed: randomSeed(),
        human: me,
        ...(prepared ? { prepare: prepared } : {}),
        ...(clock ? { clock } : {}),
      },
      setup && prepared ? { ...setup, prepare: prepared } : setup,
      drill?.info === asked.info ? drill.drill : undefined,
      given,
    );
  };

  /** An ending to practise: its position, against the bot at its best. */
  const startDrill = async (chosen: Drill): Promise<void> => {
    const prepared: Preparation = { position: chosen.position };
    // The endings of xiangqi are defended by Pikafish where the player has it.
    const expert =
      chosen.game === 'xiangqi' && boot.status === 'ready' && boot.brains.some((entry) => entry.id === 'pikafish');
    await newGame(
      {
        type: 'NewGame',
        variant: '',
        mode: 'classic',
        board: chosen.board,
        human: chosen.color,
        ...DRILL_BOT,
        ...(expert ? { bot: 'pikafish' } : {}),
        seed: randomSeed(),
        prepare: prepared,
      },
      { mode: 'classic', board: chosen.board, prepare: prepared },
      chosen,
    );
  };

  /** Opens the battle the run stands at (roadmap 51): a game against the bot like any other, which
   * the run keeps and judges. */
  const fightQuest = async (trial?: TrialBrief): Promise<boolean> => {
    if (roomRef.current) await leaveRoom();
    setWaitingSince(performance.now());
    setError(null);
    setNotice(null);
    const res = await ask({ type: 'QuestFight' });
    const run = res.type === 'Game' ? await ask({ type: 'QuestState' }) : null;
    setWaitingSince(null);
    if (!apply('solo', res) || res.type !== 'Game') return false;
    const stage = run?.type === 'Quest' ? run.quest?.stage : undefined;
    // With potions and an army of its own it is no measure of strength.
    unrated.current.add(res.info);
    setBattle({ info: res.info, takebacks: stage?.at === 'battle' ? stage.takebacks : 0, ...(trial ? { trial } : {}) });
    setAsked(null);
    setDrill(null);
    setDraft(null);
    setWatchPlaying(true);
    setNav('play');
    setTab('moves');
    return true;
  };

  /** What a bot bans next: it is told the pieces of the game and the bans, never an army. */
  const askBan = async (pending: PendingGame, bans: string[]): Promise<string | null> => {
    const res = await ask({
      type: 'DraftBan',
      mode: settings.mode,
      board: settings.board,
      budget: prepare.budget,
      bans,
      seed: pending.seed,
    });
    if (res.type === 'Ban') return res.piece ?? null;
    setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    return null;
  };

  /** Shows the position the game started from: the armies of the start are known to everybody. */
  const showStart = async (): Promise<void> => {
    if (!game) return;
    const res = await askFor(game.mode, { type: 'GameStart' });
    if (res.type !== 'Preview') {
      setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
      return;
    }
    const pieces = positionOf(res.cells, res.info.width, 'White').pieces;
    setFirstBoard({ info: res.info, view: viewOfBoard(res.info, res.tiles, pieces) });
  };

  /** Opens a game from a PGN or a FEN (roadmap 17), against the bot chosen for new games. */
  const importGame = async (text: string, human: Color | null, variant = ''): Promise<void> => {
    if (text.trim() === '') {
      setImportError(strings.importEmpty);
      return;
    }
    if (roomRef.current) await leaveRoom();
    const seed = randomSeed();
    const chosen = boot.status === 'ready' ? boot.brains.find((entry) => entry.id === settings.bot) : undefined;
    // From the study room there is no setup to choose another bot in.
    const bot =
      boot.status === 'ready' && variant && !(chosen && brainSupports(chosen, variant))
        ? boot.brains.find((entry) => entry.id === DRILL_BOT.bot)
        : chosen;
    setWaitingSince(performance.now());
    setImportError(null);
    setError(null);
    setNotice(null);
    const res = await ask({
      type: 'ImportGame',
      text,
      ...(human ? { human } : {}),
      bot: bot?.id ?? settings.bot,
      seed,
      level: requestedLevel(bot, settings.level),
    });
    setWaitingSince(null);
    if (res.type === 'Game') {
      unrated.current.add(res.info);
      // Copied again it keeps the headers it came with: without them it would be another map.
      apply('solo', res, { seed, ...pgnOrigin(text) });
      setImportOpen(false);
      setNav('play');
      setTab('moves');
    } else {
      const message = res.type === 'Error' ? res.message : strings.errorUnexpectedReply;
      setImportError(message);
      // Opened from the statistics, without the dialog that shows it.
      if (!importOpen) setError(message);
    }
  };

  /** Judges the game turn by turn, a few turns a request, so that the progress shows. */
  const runAnalysis = async (): Promise<void> => {
    if (!game) return;
    const { mode, info } = game;
    analysisRun.current += 1;
    const run = analysisRun.current;
    setError(null);
    setAnalysis({ info, turns: new Map(), total: 0, running: true });
    const batch = async (from: number, count: number): Promise<number | null> => {
      const res = await askFor(mode, { type: 'AnalyzeGame', from, count });
      if (run !== analysisRun.current) return null;
      if (res.type !== 'Analysis') {
        setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
        setAnalysis((current) => (current && current.info === info ? { ...current, running: false } : current));
        return null;
      }
      setAnalysis((current) => {
        if (!current || current.info !== info) return current;
        const turns = new Map(current.turns);
        for (const turn of res.turns) turns.set(turn.turn, turn);
        return { ...current, turns, total: res.total, by: res.by };
      });
      return res.total;
    };
    const total = await batch(1, ANALYSIS_BATCH);
    if (total === null) return;
    for (const [from, count] of analysisBatches(total, Math.min(total, ANALYSIS_BATCH), ANALYSIS_BATCH)) {
      if ((await batch(from, count)) === null) return;
    }
    if (run === analysisRun.current)
      setAnalysis((current) => (current && current.info === info ? { ...current, running: false } : current));
  };

  /** A request about the analysis board; its answer replaces the board or shows the bot's choice. */
  const sandboxAsk = async (req: Request): Promise<SandboxView | null> => {
    if (!game) return null;
    const { mode, info } = game;
    setSandboxBusy(true);
    setError(null);
    setSelected(null);
    setPromotion(null);
    const res = await askFor(mode, req);
    setSandboxBusy(false);
    if (res.type === 'Sandbox') {
      setSandbox((current) =>
        req.type === 'AnalysisStart' || (current && current.info === info)
          ? { info, view: res.sandbox, best: null }
          : current,
      );
      if (req.type === 'AnalysisStart') {
        setPremoves([]);
        setArrows([]);
        setHighlights([]);
      }
      return res.sandbox;
    }
    if (res.type === 'Best') {
      setSandbox((current) =>
        current && current.info === info
          ? { ...current, best: { mv: res.mv, notation: res.notation, score: res.score } }
          : current,
      );
    } else {
      setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    }
    return null;
  };

  const closeSandbox = async (): Promise<void> => {
    setSandbox(null);
    setRetry(null);
    setSelected(null);
    setPromotion(null);
    if (game) await askFor(game.mode, { type: 'AnalysisStop' });
  };

  /** Sets the `at`-th mistake up on the analysis board, to be tried again (roadmap 45). */
  const openMistake = async (list: Mistake[], at: number): Promise<void> => {
    if (!game) return;
    setRetry({ info: game.info, list, at, state: 'find' });
    if (!(await sandboxAsk({ type: 'AnalysisStart', turn: list[at].turn - 1 }))) setRetry(null);
  };
  const retryState = (state: RetryState): void => setRetry((current) => (current ? { ...current, state } : current));

  /** A move against a mistake: the best one is known, any other is weighed by the engine. */
  const tryAgain = async (mistake: Mistake, mv: Move): Promise<void> => {
    if (!game) return;
    retryState('checking');
    const best = moveName(mv) === moveName(mistake.best);
    const tried = await sandboxAsk({ type: 'AnalysisMove', mv });
    if (!tried) {
      retryState('find');
      return;
    }
    if (best) {
      retryState('best');
      return;
    }
    setSandboxBusy(true);
    const res = await askFor(game.mode, { type: 'AnalysisBest' });
    setSandboxBusy(false);
    // The score is for the side to move there: the opponent, unless the turn goes on.
    const score = res.type === 'Best' ? (tried.view.to_move === mistake.color ? res.score : -res.score) : -Infinity;
    if (asGood(mistake.before, score)) {
      retryState('good');
      return;
    }
    await sandboxAsk({ type: 'AnalysisUndo' });
    retryState('wrong');
  };

  const createRoom = async (): Promise<void> => {
    const turn = turnPart(settings);
    if (!turn) {
      setError(strings.turnUnusable);
      return;
    }
    await stopSearch();
    if (roomRef.current) await leaveRoom();
    setLobbyBusy('creating');
    setError(null);
    const choice = { mode: settings.onlineMode, board: settings.onlineBoard, variant: settings.onlineVariant };
    const players = setupPlayers(choice, catalogBoards, catalogVariants);
    const control = timeControl(settings.onlineClock);
    const color = roomColor(settings.onlineColor, players);
    const guests = Math.min(Math.max(1, settings.onlineGuests), players - 1);
    const bot = boot.status === 'ready' ? boot.brains.find((entry) => entry.id === settings.onlineBot) : undefined;
    const map = mapOf(choice.mode);
    let prepared = preparation(
      { kind: 'usual', budget: prepare.budget, others: 'same' },
      { bans: [], armies: [], map },
    );
    let draft: { own_armies?: boolean; ban_turns?: number } = {};
    if (setupKind(choice.mode) === 'mode') {
      const ground = await loadGround(choice.mode, choice.board, prepare.budget);
      if (typeof ground !== 'string' && ground.rules) {
        const kind = usableKind(settings.onlineLineup, ground);
        // Roadmap 31: the guests' own armies and the bans of the room; not with a position.
        const own = kind !== 'position' && settings.onlineOwnArmies && ground.rules.builds;
        const most = Math.floor(ground.rules.max_bans / players);
        const bans = kind === 'position' ? 0 : Math.min(settings.onlineBans, most);
        if (own) draft = { ...draft, own_armies: true };
        if (bans > 0) draft = { ...draft, ban_turns: bans };
        // The army the creator brings is the army of everybody who brings none.
        const army = usableArmy(ground.rules, prepare.builds[buildKey(choice.mode, choice.board)]);
        const position = prepare.positions[positionKey(choice.mode, choice.board)] ?? ground.usual;
        prepared = preparation(
          { kind, budget: prepare.budget, others: 'same' },
          { bans: [], armies: [{ color: 'White', army }], position, map },
        );
        if (!prepared && (own || bans > 0)) prepared = { budget: prepare.budget };
      }
    }
    const same =
      boot.status === 'ready' &&
      !draft.own_armies &&
      startsTheSame(choice.mode, boot.modes, { kind: settings.onlineLineup, bans: settings.onlineBans });
    const odds = players === 2 ? await chosenRoomOdds(settings, choice, control ?? undefined, same) : undefined;
    const res = await ask({
      type: 'OpenRoom',
      ...setupRequest(choice),
      name: settings.playerName.trim(),
      ...(color ? { color } : {}),
      ...(control ? { clock: control } : {}),
      ...(players > 2 ? { guests, bot: settings.onlineBot, level: requestedLevel(bot, settings.onlineLevel) } : {}),
      ...(prepared ? { prepare: prepared } : {}),
      ...draft,
      ...(odds ? { odds } : {}),
      ...(settings.onlineSeries && countsPoints(choice, catalogVariants) ? { series: true } : {}),
    });
    await openedRoom(res, turn);
  };

  /** Opens a room for the people of a game saved in one, to play it on (roadmap 35). */
  const resumeRoom = async (file: string): Promise<void> => {
    const turn = turnPart(settings);
    if (!turn) {
      setError(strings.turnUnusable);
      return;
    }
    await stopSearch();
    if (roomRef.current) await leaveRoom();
    setLobbyBusy('creating');
    setError(null);
    await openedRoom(await ask({ type: 'ResumeRoom', file, name: settings.playerName.trim() }), turn);
  };

  /** The host answered a request to open a room: gets a code for it and shows it. */
  const openedRoom = async (
    res: Response,
    turn: NonNullable<ReturnType<typeof turnPart>>,
    rated?: MatchInfo,
  ): Promise<void> => {
    if (res.type !== 'Room') {
      setLobbyBusy('idle');
      setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
      return;
    }
    const reply = await online({ type: 'host', ...turn, ...(rated ? { match: rated.id } : {}) });
    setLobbyBusy('idle');
    if (!reply.ok || !reply.code) {
      await ask({ type: 'LeaveRoom' });
      setError(onlineError(reply.ok ? strings.errorUnexpectedReply : reply.message));
      return;
    }
    setGame(null);
    setSelected(null);
    setChat([]);
    setRoom({ role: 'host', code: reply.code, view: res.room, connection: 'open', ...(rated ? { match: rated } : {}) });
    if (!rated) setNav('online');
    setTab('moves');
  };

  /** Comes into the room of the code `text`, to play or only to watch. */
  const joinRoom = async (text: string, watch: boolean, rated?: MatchInfo): Promise<void> => {
    const code = normalizeRoomCode(text);
    if (!code) {
      setError(strings.invalidRoomCode);
      return;
    }
    const turn = turnPart(settings) ?? (rated ? {} : null);
    if (!turn) {
      setError(strings.turnUnusable);
      return;
    }
    if (!rated) await stopSearch();
    if (roomRef.current) await leaveRoom();
    setLobbyBusy('joining');
    setError(null);
    const reply = await online({ type: 'join', code, ...turn, ...(rated ? { match: rated.id } : {}) });
    if (!reply.ok) {
      setLobbyBusy('idle');
      // Main goes on looking for a rated game by itself, and says so.
      if (!rated) setError(onlineError(reply.message));
      return;
    }
    // Both apps must speak the same protocol: the room's host answers for the other app.
    const hello = await askRemote({ type: 'Hello' });
    if (hello.type !== 'Hello' || hello.protocol !== PROTOCOL_VERSION) {
      await online({ type: 'leave' });
      setLobbyBusy('idle');
      if (hello.type === 'Hello') setError(strings.onlineErrorOtherVersion(hello.protocol, PROTOCOL_VERSION));
      else setError(hello.type === 'Error' ? onlineError(hello.message) : strings.errorUnexpectedReply);
      return;
    }
    const res = await askRemote({
      type: watch ? 'WatchRoom' : 'JoinRoom',
      name: rated ? rated.name : settings.playerName.trim(),
    });
    setLobbyBusy('idle');
    if (res.type !== 'Joined') {
      await online({ type: 'leave' });
      setError(res.type === 'Error' ? onlineError(res.message) : strings.errorUnexpectedReply);
      return;
    }
    setChat([]);
    setRoom({
      role: 'guest',
      code,
      view: res.room,
      token: res.token,
      connection: 'open',
      via: reply.via,
      ...(rated ? { match: rated } : {}),
    });
    if (rated) setNav('online');
    // Without a game the room still waits for other guests.
    if (res.game) receive('guest', res.game, res.info);
    else setGame(null);
    setTab('moves');
  };

  const reconnect = async (): Promise<void> => {
    const current = roomRef.current;
    if (!current || current.role !== 'guest' || !current.token) return;
    const turn = turnPart(settings);
    if (!turn) {
      setError(strings.turnUnusable);
      return;
    }
    setRoom({ ...current, connection: 'reconnecting' });
    setError(null);
    const rated = current.match;
    const reply = await online({ type: 'join', code: current.code, ...turn, ...(rated ? { match: rated.id } : {}) });
    if (!reply.ok) {
      setRoom((latest) => (latest ? { ...latest, connection: 'lost' } : latest));
      if (!rated) setError(onlineError(reply.message));
      return;
    }
    const res = await askRemote({ type: 'Reconnect', token: current.token });
    if (res.type !== 'Joined') {
      // Leaving a rated game loses it: it is only tried again.
      if (!rated) await online({ type: 'leave' });
      setRoom((latest) => (latest ? { ...latest, connection: 'lost' } : latest));
      setError(res.type === 'Error' ? onlineError(res.message) : strings.errorUnexpectedReply);
      return;
    }
    setRoom((latest) =>
      latest ? { ...latest, connection: 'open', view: res.room, token: res.token, via: reply.via } : latest,
    );
    if (res.game) receive('guest', res.game, res.info);
  };

  // ---------- rated games (roadmap 42) ----------

  const runLadder = useCallback(async (command: LadderCommand): Promise<LadderReply> => {
    const reply = await askLadder(command);
    if (reply.ok) setLadder(reply.state);
    return reply;
  }, []);
  // Whoever may be challenged as long as the app runs is there from the start.
  useEffect(() => void runLadder({ type: 'state' }), [runLadder]);
  const challenges = (ladder?.offers.length ?? 0) + (ladder?.greetings.length ?? 0) + (ladder?.invites.length ?? 0);
  const heardChallenges = useRef(0);
  useEffect(() => {
    if (challenges > heardChallenges.current) {
      if (settings.sound) playSound('notify');
      if (settings.attention && !document.hasFocus()) void windowCommand({ type: 'attention' });
    }
    heardChallenges.current = challenges;
  }, [challenges, settings.sound, settings.attention]);
  const actDuel = async (command: LadderCommand): Promise<LadderReply> => {
    setDuelOver(null);
    const reply = await runLadder(command);
    if (!reply.ok) setError(ladderError(reply.message));
    return reply;
  };
  useEffect(() => {
    if (nav !== 'ladder') return;
    setLadderNotice(null);
    // Only a problem worth a word here: the page shows the others itself.
    void runLadder({ type: 'state' }).then((reply) => {
      if (!reply.ok) setError(ladderError(reply.message));
    });
  }, [nav, runLadder]);

  /** A game at this computer is not lost to one that begins somewhere else. */
  const keepGame = async (nameOf: (variant: string) => string): Promise<void> => {
    const playing = gameRef.current;
    if (playing?.mode !== 'solo' || playing.snap.view.outcome || playing.snap.moves.length === 0) return;
    await ask({ type: 'SaveGame', name: nameOf(localName(playing.info)) });
    setSaves(null);
  };

  /** Two apps agreed on a game: opens the room, or joins the one the other opened. */
  const startMatch = async (found: MatchInfo): Promise<void> => {
    if (roomRef.current) await leaveRoom();
    setMatch(found);
    setCounted(null);
    setLadderNotice(null);
    await keepGame(strings.ladderKeptGame);
    const turn = turnPart(settings) ?? {};
    if (found.role === 'guest') {
      await joinRoom(found.code ?? '', false, found);
      return;
    }
    const color: Color = found.side === 'white' ? 'White' : 'Black';
    await openedRoom(
      await ask({ type: 'OpenRoom', variant: found.variant, name: found.name, color, clock: found.clock }),
      turn,
      found,
    );
  };

  // ---------- friends (roadmap 46) ----------

  /** The code of the room this player opened, while it waits for guests. */
  const waitingRoom =
    room !== null && room.role === 'host' && !room.closed && !room.match && room.view.free > 0 && !room.view.playing
      ? room.code
      : null;
  const seeksFriends = waitingRoom !== null || (nav === 'online' && room === null);
  useEffect(() => {
    if (!seeksFriends) return undefined;
    void runLadder({ type: 'watch', on: true });
    return () => void runLadder({ type: 'watch', on: false });
  }, [seeksFriends, runLadder]);
  // The room is full, closed or left: nobody has to answer any more.
  useEffect(() => {
    if (waitingRoom === null) return undefined;
    return () => void runLadder({ type: 'uninvite' });
  }, [waitingRoom, runLadder]);
  const answerInvite = async (id: string, accept: boolean): Promise<void> => {
    const reply = await actDuel({ type: 'invite-answer', id, accept });
    if (!accept || !reply.ok || reply.text === undefined) return;
    await keepGame(strings.inviteKeptGame);
    setNav('online');
    await joinRoom(reply.text, false);
  };
  /** What a friend plays in their room: an id this app does not know is a game put together there. */
  const invitedTo = (id: string): string => {
    const known = catalogVariants.find((entry) => entry.id === id);
    return known ? localName(known) : strings.inviteOwnSetup;
  };

  const findNext = async (): Promise<void> => {
    const last = roomRef.current?.match;
    await leaveRoom();
    setNav('ladder');
    const search: LadderCommand = {
      type: 'search',
      ladders: settings.ladderKinds,
      tempos: settings.ladderTempos,
      direct: settings.ladderDirect,
    };
    if (search.ladders.length === 0 && last) search.ladders = [last.ladder];
    if (search.tempos.length === 0 && last) search.tempos = [last.tempo];
    const reply = await runLadder(search);
    if (!reply.ok) setError(ladderError(reply.message));
  };

  /** A room for strangers or for friends ends the search, and takes a challenge back. */
  const stopSearch = async (): Promise<void> => {
    if (ladder?.search || ladder?.duel) await runLadder({ type: 'stop' });
  };

  /** The room of the rated game `id` is over, though the board may show no result. */
  const closeRated = (id: string): void => {
    const current = roomRef.current;
    if (current?.match?.id !== id || current.closed) return;
    setRoom((latest) => (latest ? { ...latest, closed: true } : latest));
    if (current.role === 'host') void ask({ type: 'LeaveRoom' });
  };

  onLadder.current = (event) => {
    const current = roomRef.current;
    switch (event.type) {
      case 'state':
        setLadder(event.state);
        if (event.state.duel) setDuelOver(null);
        break;
      case 'duel-over':
        setDuelOver(event);
        break;
      case 'match':
        setDuelOver(null);
        void startMatch(event.match);
        break;
      case 'unmatched':
        setMatch(null);
        // A challenge has a box of its own, and a search that was stopped goes on no more.
        setLadderNotice(ladder?.search ? strings.ladderVanished : null);
        // The room of the game that did not come about; nothing was played in it.
        if (current?.match && !current.view.playing) void leaveRoom();
        break;
      case 'counted':
        setCounted(event.game);
        // One of the two left: the board has no result, and nothing more will happen in the room.
        if (event.game.reason === ABANDONED) closeRated(event.game.id);
        break;
      case 'off':
        setCalledOff(event);
        closeRated(event.match);
        break;
    }
  };

  // The guest of a rated game comes back by itself: its clock runs on in the room.
  const reconnectRef = useRef(reconnect);
  reconnectRef.current = reconnect;
  const comingBack =
    room?.match !== undefined && room.role === 'guest' && room.connection === 'lost' && !room.closed && !gameOver;
  useEffect(() => {
    if (!comingBack) return undefined;
    const timer = setTimeout(() => void reconnectRef.current(), RECONNECT_AFTER_MS);
    return () => clearTimeout(timer);
  }, [comingBack]);

  const quitRated = (): void => {
    if (!confirmLeave) {
      setConfirmLeave(true);
      setTimeout(() => setConfirmLeave(false), 3000);
      return;
    }
    setConfirmLeave(false);
    void leaveRoom();
  };

  /** A ban or an army of this person before a match of the room (roadmap 31). */
  const roomDraftStep = async (req: Request): Promise<void> => {
    const current = roomRef.current;
    if (!current) return;
    setWaitingSince(performance.now());
    setError(null);
    const res = await askFor(current.role, req);
    setWaitingSince(null);
    if (apply(current.role, res) && res.type === 'Game') setTab('moves');
  };

  /** Asks the host of the room for something about this person's own place in it. */
  const askSeat = async (req: Request): Promise<void> => {
    const current = roomRef.current;
    if (!current) return;
    setError(null);
    apply(current.role, await askFor(current.role, req));
  };

  /** Somebody who watches looks from the side of `color`. */
  const watchFrom = async (color: Color): Promise<void> => {
    const res = await askRemote({ type: 'WatchFrom', color });
    if (apply('guest', res))
      setRoom((current) => (current ? { ...current, view: { ...current.view, color } } : current));
  };

  /** Somebody who watches takes a free seat. */
  const sitDown = async (): Promise<void> => {
    const res = await askRemote({ type: 'JoinRoom', name: settings.playerName.trim() });
    if (res.type !== 'Joined') {
      setError(res.type === 'Error' ? onlineError(res.message) : strings.errorUnexpectedReply);
      return;
    }
    setRoom((current) => (current ? { ...current, view: res.room, token: res.token } : current));
    if (res.game) receive('guest', res.game, res.info);
    else setGame(null);
  };

  /** The room this app opened: start with the guests that are here, or put one of them out. */
  const askRoom = async (req: Request): Promise<void> => {
    setWaitingSince(performance.now());
    setError(null);
    const res = await ask(req);
    setWaitingSince(null);
    if (apply('host', res) && res.type === 'Game') setTab('moves');
  };

  const refreshSaves = useCallback(async (): Promise<void> => {
    const res = await ask({ type: 'ListSaves' });
    if (res.type === 'Saves') {
      setSaves(res.saves);
      setUnfinished(res.current ?? null);
    } else if (res.type === 'Error') setError(res.message);
  }, []);
  useEffect(() => {
    // The menu offers the game the app was closed in.
    if ((nav === 'saves' || nav === 'home') && ready) void refreshSaves();
    // An engine whose first start took long has joined the bots since.
    if ((nav === 'play' || nav === 'online') && ready) void refreshBrains();
  }, [nav, ready, refreshSaves]);

  /** The room waits for bans and armies before its next game (roadmap 31). */
  const drafting = room !== null && !room.closed && room.view.prepare?.drafting === true;
  const preparing =
    (nav === 'play' && setupStep === 'prepare') || (nav === 'online' && (room === null || drafting)) || draft !== null;
  const wantsPieces =
    (nav === 'library' || nav === 'guide' || nav === 'quest' || preparing) && ready && pieces === null;
  useEffect(() => {
    if (!wantsPieces) return;
    void ask({ type: 'ListPieces' }).then((res) => {
      if (res.type === 'Pieces') {
        setPieces(res.pieces);
        setTraits(res.traits);
      } else setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    });
  }, [wantsPieces]);

  /** Opens the page of a piece in the library, from a legend or the guide. */
  const openPiece = (id: string): void => {
    setLibraryPiece(id);
    setNav('library');
    setError(null);
  };

  /** Opens the setup of a ready-made variant, from the guide or a lesson. */
  const playVariant = (variant: string): void => {
    update({ variant, mode: PRESET_MODE });
    setSetupStep('rules');
    setNav('play');
    setTab('setup');
  };

  /** Opens a page from the rail, the main menu or the page of a group. */
  const openNav = (target: Nav): void => {
    setError(null);
    if (target === 'library') setLibraryPiece(null);
    if (target === 'play') setTab('setup');
    setNav(target);
  };

  /** Goes back to the game, or to the room that waits for one. */
  const showBoard = (): void => {
    setError(null);
    setNav(room ? 'online' : 'play');
    setTab((shown) => (shown === 'setup' ? 'moves' : shown));
  };

  const openImport = (): void => {
    setError(null);
    setImportError(null);
    setImportOpen(true);
  };

  const loadSave = async (file: string): Promise<void> => {
    if (roomRef.current) await leaveRoom();
    setWaitingSince(performance.now());
    setError(null);
    const res = await ask({ type: 'LoadGame', file });
    setWaitingSince(null);
    if (res.type === 'Game') unrated.current.add(res.info);
    // Bots that were watched go on when they are told to.
    setWatchPlaying(false);
    const save = [...(saves ?? []), ...(unfinished ? [unfinished] : [])].find((entry) => entry.file === file);
    if (apply('solo', res, savedOrigin(save))) {
      setNav('play');
      setTab('moves');
    }
  };

  const deleteSave = async (file: string): Promise<void> => {
    const res = await ask({ type: 'DeleteSave', file });
    if (res.type === 'Saves') {
      setSaves(res.saves);
      setUnfinished(res.current ?? null);
    } else if (res.type === 'Error') setError(res.message);
  };

  /** The name the game was saved under; null when it was not. */
  const saveGame = async (name: string): Promise<string | null> => {
    setError(null);
    const res = await ask({ type: 'SaveGame', name });
    if (res.type === 'Saved') {
      setNotice(strings.savedNotice(res.save.name));
      setSaveName(null);
      setSaves(null);
      return res.save.name;
    }
    setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    return null;
  };

  const resign = (): void => {
    // The question goes away three seconds after it was asked, and an answer takes its timer along:
    // left running, it would take away the question of the next game.
    clearTimeout(resignAsked.current);
    if (!confirmResign) {
      setConfirmResign(true);
      resignAsked.current = setTimeout(() => setConfirmResign(false), 3000);
      return;
    }
    setConfirmResign(false);
    void send({ type: 'Resign' });
  };

  const offerDraw = async (): Promise<void> => {
    if (!game || !view) return;
    const mode = game.mode;
    setDrawAsked({ info: game.info, turns: ownTurns(game.snap.moves, view.perspective) });
    setWaitingSince(performance.now());
    setError(null);
    const res = await askFor(mode, { type: 'OfferDraw' });
    setWaitingSince(null);
    // A bot answers at once: a game that goes on is a refusal.
    if (apply(mode, res) && mode === 'solo' && res.type === 'View' && !res.game.view.outcome)
      setNotice(strings.drawRefusedByBot);
  };

  /** Tells the partner what the player asks for (roadmap 48). What is picked up on the board stays so. */
  const callPartner = async (call: PartnerCall): Promise<void> => {
    if (!game) return;
    const { mode } = game;
    apply(mode, await askFor(mode, { type: 'CallPartner', ...call }));
  };

  /** The next person sits down at the screen, and the cover goes. */
  const openCurtain = async (): Promise<void> => {
    if (!view) return;
    if (view.to_move === view.perspective || (await send({ type: 'TakeSeat', color: view.to_move }))) setCurtain(false);
  };

  /** Several people at one computer, nothing hidden: `color` answers an offer from where they sit. */
  const answerAs = async (color: Color, req: Request): Promise<void> => {
    if (!view) return;
    const mover = view.to_move;
    if ((await send({ type: 'TakeSeat', color })) && (await send(req))) await send({ type: 'TakeSeat', color: mover });
  };

  const askHint = async (): Promise<void> => {
    if (!game || game.mode !== 'solo') return;
    setHintPending(true);
    setError(null);
    setHint(null);
    countHelp(game.info);
    if (practising) record((before) => helpInRun(before, drill.drill.id));
    const res = await askFor('solo', { type: 'Hint' });
    setHintPending(false);
    if (res.type === 'Hint') setHint({ mv: res.mv, chance: res.chance, others: res.others });
    else {
      setHelper(null);
      setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    }
  };
  const helping = helper !== null && helper.info === game?.info && game.mode === 'solo' ? helper : null;
  /** The computer has something to do for the player now. */
  const helpNow =
    helping !== null &&
    canMove &&
    !covered &&
    !sandboxOpen &&
    view !== null &&
    !view.arranging &&
    helping.kind !== 'feedback' &&
    (helping.kind === 'hints' || view.perspective === helping.color);
  const help = useRef({ askHint, sendMove });
  help.current = { askHint, sendMove };
  useEffect(() => {
    if (helpNow && hint === null) void help.current.askHint();
  }, [helpNow, hint, view]);
  const helpPlays = helpNow && helping.kind === 'plays';
  useEffect(() => {
    if (!helpPlays || !hint) return undefined;
    const timer = setTimeout(() => void help.current.sendMove(hint.mv), WATCH_DELAY[settings.watchSpeed]);
    return () => clearTimeout(timer);
  }, [helpPlays, hint, settings.watchSpeed]);

  /** The game in PGN, as far as this player knows it. */
  function pgnOf(played: Game, fen?: string): string {
    const { info, snap, setup } = played;
    const several = played.mode === 'solo' && peopleOf(snap.players).length > 1;
    const name = (color: Color): string => {
      const player = snap.players.find((entry) => entry.color === color);
      return player ? playerName(player, several) : colorName(color);
    };
    return pgnText({
      event: played.mode === 'solo' ? strings.pgnEvent : strings.pgnEventOnline,
      date: new Date(),
      white: name('White'),
      black: name('Black'),
      variant: localName(info),
      moves: snap.moves,
      outcome: snap.view.outcome,
      variantId: info.id,
      ...(setup ? { mode: setup.mode, board: setup.board, prepare: setup.prepare } : {}),
      ...(played.seed !== undefined ? { seed: played.seed } : {}),
      ...(played.edition !== undefined ? { edition: played.edition } : {}),
      lineups: snap.lineups,
      ...(fen ? { fen } : {}),
    });
  }

  /** Copies the position on the board as FEN, where the game may be analysed. */
  const copyFen = async (): Promise<void> => {
    if (!game) return;
    const res = await askFor(game.mode, { type: 'GetFen', turn: shownTurn });
    if (res.type !== 'Fen') {
      setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
      return;
    }
    if (await copyText(res.fen)) {
      setError(null);
      setNotice(strings.fenCopied);
    } else setError(strings.pgnCopyFailed);
  };

  /** Copies a picture of the board with the bars of the players, as it is on the screen. */
  const copyImage = async (): Promise<void> => {
    const frame = boardFrame.current?.parentElement?.getBoundingClientRect();
    const copied = frame
      ? await copyBoard({ x: frame.x, y: frame.y, width: frame.width, height: frame.height })
      : false;
    setError(copied ? null : strings.imageFailed);
    setNotice(copied ? strings.imageCopied : null);
  };

  /** Puts the game among the records of the study room (roadmap 47). */
  const recordGame = async (): Promise<void> => {
    const variant = game && studiedAs(game.info.id);
    if (!game || !variant) return;
    const start = await askFor(game.mode, { type: 'GetFen', turn: 0 });
    const res = await ask({
      type: 'ReadRecords',
      text: pgnOf(
        { ...game, info: { ...game.info, id: variant }, seed: undefined, edition: undefined, setup: undefined },
        start.type === 'Fen' ? start.fen : undefined,
      ),
      variant,
    });
    const problem =
      res.type === 'Error'
        ? res.message
        : res.type === 'Records'
          ? res.records[0]?.problem
          : strings.errorUnexpectedReply;
    if (res.type !== 'Records' || problem || !res.records[0]) {
      setError(problem ?? strings.errorUnexpectedReply);
      return;
    }
    try {
      await saveDocs([
        withOpening(
          docOfRecord(res.records[0], 'game', strings.gamesUnnamed, crypto.randomUUID(), Date.now()),
          openings,
        ),
      ]);
      setError(null);
      setNotice(strings.gameKept);
    } catch {
      setError(strings.studyNoStore);
    }
  };

  const copyPgn = async (): Promise<void> => {
    if (!game) return;
    // An imported game may start from a position of its own: without it the moves mean nothing.
    let fen: string | undefined;
    if (offTheBooks(game.info) && game.snap.analysis) {
      const res = await askFor(game.mode, { type: 'GetFen', turn: 0 });
      if (res.type === 'Fen') fen = res.fen;
    }
    if (await copyText(pgnOf(game, fen))) {
      setError(null);
      setNotice(strings.pgnCopied);
    } else {
      setError(strings.pgnCopyFailed);
    }
  };

  // ---------- moving ----------

  /** The position the player moves in: the analysis board when it is open, else the game. */
  const active = sandboxOpen ? sandboxOpen.view.view : view;
  /** The mistake on the analysis board, while mistakes are tried again. */
  const retryOpen = retry !== null && sandboxOpen !== null && retry.info === sandboxOpen.info ? retry : null;
  const mistake = retryOpen ? retryOpen.list[retryOpen.at] : undefined;
  const canRetry = retryOpen === null || retryOpen.state === 'find' || retryOpen.state === 'wrong';
  const canAct = sandboxOpen ? !sandboxBusy && !sandboxOpen.view.view.outcome && canRetry : canMove;
  /** The move that waits for the player to say yes (roadmap 45). */
  const toConfirm =
    pendingMove !== null && pendingMove.view === view && canMove && !sandboxOpen ? pendingMove.mv : null;
  /** The enemy pieces that could take a royal piece after the move asked about, in words. */
  const exposedTo =
    toConfirm && pendingMove && game && view && pendingMove.exposed.length > 0
      ? strings.joinList(
          pendingMove.exposed.map((square) => {
            const cell = cellAt(view, square);
            return strings.aidPieceOn(cell.type === 'Piece' ? kindName(game.info, cell.kind) : '', squareName(square));
          }),
        )
      : null;
  /** Moves may leave a royal piece to be taken, and the player wants to be warned (roadmap 64). */
  const guardsKing = settings.guardRoyal && aidsLive && game !== null && guardsRoyals(game.info);
  /** Keeps `mv` until the player says yes: they asked to be asked, or it leaves a royal piece within
   * reach of an enemy piece in sight. Any other move is played at once. */
  const hold = async (mv: Move, at: PlayerView): Promise<void> => {
    if (guarding.current) return;
    guarding.current = true;
    const exposed = guardsKing ? await aids.exposedBy(mv) : [];
    guarding.current = false;
    if (gameRef.current?.snap.view !== at) return;
    if (exposed.length === 0 && !settings.confirmMoves) {
      setPendingMove(null);
      void sendMove(mv);
      return;
    }
    setSelected(null);
    setHeld(null);
    setUsing(null);
    setPromotion(null);
    setPendingMove({ mv, view: at, exposed });
  };
  /** Plays a move on the analysis board, or in the game: there, when the player wants to be asked, only
   * once they are `sure`. */
  const submit = (mv: Move, sure = false): void => {
    if (retryOpen && mistake) void tryAgain(mistake, mv);
    else if (sandboxOpen) void sandboxAsk({ type: 'AnalysisMove', mv });
    else if (!sure && view && !view.arranging && (settings.confirmMoves || guardsKing)) void hold(mv, view);
    else {
      setPendingMove(null);
      void sendMove(mv);
    }
  };
  /** The turn has come to placing the duck: a press on an empty square does it (roadmap 45). */
  const placingDuck = active?.continuation?.duck === true && canAct;

  const play = (from: Square, to: Square, dragged = false): boolean => {
    if (!active || !game) return false;
    const choices = movesBetween(active.legal_moves, from, to);
    // A pawn of another game among the troops (roadmap 40) asks what it becomes, as in chess.
    if (choices.length > 0 && hasCombinedArms(game.info) && !choices.some((move) => move.promotion)) {
      // A click on a piece of one's own may mean "that one instead" as well as "get on board": ask.
      // A drag, and a turn that has to go on with this piece, leave no doubt.
      const reselect = !dragged && !active.continuation && isOwnPiece(active, to);
      if (choices.length === 1 && !reselect) submit(choices[0]);
      else setPromotion({ from, to, options: choices, units: true, reselect });
      return true;
    }
    if (choices.length === 1) {
      submit(choices[0]);
      return true;
    }
    if (choices.length > 1) {
      const best =
        settings.autoPromote && choices.some((move) => move.promotion) ? bestPromotion(choices, game.info) : undefined;
      if (best) submit(best);
      else setPromotion({ from, to, options: choices });
      return true;
    }
    return false;
  };

  /** A press during the opponent's turn: pick up one of the player's pieces (where the premoves
   * already set up put it), or add a premove to the queue. */
  const pressPremove = (square: Square): void => {
    if (!view) return;
    const cell = cellAt(premoveView(view, premoves), square);
    const own = cell.type === 'Piece' && cell.color === view.perspective;
    if (selected && !sameSquare(selected, square) && !own) {
      const from = selected;
      setPremoves((list) => [...list, { from, to: square }]);
      setSelected(null);
      return;
    }
    if (own) {
      setSelected(selected && sameSquare(selected, square) ? null : square);
      return;
    }
    // A press on anything else with nothing picked up drops the premoves.
    setSelected(null);
    setPremoves([]);
  };

  /** Drops a piece of `kind` on `square` when the host allows it. */
  const dropOn = (kind: string, square: Square): boolean => {
    const drop = active ? dropsOf(active.legal_moves, kind).find((move) => sameSquare(move.to, square)) : undefined;
    if (!drop) return false;
    setHeld(null);
    submit(drop);
    return true;
  };

  /** Picks a piece up from the hand: a click keeps it picked up, a drag drops it where it is let
   * go. */
  const holdPiece = (kind: string, event: ReactPointerEvent<HTMLButtonElement>): void => {
    if (event.button !== 0 || !active || !canAct) return;
    const { pointerId, clientX: startX, clientY: startY } = event;
    const wasHeld = held === kind;
    const board = active;
    let moving = false;
    setSelected(null);
    setPromotion(null);
    setUsing(null);
    setHeld(kind);
    const onMove = (moved: PointerEvent): void => {
      if (moved.pointerId !== pointerId) return;
      if (!moving && Math.hypot(moved.clientX - startX, moved.clientY - startY) < DRAG_THRESHOLD) return;
      moving = true;
      setHeldGhost({ x: moved.clientX, y: moved.clientY });
    };
    const stop = (): void => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      window.removeEventListener('pointercancel', stop);
      setHeldGhost(null);
    };
    const onUp = (up: PointerEvent): void => {
      if (up.pointerId !== pointerId) return;
      stop();
      if (moving) {
        const square = squareAt(up.clientX, up.clientY, board);
        if (!square || !dropOn(kind, square)) setHeld(null);
      } else if (wasHeld) {
        setHeld(null);
      }
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
    window.addEventListener('pointercancel', stop);
  };

  const toggleHeld = (kind: string): void => {
    if (!canAct) return;
    setSelected(null);
    setPromotion(null);
    setUsing(null);
    setHeld((current) => (current === kind ? null : kind));
  };

  /** Takes an item out of the satchel, or puts it back: the next press on the board uses it. */
  const toggleUsing = (item: string): void => {
    if (!canAct) return;
    setSelected(null);
    setPromotion(null);
    setHeld(null);
    setPendingMove(null);
    setUsing((current) => (current === item ? null : item));
  };

  const onPress = (square: Square): void => {
    if (!active) return;
    // Nothing is picked up: a press on an enemy piece shows where it can go (roadmap 64).
    if (!selected && !held && !using && !placingDuck && aids.pressEnemy(square)) return;
    if (canPremove) {
      pressPremove(square);
      return;
    }
    if (!canAct) return;
    setPendingMove(null);
    if (placingDuck) {
      const placed = duckMove(active, square);
      if (placed) submit(placed);
      return;
    }
    if (using) {
      const use = usesOf(active.legal_moves, using).find((move) => sameSquare(move.to, square));
      setUsing(null);
      if (use) {
        submit(use);
        return;
      }
    }
    if (held && dropOn(held, square)) return;
    if (selected && play(selected, square)) return;
    // A covered piece is turned up by a press, unless a piece was picked up: that one could not take it.
    const turned = selected || held ? undefined : flipMove(active, square);
    if (turned) {
      submit(turned);
      return;
    }
    if (selected) void explain(selected, square);
    setPromotion(null);
    setHeld(null);
    // Clicking the selected piece again, or anything that is not mine, clears the selection.
    const cell = active.cells[square.rank * active.width + square.file];
    const own = cell?.type === 'Piece' && cell.color === active.perspective;
    setSelected(own && !(selected && sameSquare(selected, square)) ? square : null);
  };

  /** Says why the piece on `from` cannot take the piece on `to`, or, without `to`, why it has no
   * move: a guard or a gorgon beside a piece looks like any other piece (roadmap 28). */
  const explain = async (from: Square, to?: Square): Promise<void> => {
    if (!game || !view || sandboxOpen) return;
    const target = to ? cellAt(view, to) : null;
    if (to && (sameSquare(from, to) || target?.type !== 'Piece' || target.color === view.perspective)) return;
    const mover = cellAt(view, from);
    if (mover.type !== 'Piece') return;
    const res = await askFor(game.mode, { type: 'Explain', from, ...(to ? { to } : {}) });
    if (res.type !== 'Explained' || !res.obstacle) return;
    const name = (kind: string): string => kindName(game.info, kind);
    const by = res.obstacle.by;
    const cause = by ? cellAt(view, by) : null;
    setObstacle({
      text: obstacleText(res.obstacle, {
        piece: name(mover.kind),
        target: target?.type === 'Piece' ? name(target.kind) : '',
        by: cause?.type === 'Piece' ? name(cause.kind) : '',
      }),
      by,
    });
  };

  const onSelect = (square: Square | null): void => {
    if ((!canAct && !canPremove) || placingDuck) return;
    setPendingMove(null);
    setPromotion(null);
    setHeld(null);
    setUsing(null);
    setSelected(square);
    // A piece without any move says why.
    if (square && canAct && active && movesFrom(active.legal_moves, square).length === 0) void explain(square);
  };

  const onDrop = (from: Square, to: Square): void => {
    if (canPremove) {
      setPremoves((list) => [...list, { from, to }]);
      setSelected(null);
      return;
    }
    if (!canAct || placingDuck) return;
    if (!play(from, to, true)) void explain(from, to);
  };

  const onMark = (from: Square, to: Square, mark: Mark): void => {
    // As on chess.com, the right button first takes the premoves back; it draws once there are none.
    if (premoves.length > 0) {
      setPremoves([]);
      setSelected(null);
      return;
    }
    if (sameSquare(from, to)) setHighlights((list) => toggleHighlight(list, { square: from, mark }));
    else setArrows((list) => toggleArrow(list, { from, to, mark }));
  };

  const clearMarks = (): void => {
    if (arrows.length > 0) setArrows([]);
    if (highlights.length > 0) setHighlights([]);
  };

  // What was said about a piece goes with the next thing done on the board.
  useEffect(() => {
    setObstacle(null);
    setLifting(NO_SQUARES);
  }, [selected, view, review, sandboxView]);

  // ---------- what to show ----------

  const targets =
    active && canAct
      ? placingDuck
        ? duckMoves(active.legal_moves)
        : using
          ? usesOf(active.legal_moves, using)
          : held
            ? dropsOf(active.legal_moves, held)
            : selected
              ? movesFrom(active.legal_moves, selected)
              : []
      : [];
  const ambush = active && selected && canAct ? actionFrom(active.legal_moves, selected, AMBUSH) : undefined;
  const continuation = active && canAct ? active.continuation : undefined;
  const stop = active && continuation ? actionFrom(active.legal_moves, continuation.square, STOP) : undefined;
  const pass = active && canAct ? passMove(active.legal_moves) : undefined;
  /** Byzantine chess: enemy pawns that block each other, which may be lifted before the move. */
  const lifts = game && active && canAct ? liftsOf(game.info, active, active.legal_moves) : [];
  /** Before the first move of janggi: the ways the player may set the pieces out. */
  const lineups = game && active && canAct ? arrangements(game.info, active.legal_moves) : [];
  const terrainIn = view ? pliesToTerrainChange(view) : null;
  const portalMove = view && game ? portalUsed(view, game.info) : null;
  const lost = view ? lostLine(view, game?.info) : null;
  /** Nobody in particular is "you": several people at this computer, or a game that is watched. */
  const neutral = shared || watching;
  let status: string;
  if (boot.status === 'loading') status = strings.statusConnecting;
  else if (waitingForGuest) status = strings.statusWaitingGuest;
  else if (!view) status = strings.statusNoGame;
  else if (view.outcome)
    status = neutral
      ? sharedOutcomeText(view.outcome, game?.info)
      : outcomeText(view.outcome, view.perspective, game?.info);
  else if (room?.match && room.closed) status = strings.roomClosed;
  else if (view.arranging) {
    if (neutral) status = strings.statusArrangeOf(colorName(view.to_move));
    else status = myTurn ? strings.statusArrange : strings.statusOpponentArranges;
  } else if (paused) status = strings.pausedTitle;
  else if (hintPending) status = strings.hintThinking;
  else if (busy && game?.mode === 'solo' && people.length < game.snap.players.length) status = strings.statusThinking;
  else if (myTurn && view.continuation) {
    const square = squareName(view.continuation.square);
    if (view.continuation.duck) status = strings.statusDuck;
    else if (view.continuation.deploy && game)
      status = strings.statusDeploy(square, kindNames(game.info, deployable(view)));
    else if (view.continuation.spares_royals) status = strings.questHasteStatus(view.continuation.moves_left);
    else if (view.continuation.any_piece) status = strings.statusNextMove(view.continuation.moves_left);
    else if (view.continuation.chain) status = strings.statusMustCaptureAgain(square);
    else if (view.continuation.may_stop) status = strings.statusContinue(square, view.continuation.moves_left);
    else status = strings.statusMustContinue(square);
  } else if (neutral) status = strings.statusTurnOf(colorName(view.to_move), (myTurn || watching) && view.in_check);
  else if (myTurn && !view.in_check && view.legal_moves.some((move) => move.action === FLIP))
    status = strings.statusFlip;
  else if (myTurn) status = view.in_check ? strings.statusYourTurnCheck : strings.statusYourTurn;
  else status = strings.statusOpponentTurn;

  const shownError = boot.status === 'failed' ? boot.message : error;
  /** Pages without a board take the whole width: the main menu, the library, the guide, and every
   * page while no game is on (roadmap 18: no empty board). */
  /** The rated game of this room, once it was counted. */
  const result = counted !== null && counted.id === room?.match?.id ? counted : null;
  const ratedPlaying = room?.match !== undefined && !gameOver && !room.closed;
  const unratedWhy = calledOff !== null && calledOff.match === room?.match?.id ? calledOff.why : null;
  /** The opponent of a rated game has yet to make a first move. */
  const awaitsFirst =
    ratedPlaying &&
    view !== null &&
    view.ply <= 1 &&
    !myTurn &&
    !roomDown &&
    room.view.people.every((person) => person.connected);
  const wide =
    !standsBesideBoard(nav) ||
    (game === null && room === null) ||
    (nav === 'online' && drafting) ||
    // Beside a board there is room for them on a computer; on a phone they would start below it.
    (wholeScreen && (nav === 'settings' || nav === 'saves'));
  // On a phone the board scrolls away with what is below it, where the game was started.
  const playedInfo = game?.info;
  useEffect(() => {
    document.querySelector('.app')?.scrollTo(0, 0);
  }, [playedInfo, wide]);
  /** The page that is open is the game, or the room it is played in; not the setup of another game. */
  const boardHere = (nav === 'play' && game !== null && tab !== 'setup') || (nav === 'online' && room !== null);
  const clockShown = game ? shownClock(game, waitingSince, now) : { elapsed: 0 };
  const perspective = view?.perspective ?? 'White';
  const twoPlayers = game !== null && game.info.players === 2;
  /** Whose side the board is seen from: the player's. Several people around one screen keep the
   * board as it is, unless something is hidden or they want it to turn. */
  const ownHome: Color = shared && !secret && !settings.turnBoard ? (people[0] ?? perspective) : perspective;
  /** Where nobody may give check both sides race the same way: the board is seen from White's side, as
   * it is drawn everywhere (roadmap 45). */
  const home: Color = game?.info.no_checks ? 'White' : ownHome;
  /** The player at the bottom of the board, or the other one when the board is flipped. */
  const orientation: Color = flipped && twoPlayers ? (home === 'White' ? 'Black' : 'White') : home;
  const top: Color = orientation === 'White' ? 'Black' : 'White';
  const ratio = !game
    ? 1
    : game.info.geometry === 'hex'
      ? hexLayout(game.info, orientation).aspect
      : game.info.geometry === 'kingdoms'
        ? kingdomsLayout(game.info, orientation).aspect
        : game.info.geometry === 'round'
          ? 1
          : game.info.width / game.info.height;
  const columnStyle = { '--ratio': ratio } as CSSProperties;
  /** Games of more than two: every other player has a bar in a row above the board. */
  const seats = game ? tableSeats(game.info, orientation) : null;
  const seatedAt = (colors: readonly Color[]): PlayerInfo[] =>
    colors.flatMap((color) => game?.snap.players.filter((player) => player.color === color) ?? []);
  const others =
    !game || game.info.players <= 2
      ? []
      : seats
        ? seatedAt(seats.top)
        : game.snap.players.filter((player) => player.color !== orientation);
  /** Below the board: the player, at two tables side by side the players of the near sides. */
  const near = seats ? seatedAt(seats.bottom) : [];
  const topPlayer = game?.snap.players.find((player) => player.color === top);
  const bottomPlayer = game?.snap.players.find((player) => player.color === orientation);
  const solo = game?.mode === 'solo';
  /** A game on this computer, or of a room this app opened (roadmap 35): the host here has it. */
  const mayStoreGame = solo || game?.mode === 'host';
  const inRoomGame = game !== null && room !== null && game.mode === room.role;
  /** The same, for one of its players. */
  const seated = inRoomGame && !watching;
  /** Everybody the room is for is there: a rematch is possible. */
  /** Everybody is here, and may play again together: a rated game is played once. */
  const roomFull = room !== null && !room.closed && room.view.free === 0 && room.match === undefined;
  const roomMe = room?.view.people.find((person) => person.you);
  const saidBy = (color: Color): string | undefined =>
    settings.chat && bubble?.color === color ? bubble.text : color === talker ? (botSays ?? undefined) : undefined;
  /** Says something to the room; false when the host did not pass it on. */
  const say = async (text: string): Promise<boolean> => {
    if (!room) return false;
    const res = await askFor(room.role, { type: 'Say', text });
    if (res.type === 'Error') setError(res.message.includes('too many') ? strings.chatTooFast : res.message);
    return res.type === 'Done';
  };
  const roomOthers = room?.view.people.filter((person) => !person.you) ?? [];
  const personNames = (list: typeof roomOthers): string =>
    list.map((person) => person.name || colorName(person.color)).join(', ');
  const analysisDone =
    analysis !== null && game !== null && analysis.info === game.info && !analysis.running ? analysis : null;
  /** The position on the board: the game as it stands, or one gone over with the move list. */
  const shownView = review?.view ?? view;
  const material = game && shownView ? materialDiff(game.info, shownView) : null;
  const materialOf = (color: Color) => {
    const lead = material?.get(color);
    return game && lead
      ? { info: game.info, lead, opponent: (color === 'White' ? 'Black' : 'White') as Color }
      : undefined;
  };
  /** The mistakes the analysis found, for whoever may try them again: the player's own, or everybody's
   * where nobody in particular is "you" (roadmap 45). */
  const mistakes =
    analysisDone && game && twoPlayers && game.snap.analysis
      ? mistakesOf(
          [...analysisDone.turns.values()],
          game.snap.moves,
          neutral ? null : perspective,
          settings.traditional,
        )
      : [];
  /** The match of two games this game is part of (roadmap 27). */
  const series = game?.snap.series;
  /** The checks a player has given, where they are counted. */
  const checksOf = (color: Color): string | null => (game ? checksBadge(game.info, game.snap.view, color) : null);
  /** What a player has scored in the position on the board, where points are counted. */
  const pointsOf = (color: Color): string | null =>
    game && boardView ? pointsBadge(game.info, boardView, color, series) : null;
  const pointsIn = game && view ? turnsToPoints(game.info, view) : null;
  /** The pieces `color` holds in hand in the position on the board, under a variant with drops. */
  const handFor = (color: Color) => {
    if (!game || !view) return null;
    const shown = sandboxOpen ? sandboxOpen.view.view : (shownView ?? view);
    const pieces = handOf(game.info, shown, color);
    if (pieces === undefined) return null;
    const mine = active !== null && !reviewing && canAct && color === active.perspective;
    const droppable = mine
      ? pieces?.map((entry) => entry.kind).filter((kind) => dropsOf(active.legal_moves, kind).length > 0)
      : undefined;
    return (
      <Hand
        info={game.info}
        color={color}
        pieces={pieces}
        droppable={droppable}
        held={mine ? held : null}
        onHold={holdPiece}
        onToggle={toggleHeld}
        onHover={(kind) => {
          setInspected({ kind, color });
          setPointed(null);
        }}
      />
    );
  };
  /** The army of the run fights by itself (roadmap 60): its bot is not called by a persona. */
  const ownArmy = (player: PlayerInfo): string | undefined =>
    inBattle && player.bot && player.color === 'White' ? strings.questOwnArmy : undefined;
  /** One of the bars that share a row, in a game of more than two. */
  const rowBar = (player: PlayerInfo) =>
    game &&
    view && (
      <PlayerBar
        key={player.color}
        player={player}
        color={player.color}
        shared={shared}
        clock={clockShown.clock}
        elapsed={clockShown.elapsed}
        toMove={view.to_move === player.color}
        over={gameOver}
        out={view.out.includes(player.color)}
        partner={!neutral && player.color !== perspective && sameSide(game.info, player.color, perspective)}
        hand={handFor(player.color)}
        said={saidBy(player.color)}
        title={ownArmy(player)}
      />
    );
  const countOf = (color: Color): string | null => (boardView ? countBadge(boardView, color) : null);
  const heldPiece = held && game ? game.info.pieces.find((piece) => piece.id === held) : undefined;
  /** A player's name as the bars show it. */
  const nameOf = (color: Color): string => {
    const player = game?.snap.players.find((entry) => entry.color === color);
    return player ? playerName(player, shared) : colorName(color);
  };
  const seriesNote =
    game && series
      ? seriesText(
          series,
          game.snap.players.map((player) => player.color),
          gameOver,
          nameOf,
          neutral ? null : perspective,
        )
      : null;
  /** The second game of a match against bots or at one screen; in a room it is a rematch. */
  const nextGame = solo === true && gameOver && series !== undefined && !series.decided;
  const drawState = gameOver || !game ? null : offerState(game.snap.draw_offer, perspective);
  /** Who still has to answer an offer: everybody in the game who has not agreed. */
  const stillAsked = (offer: typeof drawState): Color[] =>
    offer && game && view
      ? game.snap.players
          .map((player) => player.color)
          .filter((color) => color !== offer.by && !offer.agreed.includes(color) && !view.out.includes(color))
      : [];
  const drawWaiting = stillAsked(drawState);
  const drawAskedThisTurn =
    game !== null &&
    drawAsked !== null &&
    drawAsked.info === game.info &&
    drawAsked.turns === ownTurns(game.snap.moves, perspective);
  const takebackOffer = gameOver || !game ? null : offerState(game.snap.takeback_offer, perspective);
  /** Bots do not answer a request to take back. */
  const roomWaiting = (colors: Color[]): Color[] =>
    colors.filter((color) => !game?.snap.players.some((player) => player.color === color && player.bot));
  const takebackAskedThisTurn =
    game !== null &&
    takebackAsked !== null &&
    takebackAsked.info === game.info &&
    takebackAsked.turns === ownTurns(game.snap.moves, perspective);
  /** The analysis of this game, and what it says about the position on the board. */
  const analysisOpen = analysis !== null && game !== null && analysis.info === game.info ? analysis : null;
  const reviewing = review !== null && sandboxOpen === null;
  const judgedTurn = analysisOpen && reviewing && review ? analysisOpen.turns.get(review.turn) : undefined;
  const nextTurn = analysisOpen
    ? analysisOpen.turns.get((reviewing && review ? review.turn : moveCount) + 1)
    : undefined;
  const verdicts = analysisOpen
    ? new Map([...analysisOpen.turns.values()].map((turn) => [turn.turn - 1, turnKind(turn)]))
    : undefined;
  /** The position on the board: the analysis board, a position gone over, or the game. */
  const boardView = sandboxOpen
    ? sandboxOpen.view.view
    : reviewing
      ? (shownView ?? view)
      : view
        ? premoveView(view, premoves)
        : null;
  const shownHighlights: readonly Highlight[] = [
    ...highlights,
    ...(obstacle?.by ? [{ square: obstacle.by, mark: 'red' as const }] : []),
    ...lifting.map((square) => ({ square, mark: 'red' as const })),
    ...(toConfirm && pendingMove ? pendingMove.exposed.map((square) => ({ square, mark: 'red' as const })) : []),
  ];
  /** What the board draws of the help of roadmap 64. */
  const foreseen =
    aids.foreseen && selected && sameSquare(aids.foreseen.mv.from, selected) && !toConfirm ? aids.foreseen : null;
  const boardAids: BoardAids | null =
    aidsLive && game && view
      ? {
          ghosts:
            settings.fogMemory && aids.memory
              ? aids.memory.ghosts.map((ghost) => ({ ...ghost, age: ghostAge(ghost, view, game.info.players) }))
              : [],
          danger: aids.danger ?? [],
          reach: selected ? [] : (aids.reach?.squares ?? []),
          gains: foreseen?.gains ?? [],
          losses: foreseen?.losses ?? [],
          exposed: foreseen?.exposed ?? [],
        }
      : null;
  const boardHint = sandboxOpen
    ? (sandboxOpen.best?.mv ?? null)
    : reviewing
      ? (nextTurn?.best_move ?? null)
      : (toConfirm ?? hint?.mv ?? null);
  /** The game on the board is an ending to practise. */
  const practising = drill !== null && drill.info === game?.info;
  /** The game on the board is a battle of a run (roadmap 51): the run keeps it, and no bot helps. */
  const inBattle = battle !== null && battle.info === game?.info;
  /** The bot that says a word now and then (roadmap 65): the one opponent of a game against the computer. */
  const talker =
    game && solo && settings.botTalk && !inBattle && !watching && !covered && game.snap.players.length === 2
      ? (game.snap.players.find((player) => player.bot !== undefined)?.color ?? null)
      : null;
  const botSays = useBotTalk(game?.snap.moves ?? NO_MOVES, view?.outcome, talker);
  /** What the player carries into it, and the item taken out. */
  const satchel = game && view && !sandboxOpen && !reviewing ? satchelOf(game.info, view) : [];
  const usingItem = satchel.find((entry) => entry.item.id === using)?.item;
  const backToRun = (): void => {
    setEndDialog(false);
    setError(null);
    setNav('quest');
  };
  /** How the game opened, by name, and how many of its turns are known moves. */
  const opening =
    game && !game.setup?.prepare ? namedOpening(openings, game.info.id, game.snap.moves, settings.language) : null;
  /** Who is ahead in the position on the board, once the analysis has come to it. */
  const score =
    analysisOpen && !sandboxOpen && twoPlayers
      ? advantage([...analysisOpen.turns.values()]).find((point) => point.turn === shownTurn)?.score
      : undefined;
  const lostOnTime = view?.outcome?.type === 'Win' && view.outcome.reason === 'timeout';
  const flights = settings.animation && review === null && sandboxOpen === null && game ? game.flights : NO_FLIGHTS;
  const flash = settings.animation && review === null && sandboxOpen === null && game ? game.flash : null;

  // What the piece last pointed at carries now: some of it may have left since.
  const stillThere = ({ kind, color, square }: Inspected): boolean => {
    const cell = square && boardView ? cellAt(boardView, square) : undefined;
    return cell?.type === 'Piece' && cell.kind === kind && cell.color === color;
  };
  const pointedAt =
    inspected?.square && boardView && stillThere(inspected)
      ? {
          ...inspected,
          cargo: carriedAt(boardView, inspected.square),
          ...(liesDown(boardView, inspected.square) ? { under: mayLieUnder(boardView, inspected.color) } : {}),
        }
      : inspected;
  /** What lies on a square besides a piece (roadmap 34). */
  const groundAt = (square: Square | null | undefined): GroundNote[] =>
    square && game && boardView ? groundNotes(game.info, boardView, square, orientation) : [];
  /** The same for a piece, as long as it stands there: the duck may have taken its square since. */
  const groundUnder = (piece: Inspected): GroundNote[] => (stillThere(piece) ? groundAt(piece.square) : []);
  const tabPieces =
    game && boardView && mapNotes(game.info, boardView, orientation).length > 0
      ? strings.tabPiecesMap
      : strings.tabPieces;

  // ---------- the menu over the game, and quitting (roadmap 53) ----------
  /** Quitting now would lose a game with others. (Games at this computer are kept by the host.) */
  const atStake = room !== null && !room.closed && room.view.playing && !room.view.watching && !gameOver;
  useEffect(() => {
    void windowCommand({ type: 'hold', on: atStake });
    if (!atStake) setQuitAsked(false);
  }, [atStake]);
  const quit = (): void => {
    if (atStake) setQuitAsked(true);
    else void windowCommand({ type: 'quit' });
  };
  // The clock of a game against bots stands while the menu is open, and goes on when the player does.
  const mayPause =
    solo && !watching && game?.snap.clock !== undefined && !gameOver && !busy && !paused && !view?.arranging;
  const menuPause = useRef<'none' | 'asked' | 'over'>('none');
  useEffect(() => {
    if (gameMenu) {
      // Asked for once: a host that refuses is not asked again and again.
      if (menuPause.current !== 'none' || !mayPause) return;
      menuPause.current = 'asked';
      void send({ type: 'Pause', paused: true });
    } else if (menuPause.current === 'over' && !busy) {
      menuPause.current = 'none';
      if (paused) void send({ type: 'Pause', paused: false });
    }
  }, [gameMenu, mayPause, paused, busy, send]);
  /** Closes the menu. A player who does not go on with the game finds its clock still standing. */
  const closeMenu = (goOn: boolean): void => {
    menuPause.current = goOn && menuPause.current === 'asked' ? 'over' : 'none';
    setGameMenu(false);
  };
  /** Only the board, the players and the clocks, or everything again. The tab of the moves holds what
   * a game asks of the player, which stays in sight. */
  const toggleFocus = (): void => {
    setFocus((on) => !on);
    setTab('moves');
  };
  const focused = focus && !wide && game !== null;
  useEffect(() => {
    if (wide) setFocus(false);
  }, [wide]);
  useWheelSteps(
    boardFrame,
    settings.wheelMoves && !wide && game !== null && !covered && !sandboxOpen && !gameMenu
      ? (moves) => step(moves)
      : null,
  );
  /** What the Esc key lets go of before it opens the menu. */
  const toDrop =
    boardShown &&
    !wide &&
    (selected !== null ||
      held !== null ||
      using !== null ||
      promotion !== null ||
      toConfirm !== null ||
      sandboxOpen !== null ||
      premoves.length > 0 ||
      arrows.length > 0 ||
      highlights.length > 0 ||
      aids.reach !== null ||
      focus ||
      endDialog);
  /** The Esc key opens the menu: nothing is left to drop, and no other dialog is open. */
  const opensMenu = (): boolean =>
    !toDrop && !covered && document.querySelector('.modal-backdrop, .curtain, .unit-chooser') === null;

  // Keys: go over the game, flip the board, let go of what is picked up or drawn.
  keyHandler.current = (event: KeyboardEvent): void => {
    if (event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey) return;
    const target = event.target as HTMLElement | null;
    if (keysOpen) {
      // Nothing under the list of keys is played with.
      if (event.key !== 'Escape' && event.key !== '?') return;
      setKeysOpen(false);
      event.preventDefault();
      return;
    }
    if (event.key === 'Escape' && (gameMenu || quitAsked || importOpen || firstBoard)) {
      // The dialog on top goes; what is under it stays as it is.
      if (quitAsked) {
        setQuitAsked(false);
        void windowCommand({ type: 'stay' });
      } else if (gameMenu) closeMenu(true);
      else if (importOpen) setImportOpen(false);
      else setFirstBoard(null);
      event.preventDefault();
      return;
    }
    // Nothing under a dialog is played with.
    if (gameMenu || quitAsked) return;
    if (
      event.key === 'Escape' &&
      target?.matches('textarea, input:not([type="checkbox"], [type="radio"], [type="range"])')
    ) {
      target.blur();
      return;
    }
    if (event.key === 'Escape' && opensMenu()) {
      setGameMenu(true);
      event.preventDefault();
      return;
    }
    if (target?.closest('input, select, textarea')) return;
    if (event.key === '?' && document.querySelector('.modal-backdrop') === null) {
      setKeysOpen(true);
      event.preventDefault();
      return;
    }
    if (wide || !game || covered) return;
    if (event.key === 'i' || event.key === 'I') {
      // The card of the piece picked up, else of the piece last pointed at.
      const cell = selected && boardView ? cellAt(boardView, selected) : null;
      const piece =
        cell?.type === 'Piece' && selected ? { kind: cell.kind, color: cell.color, square: selected } : pointedAt;
      if (!piece) return;
      setPieceModal(piece);
      event.preventDefault();
      return;
    }
    if (toConfirm && (event.key === 'Enter' || event.key === 'Escape')) {
      if (event.key === 'Enter') submit(toConfirm, true);
      else setPendingMove(null);
      event.preventDefault();
      return;
    }
    if (sandboxOpen) {
      if (event.key === 'ArrowLeft' && !retryOpen && sandboxOpen.view.moves.length > 0 && !sandboxBusy)
        void sandboxAsk({ type: 'AnalysisUndo' });
      else if (event.key === 'Escape') void closeSandbox();
      else return;
      event.preventDefault();
      return;
    }
    switch (event.key) {
      case 'ArrowLeft':
        step(-1);
        break;
      case 'ArrowRight':
        step(1);
        break;
      case 'Home':
        void goTo(0);
        break;
      case 'End':
        void goTo(game.snap.moves.length);
        break;
      case 'b':
      case 'B':
        update({ blindfold: !settings.blindfold });
        break;
      case 'f':
      case 'F':
        if (!twoPlayers) return;
        setFlipped((value) => !value);
        break;
      case 'x':
      case 'X':
        if (!aidsLive) return;
        aids.toggleDanger();
        break;
      case 'z':
      case 'Z':
        toggleFocus();
        break;
      case 'Escape':
        setFocus(false);
        aids.dropReach();
        setSelected(null);
        setHeld(null);
        setPremoves([]);
        setPromotion(null);
        setArrows([]);
        setHighlights([]);
        setEndDialog(false);
        setPieceModal(null);
        break;
      default:
        return;
    }
    event.preventDefault();
  };

  /** Once the game is over the analysis is what comes next; before that it is one of the tools. */
  const analyzeButton = game?.snap.analysis && (
    <button
      type="button"
      className="analyze-game"
      title={strings.analyzeHint}
      disabled={analysisOpen?.running === true}
      onClick={() => void runAnalysis()}
    >
      {strings.analyze}
    </button>
  );

  const mayBeHelped = solo && view !== null && !gameOver && !watching && !inBattle;
  /** Takes the last turn of the person at this computer back, which the rating does not forgive. */
  const takeBackHere = (): void => {
    if (!game) return;
    setPremoves([]);
    countHelp(game.info);
    if (practising) record((before) => helpInRun(before, drill.drill.id));
    void send({ type: 'Takeback' }).then((taken) => {
      if (taken && inBattle)
        setBattle((fought) => fought && { ...fought, takebacks: Math.max(0, fought.takebacks - 1) });
    });
  };

  const gamePanel = (
    <div className="game-panel">
      <p
        className={`status${view?.outcome ? ' finished' : ''}`}
        aria-live="polite"
        data-waiting={busy || hintPending ? '' : undefined}
      >
        {status}
      </p>
      {inBattle && (
        <div className="quest-return" data-quest-battle="">
          <span>{strings.questBattleBadge}</span>
          {battle.trial && view && (
            <span className="quest-return-trial" data-trial-turns={battle.trial.turns}>
              {battle.trial.text}{' '}
              <b>
                {strings.questTrialTurn(
                  Math.min(turnNumber(view.ply, battle.info.players), battle.trial.turns),
                  battle.trial.turns,
                )}
              </b>
            </span>
          )}
          <button type="button" className={gameOver ? 'primary' : undefined} onClick={backToRun}>
            {strings.questBackToRun2}
          </button>
        </div>
      )}
      {game?.info.synergy && !sandboxOpen && (
        <section className="trait-bar" data-trait-bar="">
          {playerColors(game.info.players).map((color) => (
            <div key={color} className="trait-bar-side" data-army-of={color}>
              <span>{strings.synergyOf(sideName(game.info, color))}</span>
              <TraitChips
                rows={armyTraits(game.info.synergy, playerColors(game.info.players), color)}
                label={strings.synergyTitle}
                onlyReached
              />
            </div>
          ))}
          <button type="button" className="link" data-open-traits="" onClick={() => setTab('pieces')}>
            {strings.synergyDetails}
          </button>
        </section>
      )}
      {satchel.length > 0 && active && (
        <section className="satchel" data-satchel={satchel.length}>
          <div className="satchel-title">{strings.questSatchel}</div>
          <div className="satchel-items">
            {satchel.map(({ item, count }) => (
              <button
                key={item.id}
                type="button"
                className={`satchel-item${using === item.id ? ' active' : ''}`}
                data-item={item.id}
                data-count={count}
                title={localDescription(item)}
                disabled={!canAct || gameOver}
                onClick={() => toggleUsing(item.id)}
              >
                <QuestIcon icon={item.icon} />
                <span>{count > 1 ? `${localName(item)} ×${count}` : localName(item)}</span>
              </button>
            ))}
          </div>
          <p className="satchel-note">
            {usingItem
              ? usesOf(active.legal_moves, usingItem.id).length > 0
                ? strings.questUsing(localName(usingItem))
                : strings.questNoTarget
              : strings.questSatchelHint}
          </p>
        </section>
      )}
      {handOver && (
        <div className="draw-offer hand-over" data-hand-over={handOver}>
          <p className="notice">{strings.handOver(colorName(handOver))}</p>
          <div className="draw-offer-actions">
            <button type="button" className="primary pass-screen" disabled={busy} onClick={() => setCurtain(true)}>
              {strings.handOverButton(colorName(handOver))}
            </button>
          </div>
        </div>
      )}
      {botsOnly && game && !gameOver && !sandboxOpen && (
        <WatchBots
          playing={watchPlaying}
          speed={settings.watchSpeed}
          busy={busy}
          from={perspective}
          // An army of a run that fights by itself is watched from its own side (roadmap 60).
          colors={inBattle ? [] : game.snap.players.map((player) => player.color)}
          onPlay={(playing) => {
            if (playing) void goTo(moveCount);
            setWatchPlaying(playing);
          }}
          onStep={() => void send({ type: 'PlayBots' })}
          onSpeed={(watchSpeed) => update({ watchSpeed })}
          onFrom={(color) => void send({ type: 'TakeSeat', color })}
        />
      )}
      {toConfirm && game && (
        <div
          className={`draw-offer confirm-move${exposedTo ? ' aid-exposed-ask' : ''}`}
          data-confirm-move={moveName(toConfirm)}
          data-exposed={exposedTo ? '' : undefined}
        >
          <p className="notice">
            {exposedTo
              ? strings.aidExposedAsk(moveText(toConfirm, game.info), exposedTo)
              : strings.confirmMoveAsk(moveText(toConfirm, game.info))}
          </p>
          <div className="draw-offer-actions">
            <button type="button" className="primary confirm-yes" onClick={() => submit(toConfirm, true)}>
              {strings.confirmMove}
            </button>
            <button type="button" className="confirm-no" onClick={() => setPendingMove(null)}>
              {strings.confirmMoveCancel}
            </button>
          </div>
        </div>
      )}
      {settings.typeMoves && game && active && ownGame && !watching && !gameOver && !covered && !active.arranging && (
        <TypeMove
          info={game.info}
          view={active}
          disabled={!canAct}
          onMove={(mv) => submit(mv)}
          onChoose={(moves) => void play(moves[0].from, moves[0].to, true)}
        />
      )}
      {lineups.length > 0 && game && view && (
        <div className="lineups" role="group" aria-label={strings.lineupTitle}>
          {lineups.map((lineup) => (
            <button
              key={lineup.id}
              type="button"
              className="lineup"
              data-lineup={lineup.id}
              onClick={() => submit(lineup.mv)}
            >
              <span className="lineup-pieces" aria-hidden="true">
                {lineup.pieces.map((kind, index) => (
                  <PieceIcon key={index} info={game.info} kind={kind} color={view.to_move} />
                ))}
              </span>
              <span className="lineup-name">{lineup.name}</span>
            </button>
          ))}
          <p className="hint">{strings.lineupHint}</p>
        </div>
      )}
      {drawState && shared && !secret && (
        <div className="draw-offer shared-offer" data-draw-by={drawState.by}>
          <p className="notice">{strings.drawOfferedBy(colorName(drawState.by))}</p>
          {drawWaiting
            .filter((color) => people.includes(color))
            .map((color) => (
              <div key={color} className="draw-offer-actions" data-answer={color}>
                <button
                  type="button"
                  className="primary accept-draw"
                  disabled={busy}
                  onClick={() => void answerAs(color, { type: 'OfferDraw' })}
                >
                  {colorName(color)}: {strings.acceptDraw}
                </button>
                <button
                  type="button"
                  className="decline-draw"
                  disabled={busy}
                  onClick={() => void answerAs(color, { type: 'DeclineDraw' })}
                >
                  {colorName(color)}: {strings.declineDraw}
                </button>
              </div>
            ))}
        </div>
      )}
      {drawState?.waitingForMe && (!shared || secret) && (
        <div className="draw-offer" data-draw-by={drawState.by}>
          <p className="notice">
            {twoPlayers && !shared ? strings.drawOfferedToYou : strings.drawOfferedBy(nameOf(drawState.by))}
          </p>
          {!twoPlayers && drawState.agreed.length > 0 && (
            <p className="meta draw-agreed">{strings.drawAgreedSoFar(drawState.agreed.map(nameOf).join(', '))}</p>
          )}
          <div className="draw-offer-actions">
            <button
              type="button"
              className="primary accept-draw"
              disabled={busy || roomDown}
              onClick={() => void send({ type: 'OfferDraw' })}
            >
              {strings.acceptDraw}
            </button>
            <button
              type="button"
              className="decline-draw"
              disabled={busy || roomDown}
              onClick={() => void send({ type: 'DeclineDraw' })}
            >
              {strings.declineDraw}
            </button>
          </div>
        </div>
      )}
      {drawState?.mine && (!shared || secret) && (
        <p className="notice draw-pending">
          {twoPlayers ? strings.drawOffered : strings.drawWaitingFor(drawWaiting.map(nameOf).join(', '))}
        </p>
      )}
      {drawState && !drawState.mine && !drawState.waitingForMe && (!shared || secret) && (
        <p className="notice draw-pending draw-agreed-mine">{strings.drawYouAgreed}</p>
      )}
      {takebackOffer?.waitingForMe && (
        <div className="draw-offer takeback-offer">
          <p className="notice">{strings.takebackOfferedToYou(nameOf(takebackOffer.by))}</p>
          {takebackOffer.agreed.length > 0 && (
            <p className="meta draw-agreed">{strings.drawAgreedSoFar(takebackOffer.agreed.map(nameOf).join(', '))}</p>
          )}
          <div className="draw-offer-actions">
            <button
              type="button"
              className="primary accept-takeback"
              disabled={busy || roomDown}
              onClick={() => void send({ type: 'Takeback' })}
            >
              {strings.acceptTakeback}
            </button>
            <button
              type="button"
              className="decline-takeback"
              disabled={busy || roomDown}
              onClick={() => void send({ type: 'DeclineTakeback' })}
            >
              {strings.declineTakeback}
            </button>
          </div>
        </div>
      )}
      {takebackOffer?.mine && (
        <p className="notice takeback-pending">
          {twoPlayers
            ? strings.takebackAsked
            : strings.takebackWaitingFor(roomWaiting(stillAsked(takebackOffer)).map(nameOf).join(', '))}
        </p>
      )}
      {takebackOffer && !takebackOffer.mine && !takebackOffer.waitingForMe && (
        <p className="notice takeback-agreed-mine">{strings.takebackYouAgreed}</p>
      )}
      {game && (
        <PieceInspector
          info={game.info}
          piece={pointedAt}
          ground={pointedAt?.square ? groundUnder(pointedAt) : groundAt(pointed)}
          onDetails={() => pointedAt && setPieceModal(pointedAt)}
        />
      )}
      {game && boardView && <MapNotes info={game.info} view={boardView} bottom={orientation} />}
      {ambush && selected && !promotion && (
        <div className="piece-actions">
          <button type="button" className="ambush-action" onClick={() => submit(ambush)}>
            {strings.ambushAt(squareName(selected))}
          </button>
          <span className="hint">{strings.ambushHint}</span>
        </div>
      )}
      {heldPiece && (
        <div className="piece-actions">
          <span className="hint drop-note" data-dropping={heldPiece.id}>
            {strings.dropChosen(localName(heldPiece))}
          </span>
        </div>
      )}
      {stop && !promotion && (
        <div className="piece-actions">
          <button type="button" className="stop-action" onClick={() => submit(stop)}>
            {strings.stopTurn}
          </button>
          <span className="hint">{strings.stopHint}</span>
        </div>
      )}
      {pass && !promotion && (
        <div className="piece-actions">
          <button type="button" className="pass-action" onClick={() => submit(pass)}>
            {strings.passTurn}
          </button>
          <span className="hint">
            {active?.facing ? strings.passDraws(!!game?.info.points) : strings.passHint(!!game?.info.points)}
          </span>
        </div>
      )}
      {lifts.length > 0 && !promotion && (
        <div className="piece-actions lifts">
          {lifts.map(({ mv, squares }) => (
            <button
              key={squareName(mv.from)}
              type="button"
              className="lift-action"
              data-lift={squareName(mv.from)}
              onClick={() => submit(mv)}
              onPointerEnter={() => setLifting(squares)}
              onPointerLeave={() => setLifting(NO_SQUARES)}
              onFocus={() => setLifting(squares)}
              onBlur={() => setLifting(NO_SQUARES)}
            >
              {strings.liftPawns(squares.map(squareName))}
            </button>
          ))}
          <span className="hint">{strings.liftHint}</span>
        </div>
      )}
      {retryOpen && mistake && (
        <RetryPanel
          mistake={mistake}
          at={retryOpen.at}
          total={retryOpen.list.length}
          state={retryOpen.state}
          neutral={neutral}
          onShow={() => {
            retryState('shown');
            void sandboxAsk({ type: 'AnalysisMove', mv: mistake.best });
          }}
          onNext={() => void openMistake(retryOpen.list, retryOpen.at + 1)}
          onExit={() => void closeSandbox()}
        />
      )}
      {sandboxOpen && !retryOpen && (
        <div className="sandbox-panel" data-sandbox-moves={sandboxOpen.view.moves.length}>
          <h3>{strings.analysisBoardFrom(sandboxOpen.view.from_turn)}</h3>
          <p className="hint">{strings.analysisBoardHint}</p>
          <p className="sandbox-moves">
            {sandboxOpen.view.moves.length === 0
              ? strings.analysisNoMoves
              : sandboxOpen.view.moves
                  .map((notation, index) => (settings.traditional && sandboxOpen.view.traditional?.[index]) || notation)
                  .join('  ')}
          </p>
          {sandboxOpen.view.view.outcome && (
            <p className="meta">{outcomeText(sandboxOpen.view.view.outcome, perspective, sandboxOpen.info)}</p>
          )}
          {sandboxOpen.best && (
            <p className="meta sandbox-best-line">
              {sandboxOpen.best.notation
                ? strings.analysisBestLine(sandboxOpen.best.notation, scoreText(sandboxOpen.best.score))
                : strings.analysisNoMove}
            </p>
          )}
          <div className="game-actions">
            <button
              type="button"
              className="sandbox-undo"
              disabled={sandboxBusy || sandboxOpen.view.moves.length === 0}
              onClick={() => void sandboxAsk({ type: 'AnalysisUndo' })}
            >
              {strings.analysisUndo}
            </button>
            <button
              type="button"
              className="sandbox-best"
              disabled={sandboxBusy || sandboxOpen.view.view.outcome !== undefined}
              onClick={() => void sandboxAsk({ type: 'AnalysisBest' })}
            >
              {strings.analysisBest}
            </button>
            <button type="button" className="primary sandbox-exit" onClick={() => void closeSandbox()}>
              {strings.analysisExit}
            </button>
          </div>
        </div>
      )}
      {opening && !sandboxOpen && (
        <p className="opening-name" data-opening={opening.turns}>
          {strings.opening}: {opening.name}
        </p>
      )}
      {game && !sandboxOpen && (
        <MoveList
          info={game.info}
          moves={game.snap.moves}
          outcome={view?.outcome}
          current={review ? review.turn - 1 : undefined}
          onPick={(turn) => void goTo(turn)}
          verdicts={verdicts}
          traditional={settings.traditional}
        />
      )}
      {game && boardView?.facedown && !covered && <FaceDownPanel info={game.info} view={boardView} />}
      {game?.snap.calls && !sandboxOpen && !covered && (
        <PartnerPanel info={game.info} view={game.snap.view} calls={game.snap.calls} onCall={callPartner} />
      )}
      {game && !sandboxOpen && (
        <div className="review-bar">
          <button
            type="button"
            className="review-first"
            title={strings.reviewFirst}
            aria-label={strings.reviewFirst}
            disabled={shownTurn === 0}
            onClick={() => void goTo(0)}
          >
            <Icon path={ICONS.first} />
          </button>
          <button
            type="button"
            className="review-previous"
            title={strings.reviewPrevious}
            aria-label={strings.reviewPrevious}
            disabled={shownTurn === 0}
            onClick={() => step(-1)}
          >
            <Icon path={ICONS.previous} />
          </button>
          <button
            type="button"
            className="review-next"
            title={strings.reviewNext}
            aria-label={strings.reviewNext}
            disabled={review === null}
            onClick={() => step(1)}
          >
            <Icon path={ICONS.next} />
          </button>
          <button
            type="button"
            className="review-last"
            title={strings.reviewLast}
            aria-label={strings.reviewLast}
            disabled={review === null}
            onClick={() => void goTo(moveCount)}
          >
            <Icon path={ICONS.last} />
          </button>
          <button
            type="button"
            className={`review-play${autoplay ? ' active' : ''}`}
            title={autoplay ? strings.autoplayStop : strings.autoplay}
            aria-label={autoplay ? strings.autoplayStop : strings.autoplay}
            aria-pressed={autoplay}
            disabled={moveCount === 0}
            onClick={playThrough}
          >
            <Icon path={autoplay ? ICONS.pause : ICONS.play} />
          </button>
          <button
            type="button"
            className={`flip-board${flipped ? ' active' : ''}`}
            title={strings.flipBoard}
            aria-label={strings.flipBoard}
            aria-pressed={flipped}
            disabled={!twoPlayers}
            onClick={() => setFlipped((value) => !value)}
          >
            <Icon path={ICONS.flip} />
          </button>
        </div>
      )}
      {reviewing && review && (
        <p className="notice review-note" data-review={review.turn}>
          {review.turn === 0 ? strings.reviewingStart(moveCount) : strings.reviewing(review.turn, moveCount)}
        </p>
      )}
      {game && gameOver && secret && !sandboxOpen && (
        <label className="field aid-eyes">
          <span>{strings.eyesLabel}</span>
          <select
            name="eyes"
            value={eyes ?? ''}
            title={strings.eyesHint}
            onChange={(event) =>
              lookThrough(game.snap.players.find((player) => player.color === event.target.value)?.color ?? null)
            }
          >
            <option value="">{strings.eyesTruth}</option>
            {game.snap.players.map((player) => (
              <option key={player.color} value={player.color}>
                {nameOf(player.color)}
              </option>
            ))}
          </select>
        </label>
      )}
      {analysisOpen && !sandboxOpen && (
        <div className="analysis-panel" data-analysis={analysisOpen.running ? 'running' : 'done'}>
          <p className="meta analysis-progress">
            {analysisOpen.running
              ? strings.analyzing(analysisOpen.turns.size, analysisOpen.total)
              : strings.analysisDone(analysisOpen.total)}
          </p>
          {analysisOpen.by === 'fsf' && <p className="meta analysis-by">{strings.analysisByFsf}</p>}
          {analysisOpen.by === 'pikafish' && <p className="meta analysis-by">{strings.analysisByPikafish}</p>}
          {analysisOpen.by === 'stockfish' && <p className="meta analysis-by">{strings.analysisByStockfish}</p>}
          {game && (
            <GameReview
              turns={[...analysisOpen.turns.values()]}
              moves={game.snap.moves}
              book={opening?.turns ?? 0}
              current={shownTurn}
              many={!twoPlayers}
              traditional={settings.traditional}
              nameOf={(color) => (color === perspective && !neutral ? strings.you : colorName(color))}
              onPick={(turn) => void goTo(turn)}
            />
          )}
          {mistakes.length > 0 && (
            <button
              type="button"
              className="retry-mistakes"
              disabled={busy || sandboxBusy}
              onClick={() => void openMistake(mistakes, 0)}
            >
              {strings.retryMistakes(mistakes.length)}
            </button>
          )}
          {!twoPlayers && <p className="meta analysis-many">{strings.analysisMany}</p>}
          {judgedTurn && (
            <p className="meta analysis-turn" data-verdict={judgedTurn.verdict} data-mark={judgedTurn.mark}>
              {strings.analysisTurn(
                recordText(game?.snap.moves[judgedTurn.turn - 1], settings.traditional),
                strings.verdictName(turnKind(judgedTurn)),
                scoreText(judgedTurn.before),
                scoreText(judgedTurn.after),
              )}
            </p>
          )}
          {reviewing && nextTurn?.best && (
            <p className="meta analysis-best">
              {strings.analysisBestWas(
                recordText(game?.snap.moves[nextTurn.turn - 1], settings.traditional),
                recordText({ notation: nextTurn.best, traditional: nextTurn.best_traditional }, settings.traditional),
              )}
            </p>
          )}
        </div>
      )}
      <div className="notes" hidden={sandboxOpen !== null}>
        {helping?.kind === 'feedback' && game && game.snap.analysis && review === null && (
          <MoveFeedback
            key={game.info.id}
            moves={game.snap.moves}
            color={helping.color}
            traditional={settings.traditional}
            onTakeback={busy || hintPending || gameOver ? null : takeBackHere}
          />
        )}
        {hint && game && review === null && (
          <p className="meta hint-note">
            {strings.hintMove(hintText(hint.mv, game.info))}
            {hint.chance !== undefined && ` ${(secret ? strings.hintChanceHidden : strings.hintChance)(hint.chance)}`}
            {hint.others.length > 0 && ` ${strings.hintOthers} `}
            {hint.others.map((line, index) => (
              <span key={index} data-hint-other={index}>
                {index > 0 && ', '}
                {hintText(line.mv, game.info)}
                {line.chance !== undefined && ` (${line.chance}%)`}
              </span>
            ))}
            {hint.others.length > 0 && '.'}
          </p>
        )}
        {premoves.length > 0 && review === null && (
          <p className="meta premove-note" data-premoves={premoves.length}>
            {strings.premoveSet(premoves.map((premove) => `${squareName(premove.from)} → ${squareName(premove.to)}`))}
          </p>
        )}
        {view?.my_last_move?.action === AMBUSH && (
          <p className="meta">{strings.myLastAmbush(squareName(view.my_last_move.from))}</p>
        )}
        {view?.collision && (
          <p className="meta collision">
            {view.my_last_move?.action === DROP
              ? strings.dropFailed(squareName(view.collision.blocker))
              : strings.collision(squareName(view.collision.blocker), squareName(view.collision.landed))}
          </p>
        )}
        {portalMove && (
          <p className="meta">{strings.portalUsed(squareName(portalMove.portal), squareName(portalMove.landing))}</p>
        )}
        {view?.shot_down && <p className="meta lost-note shot-down">{strings.shotDown(squareName(view.shot_down))}</p>}
        {lost && <p className="meta lost-note">{lost}</p>}
        {aidsLive && game && view && <FogNotes info={game.info} view={view} aids={aids} news={settings.fogMemory} />}
        {game &&
          view &&
          !gameOver &&
          copyingLines(view.copying, game.info).map((line) => (
            <p key={line} className="meta copying">
              {line}
            </p>
          ))}
        {game?.terrainChanged && <p className="meta terrain-note">{strings.terrainChanged}</p>}
        {game?.portalsMoved && <p className="meta terrain-note">{strings.portalsMoved}</p>}
        {terrainIn !== null && (
          <p className="meta terrain-note" data-terrain-in={terrainIn}>
            {strings.terrainIn(terrainIn)}
          </p>
        )}
        {pointsIn !== null && (
          <p className="meta points-note" data-points-in={pointsIn}>
            {strings.pointsIn(pointsIn)}
          </p>
        )}
        {series && seriesNote && (
          <p className="meta series-note" data-series-game={series.game} data-series-decided={series.decided}>
            {seriesNote}
          </p>
        )}
      </div>
      {seated && gameOver && roomFull && (roomMe?.rematch || roomOthers.some((person) => person.rematch)) && (
        <p className="notice rematch-state">
          {roomMe?.rematch
            ? strings.rematchWaiting(personNames(roomOthers.filter((person) => !person.rematch)))
            : strings.rematchOffered(personNames(roomOthers.filter((person) => person.rematch)))}
        </p>
      )}
      <div className="game-actions" hidden={sandboxOpen !== null}>
        {solo && !watching && game?.snap.clock && !gameOver && (
          <button
            type="button"
            className="pause-game"
            disabled={busy || paused || view?.arranging}
            onClick={() => void send({ type: 'Pause', paused: true })}
          >
            {strings.pause}
          </button>
        )}
        {view && game && !gameOver && seated && !room?.match && (
          <button
            type="button"
            className="ask-takeback"
            title={strings.takebackAskHint}
            disabled={
              busy ||
              roomDown ||
              takebackOffer !== null ||
              takebackAskedThisTurn ||
              ownTurns(game.snap.moves, perspective) === 0
            }
            onClick={() => {
              setPremoves([]);
              setTakebackAsked({ info: game.info, turns: ownTurns(game.snap.moves, perspective) });
              void send({ type: 'Takeback' });
            }}
          >
            {strings.takebackAsk}
          </button>
        )}
        {solo && game && !watching && (!inBattle || battle.takebacks > 0) && (
          <button
            type="button"
            className="takeback"
            title={strings.takebackHint}
            disabled={
              busy ||
              hintPending ||
              lostOnTime ||
              (shared && secret) ||
              !game.snap.moves.some((record) => (shared ? people.includes(record.color) : record.color === perspective))
            }
            onClick={takeBackHere}
          >
            {strings.takeback}
          </button>
        )}
        {solo && view && !gameOver && !watching && !inBattle && (
          <button
            type="button"
            className="hint-move"
            disabled={!canMove || view.arranging}
            onClick={() => void askHint()}
          >
            {strings.hint}
          </button>
        )}
        {view && !gameOver && (solo ? !watching : seated) && (
          <button
            type="button"
            className="offer-draw"
            disabled={busy || hintPending || roomDown || drawState !== null || drawAskedThisTurn}
            onClick={() => void offerDraw()}
          >
            {strings.offerDraw}
          </button>
        )}
        {view && !gameOver && (solo ? !watching : seated) && (
          <button
            type="button"
            className={`resign${confirmResign ? ' danger' : ''}`}
            disabled={busy || !!room?.closed}
            onClick={resign}
          >
            {confirmResign ? strings.confirmResign : strings.resign}
          </button>
        )}
        {gameOver && analyzeButton}
        {solo && gameOver && !inBattle && (
          <button type="button" className="open-setup" onClick={() => setTab('setup')}>
            {strings.newGame}
          </button>
        )}
        {(nextGame || (seated && gameOver && roomFull && !roomMe?.rematch)) && (
          <button
            type="button"
            className="primary rematch"
            disabled={busy}
            onClick={() => void send({ type: 'Rematch' })}
          >
            {rematchLabel(series)}
          </button>
        )}
        {room && (
          <button
            type="button"
            className={`leave-room${confirmLeave ? ' danger' : ''}`}
            onClick={() => (ratedPlaying ? quitRated() : void leaveRoom())}
          >
            {ratedPlaying
              ? confirmLeave
                ? strings.ladderLeaveConfirm
                : strings.ladderLeave
              : room.role === 'host' && !room.closed && !room.match
                ? strings.closeRoom
                : strings.leaveRoom}
          </button>
        )}
      </div>
      {game && !sandboxOpen && (
        <details
          className="game-tools"
          open={settings.gameTools}
          onToggle={(event) => {
            if (event.currentTarget.open !== settings.gameTools) update({ gameTools: event.currentTarget.open });
          }}
        >
          <summary>
            {strings.gameTools}
            {helping && ` · ${strings.helperNames[helping.kind]}`}
          </summary>
          {(game.snap.analysis || mayBeHelped) && <h3>{strings.gameToolsAnalysis}</h3>}
          {game.snap.analysis && (
            <div className="game-actions">
              {!gameOver && analyzeButton}
              <button
                type="button"
                className="open-sandbox"
                title={strings.analysisBoardHint}
                disabled={busy || sandboxBusy}
                onClick={() => void sandboxAsk({ type: 'AnalysisStart', turn: shownTurn })}
              >
                {strings.analysisBoard}
              </button>
            </div>
          )}
          {mayBeHelped && (
            <HelperField
              help={helping?.kind ?? 'none'}
              disabled={view.arranging}
              judged={game.snap.analysis}
              onChange={(kind) => {
                // Being told the better move, and taking back to play it, is help like a hint.
                if (kind === 'feedback') countHelp(game.info);
                setHelper(kind === 'none' ? null : { info: game.info, kind, color: perspective });
              }}
            />
          )}
          {aidsLive && (
            <div className="game-actions">
              <button
                type="button"
                className={`aid-danger-toggle${aids.dangerOn ? ' active' : ''}`}
                title={strings.aidDangerHint}
                aria-pressed={aids.dangerOn}
                onClick={aids.toggleDanger}
              >
                {strings.aidDanger}
              </button>
            </div>
          )}
          <div className="game-actions">
            <button type="button" className="focus-enter" title={strings.focusEnterHint} onClick={toggleFocus}>
              {strings.focusEnter}
            </button>
            <button type="button" className="open-keys" onClick={() => setKeysOpen(true)}>
              {strings.shortcutsOpen}
            </button>
          </div>
          <h3>{strings.gameToolsKeep}</h3>
          <div className="game-actions">
            {mayStoreGame && !inBattle && (
              <button
                type="button"
                className="save-game"
                disabled={busy}
                onClick={() => setSaveName(strings.defaultSaveName(localName(game.info), formatDateTime(new Date())))}
              >
                {strings.saveGame}
              </button>
            )}
            {game.snap.analysis && studiedAs(game.info.id) && moveCount > 0 && (
              <button type="button" className="keep-game" onClick={() => void recordGame()}>
                {strings.gameKeep}
              </button>
            )}
            {twoPlayers && (
              <button type="button" className="copy-pgn" onClick={() => void copyPgn()}>
                {strings.copyPgn}
              </button>
            )}
            {game.snap.analysis && twoPlayers && (
              <button type="button" className="copy-fen" onClick={() => void copyFen()}>
                {strings.copyFen}
              </button>
            )}
            <button type="button" className="copy-image" disabled={covered || paused} onClick={() => void copyImage()}>
              {strings.copyImage}
            </button>
            <button
              type="button"
              className="show-start"
              title={strings.gameStartHint}
              disabled={covered}
              onClick={() => void showStart()}
            >
              {strings.gameStart}
            </button>
          </div>
          {saveName !== null && mayStoreGame && (
            <div className="save-row">
              <input
                name="save-name"
                type="text"
                maxLength={80}
                value={saveName}
                aria-label={strings.saveNameLabel}
                onChange={(event) => setSaveName(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === 'Enter') void saveGame(saveName);
                }}
              />
              <button type="button" className="primary save-confirm" onClick={() => void saveGame(saveName)}>
                {strings.saveConfirm}
              </button>
              <button type="button" className="ghost" onClick={() => setSaveName(null)}>
                {strings.cancel}
              </button>
            </div>
          )}
          {solo && game.seed !== undefined && <p className="meta seed">{strings.seedValue(game.seed)}</p>}
        </details>
      )}
      {room && inRoomGame && (
        <RoomChat
          lines={chat}
          disabled={roomDown || (roomOthers.length === 0 && (room.view.watchers.length === 0 || room.view.watching))}
          hidden={!settings.chat}
          onHide={(hidden) => update({ chat: !hidden })}
          onSay={say}
        />
      )}
    </div>
  );

  const pieceInfos = useMemo(() => pieces?.map((entry) => entry.card.info) ?? null, [pieces]);
  /** The card of a piece of the game, from the legend. */
  const openPieceCard = (id: string): void => setPieceModal({ kind: id, color: perspective });

  const tabs = (choices: [Tab, string][]) => (
    <div className="tabs" role="tablist">
      {choices.map(([id, label]) => (
        <button
          key={id}
          type="button"
          role="tab"
          aria-selected={tab === id}
          className={tab === id ? 'active' : ''}
          data-tab={id}
          disabled={id !== 'setup' && !game}
          onClick={() => setTab(id)}
        >
          {label}
        </button>
      ))}
    </div>
  );

  let panel;
  if (nav === 'settings') {
    panel = (
      <SettingsPanel
        settings={settings}
        update={update}
        bots={boot.status === 'ready' ? boot.brains.map((brain) => brain.id) : undefined}
      />
    );
  } else if (nav === 'saves') {
    panel = (
      <SavesPanel
        saves={saves}
        current={game?.mode === 'solo' && !gameOver ? null : unfinished}
        disabled={busy || !ready}
        onLoad={(file) => void loadSave(file)}
        onResume={(file) => void resumeRoom(file)}
        onDelete={(file) => void deleteSave(file)}
        onImport={openImport}
      />
    );
  } else if (nav === 'online') {
    if (!room) {
      panel = ready ? (
        <OnlineLobby
          variants={boot.variants}
          modes={boot.modes}
          boards={boot.boards}
          brains={boot.brains}
          settings={settings}
          update={update}
          pieces={pieceInfos}
          prepare={prepare}
          updatePrepare={updatePrepare}
          busy={lobbyBusy}
          onCreate={() => void createRoom()}
          onJoin={(code, watch) => void joinRoom(code, watch)}
        />
      ) : null;
    } else {
      const shownTab = tab === 'pieces' && game ? 'pieces' : 'moves';
      const header = (
        <RoomHeader
          room={room}
          playing={room.view.playing && !gameOver}
          busy={busy}
          invite={
            waitingRoom !== null && (
              <InviteFriends
                state={ladder}
                code={waitingRoom}
                variant={catalogVariants.some((entry) => entry.id === room.view.variant.id) ? room.view.variant.id : ''}
                act={actDuel}
              />
            )
          }
          onReconnect={() => void reconnect()}
          onStart={() => void askRoom({ type: 'StartRoom' })}
          onRemove={(color) => void askRoom({ type: 'RemoveGuest', color })}
        />
      );
      const watchers = !room.closed && !room.match && (
        <Watchers
          room={room.view}
          code={room.code}
          hosting={room.role === 'host'}
          hides={
            game
              ? secret && !gameOver
              : room.view.variant.fog ||
                room.view.variant.ambush ||
                (room.view.variant.facedown && !room.view.variant.covered)
          }
          colors={game?.snap.players.map((player) => player.color) ?? []}
          busy={busy || room.connection !== 'open'}
          onShow={(shown) => void askSeat({ type: 'ShowWatchers', shown })}
          onFrom={(color) => void watchFrom(color)}
          onRemove={(id) => void askRoom({ type: 'RemoveWatcher', id })}
        />
      );
      panel =
        drafting && room.view.watching ? (
          <>
            {header}
            {watchers}
            <p className="hint">{strings.watchDraft}</p>
          </>
        ) : drafting ? (
          <>
            {header}
            {watchers}
            <RoomDraft
              room={room}
              library={pieceInfos}
              prepare={prepare}
              updatePrepare={updatePrepare}
              busy={busy || room.connection !== 'open'}
              onBan={(piece) => void roomDraftStep({ type: 'RoomBan', ...(piece ? { piece } : {}) })}
              onBring={(army) => void roomDraftStep({ type: 'BringArmy', army })}
            />
          </>
        ) : (
          <>
            {header}
            {watchers}
            {awaitsFirst && <CallOff onCallOff={() => void online({ type: 'call-off' })} />}
            {unratedWhy && <LadderOff why={unratedWhy} busy={busy} onAgain={() => void findNext()} />}
            {result && (
              <LadderResult
                game={result}
                sure={(ladder?.standings[result.ladder]?.rd ?? Infinity) <= PROVISIONAL_RD}
                blocked={ladder?.blocked.some((entry) => entry.player === result.opponent.player) ?? false}
                busy={busy}
                onAgain={() => void findNext()}
                onBlock={() =>
                  void runLadder({
                    type: 'block',
                    player: result.opponent.player,
                    name: result.opponent.name,
                    blocked: true,
                  })
                }
              />
            )}
            {room.view.watching && room.view.free > 0 && (!game || gameOver) && (
              <button
                type="button"
                className="primary take-seat"
                disabled={busy || room.connection !== 'open'}
                onClick={() => void sitDown()}
              >
                {strings.watchSitDown}
              </button>
            )}
            {tabs([
              ['moves', strings.tabMoves],
              ['pieces', tabPieces],
            ])}
            {shownTab === 'pieces' && game ? (
              <Legend info={game.info} perspective={perspective} onOpenPiece={openPieceCard} />
            ) : (
              gamePanel
            )}
          </>
        );
    }
  } else {
    const setupForm =
      ready && draft ? (
        pieceInfos ? (
          <Draft
            rules={draft.ground.rules}
            board={draft.ground.board}
            library={pieceInfos}
            sides={draft.sides}
            each={draft.each}
            armies={draft.armies}
            askBot={(bans) => askBan(draft, bans)}
            busy={busy}
            onStart={(bans, armies) =>
              void startGame(
                draft.seed,
                draft.seats,
                preparation(
                  { ...prepare, kind: armies.length > 0 ? 'army' : 'usual' },
                  { bans, armies, map: mapOf(settings.mode) },
                ),
              )
            }
            onCancel={() => setDraft(null)}
          />
        ) : (
          <p className="hint">{strings.prepareLoading}</p>
        )
      ) : (
        ready && (
          <>
            <SetupForm
              variants={boot.variants}
              modes={boot.modes}
              boards={boot.boards}
              brains={boot.brains}
              pieces={pieceInfos}
              settings={settings}
              update={update}
              progress={progress}
              prepare={prepare}
              updatePrepare={updatePrepare}
              step={setupStep}
              setStep={setSetupStep}
              seedText={seedText}
              setSeedText={setSeedText}
              disabled={busy}
              onStart={() => void startSolo()}
            />
            <button type="button" className="link open-import" onClick={openImport}>
              {strings.menuImport}
            </button>
          </>
        )
      );
    const shownTab = tab !== 'setup' && game ? tab : 'setup';
    panel = !game ? (
      <>
        <h2 className="panel-title">{strings.navNames.play}</h2>
        {setupForm}
      </>
    ) : (
      <>
        {tabs([
          ['setup', strings.tabNewGame],
          ['moves', strings.tabMoves],
          ['pieces', tabPieces],
        ])}
        {shownTab === 'setup' && setupForm}
        {shownTab === 'moves' && gamePanel}
        {shownTab === 'pieces' && <Legend info={game.info} perspective={perspective} onOpenPiece={openPieceCard} />}
      </>
    );
  }

  // Cờ Tam Quốc names its players by kingdom; read by colorName while the page renders.
  setNaming(namingOf(game?.info));

  return (
    <div
      className={`app${wide ? ' wide' : ''}`}
      data-focus={focused ? '' : undefined}
      data-blindfold={settings.blindfold ? settings.blindLevel : undefined}
      data-native={settings.nativeBoards ? '' : undefined}
      data-traditional={settings.traditional ? '' : undefined}
      data-board-theme={settings.boardTheme}
      data-pieces={settings.pieceSet}
      data-letters={settings.letterWeight}
      data-hint-colour={settings.hintColour}
      data-naming={namingOf(game?.info)}
      style={{ '--piece-scale': settings.pieceSize / 100 } as CSSProperties}
    >
      {/* Shading of the standard pieces, shared by every piece on the page. */}
      <svg className="svg-defs" aria-hidden="true" focusable="false">
        <defs>
          <linearGradient id="piece-white" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor="#ffffff" />
            <stop offset="1" stopColor="#d9d7d2" />
          </linearGradient>
          <linearGradient id="piece-black" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor="#66625e" />
            <stop offset="1" stopColor="#2c2a28" />
          </linearGradient>
        </defs>
      </svg>
      <Rail
        here={boardHere ? 'board' : nav}
        table={game ? 'board' : room ? 'room' : null}
        news={{ challenges, searching: Boolean(ladder?.search) }}
        onOpen={openNav}
        onBoard={showBoard}
      >
        {!wholeScreen && (
          <div className="rail-bottom">
            <button
              type="button"
              className="rail-window"
              title={strings.railCoverTitle}
              aria-label={settings.windowMode === 'windowed' ? strings.railCover : strings.railWindow}
              onClick={switchScreen}
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path
                  d={
                    settings.windowMode === 'windowed'
                      ? 'M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5'
                      : 'M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5'
                  }
                />
              </svg>
            </button>
            <LanguageSwitch value={settings.language} onChange={(language) => update({ language })} />
          </div>
        )}
      </Rail>

      {wide && (
        <main className={`page${nav === 'home' ? ' home' : ''}`} data-page={nav}>
          {!ready ? (
            <p className="status page-status" aria-live="polite">
              {status}
            </p>
          ) : nav === 'home' ? (
            <MainMenu
              welcome={
                settings.welcomed || progress.totals.win + progress.totals.loss + progress.totals.draw > 0
                  ? null
                  : (answer) => {
                      update({ welcomed: true, ...(answer === null ? {} : WELCOME_LEVELS[answer]) });
                      if (answer !== null) openNav(answer === 'new' ? 'lessons' : 'play');
                    }
              }
              gameName={game ? localName(game.info) : null}
              unfinished={unfinished}
              onContinue={showBoard}
              onResume={(file) => void loadSave(file)}
              onOpen={openNav}
              onQuit={quit}
            />
          ) : isGroup(nav) ? (
            <GroupPage group={nav} onOpen={openNav} />
          ) : nav === 'quest' ? (
            <QuestPage
              pieces={pieces}
              disabled={busy}
              settings={settings}
              onFeats={noteFeats}
              onFight={fightQuest}
              onOpenPiece={openPiece}
            />
          ) : nav === 'lessons' ? (
            <LessonsPage settings={settings} progress={progress} record={record} onPlay={playVariant} />
          ) : nav === 'puzzles' ? (
            <PuzzlePage settings={settings} progress={progress} record={record} />
          ) : nav === 'study' ? (
            openings.length === 0 ? (
              <p className="hint">{strings.studyLoading}</p>
            ) : (
              <StudyPage
                openings={openings}
                settings={settings}
                update={update}
                progress={progress}
                record={record}
                onPlay={({ variant, line, fen }, human) =>
                  void importGame(openingPgn(variant, line, fen), human, variant)
                }
              />
            )
          ) : nav === 'practice' ? (
            <PracticePage
              progress={progress}
              record={record}
              sound={settings.sound}
              disabled={busy}
              onDrill={(chosen) => void startDrill(chosen)}
            />
          ) : nav === 'ladder' ? (
            <LadderPage
              state={ladder}
              settings={settings}
              update={update}
              match={match}
              inRoom={room !== null}
              notice={ladderNotice}
              run={runLadder}
              onGame={() => setNav('online')}
            />
          ) : nav === 'stats' ? (
            <StatsPage
              progress={progress}
              record={record}
              copy={copyText}
              disabled={busy}
              onOpen={(played) => void importGame(played.pgn ?? '', played.color as Color)}
            />
          ) : nav === 'library' ? (
            <Library
              pieces={pieces}
              traits={traits}
              variants={boot.variants}
              open={libraryPiece}
              onOpen={setLibraryPiece}
            />
          ) : nav === 'guide' ? (
            <Guide variants={boot.variants} pieces={pieces} onOpenPiece={openPiece} onPlay={playVariant} />
          ) : (
            <div className="page-panel" data-panel={nav}>
              {panel}
              {notice && !shownError && <p className="notice">{notice}</p>}
            </div>
          )}
          {shownError && (
            <p className="error" role="alert">
              {strings.errorPrefix}: {shownError}
            </p>
          )}
        </main>
      )}
      <main className="stage" hidden={wide}>
        <div className="board-column" style={columnStyle}>
          {game && view ? (
            <>
              {others.length > 0 ? (
                <div className={`player-row${seats ? ' tables' : ''}`}>{others.map(rowBar)}</div>
              ) : (
                topPlayer && (
                  <PlayerBar
                    player={topPlayer}
                    color={top}
                    shared={shared}
                    clock={clockShown.clock}
                    elapsed={clockShown.elapsed}
                    toMove={view.to_move === top}
                    over={gameOver}
                    material={materialOf(top)}
                    checks={checksOf(top)}
                    points={pointsOf(top)}
                    pointsTitle={pointsTitle(game.info)}
                    count={countOf(top)}
                    hand={handFor(top)}
                    said={saidBy(top)}
                  />
                )
              )}
              <div
                className={`board-frame${settings.coordinates ? '' : ' no-coords'}${settings.showLegal ? '' : ' no-legal'}${placingDuck ? ' placing-duck' : ''}`}
                ref={boardFrame}
              >
                <Board
                  info={game.info}
                  view={boardView ?? view}
                  selected={reviewing ? null : selected}
                  targets={reviewing ? [] : targets}
                  interactive={sandboxOpen ? canAct : review === null && (canMove || canPremove)}
                  onSelect={onSelect}
                  onPress={onPress}
                  onDrop={onDrop}
                  promotion={reviewing ? null : promotion}
                  onPromote={submit}
                  onCancelPromotion={() => setPromotion(null)}
                  onReselect={(square) => {
                    setPromotion(null);
                    setSelected(square);
                  }}
                  orientation={orientation}
                  arrows={arrows}
                  highlights={shownHighlights}
                  hint={boardHint}
                  hintOthers={sandboxOpen || reviewing ? undefined : hint?.others}
                  premoves={reviewing || sandboxOpen ? NO_PREMOVES : premoves}
                  flights={flights}
                  flash={flash}
                  aids={boardAids}
                  onMark={onMark}
                  onClearMarks={clearMarks}
                  tips={settings.tileTips && !covered}
                  onLongPress={(square) => {
                    const cell = boardView ? cellAt(boardView, square) : null;
                    if (cell?.type === 'Piece' && !covered)
                      setPieceModal({ kind: cell.kind, color: cell.color, square });
                  }}
                  onHover={(square) => {
                    // A target of the piece picked up: what the move would show (roadmap 64).
                    aids.pointAt(
                      square && selected && active && canAct
                        ? (movesBetween(active.legal_moves, selected, square)[0] ?? null)
                        : null,
                    );
                    if (!square || !boardView) return;
                    const cell = cellAt(boardView, square);
                    if (cell.type !== 'Piece') {
                      // An empty square with a tile or a portal: that is what is told of.
                      if (groundAt(square).length === 0) return;
                      setInspected(null);
                      setPointed(square);
                      return;
                    }
                    setPointed(square);
                    const same =
                      inspected?.kind === cell.kind &&
                      inspected.color === cell.color &&
                      inspected.square !== undefined &&
                      sameSquare(inspected.square, square);
                    if (!same) setInspected({ kind: cell.kind, color: cell.color, square });
                  }}
                />
                {settings.fanfare && view && !covered && !sandboxOpen && review === null && (
                  <Fanfare
                    check={view.in_check && !gameOver ? view.ply : null}
                    won={
                      game.justEnded &&
                      !neutral &&
                      view.outcome?.type === 'Win' &&
                      sameSide(game.info, view.outcome.winner, perspective)
                    }
                  />
                )}
                {paused && (
                  <div className="pause-cover" data-paused="">
                    <h2>{strings.pausedTitle}</h2>
                    <p>{strings.pausedHint}</p>
                    <button
                      type="button"
                      className="primary big resume-game"
                      disabled={busy}
                      onClick={() => void send({ type: 'Pause', paused: false })}
                    >
                      {strings.resume}
                    </button>
                  </div>
                )}
                {score !== undefined && <EvalBar score={score} bottom={orientation} />}
                {obstacle && (
                  <p className="board-toast" role="status" data-obstacle="">
                    {obstacle.text}
                  </p>
                )}
                {endDialog && view.outcome && (
                  <div className="end-dialog" role="dialog" aria-label={strings.gameOverTitle}>
                    <button
                      type="button"
                      className="ghost end-close"
                      title={strings.closeDialog}
                      aria-label={strings.closeDialog}
                      onClick={() => setEndDialog(false)}
                    >
                      ×
                    </button>
                    <h2>{strings.gameOverTitle}</h2>
                    <p className="end-score">{resultScore(view.outcome, game.info)}</p>
                    <p className="end-text">
                      {neutral
                        ? sharedOutcomeText(view.outcome, game.info)
                        : outcomeText(view.outcome, view.perspective, game?.info)}
                    </p>
                    {seriesNote && <p className="end-text end-series">{seriesNote}</p>}
                    {result && (
                      <p className="end-news end-rating">
                        {strings.ladderRated(
                          result.before,
                          result.after,
                          (ladder?.standings[result.ladder]?.rd ?? Infinity) <= PROVISIONAL_RD,
                        )}
                      </p>
                    )}
                    {unratedWhy && <p className="end-news">{strings.ladderOff[unratedWhy]}</p>}
                    {news.map((line) => (
                      <p key={line} className="end-news">
                        {line}
                      </p>
                    ))}
                    <div className="end-actions">
                      {inBattle && (
                        <button type="button" className="primary end-quest" onClick={backToRun}>
                          {strings.questBackToRun2}
                        </button>
                      )}
                      {solo && !nextGame && asked?.info === game.info && (
                        <button
                          type="button"
                          className="primary end-again"
                          disabled={busy}
                          onClick={() => void playAgain(false)}
                        >
                          {practising ? strings.drillAgain : strings.playAgain}
                        </button>
                      )}
                      {solo &&
                        !nextGame &&
                        asked?.info === game.info &&
                        twoPlayers &&
                        !shared &&
                        !watching &&
                        !practising && (
                          <button
                            type="button"
                            className="end-swap"
                            disabled={busy}
                            onClick={() => void playAgain(true)}
                          >
                            {strings.playAgainSwap}
                          </button>
                        )}
                      {practising && (
                        <button type="button" className="end-drills" onClick={() => setNav('practice')}>
                          {strings.drillList}
                        </button>
                      )}
                      {solo && !nextGame && !practising && !inBattle && (
                        <button
                          type="button"
                          className="end-new"
                          onClick={() => {
                            setEndDialog(false);
                            setNav('play');
                            setTab('setup');
                          }}
                        >
                          {strings.newGame}
                        </button>
                      )}
                      {(result || unratedWhy) && (
                        <button
                          type="button"
                          className="primary end-next"
                          disabled={busy}
                          onClick={() => void findNext()}
                        >
                          {strings.ladderAgain}
                        </button>
                      )}
                      {(nextGame || (seated && roomFull && !roomMe?.rematch)) && (
                        <button
                          type="button"
                          className="primary end-rematch"
                          disabled={busy}
                          onClick={() => {
                            setEndDialog(false);
                            void send({ type: 'Rematch' });
                          }}
                        >
                          {rematchLabel(series)}
                        </button>
                      )}
                      <button
                        type="button"
                        className="end-review"
                        onClick={() => {
                          setEndDialog(false);
                          void goTo(0);
                        }}
                      >
                        {strings.reviewGame}
                      </button>
                      {game.snap.analysis && (
                        <button
                          type="button"
                          className="end-analyze"
                          onClick={() => {
                            setEndDialog(false);
                            void runAnalysis();
                          }}
                        >
                          {strings.analyze}
                        </button>
                      )}
                    </div>
                  </div>
                )}
              </div>
              {near.length > 0 && <div className="player-row tables">{near.map(rowBar)}</div>}
              {bottomPlayer && near.length === 0 && (
                <PlayerBar
                  player={bottomPlayer}
                  color={orientation}
                  shared={shared}
                  clock={clockShown.clock}
                  elapsed={clockShown.elapsed}
                  toMove={view.to_move === orientation}
                  over={gameOver}
                  out={view.out.includes(orientation)}
                  material={materialOf(orientation)}
                  checks={checksOf(orientation)}
                  points={pointsOf(orientation)}
                  pointsTitle={pointsTitle(game.info)}
                  count={countOf(orientation)}
                  hand={handFor(orientation)}
                  said={saidBy(orientation)}
                  title={ownArmy(bottomPlayer)}
                />
              )}
            </>
          ) : (
            <div className="board-frame">
              <div className="board-placeholder" aria-hidden="true">
                {Array.from({ length: 64 }, (_, index) => (
                  <span key={index} className={(Math.floor(index / 8) + index) % 2 === 0 ? 'light' : 'dark'} />
                ))}
              </div>
              {waitingForGuest && (
                <div className="placeholder-note">
                  <span>{strings.statusWaitingGuest}</span>
                </div>
              )}
            </div>
          )}
        </div>
      </main>

      {/* The panel shows once: on the page while the app is wide, else in this column. */}
      <aside className="panel" hidden={wide}>
        {!wide && (
          <>
            {panel}
            {notice && !shownError && <p className="notice">{notice}</p>}
            {shownError && (
              <p className="error" role="alert">
                {strings.errorPrefix}: {shownError}
              </p>
            )}
          </>
        )}
      </aside>

      {tempo && ready && (
        <TempoDialog
          settings={settings}
          variant={tempo.variant}
          receiver={tempo.receiver}
          count={tempo.count}
          seed={tempo.seed}
          disabled={busy}
          onDone={(moves) => void startTempo(tempo, moves)}
          onClose={() => setTempo(null)}
        />
      )}
      {importOpen && ready && (
        <ImportDialog
          opponent={{
            bot: settings.bot,
            level: boot.brains.find((entry) => entry.id === settings.bot)?.levels
              ? strings.levelName(settings.level).replace(/^\d+ · /, '')
              : '',
          }}
          disabled={busy}
          error={importError}
          onImport={(text, human) => void importGame(text, human)}
          onClose={() => setImportOpen(false)}
        />
      )}
      {held && heldGhost && game && view && (
        <div className="hand-ghost" style={{ left: heldGhost.x, top: heldGhost.y }} aria-hidden="true">
          <PieceIcon info={game.info} kind={held} color={active?.perspective ?? view.perspective} />
        </div>
      )}
      {covered && view && (
        <div
          className="curtain"
          role="dialog"
          aria-label={strings.curtainTitle(colorName(view.to_move))}
          data-curtain={view.to_move}
        >
          <span className={`curtain-chip color-chip ${colorClass(view.to_move)}`} aria-hidden="true" />
          <h2>{strings.curtainTitle(colorName(view.to_move))}</h2>
          <p>{strings.curtainHint}</p>
          <button type="button" className="primary big take-seat" disabled={busy} onClick={() => void openCurtain()}>
            {strings.curtainOpen(colorName(view.to_move))}
          </button>
          {shownError && (
            <p className="error" role="alert">
              {strings.errorPrefix}: {shownError}
            </p>
          )}
        </div>
      )}
      {firstBoard && (
        <div className="modal-backdrop" onClick={() => setFirstBoard(null)}>
          <div
            className="modal start-modal"
            role="dialog"
            aria-label={strings.gameStart}
            onClick={(event) => event.stopPropagation()}
          >
            <button
              type="button"
              className="ghost end-close"
              title={strings.closeDialog}
              aria-label={strings.closeDialog}
              onClick={() => setFirstBoard(null)}
            >
              ×
            </button>
            <h2>{strings.gameStart}</h2>
            <div
              className="editor-board"
              style={{ '--ratio': boardGeometry(firstBoard.info, orientation).aspect } as CSSProperties}
            >
              <Board
                info={firstBoard.info}
                view={firstBoard.view}
                selected={null}
                targets={[]}
                interactive={false}
                orientation={orientation}
                onSelect={() => undefined}
                onPress={() => undefined}
                onDrop={() => undefined}
                promotion={null}
                onPromote={() => undefined}
                onCancelPromotion={() => undefined}
              />
            </div>
          </div>
        </div>
      )}
      <DuelBox
        state={ladder}
        over={duelOver}
        direct={settings.ladderDirect}
        inRoom={room !== null && !room.closed}
        act={actDuel}
        variantName={invitedTo}
        onInvite={(id, accept) => void answerInvite(id, accept)}
        onSeen={() => setDuelOver(null)}
      />
      {earned.length > 0 && (
        <p className="toast" role="status" data-earned={earned.join(' ')}>
          🏆 {strings.achievementEarned(earned.map(strings.achievementName).join(', '))}
        </p>
      )}
      {pieceModal && game && (
        <PieceModal
          info={game.info}
          piece={pieceModal}
          ground={groundUnder(pieceModal)}
          onClose={() => setPieceModal(null)}
        />
      )}
      {focused && (
        <button type="button" className="ghost focus-exit" onClick={() => setFocus(false)}>
          {strings.focusExit}
        </button>
      )}
      {keysOpen && <ShortcutsDialog onClose={() => setKeysOpen(false)} />}
      {gameMenu && !quitAsked && (
        <GameMenu
          mode={settings.windowMode}
          onMode={(mode) => update(inWindowMode(mode))}
          note={
            !game || gameOver
              ? null
              : game.mode !== 'solo'
                ? strings.gameMenuRunning
                : paused
                  ? strings.gameMenuPaused
                  : watching
                    ? null
                    : strings.gameMenuKept
          }
          onSave={
            game && mayStoreGame && !inBattle && !gameOver && moveCount > 0
              ? () => saveGame(strings.defaultSaveName(localName(game.info), formatDateTime(new Date())))
              : undefined
          }
          onContinue={() => closeMenu(true)}
          onSettings={() => {
            closeMenu(false);
            setError(null);
            setNav('settings');
          }}
          onHome={() => {
            closeMenu(false);
            setError(null);
            setNav('home');
          }}
          onQuit={quit}
        />
      )}
      {quitAsked && atStake && (
        <QuitDialog
          why={room?.match ? strings.quitRated : room?.role === 'host' ? strings.quitHosting : strings.quitGuest}
          onStay={() => {
            setQuitAsked(false);
            void windowCommand({ type: 'stay' });
          }}
          onQuit={() =>
            void Promise.race([leaveRoom(), new Promise((resolve) => setTimeout(resolve, FAREWELL_MS))]).finally(
              () => void windowCommand({ type: 'quit' }),
            )
          }
        />
      )}
    </div>
  );
}
