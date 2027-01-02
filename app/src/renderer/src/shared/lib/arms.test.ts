// Combined arms on screen (roadmap 23, Cờ Tư Lệnh): what is carried, who goes, and the rules in words.
// Roadmap 25: two pieces that go together, and points.
import { describe, expect, it } from 'vitest';
import type {
  Move,
  MoveRecord,
  PieceInfo,
  PlayerView,
  RuleInfo,
  Snapshot,
  Square,
  VariantInfo,
  ViewCell,
} from '../../../../shared/protocol/index';
import {
  carriedAt,
  deployable,
  flightsBetween,
  groupRules,
  hasCombinedArms,
  kindNames,
  leapReach,
  materialDiff,
  moveLines,
  moveName,
  movesBetween,
  movesFrom,
  outcomeText,
  pickMove,
  pieceTitle,
  pieceTraits,
  pointsBadge,
  premoveView,
  riverAbove,
  ruleLine,
  soundFor,
  specialRuleLines,
  turnsToPoints,
  unitKinds,
  unitOptions,
  unitOptionText,
} from './logic';
import { setLanguage, strings } from '../i18n/strings';

const sq = (name: string): Square => ({ file: name.charCodeAt(0) - 97, rank: Number(name.slice(1)) - 1 });
const rule = (changes: Partial<RuleInfo> = {}): RuleInfo => ({
  kind: 'slide',
  vectors: [
    [1, 0],
    [-1, 0],
    [0, 1],
    [0, -1],
  ],
  mode: 'both',
  max: 2,
  min: 1,
  only_unmoved: false,
  lame: false,
  royal_only: false,
  same_color: false,
  from_zone: '',
  to_zone: '',
  multi: false,
  targets: [],
  blocked_by: [],
  shuns: [],
  ...changes,
});

function piece(id: string, name: string, symbol: string, changes: Partial<PieceInfo> = {}): PieceInfo {
  // Only the fields these tests read differ from a plain piece.
  return {
    id,
    name,
    name_en: id,
    symbol,
    glyph: '',
    family: 'commander',
    icon: id,
    value: 100,
    royal: false,
    tags: [],
    moves: [],
    promotes_to: [],
    promotes_in: '',
    castling: false,
    en_passant: false,
    detect: 1,
    steps: 1,
    explodes: 0,
    shields: 0,
    guards: 0,
    sight: 0,
    becomes: '',
    promotes_on_capture: '',
    leaves: '',
    leaves_tile: '',
    grants: '',
    carries: 0,
    carries_tags: [],
    flak: [0, 0],
    airborne: false,
    hero: '',
    ...changes,
  } as PieceInfo;
}

const PIECES = [
  piece('commander', 'Tư lệnh', 'C', { royal: true, value: 0, tags: ['land', 'foot', 'commander'] }),
  piece('infantry', 'Bộ binh', 'I', {
    hero: 'infantry_hero',
    tags: ['land', 'foot'],
    moves: [rule({ max: 1, remote: 'when_barred' })],
  }),
  piece('infantry_hero', 'Bộ binh anh hùng', 'J', { value: 200, tags: ['land', 'foot'] }),
  piece('tank', 'Xe tăng', 'T', { value: 200, tags: ['land', 'tank'], carries: 1, carries_tags: ['foot'] }),
  piece('air_force', 'Không quân', 'F', {
    value: 400,
    tags: ['aircraft'],
    airborne: true,
    carries: 1,
    carries_tags: ['foot', 'tank'],
  }),
  piece('navy', 'Hải quân', 'N', {
    value: 800,
    tags: ['ship'],
    carries: 2,
    carries_tags: ['foot', 'tank', 'aircraft'],
    flak: [1, 0],
  }),
  piece('missile', 'Tên lửa', 'S', { value: 200, flak: [2, 1] }),
];

const info = (changes: Partial<VariantInfo> = {}): VariantInfo =>
  ({
    id: 'commander-chess',
    name: 'Cờ Tư Lệnh',
    name_en: 'Commander Chess',
    width: 4,
    height: 4,
    players: 2,
    geometry: 'square',
    fog: false,
    win: 'capture_royal',
    max_hidden: 0,
    moves_per_turn: 1,
    moves_by_side: [],
    promotes_on_entry: false,
    pass: false,
    bikjang: false,
    bare_king: false,
    blocked_pair: [],
    facedown: false,
    progressive: 0,
    checks_to_win: 0,
    counting: 0,
    repetition: 3,
    lineups: [],
    pieces: PIECES,
    tiles: [],
    portals: [],
    zones: [],
    events: [],
    losses: [['navy'], ['infantry', 'infantry_hero', 'tank']],
    ...changes,
  }) as unknown as VariantInfo;

const own = (kind: string): ViewCell => ({ type: 'Piece', color: 'White', kind, hidden: false });
const enemy = (kind: string): ViewCell => ({ type: 'Piece', color: 'Black', kind, hidden: false });

/** A 4x4 view with the given pieces; everything else is empty. */
function view(pieces: Record<string, ViewCell>, changes: Partial<PlayerView> = {}): PlayerView {
  const cells: ViewCell[] = Array.from({ length: 16 }, () => ({ type: 'Empty' }));
  for (const [name, cell] of Object.entries(pieces)) cells[sq(name).rank * 4 + sq(name).file] = cell;
  return {
    variant: 'commander-chess',
    width: 4,
    height: 4,
    perspective: 'White',
    to_move: 'White',
    ply: 4,
    cells,
    tiles: Array.from({ length: 16 }, () => 0),
    in_check: false,
    legal_moves: [],
    facing: false,
    lost: [],
    out: [],
    checks: [],
    hand: [],
    promoted: [],
    carried: [],
    points: [],
    ...changes,
  } as unknown as PlayerView;
}

const mv = (from: string, to: string, unit?: string, action?: string): Move => ({
  from: sq(from),
  to: sq(to),
  ...(unit ? { unit } : {}),
  ...(action ? { action } : {}),
});

describe('moves of combined arms', () => {
  it('writes the piece that goes and the shot as the host does', () => {
    expect(moveName(mv('b4', 'c3', 'air_force', 'fire'))).toBe('b4c3@air_force*fire');
    expect(moveName(mv('b4', 'c3', 'tank'))).toBe('b4c3@tank');
    expect(moveName(mv('b4', 'c3'))).toBe('b4c3');
  });

  it('plays a shot like a move, but leaves the other actions out', () => {
    const moves = [
      mv('a1', 'a2'),
      mv('a1', 'b1', undefined, 'fire'),
      mv('a1', 'a1', undefined, 'stop'),
      mv('b2', 'b3'),
    ];
    expect(movesFrom(moves, sq('a1')).map(moveName)).toEqual(['a1a2', 'a1b1*fire']);
    expect(movesBetween(moves, sq('a1'), sq('b1')).map(moveName)).toEqual(['a1b1*fire']);
    expect(movesBetween(moves, sq('a1'), sq('a1'))).toEqual([]);
  });

  it('plays a move set up ahead with the whole square, and goes there rather than fire', () => {
    const moves = [
      mv('a1', 'a2', 'navy', 'fire'),
      mv('a1', 'a2', 'tank'),
      mv('a1', 'a2', undefined, 'fire'),
      mv('a1', 'a2'),
    ];
    expect(moveName(pickMove(moves, sq('a1'), sq('a2'), info())!)).toBe('a1a2');
    expect(moveName(pickMove(moves.slice(0, 2), sq('a1'), sq('a2'), info())!)).toBe('a1a2@tank');
    // Two pieces rather than one, when not everything can go.
    const some = [...moves.slice(0, 2), mv('a1', 'a2', 'air_force+tank')];
    expect(moveName(pickMove(some, sq('a1'), sq('a2'), info())!)).toBe('a1a2@air_force+tank');
  });
});

describe('the pieces on one square', () => {
  const loaded = (): PlayerView =>
    view({ a1: own('navy'), b2: enemy('infantry') }, { carried: [{ square: sq('a1'), pieces: ['infantry', 'tank'] }] });

  it('names what a carrier carries, and nothing elsewhere', () => {
    expect(carriedAt(loaded(), sq('a1'))).toEqual(['infantry', 'tank']);
    expect(carriedAt(loaded(), sq('b2'))).toEqual([]);
    expect(kindNames(info(), ['infantry', 'tank'])).toBe('Bộ binh và Xe tăng');
  });

  it('puts each choice into words', () => {
    const board = loaded();
    const choices = [
      mv('a1', 'b2'),
      mv('a1', 'b2', 'navy', 'fire'),
      mv('a1', 'b2', 'tank'),
      mv('a1', 'b2', 'tank+infantry'),
    ];
    const options = unitOptions(board, choices);
    expect(options.map(({ kind, cargo, stays, fire }) => ({ kind, cargo, stays, fire }))).toEqual([
      { kind: 'navy', cargo: ['infantry', 'tank'], stays: [], fire: false },
      { kind: 'navy', cargo: [], stays: ['infantry', 'tank'], fire: true },
      { kind: 'tank', cargo: [], stays: ['navy', 'infantry'], fire: false },
      { kind: 'tank', cargo: ['infantry'], stays: ['navy'], fire: false },
    ]);
    expect(options.map((option) => unitOptionText(info(), board, option))).toEqual([
      `${strings.unitAll('Hải quân, Bộ binh và Xe tăng')}: ${strings.unitTakes}`,
      `${strings.unitOnly('Hải quân')}: ${strings.unitFires}`,
      `${strings.unitOnly('Xe tăng')}: ${strings.unitTakes}`,
      `${strings.unitSome('Xe tăng và Bộ binh')}: ${strings.unitTakes}`,
    ]);
    expect(unitKinds(choices[0])).toEqual([]);
    expect(unitKinds(choices[3])).toEqual(['tank', 'infantry']);
  });

  it('says when a piece joins another one, and when an aircraft bombs and comes back', () => {
    const board = view({ a1: own('infantry'), a2: own('tank'), b1: own('air_force'), c1: enemy('tank') });
    const text = (move: Move): string => unitOptionText(info(), board, unitOptions(board, [move])[0]);
    expect(text(mv('a1', 'a2'))).toBe(`Bộ binh: ${strings.unitBoards('Xe tăng')}`);
    expect(text(mv('b1', 'c1', undefined, 'fire'))).toBe(`Không quân: ${strings.unitBombs}`);
    expect(text(mv('b1', 'b2'))).toBe('Không quân');
  });

  it('says that a guest changes places with a piece, which it never boards', () => {
    // A Trickster of the magic pieces among the troops (roadmap 40).
    const guest = piece('trickster', 'Kẻ tráo trở', 'R', { family: 'arcane', moves: [rule({ kind: 'swap', max: 0 })] });
    const both = info({ pieces: [...info().pieces, guest] });
    const board = view({ a1: own('trickster'), a2: own('tank') });
    expect(unitOptionText(both, board, unitOptions(board, [mv('a1', 'a2')])[0])).toBe(
      `Kẻ tráo trở: ${strings.unitSwaps('Xe tăng')}`,
    );
  });

  it('names who may still leave a square in a turn going on', () => {
    const board = view(
      { a1: own('navy') },
      {
        carried: [{ square: sq('a1'), pieces: ['infantry', 'tank'] }],
        legal_moves: [mv('a1', 'b1', 'infantry'), mv('a1', 'a2', 'navy'), mv('a1', 'a1', undefined, 'stop')],
        continuation: {
          square: sq('a1'),
          moves_left: 2,
          may_stop: true,
          chain: false,
          any_piece: false,
          struck: [],
          deploy: true,
          spent: ['tank'],
        },
      },
    );
    expect(deployable(board)).toEqual(['navy', 'infantry']);
    expect(deployable(loaded())).toEqual([]);
    // At sea the ship cannot leave the infantry behind, but they can go together.
    const together = { ...board, legal_moves: [mv('a1', 'a2', 'navy+infantry')] };
    expect(deployable(together)).toEqual(['navy', 'infantry']);
    const rest = { ...board, legal_moves: [mv('a1', 'a2')], continuation: { ...board.continuation!, spent: [] } };
    expect(deployable(rest)).toEqual(['navy', 'infantry', 'tank']);
  });

  it('moves what a piece carries along with a move set up ahead', () => {
    const moved = premoveView(loaded(), [{ from: sq('a1'), to: sq('a3') }]);
    expect(carriedAt(moved, sq('a3'))).toEqual(['infantry', 'tank']);
    expect(carriedAt(moved, sq('a1'))).toEqual([]);
  });

  it('counts the pieces on board in the material', () => {
    const lead = materialDiff(info(), loaded());
    // A ship and a tank more; the infantry of both sides cancel out.
    expect(lead?.get('White')).toEqual({ pieces: ['tank', 'navy'], lead: 10 });
  });

  it('does not slide the carrier when a piece gets on board', () => {
    const before = view({ a1: own('infantry'), a2: own('tank') });
    const boarded = view(
      { a2: own('tank') },
      { ply: 5, my_last_move: mv('a1', 'a2'), carried: [{ square: sq('a2'), pieces: ['infantry'] }] },
    );
    expect(flightsBetween(before, boarded)).toEqual([]);
    // The loaded tank then slides as one.
    const gone = view(
      { a3: own('tank') },
      { ply: 7, my_last_move: mv('a2', 'a3'), carried: [{ square: sq('a3'), pieces: ['infantry'] }] },
    );
    expect(flightsBetween(boarded, gone)).toEqual([{ from: sq('a2'), to: sq('a3') }]);
    // A shot goes nowhere.
    const fired = view({ a2: own('tank') }, { ply: 5, my_last_move: mv('a2', 'a3', undefined, 'fire') });
    expect(flightsBetween(view({ a2: own('tank') }), fired)).toEqual([]);
  });
});

describe('the rules of combined arms in words', () => {
  it('knows the variants that need them', () => {
    expect(hasCombinedArms(info())).toBe(true);
    expect(hasCombinedArms(info({ pieces: [PIECES[0]] }))).toBe(false);
  });

  it('lists them with the groups that may not be lost, heroes unnamed', () => {
    const lines = specialRuleLines(info());
    expect(lines).toEqual([
      strings.carryRule,
      strings.remoteRule,
      strings.flakRule,
      strings.heroRule,
      strings.lossesRule(['Hải quân', 'Bộ binh và Xe tăng']),
      strings.armsNotation,
    ]);
    expect(specialRuleLines(info({ fog: true }))).toContain(strings.flakRuleFog);
    expect(specialRuleLines(info({ pieces: [PIECES[0]], losses: [] }))).toEqual([]);
  });

  it('counts points where the variant does', () => {
    const points = {
      values: PIECES.map((entry) => entry.value / 10),
      bonus: 100,
      at_ply: 180,
      counts: 'taken' as const,
      second_tenths: 0,
    };
    const total = info({ losses: [], points });
    const line = specialRuleLines(total).find((text) => text.includes(strings.onlyRoyalRule));
    expect(line).toContain('Hải quân 80; Không quân 40; Xe tăng và Tên lửa 20; Bộ binh 10');
    expect(line).not.toContain('anh hùng');
    expect(line).toContain('90 lượt');
    expect(line).not.toContain(strings.pointsRuleFog);
    expect(specialRuleLines(info({ points, fog: true })).join(' ')).toContain(strings.pointsRuleFog);
    expect(specialRuleLines(info({ points })).join(' ')).not.toContain(strings.onlyRoyalRule);
    const board = view({}, { points: [40, 0], ply: 177 });
    expect(pointsBadge(total, board, 'White')).toBe(strings.pointsShown(40));
    expect(pointsBadge(total, board, 'Black')).toBe(strings.pointsShown(0));
    expect(turnsToPoints(total, board)).toBe(2);
    expect(turnsToPoints(total, { ...board, ply: 0 })).toBe(90);
    expect(turnsToPoints(total, { ...board, outcome: { type: 'Draw', reason: 'move_limit' } })).toBeNull();
    // Variants without points show nothing.
    expect(pointsBadge(info(), view({}), 'White')).toBeNull();
    expect(turnsToPoints(info(), view({}))).toBeNull();
    const blackWins = { type: 'Win', winner: 'Black', reason: 'points' } as const;
    expect(outcomeText(blackWins, 'Black')).toBe(strings.winByPoints);
    expect(outcomeText(blackWins, 'White')).toBe(strings.lossByPoints);
  });

  it('describes the abilities of a piece', () => {
    const traits = (id: string): string[] =>
      pieceTraits(
        PIECES.find((entry) => entry.id === id)!,
        info(),
      );
    expect(traits('infantry')).toEqual([strings.traitHero('Bộ binh anh hùng')]);
    expect(traits('air_force')).toEqual([strings.traitCarries(1, 'lính, xe tăng'), strings.traitAirborne]);
    expect(traits('navy')).toEqual([strings.traitCarries(2, 'lính, xe tăng, máy bay'), strings.traitFlak(1, 0)]);
    expect(traits('missile')).toEqual([strings.traitFlak(2, 1)]);
  });

  it('describes what a rule aims at, what stops it and how it fires', () => {
    expect(ruleLine(rule({ mode: 'capture', targets: ['ship', 'aircraft'] }))).toContain(
      strings.ruleTargets('tàu và máy bay'),
    );
    expect(ruleLine(rule({ blocked_by: ['ship'] }))).toContain(strings.ruleBlockedBy('tàu'));
    expect(ruleLine(rule({ remote: 'optional' }))).toContain(strings.ruleRemoteOptional);
    expect(ruleLine(rule({ remote: 'when_barred' }))).toContain(strings.ruleRemoteBarred);
  });

  it('puts the rules of the two banks into one line', () => {
    const rules = [
      rule({ from_zone: 'home', to_zone: 'home' }),
      rule({ from_zone: 'far', to_zone: 'far' }),
      rule({ from_zone: 'ford', to_zone: 'ford', vectors: [[0, 1]] }),
      rule({ from_zone: 'home' }),
    ];
    expect(groupRules(rules).map(({ within }) => within)).toEqual([['home', 'far'], ['ford'], []]);
    const lines = moveLines(piece('gun', 'Pháo', 'A', { moves: rules }), info());
    expect(lines).toHaveLength(3);
    expect(lines[0]).toContain(strings.ruleWithin([strings.zoneShort('home'), strings.zoneShort('far')]));
    expect(lines[2]).toContain(strings.ruleFromZone(strings.zoneShort('home')));
  });

  it('says the reach of a leaper that lands on every square up to a distance', () => {
    const lines = (n: number): [number, number][] => [
      [0, n],
      [0, -n],
      [n, 0],
      [-n, 0],
    ];
    const diagonals = (n: number): [number, number][] => [
      [n, n],
      [n, -n],
      [-n, n],
      [-n, -n],
    ];
    const everywhere = [1, 2, 3].flatMap((n) => [...lines(n), ...diagonals(n)]);
    expect(leapReach(everywhere)).toEqual([3, 3]);
    expect(leapReach([...lines(1), ...lines(2), ...diagonals(1)])).toEqual([2, 1]);
    // A king, the elephant's two squares, a knight and half a set are not one.
    expect(leapReach([...lines(1), ...diagonals(1)])).toBeNull();
    expect(leapReach(diagonals(2))).toBeNull();
    expect(leapReach([...lines(1), [1, 2]])).toBeNull();
    expect(leapReach([...lines(1), [0, 2], [0, -2]])).toBeNull();
    expect(ruleLine(rule({ kind: 'leap', vectors: everywhere }))).toBe(
      'Đi tối đa 3 ô theo mọi hướng, vượt qua mọi quân trên đường.',
    );
    expect(ruleLine(rule({ kind: 'leap', vectors: [...lines(1), ...lines(2), ...diagonals(1)] }))).toBe(
      'Đi tối đa 2 ô theo hàng và cột và tối đa 1 ô theo đường chéo, vượt qua mọi quân trên đường.',
    );
  });

  it('gives the letter of the pieces drawn without one', () => {
    expect(pieceTitle(PIECES[5])).toBe('Hải quân (N)');
    expect(pieceTitle(piece('rook', 'Xe', 'R', { family: 'chess' }))).toBe('Xe');
  });

  it('reports a lost group from my side', () => {
    const whiteWins = { type: 'Win', winner: 'White', reason: 'group_lost' } as const;
    expect(outcomeText(whiteWins, 'White')).toBe(strings.winByGroupLost);
    expect(outcomeText(whiteWins, 'Black')).toBe(strings.lossByGroupLost);
  });

  it('has a name for every tag, zone and family of the game, in both languages', () => {
    for (const language of ['vi', 'en'] as const) {
      setLanguage(language);
      for (const tag of ['land', 'ship', 'aircraft', 'foot', 'tank', 'heavy', 'engineer', 'commander', 'base']) {
        expect(strings.tagName(tag), `${language} ${tag}`).not.toBe(language === 'vi' ? tag : '');
      }
      for (const zone of ['home', 'far', 'ford']) {
        expect(strings.zoneName(zone)).not.toBe(zone);
        expect(strings.zoneShort(zone)).not.toContain('"');
      }
      for (const tile of ['sea', 'ground']) expect(strings.tileTip(tile)).not.toBe('');
      expect(strings.familyName('commander')).not.toBe('commander');
      expect(strings.familyNote('commander')).not.toBe('');
      expect(strings.guideSections().some((section) => section.id === 'arms')).toBe(true);
    }
    setLanguage('vi');
  });
});

describe('the board of Cờ Tư Lệnh', () => {
  it('draws the river between the banks, but not on the sea', () => {
    const board = info({ zones: [{ id: 'home', squares: [[sq('a1'), sq('b1'), sq('a2'), sq('b2')], []] }] });
    expect(riverAbove(board, sq('b2'), undefined)).toBe(true);
    expect(riverAbove(board, sq('b2'), 'ground')).toBe(true);
    expect(riverAbove(board, sq('a2'), 'sea')).toBe(false);
    expect(riverAbove(board, sq('b1'), 'ground')).toBe(false);
  });

  it('sounds a shot like a capture', () => {
    const snap = (moves: MoveRecord[]): Snapshot => ({ view: view({}), moves, players: [] }) as unknown as Snapshot;
    const move = (notation: string): MoveRecord => ({ color: 'White', notation }) as MoveRecord;
    expect(soundFor(snap([]), snap([move('F_c3')]))).toBe('capture');
    expect(soundFor(snap([]), snap([move('T&c3')]))).toBe('move');
  });
});
