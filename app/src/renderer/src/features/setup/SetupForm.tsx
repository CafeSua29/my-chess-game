import { type CSSProperties, useEffect, useState } from 'react';
import type {
  BoardInfo,
  BrainInfo,
  Color,
  MapChoices,
  ModeInfo,
  PieceInfo,
  VariantSummary,
} from '../../../../shared/protocol/index';
import {
  BYOYOMI_CONTROLS,
  CLOCK_LIMITS,
  type ClockChoice,
  type ClockGroup,
  type ClockKind,
  DELAY_CONTROLS,
  TIME_CONTROLS,
  changeClock,
  clockGroup,
  clockId,
  parseClock,
} from '../../shared/lib/clocks';
import { GamePicker } from './GamePicker';
import { HandicapField, OddsField } from './HandicapField';
import { startsTheSame } from './handicaps';
import { boardGroups, gameOf, gameOfVariant, OWN_PIECES } from './games';
import { MOST_CROWNS, type Progress, START_RATING, crownKey } from '../../shared/lib/progress';
import {
  type Combo,
  KINGDOMS_MODE,
  LEVEL_COUNT,
  type Naming,
  PRESET_MODE,
  arrangingRules,
  boardFor,
  boardForPlayers,
  brainSupports,
  comboBoards,
  comboId,
  comboPlayers,
  countsPoints,
  gameNaming,
  groupVariants,
  kingdomsComposed,
  kingdomsRule,
  isChessForStockfish,
  fitLevel,
  LEVELS,
  levelElo,
  modeIsShuffled,
  modeTraits,
  nameIn,
  parseCombo,
  piecesDrawn,
  playerColors,
  ruleClash,
  ruleStanding,
  setupKind,
  setupPeople,
  setupPlayers,
  setupVariantId,
  teamNames,
  toggleArmy,
  togglePerson,
  variantTraits,
  withRule,
} from '../../shared/lib/logic';
import { chosenRules, mapThings } from '../../shared/lib/mapAmounts';
import { personaIcon } from '../../shared/lib/personas';
import { PikafishCard, StockfishCard } from '../settings/PikafishCard';
import { Emblem } from '../../shared/board/PieceArt';
import { PrepareStep } from './PrepareStep';
import type { Prepare } from '../../shared/lib/prepare';
import { MapAmounts, RuleTiles, ownMap } from './RuleTiles';
import { DEFAULT_SETTINGS, type Settings } from '../../shared/lib/settings';
import { localDescription, localName, strings } from '../../shared/i18n/strings';

/** Every level a bot with levels offers: the ordinary ones, then "Unfair". */

/** The setup starts with the kind of chess (roadmap 28), which is all most games need. To change it,
 * it goes in layers (roadmap 18): the armies, the rules added to them (or the ready-made variant),
 * who plays (roadmap 24), the board, whose pieces they are, then the bots with the rest. */
export type SetupStep = 'game' | 'army' | 'rules' | 'players' | 'board' | 'prepare' | 'level';

/** The variant select, grouped by board size; shared by the bot setup and the online room. */
export function VariantField({
  variants,
  value,
  disabled,
  name,
  onChange,
}: {
  variants: readonly VariantSummary[];
  value: string;
  disabled: boolean;
  name: string;
  onChange: (id: string) => void;
}) {
  const variant = variants.find((entry) => entry.id === value);
  return (
    <>
      <label className="field">
        <span>{strings.variantLabel}</span>
        <select name={name} value={value} disabled={disabled} onChange={(event) => onChange(event.target.value)}>
          {groupVariants(variants).map((group) => (
            <optgroup key={group.size} label={strings.boardSize(group.size)}>
              {group.variants.map((entry) => (
                <option key={entry.id} value={entry.id}>
                  {localName(entry)} ({variantTraits(entry)})
                </option>
              ))}
            </optgroup>
          ))}
        </select>
      </label>
      {variant && <p className="hint">{localDescription(variant)}</p>}
    </>
  );
}

/** White, Black or a random colour; with more than two players, any colour of the game. */
export function ColorField({
  value,
  players = 2,
  naming = 'colors',
  disabled,
  onChange,
}: {
  value: string;
  players?: number;
  /** How the seats are named: the kingdoms of Cờ Tam Quốc, red and black in xiangqi. */
  naming?: Naming;
  disabled: boolean;
  onChange: (color: string) => void;
}) {
  const options: [string, string][] =
    players > 2
      ? [
          ['Random', strings.randomColor],
          ...playerColors(players).map((color): [string, string] => [color, nameIn(naming, color)]),
        ]
      : [
          ['White', nameIn(naming, 'White')],
          ['Random', strings.randomColor],
          ['Black', nameIn(naming, 'Black')],
        ];
  // A colour that does not play on this board is drawn at random.
  const shown = options.some(([color]) => color === value) ? value : 'Random';
  return (
    <div className="field">
      <span>{strings.colorLabel}</span>
      <div
        className={`segmented ${players > 2 ? 'many' : 'three'}`}
        role="radiogroup"
        aria-label={strings.colorLabel}
        data-naming={naming}
      >
        {options.map(([color, label]) => (
          <button
            key={color}
            type="button"
            role="radio"
            aria-checked={shown === color}
            className={shown === color ? 'active' : ''}
            data-color={color}
            disabled={disabled}
            onClick={() => onChange(color)}
          >
            <span className={`color-chip ${color.toLowerCase()}`} aria-hidden="true" />
            {label}
          </button>
        ))}
      </div>
    </div>
  );
}

/** A row of numbers to choose one from: how many players, people or guests. */
export function CountField({
  label,
  name,
  values,
  value,
  disabled,
  text,
  onChange,
}: {
  label: string;
  /** For the tests: `data-count-field`. */
  name: string;
  values: readonly number[];
  value: number;
  disabled: boolean;
  text?: (count: number) => string;
  onChange: (count: number) => void;
}) {
  return (
    <div className="field" data-count-field={name}>
      <span>{label}</span>
      <div
        className="segmented counts"
        role="radiogroup"
        aria-label={label}
        style={{ '--choices': values.length } as CSSProperties}
      >
        {values.map((count) => (
          <button
            key={count}
            type="button"
            role="radio"
            aria-checked={value === count}
            className={value === count ? 'active' : ''}
            data-count-value={count}
            disabled={disabled}
            onClick={() => onChange(count)}
          >
            {text ? text(count) : count}
          </button>
        ))}
      </div>
    </div>
  );
}

/** A time control in words; "" for none. */
export function clockName(id: string): string {
  const clock = parseClock(id);
  if (!clock) return '';
  if (clock.kind === 'delay') return strings.clockDelayOption(clock.minutes, clock.seconds);
  if (clock.kind === 'byoyomi') return strings.clockByoyomiOption(clock.minutes, clock.seconds, clock.periods);
  return strings.clockOption(clock.minutes, clock.seconds);
}

/** The time control. */
export function ClockField({
  value,
  disabled,
  name,
  onChange,
}: {
  value: string;
  disabled: boolean;
  name: string;
  onChange: (id: string) => void;
}) {
  const groups: [ClockGroup, string][] = [
    ['bullet', strings.clockBullet],
    ['blitz', strings.clockBlitz],
    ['rapid', strings.clockRapid],
    ['classical', strings.clockClassical],
  ];
  const clock = parseClock(value);
  const listed = [...TIME_CONTROLS, ...DELAY_CONTROLS, ...BYOYOMI_CONTROLS].includes(value);
  const custom = clock !== null && !listed;
  // A time that is also in the list stays "custom" while it is being typed.
  const [typing, setTyping] = useState(custom);
  const open = clock !== null && (custom || typing);
  const change = (patch: Partial<ClockChoice>): void => {
    if (clock) onChange(clockId(changeClock(clock, patch)));
  };
  const part = (which: 'minutes' | 'seconds' | 'periods', label: string) => {
    if (!clock) return null;
    const [least, most] = CLOCK_LIMITS[clock.kind][which];
    return (
      <label className="field">
        <span>{label}</span>
        <input
          name={`${name}-${which}`}
          type="number"
          min={least}
          max={most}
          value={clock[which]}
          disabled={disabled}
          onChange={(event) => change({ [which]: Number(event.target.value) })}
        />
      </label>
    );
  };
  const kinds: [ClockKind, string][] = [
    ['increment', strings.clockKindIncrement],
    ['delay', strings.clockKindDelay],
    ['byoyomi', strings.clockKindByoyomi],
  ];
  const secondsLabel = {
    increment: strings.clockIncrement,
    delay: strings.clockDelaySeconds,
    byoyomi: strings.clockPeriodSeconds,
  };
  return (
    <>
      <label className="field">
        <span>{strings.clockLabel}</span>
        <select
          name={name}
          value={open ? 'custom' : clock ? value : 'none'}
          disabled={disabled}
          onChange={(event) => {
            const pick = event.target.value;
            setTyping(pick === 'custom');
            onChange(pick === 'custom' ? (clock ? value : '20+0') : pick);
          }}
        >
          <option value="none">{strings.clockNone}</option>
          {groups.map(([group, label]) => (
            <optgroup key={group} label={label}>
              {TIME_CONTROLS.filter((id) => clockGroup(parseClock(id) ?? { minutes: 0, seconds: 0 }) === group).map(
                (id) => (
                  <option key={id} value={id}>
                    {clockName(id)}
                  </option>
                ),
              )}
            </optgroup>
          ))}
          <optgroup label={strings.clockDelay}>
            {DELAY_CONTROLS.map((id) => (
              <option key={id} value={id}>
                {clockName(id)}
              </option>
            ))}
          </optgroup>
          <optgroup label={strings.clockByoyomi}>
            {BYOYOMI_CONTROLS.map((id) => (
              <option key={id} value={id}>
                {clockName(id)}
              </option>
            ))}
          </optgroup>
          <option value="custom">{strings.clockCustom}</option>
        </select>
      </label>
      {open && (
        <>
          <label className="field">
            <span>{strings.clockKind}</span>
            <select
              name={`${name}-kind`}
              value={clock.kind}
              disabled={disabled}
              onChange={(event) => change({ kind: event.target.value as ClockKind })}
            >
              {kinds.map(([kind, label]) => (
                <option key={kind} value={kind}>
                  {label}
                </option>
              ))}
            </select>
            <span className="hint">{strings.clockKindHint[clock.kind]}</span>
          </label>
          <div className="clock-custom">
            {part('minutes', strings.clockMinutes)}
            {part('seconds', secondsLabel[clock.kind])}
            {clock.kind === 'byoyomi' && part('periods', strings.clockPeriodCount)}
          </div>
        </>
      )}
    </>
  );
}

/** The choice of a match of two games, where the variant counts points (roadmap 27). */
export function SeriesField({
  checked,
  name,
  disabled,
  onChange,
}: {
  checked: boolean;
  name: string;
  disabled: boolean;
  onChange: (series: boolean) => void;
}) {
  return (
    <label className={`rule-card series-field${checked ? ' active' : ''}`}>
      <input
        type="checkbox"
        className="sr-only"
        name={name}
        checked={checked}
        disabled={disabled}
        onChange={(event) => onChange(event.target.checked)}
      />
      <span className="rule-text">
        <span className="mode-name">{strings.seriesOption}</span>
        <span className="mode-description">{strings.seriesHint}</span>
      </span>
    </label>
  );
}

interface SetupFormProps {
  variants: readonly VariantSummary[];
  modes: readonly ModeInfo[];
  boards: readonly BoardInfo[];
  brains: readonly BrainInfo[];
  /** Every piece of the catalog, once it has been asked for. */
  pieces: readonly PieceInfo[] | null;
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  /** For the level that fits the player and the crowns won against each level (roadmap 65). */
  progress: Progress;
  prepare: Prepare;
  updatePrepare: (patch: Partial<Prepare>) => void;
  step: SetupStep;
  setStep: (step: SetupStep) => void;
  seedText: string;
  setSeedText: (text: string) => void;
  disabled: boolean;
  onStart: () => void;
}

/** A board drawn as its own checkerboard, at the board's proportions and in its shape. */
function BoardGlyph({ board }: { board: BoardInfo }) {
  const ownRatio = board.shape === 'hexagon' || board.shape === 'round';
  const style = {
    '--files': board.width,
    '--ranks': board.height,
    ...(ownRatio ? {} : { aspectRatio: `${board.width} / ${board.height}` }),
  } as CSSProperties;
  return <span className={`board-glyph ${board.shape}`} style={style} aria-hidden="true" />;
}

/** One board of the board step; a board the chosen rules cannot be played on is shown but not offered. */
function BoardCard({
  board,
  playable,
  settings,
  update,
  setStep,
  disabled,
}: {
  board: BoardInfo;
  playable: boolean;
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  setStep: (step: SetupStep) => void;
  disabled: boolean;
}) {
  const active = settings.board === board.id;
  return (
    <button
      type="button"
      className={`board-card${active ? ' active' : ''}${playable ? '' : ' unavailable'}`}
      data-board={board.id}
      aria-pressed={active}
      title={playable ? undefined : strings.setupBoardUnavailable}
      disabled={disabled || !playable}
      onClick={() => {
        update({ board: board.id });
        setStep('prepare');
      }}
    >
      <BoardGlyph board={board} />
      <span className="board-size">{localName(board)}</span>
    </button>
  );
}

function Traits({ traits }: { traits: readonly string[] }) {
  if (traits.length === 0) return null;
  return (
    <span className="mode-traits">
      {traits.map((trait) => (
        <span key={trait} className="chip">
          {trait}
        </span>
      ))}
    </span>
  );
}

/** Whether every side draws pieces of its own (roadmap 28): asked where the armies are chosen, and with
 * the rules when only the front rank is drawn (roadmap 34). Locked, with the reason, while a rule
 * chosen shuffles them the same way for all. */
function ArmySides({
  modes,
  armies,
  rules,
  title,
  hint,
  onChange,
  disabled,
}: {
  modes: readonly ModeInfo[];
  armies: readonly string[];
  rules: readonly string[];
  title: string;
  hint: string;
  onChange: (rules: string[]) => void;
  disabled: boolean;
}) {
  const sides = modes.find((entry) => entry.uneven);
  if (!sides || !piecesDrawn(armies, rules, modes)) return null;
  const own = rules.includes(sides.id);
  const clash = own
    ? undefined
    : ruleClash(
        sides,
        modes.filter((mode) => armies.includes(mode.id) || rules.includes(mode.id)),
      );
  return (
    <div className="field army-sides">
      <span>{title}</span>
      <div className="segmented" role="radiogroup" aria-label={title}>
        {[false, true].map((each) => (
          <button
            key={String(each)}
            type="button"
            role="radio"
            aria-checked={own === each}
            className={own === each ? 'active' : ''}
            data-army-sides={each ? 'own' : 'same'}
            disabled={disabled || (each && clash !== undefined)}
            onClick={() => onChange(each ? [...rules, sides.id] : rules.filter((rule) => rule !== sides.id))}
          >
            {each ? strings.armySidesOwn : strings.armySidesSame}
          </button>
        ))}
      </div>
      <p className="hint" data-sides-clash={clash?.other.id}>
        {clash ? strings.setupRuleClashReason(localName(clash.other), clash.reason) : hint}
      </p>
    </div>
  );
}

/** Layer 1: the armies, as boxes to tick, as many as you like (roadmap 24); or, on its own, Cờ Tam
 * Quốc or a ready-made variant. Changing them keeps the rules chosen, as far as they still fit. */
export function ArmyChecks({
  modes,
  variants,
  mode,
  onChange,
  onAlone,
  board,
  disabled,
}: {
  modes: readonly ModeInfo[];
  variants: readonly VariantSummary[];
  /** The mode id chosen, and what it becomes. */
  mode: string;
  onChange: (mode: string) => void;
  /** A choice that goes alone was picked: there is nothing more to choose here. */
  onAlone?: () => void;
  /** The board chosen: another game's brings its own pieces. */
  board?: BoardInfo;
  disabled: boolean;
}) {
  const { armies, rules } = parseCombo(mode, modes);
  const chosenRules = modes.filter((entry) => rules.includes(entry.id));
  const own = chosenRules.some((entry) => entry.uneven);
  const alone = (id: string, name: string, description: string, traits: string[]) => (
    <button
      type="button"
      className={`mode-card alone${armies[0] === id ? ' active' : ''}`}
      data-army={id}
      aria-pressed={armies[0] === id}
      disabled={disabled}
      onClick={() => {
        onChange(comboId([id], rules, modes));
        onAlone?.();
      }}
    >
      <span className="mode-name">{name}</span>
      <Traits traits={traits} />
      <span className="mode-description">{description}</span>
    </button>
  );
  return (
    <>
      <div className="rule-list army-list" role="group" aria-label={strings.setupStepArmy}>
        {modes
          .filter((entry) => entry.layer === 'army')
          .map((entry) => {
            const checked = armies.includes(entry.id);
            // The last army ticked stays: a game needs pieces.
            const last = checked && armies.length === 1;
            const home = entry.id === OWN_PIECES && board?.base ? board : undefined;
            // Pieces that a rule chosen leaves nothing to do (roadmap 34).
            const clash = checked ? undefined : ruleClash(entry, chosenRules);
            return (
              <label
                key={entry.id}
                className={`rule-card${checked ? ' active' : ''}${clash ? ' clashing' : ''}`}
                data-army={entry.id}
                title={last ? strings.setupArmyLast : undefined}
              >
                <input
                  type="checkbox"
                  className="sr-only"
                  checked={checked}
                  disabled={disabled || last || clash !== undefined}
                  // A rule about drawn armies goes when none is drawn any more (`comboId`).
                  onChange={() => onChange(comboId(toggleArmy(armies, entry.id), rules, modes))}
                />
                <span className="rule-text">
                  <span className="mode-name">{home ? strings.ownPieces(localName(home)) : localName(entry)}</span>
                  {clash && (
                    <span className="rule-reason">
                      {strings.setupRuleClashReason(localName(clash.other), clash.reason)}
                    </span>
                  )}
                  <Traits
                    traits={modeTraits(entry).filter(
                      (trait) => trait !== strings.modeTraitCheckmate && trait !== strings.modeTraitCapture,
                    )}
                  />
                  <span className="mode-description">{home ? strings.ownPiecesHint : localDescription(entry)}</span>
                </span>
              </label>
            );
          })}
      </div>
      {armies.length > 1 && <p className="hint army-mix">{own ? strings.setupArmyMixedOwn : strings.setupArmyMixed}</p>}
      <ArmySides
        modes={modes}
        armies={armies}
        rules={rules}
        title={strings.armySides}
        hint={strings.armySidesHint}
        onChange={(next) => onChange(comboId(armies, next, modes))}
        disabled={disabled}
      />
      <h3 className="board-group-title">{strings.setupArmyAlone}</h3>
      <div className="mode-list">
        {alone(KINGDOMS_MODE, strings.setupKingdoms, strings.setupKingdomsDescription, [strings.setupPlayers(3)])}
        {alone(PRESET_MODE, strings.setupPreset, strings.setupPresetDescription(variants.length), [])}
      </div>
    </>
  );
}

function ArmyStep({
  modes,
  variants,
  settings,
  board,
  choose,
  setStep,
  disabled,
}: {
  modes: readonly ModeInfo[];
  board: BoardInfo | undefined;
  variants: readonly VariantSummary[];
  settings: Settings;
  choose: (mode: string) => void;
  setStep: (step: SetupStep) => void;
  disabled: boolean;
}) {
  return (
    <div className="setup-step" data-setup-step="army">
      <p className="hint">{strings.setupArmyIntro}</p>
      <ArmyChecks
        modes={modes}
        variants={variants}
        mode={settings.mode}
        board={board}
        onChange={choose}
        onAlone={() => setStep('rules')}
        disabled={disabled}
      />
      <button type="button" className="setup-next" disabled={disabled} onClick={() => setStep('rules')}>
        {strings.setupArmyNext}
      </button>
    </div>
  );
}

/** How many ranks of pieces every side has (roadmap 34): one card for the rules `ranks3`, `ranks4`…,
 * of which a game has one or none. */
function RanksCard({
  options,
  combo,
  modes,
  boards,
  onChange,
  disabled,
}: {
  options: readonly ModeInfo[];
  combo: Combo;
  modes: readonly ModeInfo[];
  boards: readonly BoardInfo[];
  onChange: (rules: string[]) => void;
  disabled: boolean;
}) {
  const chosen = options.find((mode) => combo.rules.includes(mode.id));
  const without = combo.rules.filter((rule) => !options.some((mode) => mode.id === rule));
  const standings = options.map((mode) => ({ mode, standing: ruleStanding(mode, combo, modes, boards) }));
  const allowed = standings.filter(({ standing }) => standing.kind === 'open' || standing.kind === 'chosen');
  const blocked = standings.find(({ standing }) => standing.kind === 'clash')?.standing;
  /** The boards that are deep enough, by name. */
  const deep = (mode: ModeInfo): string =>
    strings.setupRanksBoards(mode.ranks, boards.filter((board) => mode.boards.includes(board.id)).map(localName));
  return (
    <div
      className={`rule-card ranks-card${chosen ? ' active' : ''}${allowed.length === 0 ? ' clashing' : ''}`}
      data-rule="ranks"
    >
      <span className="rule-text">
        <span className="mode-name">{strings.setupRanks}</span>
        <span className="mode-description">{strings.setupRanksHint}</span>
      </span>
      <div
        className="segmented counts"
        role="radiogroup"
        aria-label={strings.setupRanks}
        style={{ '--choices': options.length + 1 } as CSSProperties}
      >
        <button
          type="button"
          role="radio"
          aria-checked={!chosen}
          className={chosen ? '' : 'active'}
          data-ranks={2}
          title={strings.setupRanksUsual}
          disabled={disabled}
          onClick={() => onChange(without)}
        >
          {strings.setupRanksUsualShort}
        </button>
        {standings.map(({ mode, standing }) => (
          <button
            key={mode.id}
            type="button"
            role="radio"
            aria-checked={chosen === mode}
            className={chosen === mode ? 'active' : ''}
            data-ranks={mode.ranks}
            title={standing.kind === 'no-board' ? strings.setupRuleNoBoardReason : deep(mode)}
            disabled={disabled || (standing.kind !== 'open' && standing.kind !== 'chosen')}
            onClick={() => onChange(withRule(combo, mode, modes).rules)}
          >
            {mode.ranks}
          </button>
        ))}
      </div>
      {chosen && <span className="rule-note">{deep(chosen)}</span>}
      {allowed.length === 0 && (
        <span className="rule-reason">
          {blocked?.kind === 'clash'
            ? strings.setupRuleClashReason(localName(blocked.clash.other), blocked.clash.reason)
            : strings.setupRuleNoBoardReason}
        </span>
      )}
    </div>
  );
}

/** The rules of the second layer, as boxes to tick. A rule that brings another with it (the forest
 * hides pieces, so it comes with the fog) shows that one ticked and locked; one that does not go with
 * what is chosen is locked and says why (roadmap 34). Under a chosen one that lays things on the map
 * is how much of each there is (roadmap 36). */
export function RuleChecks({
  modes,
  boards,
  settings,
  field,
  update,
  map,
  onMap,
  disabled,
}: {
  modes: readonly ModeInfo[];
  boards: readonly BoardInfo[];
  settings: Settings;
  field: 'mode' | 'onlineMode';
  update: (patch: Partial<Settings>) => void;
  /** How much of each thing the map has, as chosen before. */
  map: MapChoices;
  onMap: (map: MapChoices) => void;
  disabled: boolean;
}) {
  const combo = parseCombo(settings[field], modes);
  const { armies, rules } = combo;
  const kingdoms = armies[0] === KINGDOMS_MODE;
  const board = field === 'mode' ? settings.board : settings.onlineBoard;
  const offered = modes.filter(
    (mode) => mode.layer === 'rule' && !mode.uneven && (!kingdoms || kingdomsRule(mode.id, modes)),
  );
  const ranks = offered.filter((mode) => mode.ranks > 0);
  // What the armies look like comes first, then the rest in the order of the host.
  const shapes = (mode: ModeInfo): boolean => mode.arranges || mode.front;
  const cards = [...offered.filter(shapes), ...offered.filter((mode) => !shapes(mode))].filter(
    (mode) => mode.ranks === 0,
  );
  const setRules = (next: string[]): void => update({ [field]: comboId(armies, next, modes) } as Partial<Settings>);
  const toggle = (mode: ModeInfo): void =>
    setRules(rules.includes(mode.id) ? rules.filter((rule) => rule !== mode.id) : withRule(combo, mode, modes).rules);
  const drawnFront = modes.some((mode) => mode.front && rules.includes(mode.id));
  const drawnArmy = piecesDrawn(armies, [], modes);
  const inGame = chosenRules(settings[field], modes);
  return (
    <div className="rule-list" role="group" aria-label={strings.setupStepRules}>
      {ranks.length > 0 && (
        <RanksCard
          options={ranks}
          combo={combo}
          modes={modes}
          boards={boards}
          onChange={setRules}
          disabled={disabled}
        />
      )}
      {cards.map((mode) => {
        const standing = ruleStanding(mode, combo, modes, boards);
        const checked = standing.kind === 'chosen' || standing.kind === 'implied';
        const locked = standing.kind === 'clash' || standing.kind === 'no-board';
        // The rules come before the board: say when the one chosen has to change.
        const moved =
          standing.kind === 'open' && !kingdoms && !mode.boards.includes(board)
            ? boardFor(withRule(combo, mode, modes), board, modes, boards)
            : null;
        const movesTo = moved !== null && moved !== board ? boards.find((entry) => entry.id === moved) : undefined;
        const badge =
          standing.kind === 'implied'
            ? strings.setupRuleImplied(localName(standing.by))
            : standing.kind === 'no-board'
              ? strings.setupRuleNoBoard
              : null;
        const reason =
          standing.kind === 'clash'
            ? strings.setupRuleClashReason(localName(standing.clash.other), standing.clash.reason)
            : standing.kind === 'no-board'
              ? strings.setupRuleNoBoardReason
              : null;
        const adjusted = standing.kind === 'chosen' && mapThings(mode).length > 0;
        const card = (
          <label
            key={mode.id}
            className={`rule-card${checked ? ' active' : ''}${locked ? ' clashing' : ''}${adjusted ? ' adjusted' : ''}`}
            data-rule={mode.id}
            data-standing={standing.kind}
            title={standing.kind === 'implied' ? strings.setupRuleImpliedReason(localName(standing.by)) : undefined}
          >
            <input
              type="checkbox"
              className="sr-only"
              checked={checked}
              disabled={disabled || locked || standing.kind === 'implied'}
              onChange={() => toggle(mode)}
            />
            <span className="rule-text">
              <span className="mode-name">
                {localName(mode)}
                {badge && <small className="rule-implied">{badge}</small>}
                {mode.win === 'capture_royal' && <small className="chip rule-win">{strings.modeTraitCapture}</small>}
              </span>
              {reason && <span className="rule-reason">{reason}</span>}
              <span className="mode-description">{localDescription(mode)}</span>
              {!adjusted && <RuleTiles mode={mode} />}
              {movesTo && <span className="rule-note">{strings.setupRuleBoard(localName(movesTo))}</span>}
            </span>
          </label>
        );
        if (!adjusted) return card;
        return (
          <div key={mode.id} className="rule-with-amounts">
            {card}
            <MapAmounts mode={mode} rules={inGame} kept={map} onChange={onMap} disabled={disabled} />
          </div>
        );
      })}
      {/* With an army that is drawn this is asked where the armies are chosen. */}
      {drawnFront && !drawnArmy && (
        <ArmySides
          modes={modes}
          armies={armies}
          rules={rules}
          title={strings.frontSides}
          hint={strings.armySidesHint}
          onChange={setRules}
          disabled={disabled}
        />
      )}
    </div>
  );
}

/** The armies the setup plays, by name, for the step summaries. */
function armyName(modes: readonly ModeInfo[], armies: readonly string[], board: BoardInfo | undefined): string {
  if (armies[0] === PRESET_MODE) return strings.setupPreset;
  if (armies[0] === KINGDOMS_MODE) return strings.setupKingdoms;
  return armies
    .map((army) => {
      // The board of another game brings its own pieces.
      if (army === OWN_PIECES && board?.base) return strings.ownPieces(localName(board));
      const mode = modes.find((entry) => entry.id === army);
      return mode ? localName(mode) : army;
    })
    .join(' + ');
}

/** The rules chosen, by name ("Sương mù + Rừng"), or the plain rules. */
function rulesName(modes: readonly ModeInfo[], rules: readonly string[]): string {
  const names = rules
    .map((rule) => modes.find((entry) => entry.id === rule))
    .filter((mode) => mode !== undefined)
    .map((mode) => localName(mode));
  return names.length > 0 ? names.join(' + ') : strings.setupRulesNone;
}

function RulesStep({
  variants,
  modes,
  boards,
  settings,
  update,
  prepare,
  updatePrepare,
  setStep,
  disabled,
}: {
  variants: readonly VariantSummary[];
  modes: readonly ModeInfo[];
  boards: readonly BoardInfo[];
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  prepare: Prepare;
  updatePrepare: (patch: Partial<Prepare>) => void;
  setStep: (step: SetupStep) => void;
  disabled: boolean;
}) {
  const kind = setupKind(settings.mode);
  if (kind === 'preset') {
    return (
      <div className="setup-step" data-setup-step="rules">
        <p className="hint">{strings.setupPresetIntro}</p>
        <VariantField
          variants={variants}
          value={settings.variant}
          disabled={disabled}
          name="variant"
          onChange={(variant) => update({ variant })}
        />
        <button
          type="button"
          className="setup-next"
          disabled={disabled || !settings.variant}
          onClick={() => setStep('players')}
        >
          {strings.setupNext}
        </button>
      </div>
    );
  }
  return (
    <div className="setup-step" data-setup-step="rules">
      <p className="hint">{kind === 'kingdoms' ? strings.setupRulesKingdoms : strings.setupRulesIntro}</p>
      <RuleChecks
        modes={modes}
        boards={boards}
        settings={settings}
        field="mode"
        update={update}
        map={prepare.map}
        onMap={(map) => updatePrepare({ map })}
        disabled={disabled}
      />
      <button type="button" className="setup-next" disabled={disabled} onClick={() => setStep('players')}>
        {strings.setupRulesNext}
      </button>
    </div>
  );
}

/** Who plays (roadmap 24): how many sides, how many of them are people at this computer, and which. */
function PlayersStep({
  combo,
  players,
  partners,
  people,
  next,
  boards,
  modes,
  settings,
  update,
  setStep,
  disabled,
}: {
  combo: Combo;
  /** Set in a variant of two teams (bughouse). */
  partners: VariantSummary['partners'];
  players: number;
  people: readonly Color[];
  next: 'board' | 'level';
  boards: readonly BoardInfo[];
  modes: readonly ModeInfo[];
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  setStep: (step: SetupStep) => void;
  disabled: boolean;
}) {
  const kind = setupKind(settings.mode);
  const naming = gameNaming(setupVariantId(settings, boards));
  const sides = kind === 'mode' ? comboPlayers(combo, modes, boards) : [players];
  const count = people.length;
  return (
    <div className="setup-step" data-setup-step="players">
      <p className="hint">{strings.setupPlayersIntro}</p>
      {sides.length === 0 && <p className="hint warning">{strings.setupNoBoards}</p>}
      {sides.length > 1 ? (
        <CountField
          label={strings.setupSides}
          name="sides"
          values={sides}
          value={players}
          disabled={disabled}
          onChange={(wanted) =>
            update({
              board: boardForPlayers(combo, wanted, settings.board, modes, boards),
              people: Math.min(settings.people, wanted),
            })
          }
        />
      ) : (
        <p className="hint sides-fixed">{strings.setupSidesFixed(players)}</p>
      )}
      {partners && (
        <p className="hint" data-teams="">
          {strings.setupTeams(teamNames({ partners }))}
        </p>
      )}
      <CountField
        label={strings.setupPeople}
        name="people"
        values={[...playerColors(players).map((_, index) => index + 1), 0]}
        value={count}
        disabled={disabled}
        text={(wanted) => (wanted === 0 ? strings.setupWatchBots : String(wanted))}
        onChange={(wanted) => update({ people: wanted })}
      />
      <p className="hint seats-summary" data-people={count} data-bots={players - count}>
        {count === 0 ? strings.setupSeatsWatch(players) : strings.setupSeats(count, players - count)}
      </p>
      {count > 1 && count < players && (
        <div className="field">
          <span>{strings.setupPersonSeats}</span>
          <div className="segmented many" role="group" aria-label={strings.setupPersonSeats} data-naming={naming}>
            {playerColors(players).map((color) => (
              <button
                key={color}
                type="button"
                aria-pressed={people.includes(color)}
                className={people.includes(color) ? 'active' : ''}
                data-person-seat={color}
                disabled={disabled}
                onClick={() => {
                  const seats = togglePerson(people, color);
                  update({
                    people: seats.length,
                    personSeats: seats,
                    ...(seats.length === 1 ? { color: seats[0] } : {}),
                  });
                }}
              >
                <span className={`color-chip ${color.toLowerCase()}`} aria-hidden="true" />
                {nameIn(naming, color)}
              </button>
            ))}
          </div>
        </div>
      )}
      {count > 1 && <p className="hint">{strings.setupSharedScreen}</p>}
      {count === 0 && <p className="hint">{strings.setupWatchBotsHint}</p>}
      <button
        type="button"
        className="setup-next"
        disabled={disabled || sides.length === 0}
        onClick={() => setStep(next)}
      >
        {next === 'board' ? strings.setupPlayersNext : strings.setupPlayersNextLevel}
      </button>
    </div>
  );
}

function BoardStep({
  boards,
  modes,
  settings,
  update,
  setStep,
  disabled,
}: {
  boards: readonly BoardInfo[];
  modes: readonly ModeInfo[];
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  setStep: (step: SetupStep) => void;
  disabled: boolean;
}) {
  const combo = parseCombo(settings.mode, modes);
  const playable = comboBoards(combo, modes, boards).map((board) => board.id);
  const players = boards.find((board) => board.id === settings.board)?.players ?? 2;
  // The boards for the number of sides chosen; two facing across a rectangle first.
  const { chess: plain, games, shapes: more } = boardGroups(boards, players);
  const shuffled =
    combo.armies.length > 1 ||
    [...combo.armies, ...combo.rules].some((id) => modes.some((mode) => mode.id === id && modeIsShuffled(mode)));
  const card = (board: BoardInfo) => (
    <BoardCard
      key={board.id}
      board={board}
      playable={playable.includes(board.id)}
      settings={settings}
      update={update}
      setStep={setStep}
      disabled={disabled}
    />
  );
  return (
    <div className="setup-step" data-setup-step="board">
      <p className="hint">{strings.setupBoardIntro}</p>
      {playable.length === 0 && <p className="hint warning">{strings.setupNoBoards}</p>}
      {plain.length > 0 && games.length > 0 && <h3 className="board-group-title">{strings.boardGroupChess}</h3>}
      {plain.length > 0 && <div className="board-picks">{plain.map(card)}</div>}
      {games.length > 0 && (
        <>
          <h3 className="board-group-title">{strings.boardGroupGames}</h3>
          <p className="hint">{strings.boardGroupGamesHint}</p>
          <div className="board-picks games">{games.map(card)}</div>
        </>
      )}
      {more.length > 0 && (
        <>
          <h3 className="board-group-title">{players > 2 ? strings.setupPlayers(players) : strings.setupBoardsMore}</h3>
          {players > 2 && <p className="hint">{strings.setupBoardsMoreIntro}</p>}
          <div className="board-picks more">{more.map(card)}</div>
        </>
      )}
      <p className="hint">{strings.setupBoardsOther}</p>
      {shuffled && <p className="hint">{strings.setupShuffled}</p>}
    </div>
  );
}

function LevelCards({
  bot,
  level,
  fog,
  rating,
  crowns,
  disabled,
  onChange,
}: {
  bot: string;
  level: number;
  /** The game is played in the fog. */
  fog: boolean;
  /** The rating of the player in this kind of chess. */
  rating: number;
  /** The crowns won so far, by `crownKey`. */
  crowns: Readonly<Record<string, number>>;
  disabled: boolean;
  onChange: (level: number) => void;
}) {
  const fit = fitLevel(bot, rating, fog);
  return (
    <div className="field">
      <span>{strings.levelLabel}</span>
      {fit !== null && (
        <button
          type="button"
          className="ghost level-fit"
          data-level-fit={fit}
          title={strings.levelFitHint(rating)}
          disabled={disabled || fit === level}
          onClick={() => onChange(fit)}
        >
          {strings.levelFit}
        </button>
      )}
      <div className="level-cards" role="radiogroup" aria-label={strings.levelLabel}>
        {LEVELS.map((entry) => (
          <button
            key={entry}
            type="button"
            role="radio"
            aria-checked={level === entry}
            className={`level-card${level === entry ? ' active' : ''}${entry > LEVEL_COUNT ? ' unfair' : ''}`}
            data-level={entry}
            title={strings.levelTip(entry)}
            disabled={disabled}
            onClick={() => onChange(entry)}
          >
            {personaIcon(bot, entry) ? (
              <>
                <span className="level-face" aria-hidden="true">
                  <svg className="piece svg figure white" viewBox="0 0 100 100">
                    <Emblem icon={personaIcon(bot, entry) ?? ''} />
                  </svg>
                </span>
                <span className="level-persona">{strings.personaName(bot, entry)}</span>
              </>
            ) : (
              <span className="level-number">{entry}</span>
            )}
            <span className="level-title">{strings.levelName(entry)}</span>
            <span className="level-elo" title={strings.levelEloHint}>
              {strings.levelElo(levelElo(bot, entry, fog))}
            </span>
            <span
              className="level-crowns"
              data-crowns={crowns[crownKey(bot, entry)] ?? 0}
              title={strings.crownsHint}
              aria-label={strings.crownsWon(crowns[crownKey(bot, entry)] ?? 0)}
            >
              {Array.from({ length: MOST_CROWNS }, (_, index) => (
                <span key={index} className={index < (crowns[crownKey(bot, entry)] ?? 0) ? 'won' : ''}>
                  ♛
                </span>
              ))}
            </span>
          </button>
        ))}
      </div>
      <p className="hint level-name">{strings.levelTip(level)}</p>
    </div>
  );
}

/** The bots of single seats, where they are not the bot of all (roadmap 24). */
function SeatBots({
  colors,
  brains,
  variantId,
  naming,
  settings,
  update,
  disabled,
}: {
  colors: readonly Color[];
  brains: readonly BrainInfo[];
  variantId: string;
  naming: Naming;
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  disabled: boolean;
}) {
  const own = colors.filter((color) => settings.seatBots[color]).length;
  const change = (color: Color, bot: string, level: number): void => {
    const next = { ...settings.seatBots };
    if (bot === '') delete next[color];
    else next[color] = { bot, level };
    update({ seatBots: next });
  };
  return (
    <details className="advanced seat-bots">
      <summary>
        {strings.setupSeatBots}
        {own > 0 ? ` (${own})` : ''}
      </summary>
      <p className="hint">{strings.setupSeatBotsHint}</p>
      <div className="seat-list" data-naming={naming}>
        {colors.map((color) => {
          const seat = settings.seatBots[color];
          const brain = seat && brains.find((entry) => entry.id === seat.bot);
          return (
            <div key={color} className="seat-row" data-seat={color}>
              <span className="seat-name">
                <span className={`color-chip ${color.toLowerCase()}`} aria-hidden="true" />
                {nameIn(naming, color)}
              </span>
              <select
                className="seat-bot"
                aria-label={strings.botLabel}
                value={brain ? brain.id : ''}
                disabled={disabled}
                onChange={(event) => change(color, event.target.value, seat?.level ?? settings.level)}
              >
                <option value="">{strings.setupSeatSame}</option>
                {brains.map((entry) => (
                  <option key={entry.id} value={entry.id} disabled={!brainSupports(entry, variantId)}>
                    {brainSupports(entry, variantId) ? entry.id : strings.botOptionUnavailable(entry.id)}
                  </option>
                ))}
              </select>
              <select
                className="seat-level"
                aria-label={strings.levelLabel}
                value={brain?.levels ? seat?.level : ''}
                disabled={disabled || !brain?.levels}
                onChange={(event) => seat && change(color, seat.bot, Number(event.target.value))}
              >
                {!brain?.levels && <option value="">–</option>}
                {brain?.levels &&
                  LEVELS.map((level) => (
                    <option key={level} value={level}>
                      {strings.levelName(level)}
                    </option>
                  ))}
              </select>
            </div>
          );
        })}
      </div>
    </details>
  );
}

/** The steps a setup goes through: Cờ Tam Quốc has its own board and pieces, a ready-made variant
 * too. */
export function setupSteps(mode: string): SetupStep[] {
  return setupKind(mode) === 'mode'
    ? ['game', 'army', 'rules', 'players', 'board', 'prepare', 'level']
    : ['game', 'rules', 'players', 'level'];
}

/** What is asked of everybody; the other steps are for who wants other pieces, rules or a board. */
const MAIN_STEPS: readonly SetupStep[] = ['game', 'players', 'level'];

/** The people of the setup, for the armies they build: one person's colour may still be drawn. */
function setupPersons(settings: Settings, players: number): Color[] {
  return setupPeople(settings.color, Math.min(settings.people, players), settings.personSeats, players, 0);
}

export function SetupForm(props: SetupFormProps) {
  const {
    variants,
    modes,
    boards,
    brains,
    pieces,
    settings,
    update,
    prepare,
    updatePrepare,
    step,
    setStep,
    seedText,
    setSeedText,
    disabled,
    onStart,
    progress,
  } = props;
  const bot = brains.find((entry) => entry.id === settings.bot);
  const kind = setupKind(settings.mode);
  const combo = parseCombo(settings.mode, modes);
  const board = boards.find((entry) => entry.id === settings.board);
  const variant = variants.find((entry) => entry.id === settings.variant);
  const changed =
    kind === 'mode' &&
    ((prepare.kind !== 'usual' && arrangingRules(settings.mode, modes).length === 0) || prepare.bans > 0);
  // A game with other pieces than its own is not the one the engine of another program knows.
  const variantId = changed ? '' : setupVariantId(settings, boards);
  const playable = comboBoards(combo, modes, boards).map((entry) => entry.id);
  const chosen =
    kind === 'preset'
      ? Boolean(variant)
      : kind === 'kingdoms'
        ? kingdomsComposed(settings.mode) || variants.some((entry) => entry.id === variantId)
        : Boolean(board && playable.includes(board.id));
  const players = setupPlayers(settings, boards, variants);
  // One person's seat may still be drawn; it only matters here when there are several.
  const people = setupPersons(settings, players);
  const botCount = players - people.length;
  const botPlaysVariant = botCount === 0 || !bot || brainSupports(bot, variantId);
  const botSeats = playerColors(players).filter((color) =>
    people.length === 1 ? color !== settings.color : !people.includes(color),
  );
  const order = setupSteps(settings.mode);
  const naming = gameNaming(setupVariantId(settings, boards));
  /** Two sides with somebody at this computer: one may be given time or pieces. */
  const duel = chosen && players === 2 && people.length > 0;
  const duelNames = [
    people.length > 1 ? nameIn(naming, 'White') : strings.handicapByMe,
    people.length > 1 ? nameIn(naming, 'Black') : strings.handicapByThem,
  ] as const;

  // Armies or rules that the chosen board does not take: go to the first board that does, with as
  // many players if there is one. The card of the rule said so.
  const fitting = kind === 'mode' ? boardFor(combo, settings.board, modes, boards) : null;
  const wantedBoard = fitting !== null && fitting !== settings.board ? fitting : null;
  useEffect(() => {
    if (wantedBoard) update({ board: wantedBoard });
  }, [wantedBoard, update]);
  const arranging = arrangingRules(settings.mode, modes);

  const shown = order.includes(step) ? step : 'game';
  const game = gameOf(settings, modes);
  const [asksMore, setAsksMore] = useState(false);
  const customizing = asksMore || changed || !game?.plain || !MAIN_STEPS.includes(shown);
  const customize = (): void => {
    setAsksMore(true);
    setStep(kind === 'mode' ? 'army' : 'rules');
  };
  /** What was given away in the last game is in sight, and not folded up with the rest. */
  const [givesOdds] = useState(settings.handicap !== '' || settings.timeOdds !== DEFAULT_SETTINGS.timeOdds);

  const summary: Record<SetupStep, string> = {
    game: game ? strings.gameName(game.game.id) : kind === 'preset' ? strings.setupPreset : strings.gamesCustom,
    prepare: [
      // Pieces that a rule draws or shuffles are not chosen by hand, whatever was chosen last time.
      prepare.kind === 'usual' || arranging.length > 0
        ? strings.prepareUsual
        : prepare.kind === 'army'
          ? strings.prepareArmy
          : strings.preparePosition,
      ...(prepare.bans > 0 && (prepare.kind !== 'position' || arranging.length > 0)
        ? [strings.bansShort(prepare.bans)]
        : []),
    ].join(' · '),
    army: armyName(modes, combo.armies, board),
    rules:
      kind === 'preset'
        ? variant
          ? localName(variant)
          : ''
        : `${rulesName(modes, combo.rules)}${ownMap(prepare.map, chosenRules(settings.mode, modes)) ? ` · ${strings.mapOwnShort}` : ''}`,
    players: people.length === 0 ? strings.setupWatchBots : strings.setupSeatsShort(people.length, botCount),
    board: board ? localName(board) : '',
    level:
      botCount === 0
        ? strings.setupNoBots
        : bot?.levels
          ? strings.levelName(settings.level).replace(/^\d+ · /, '')
          : (bot?.id ?? ''),
  };
  const label: Record<SetupStep, string> = {
    game: strings.setupStepGame,
    prepare: strings.setupStepPrepare,
    army: strings.setupStepArmy,
    rules: kind === 'preset' ? strings.setupStepVariant : strings.setupStepRules,
    players: strings.setupStepPlayers,
    board: strings.setupStepBoard,
    level: strings.setupStepLevel,
  };

  return (
    <div className="setup wizard" data-step={shown}>
      <ol className="setup-steps" aria-label={strings.setupStepsLabel}>
        {(customizing ? order : MAIN_STEPS).map((id, index) => (
          <li key={id}>
            <button
              type="button"
              data-step={id}
              className={shown === id ? 'active' : ''}
              aria-current={shown === id ? 'step' : undefined}
              disabled={disabled}
              onClick={() => setStep(id)}
            >
              <span className="step-number">{index + 1}</span>
              <span className="step-text">
                <span>{label[id]}</span>
                <small>{summary[id]}</small>
              </span>
            </button>
          </li>
        ))}
        {!customizing && (
          <li>
            <button type="button" data-setup-customize="" disabled={disabled} onClick={customize}>
              <span className="step-number" aria-hidden="true">
                +
              </span>
              <span className="step-text">
                <span>{strings.setupCustomize}</span>
                <small>{strings.setupCustomizeWhat}</small>
              </span>
            </button>
          </li>
        )}
      </ol>

      {shown === 'game' && (
        <GamePicker
          modes={modes}
          boards={boards}
          variants={variants}
          settings={settings}
          disabled={disabled}
          onPick={(patch) => {
            update(patch);
            // A kind of chess is played with its own pieces, whatever was built for the last game.
            updatePrepare({ kind: 'usual', bans: 0 });
            setAsksMore(false);
            setStep('level');
          }}
          onPresets={() => {
            update({ mode: PRESET_MODE });
            setStep('rules');
          }}
          onCustomize={() => {
            if (kind !== 'mode') update({ mode: modes.find((entry) => entry.layer === 'army')?.id ?? settings.mode });
            setAsksMore(true);
            setStep('army');
          }}
        />
      )}

      {shown === 'army' && (
        <ArmyStep
          board={board}
          modes={modes}
          variants={variants}
          settings={settings}
          disabled={disabled}
          setStep={setStep}
          choose={(mode) => update({ mode })}
        />
      )}

      {shown === 'rules' && (
        <RulesStep
          variants={variants}
          modes={modes}
          boards={boards}
          settings={settings}
          update={update}
          prepare={prepare}
          updatePrepare={updatePrepare}
          setStep={setStep}
          disabled={disabled}
        />
      )}

      {shown === 'players' && (
        <PlayersStep
          partners={kind === 'preset' ? variant?.partners : undefined}
          combo={combo}
          players={players}
          people={people}
          next={kind === 'mode' && customizing ? 'board' : 'level'}
          boards={boards}
          modes={modes}
          settings={settings}
          update={update}
          setStep={setStep}
          disabled={disabled}
        />
      )}

      {shown === 'board' && (
        <BoardStep
          boards={boards}
          modes={modes}
          settings={settings}
          update={update}
          setStep={setStep}
          disabled={disabled}
        />
      )}

      {shown === 'prepare' && (
        <PrepareStep
          mode={settings.mode}
          modes={modes}
          board={settings.board}
          people={people}
          library={pieces}
          prepare={prepare}
          update={updatePrepare}
          disabled={disabled}
          onNext={() => setStep('level')}
        />
      )}

      {shown === 'level' && (
        <div className="setup-step" data-setup-step="level">
          <p className="setup-game" data-setup-game={game?.game.id ?? ''}>
            <strong>{summary.game}</strong>
            {game && !game.plain && <span className="chip">{strings.gamesCustom}</span>}
            {kind === 'mode' && summary.board !== summary.game && <span>{summary.board}</span>}
            {kind === 'preset' && variant && localName(variant) !== summary.game && <span>{localName(variant)}</span>}
          </p>
          {kind === 'kingdoms' && <p className="hint">{strings.setupKingdomsBoard}</p>}
          {botCount === 0 && <p className="hint no-bots">{strings.setupAllPeople}</p>}
          {botCount > 0 && (
            <>
              <label className="field">
                <span>{botCount > 1 ? strings.setupAllBots : strings.botLabel}</span>
                <select
                  name="bot"
                  value={settings.bot}
                  disabled={disabled}
                  onChange={(event) => update({ bot: event.target.value })}
                >
                  {brains.map((entry) => {
                    const plays = brainSupports(entry, variantId);
                    return (
                      <option key={entry.id} value={entry.id} disabled={!plays}>
                        {plays ? entry.id : strings.botOptionUnavailable(entry.id)}
                      </option>
                    );
                  })}
                </select>
              </label>
              {bot && <p className="hint">{localDescription(bot)}</p>}
              {bot && !botPlaysVariant && <p className="hint warning">{strings.botNotForVariant}</p>}
              {variantId === 'xiangqi' && <PikafishCard offer />}
              {isChessForStockfish(variantId) && <StockfishCard offer />}

              {bot?.levels ? (
                <LevelCards
                  bot={bot.id}
                  level={settings.level}
                  fog={variants.some((entry) => entry.id === variantId && entry.fog)}
                  rating={progress.ratings[gameOfVariant(variantId, boards)?.id ?? '']?.value ?? START_RATING}
                  crowns={progress.crowns}
                  disabled={disabled}
                  onChange={(level) => update({ level })}
                />
              ) : (
                bot && <p className="hint">{strings.setupNoBot}</p>
              )}
              {botCount > 1 && (
                <SeatBots
                  colors={botSeats}
                  brains={brains}
                  variantId={variantId}
                  naming={naming}
                  settings={settings}
                  update={update}
                  disabled={disabled}
                />
              )}
            </>
          )}

          {people.length === 1 && (
            <ColorField
              value={settings.color}
              players={players}
              naming={naming}
              disabled={disabled}
              onChange={(color) => update({ color })}
            />
          )}
          <ClockField value={settings.clock} disabled={disabled} name="clock" onChange={(clock) => update({ clock })} />
          {countsPoints(settings, variants) && (
            <SeriesField
              checked={settings.series}
              name="series"
              disabled={disabled}
              onChange={(series) => update({ series })}
            />
          )}

          <details className="advanced" open={givesOdds}>
            <summary>{duel ? strings.setupAdvancedOdds : strings.advanced}</summary>
            {duel && (
              <OddsField
                settings={settings}
                shared={people.length > 1}
                names={duelNames}
                disabled={disabled}
                update={update}
              />
            )}
            {duel && startsTheSame(settings.mode, modes, prepare) && (
              <HandicapField settings={settings} names={duelNames} disabled={disabled} update={update} />
            )}
            <label className="field">
              <span>{strings.seedLabel}</span>
              <input
                name="seed"
                type="text"
                inputMode="numeric"
                value={seedText}
                placeholder={strings.seedPlaceholder}
                title={strings.seedHint}
                disabled={disabled}
                onChange={(event) => setSeedText(event.target.value)}
              />
            </label>
            <p className="hint">{strings.seedHint}</p>
          </details>

          <button
            type="button"
            className="primary big start-game"
            disabled={disabled || !chosen || !settings.bot || !botPlaysVariant}
            onClick={onStart}
          >
            {kind === 'mode' && prepare.bans > 0 && (prepare.kind !== 'position' || arranging.length > 0)
              ? strings.startDraft
              : people.length === 0
                ? strings.startWatching
                : strings.startGame}
          </button>
        </div>
      )}
    </div>
  );
}
