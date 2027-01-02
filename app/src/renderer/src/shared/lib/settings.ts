// Choices the player made last time, kept in the window's local storage.
import { LADDERS, TEMPOS } from '../../../../shared/ladder';
import type { TurnServer } from '../../../../shared/turn';
import { type WindowMode, ZOOMS, isWindowMode } from '../../../../shared/window';
import { COLORS, type SeatBot } from './logic';
import { type Tune, TUNES } from './music';
import { BAN_COUNTS, type PrepareKind } from './prepare';
import { ROOM_TIME_PARTS, TIME_ODDS } from './clocks';
import { FLIGHT_SPEEDS, type FlightSpeed } from '../board/boardOptions';
import { PIECE_SETS, type PieceSet } from '../board/pieceSets';
import type { Language } from '../i18n/strings';
import { STUDY_VARIANTS, type StudyVariant } from './study';

export interface Settings {
  language: Language;
  /** Mode ids of `ListModes` joined by "+" (armies, then rules), or "preset" to play `variant`. */
  mode: string;
  /** A board id of `ListModes`, for the mode. */
  board: string;
  variant: string;
  bot: string;
  level: number;
  /** How many people play at this computer (roadmap 24); the other seats are bots. With nobody the
   * bots play each other and are watched (roadmap 45). */
  people: number;
  /** The seats of several people; one person plays `color`. */
  personSeats: string[];
  /** Seats whose bot is not `bot` at `level`, by colour. */
  seatBots: Record<string, SeatBot>;
  /** "White", "Black" or "Random". */
  color: string;
  /** A time control as `clocks.ts` writes it, or "none". */
  clock: string;
  /** One side of a game of two starts with less time (roadmap 45): one of `TIME_ODDS`. */
  timeOdds: string;
  /** The pieces one side starts without: the id of a `Handicap`, "" for none; and which side. */
  handicap: string;
  handicapBy: 'me' | 'them';
  /** How fast bots play each other. */
  watchSpeed: 'slow' | 'normal' | 'fast';
  /** The tools of the game panel are unfolded (roadmap 62). */
  gameTools: boolean;
  /** Variants that count points are played as a match of two games (roadmap 27). */
  series: boolean;
  playerName: string;
  onlineMode: string;
  onlineBoard: string;
  onlineVariant: string;
  onlineColor: string;
  /** Whose pieces a room is played with (roadmap 28), as in the setup against bots. */
  onlineLineup: PrepareKind;
  /** The guests of a room bring armies of their own (roadmap 31). */
  onlineOwnArmies: boolean;
  /** How many pieces each player of a room bans before a match (roadmap 31). */
  onlineBans: number;
  onlineClock: string;
  onlineSeries: boolean;
  /** Which of the two people of a room gives the other odds in every game (roadmap 46), and what: the id
   * of a `Handicap`, "" for none, and which part of the time is left (`ROOM_TIME_PARTS`). */
  onlineOdds: 'none' | 'me' | 'them';
  onlineHandicap: string;
  onlineTimePart: number;
  /** How many guests a room waits for; the bot of the seats nobody takes. */
  onlineGuests: number;
  onlineBot: string;
  onlineLevel: number;
  /** Rated games (roadmap 42): the kinds of chess and the times looked for, by the ids of
   * shared/ladder.ts. */
  ladderKinds: string[];
  ladderTempos: string[];
  /** Strangers may connect to this computer directly, and so learn its address. */
  ladderDirect: boolean;
  /** The player's own TURN server (roadmap 24); empty when they have none. */
  turnUrl: string;
  turnUser: string;
  turnPassword: string;
  /** Sounds of the game (`sound.ts`). */
  sound: boolean;
  /** Their loudness, 0 to 100. */
  volume: number;
  /** The music behind the game (`music.ts`), and its loudness, 0 to 100, under that of the sounds. */
  music: Tune;
  musicVolume: number;
  /** Pieces slide to their new square, and how fast. */
  animation: boolean;
  flightSpeed: FlightSpeed;
  /** The squares of the last move and of a royal piece in check are coloured. */
  showLastMove: boolean;
  /** The mouse wheel over the board goes through the moves of the game. */
  wheelMoves: boolean;
  /** A word across the board at a check, and confetti at a win (roadmap 65). */
  fanfare: boolean;
  /** The bot says a word now and then. */
  botTalk: boolean;
  /** The card for who opens the game for the first time was answered or put away. */
  welcomed: boolean;
  /** Dots and rings on the squares the selected piece can go to. */
  showLegal: boolean;
  coordinates: boolean;
  /** Moves set up during the opponent's turn, played on the player's turn. */
  premove: boolean;
  /** A promotion picks the most valuable piece without asking. */
  autoPromote: boolean;
  /** A box to type moves in, every move read aloud, every move asked about before it is played
   * (roadmap 45). */
  typeMoves: boolean;
  speakMoves: boolean;
  confirmMoves: boolean;
  /** In the fog (roadmap 64): the enemy pieces gone out of sight stay as ghosts, with the news of
   * each turn; resting the pointer on a target shows what the move would show; a move that leaves a
   * royal piece to be taken is asked about. */
  fogMemory: boolean;
  foresight: boolean;
  guardRoyal: boolean;
  /** The words of the others in a room are shown. */
  chat: boolean;
  /** Resting the pointer on a tile or a portal says what it does. */
  tileTips: boolean;
  /** Several people at this computer in an open game: the board turns to the one who moves. */
  turnBoard: boolean;
  /** The player keeps the pieces in mind: how much the board still shows of them is `blindLevel`. */
  blindfold: boolean;
  /** One of `BLIND_LEVELS` (roadmap 49). */
  blindLevel: BlindLevel;
  /** Xiangqi, janggi and shogi on the boards they come from, not on a chequered one. */
  nativeBoards: boolean;
  /** Moves of xiangqi are written as in Vietnam, P2-5 (roadmap 47). */
  traditional: boolean;
  /** Boards of squares for two are shown in a mirror. */
  mirror: boolean;
  /** The kind of chess the study room shows: one of `STUDY_VARIANTS`. */
  studyVariant: StudyVariant;
  /** One of `BOARD_THEMES`. */
  boardTheme: string;
  /** One of `PIECE_SETS`. */
  pieceSet: PieceSet;
  /** How large the pieces are drawn, in percent (`PIECE_SIZES`). */
  pieceSize: number;
  /** How heavy the letters on the pieces of xiangqi, janggi and shogi are. */
  letterWeight: LetterWeight;
  /** The colour of the arrows that show a suggested move. */
  hintColour: HintColour;
  /** How the window stands on the screen (roadmap 53), and the mode F11 covers the screen with. */
  windowMode: WindowMode;
  coverMode: Exclude<WindowMode, 'windowed'>;
  /** How large the page is drawn, in percent: one of `ZOOMS`. */
  zoom: number;
  /** The task bar says when the player is needed while they look at another window. */
  attention: boolean;
  /** No sound and no music while another window is in front. */
  muteAway: boolean;
}

/** The settings of a window in that mode. */
export function inWindowMode(mode: WindowMode): Partial<Settings> {
  return mode === 'windowed' ? { windowMode: mode } : { windowMode: mode, coverMode: mode };
}

/** Blindfold chess, from the easiest: the pieces without their kind, without their side too, not at all. */
export const BLIND_LEVELS = ['kinds', 'sides', 'all'] as const;
export type BlindLevel = (typeof BLIND_LEVELS)[number];

export const PIECE_SIZES = { least: 70, most: 115, step: 5 } as const;

export const LETTER_WEIGHTS = ['light', 'normal', 'heavy'] as const;
export type LetterWeight = (typeof LETTER_WEIGHTS)[number];

/** The stylesheet has a `[data-hint-colour]` rule for each. */
export const HINT_COLOURS = ['purple', 'green', 'red', 'blue', 'orange'] as const;
export type HintColour = (typeof HINT_COLOURS)[number];

/** The TURN server of the settings, whatever its state. */
export function turnOf(settings: Settings): TurnServer {
  return { url: settings.turnUrl, username: settings.turnUser, credential: settings.turnPassword };
}

/** The colours of the board squares; the stylesheet has a `[data-theme]` rule for each. */
export const BOARD_THEMES = [
  'green',
  'brown',
  'blue',
  'gray',
  'purple',
  'walnut',
  'sea',
  'coral',
  'night',
  'paper',
] as const;

const KEY = 'fog-chess.settings';

export const DEFAULT_SETTINGS: Settings = {
  language: 'vi',
  mode: 'classic',
  board: 'square-8',
  variant: '',
  bot: '',
  level: 4,
  people: 1,
  personSeats: [],
  seatBots: {},
  color: 'White',
  clock: 'none',
  timeOdds: 'even',
  handicap: '',
  handicapBy: 'them',
  watchSpeed: 'normal',
  gameTools: false,
  series: false,
  playerName: '',
  onlineMode: 'preset',
  onlineBoard: 'square-8',
  onlineVariant: '',
  onlineColor: 'Random',
  onlineLineup: 'usual',
  onlineOwnArmies: false,
  onlineBans: 0,
  onlineClock: '10+0',
  onlineSeries: false,
  onlineOdds: 'none',
  onlineHandicap: '',
  onlineTimePart: 1,
  onlineGuests: 1,
  onlineBot: 'alphabeta',
  onlineLevel: 3,
  ladderKinds: ['standard'],
  ladderTempos: ['10+5'],
  ladderDirect: false,
  turnUrl: '',
  turnUser: '',
  turnPassword: '',
  sound: true,
  volume: 100,
  music: 'none',
  musicVolume: 40,
  animation: true,
  flightSpeed: 'normal',
  showLastMove: true,
  wheelMoves: true,
  fanfare: true,
  botTalk: true,
  welcomed: false,
  showLegal: true,
  coordinates: true,
  tileTips: true,
  premove: true,
  autoPromote: false,
  typeMoves: false,
  speakMoves: false,
  confirmMoves: false,
  fogMemory: true,
  foresight: true,
  guardRoyal: true,
  turnBoard: false,
  blindfold: false,
  blindLevel: 'all',
  nativeBoards: true,
  chat: true,
  traditional: true,
  mirror: false,
  studyVariant: 'xiangqi',
  boardTheme: 'green',
  pieceSet: 'classic',
  pieceSize: 100,
  letterWeight: 'normal',
  hintColour: 'purple',
  windowMode: 'windowed',
  coverMode: 'borderless',
  zoom: 100,
  attention: true,
  muteAway: false,
};

/** The seats of a saved setting: what is not a list of colours is ignored. */
function cleanSeats(value: unknown): string[] {
  return Array.isArray(value) ? COLORS.filter((color) => value.includes(color)) : [];
}

function cleanBots(value: unknown): Record<string, SeatBot> {
  const bots: Record<string, SeatBot> = {};
  if (typeof value !== 'object' || value === null) return bots;
  for (const color of COLORS) {
    const seat = (value as Record<string, unknown>)[color] as Partial<SeatBot> | undefined;
    if (typeof seat?.bot === 'string' && typeof seat.level === 'number')
      bots[color] = { bot: seat.bot, level: seat.level };
  }
  return bots;
}

/** A saved number as a whole one from `least` to `most`, or `fallback` for what is none. */
function within(value: number, least: number, most: number, fallback: number): number {
  return Number.isFinite(value) ? Math.min(most, Math.max(least, Math.round(value))) : fallback;
}

/** The saved settings over the defaults; anything unreadable is ignored. */
export function loadSettings(): Settings {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return { ...DEFAULT_SETTINGS };
    const saved = JSON.parse(raw) as Partial<Settings>;
    const merged = { ...DEFAULT_SETTINGS };
    for (const key of Object.keys(DEFAULT_SETTINGS) as (keyof Settings)[]) {
      if (typeof saved[key] === typeof DEFAULT_SETTINGS[key]) (merged as Record<string, unknown>)[key] = saved[key];
    }
    merged.personSeats = cleanSeats(merged.personSeats);
    merged.seatBots = cleanBots(merged.seatBots);
    merged.ladderKinds = LADDERS.map((entry) => entry.id).filter((id) => merged.ladderKinds.includes(id));
    merged.ladderTempos = TEMPOS.map((entry) => entry.id).filter((id) => merged.ladderTempos.includes(id));
    if (merged.onlineLineup !== 'army' && merged.onlineLineup !== 'position') merged.onlineLineup = 'usual';
    if (!(BAN_COUNTS as readonly number[]).includes(merged.onlineBans)) merged.onlineBans = 0;
    if (!(TIME_ODDS as readonly string[]).includes(merged.timeOdds)) merged.timeOdds = DEFAULT_SETTINGS.timeOdds;
    if (merged.handicapBy !== 'me') merged.handicapBy = 'them';
    if (merged.onlineOdds !== 'me' && merged.onlineOdds !== 'them') merged.onlineOdds = 'none';
    if (!ROOM_TIME_PARTS.includes(merged.onlineTimePart)) merged.onlineTimePart = 1;
    if (merged.watchSpeed !== 'slow' && merged.watchSpeed !== 'fast') merged.watchSpeed = 'normal';
    if (!(PIECE_SETS as readonly string[]).includes(merged.pieceSet)) merged.pieceSet = DEFAULT_SETTINGS.pieceSet;
    if (merged.language !== 'vi' && merged.language !== 'en') merged.language = 'vi';
    if (!(STUDY_VARIANTS as readonly string[]).includes(merged.studyVariant))
      merged.studyVariant = DEFAULT_SETTINGS.studyVariant;
    if (!(BOARD_THEMES as readonly string[]).includes(merged.boardTheme))
      merged.boardTheme = DEFAULT_SETTINGS.boardTheme;
    if (!(TUNES as readonly string[]).includes(merged.music)) merged.music = DEFAULT_SETTINGS.music;
    if (!(FLIGHT_SPEEDS as readonly string[]).includes(merged.flightSpeed))
      merged.flightSpeed = DEFAULT_SETTINGS.flightSpeed;
    if (!(BLIND_LEVELS as readonly string[]).includes(merged.blindLevel))
      merged.blindLevel = DEFAULT_SETTINGS.blindLevel;
    if (!(LETTER_WEIGHTS as readonly string[]).includes(merged.letterWeight))
      merged.letterWeight = DEFAULT_SETTINGS.letterWeight;
    if (!(HINT_COLOURS as readonly string[]).includes(merged.hintColour))
      merged.hintColour = DEFAULT_SETTINGS.hintColour;
    if (!isWindowMode(merged.windowMode)) merged.windowMode = DEFAULT_SETTINGS.windowMode;
    if (merged.coverMode !== 'fullscreen') merged.coverMode = 'borderless';
    if (!(ZOOMS as readonly number[]).includes(merged.zoom)) merged.zoom = DEFAULT_SETTINGS.zoom;
    merged.volume = within(merged.volume, 0, 100, DEFAULT_SETTINGS.volume);
    merged.musicVolume = within(merged.musicVolume, 0, 100, DEFAULT_SETTINGS.musicVolume);
    merged.pieceSize = within(merged.pieceSize, PIECE_SIZES.least, PIECE_SIZES.most, DEFAULT_SETTINGS.pieceSize);
    return merged;
  } catch {
    return { ...DEFAULT_SETTINGS };
  }
}

export function saveSettings(settings: Settings): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(settings));
  } catch {
    // Storage full or disabled: the settings are simply not remembered.
  }
}
