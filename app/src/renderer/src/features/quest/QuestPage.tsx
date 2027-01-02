// The adventure (roadmap 51): runs of battles against the bots, with an army that grows, relics,
// potions, gear, shops, camps and events. The host holds the run and decides everything; this page
// shows what it tells and sends what the player chooses. A battle is a game like any other: the app
// opens it on the board (`onFight`).
import { type ReactNode, useCallback, useEffect, useRef, useState } from 'react';
import type {
  PieceEntry,
  QuestAction,
  QuestCodex,
  QuestEntry,
  QuestLoot,
  QuestMission,
  QuestModeInfo,
  QuestNode,
  QuestPerk,
  QuestUnit,
  QuestView,
  Response,
} from '../../../../shared/protocol/index';
import { PieceImage } from '../../shared/board/PieceIcon';
import {
  type QuestMeta,
  dayOf,
  loadMeta,
  openLevel,
  perksBrought,
  saveMeta,
  weeklyName,
  weeklySeed,
  withClaim,
  withEnded,
  withPerk,
} from './meta';
import { type Seen, loadSeen, saveSeen, withSeen } from './collection';
import { QuestCollection } from './QuestCollection';
import { LevelPicker, QuestHistory, QuestMissions, QuestPerkShop } from './QuestMeta';
import { QuestPuzzleStage } from './QuestPuzzleStage';
import { QuestTable } from './QuestTable';
import { QuestBans, QuestDetourCard } from './QuestTerms';
import { QuestTrialCard } from './QuestTrialCard';
import {
  type LootFace,
  type QuestRecords,
  type TrialBrief,
  costText,
  dailyDate,
  dailySeed,
  entryOf,
  freshSeed,
  isFight,
  isOpen,
  loadRecords,
  lootFace,
  nodeIcon,
  noteText,
  pieceOf,
  questFeats,
  recordKey,
  recordLine,
  runNews,
  saveRecords,
  SLOT_FILES,
  SLOTS,
  slotRows,
  slotSquare,
  trialGoalText,
  typedSeed,
  unitsBySlot,
  unlockText,
  withRun,
  withSight,
} from './quest';
import { QuestIcon } from '../../shared/board/QuestIcon';
import { language, localDescription, localName, strings } from '../../shared/i18n/strings';
import type { QuestFeats } from '../../shared/lib/progress';
import type { Settings } from '../../shared/lib/settings';
import { playSound } from '../../shared/lib/sound';
import { liftedBy, traitRows } from '../../shared/lib/synergy';
import { TraitChips, TraitList } from '../../shared/board/SynergyPanel';
import { ask } from '../../shared/lib/transport';

interface QuestPageProps {
  /** The pieces of the catalog, for their pictures; null while they load. */
  pieces: PieceEntry[] | null;
  /** The app is busy with something else. */
  disabled: boolean;
  /** How boards are shown, and whether the sounds of the game are on. */
  settings: Settings;
  /** What the runs add up to, whenever it changes: for the achievements. */
  onFeats: (feats: QuestFeats) => void;
  /** Opens the battle the run stands before on the board, with what the board says of a trial;
   * resolves to false when it could not. */
  onFight: (trial?: TrialBrief) => Promise<boolean>;
  /** Opens the card of a piece. */
  onOpenPiece: (id: string) => void;
}

/** A unit is being chosen for something: gear to wear, a mark or a medal to bear, training. */
interface Choosing {
  prompt: string;
  allows: (unit: QuestUnit) => boolean;
  action: (unit: number) => QuestAction;
}

/** Height of a floor of the map, in CSS pixels. */
const FLOOR = 62;
/** The ranks of an enemy that comes as a horde. */
const HORDE_RANKS = 3;

const text = noteText;

export function QuestPage({ pieces, disabled, settings, onFeats, onFight, onOpenPiece }: QuestPageProps) {
  const sound = settings.sound;
  const [codex, setCodex] = useState<QuestCodex | null>(null);
  /** undefined: not asked yet; null: no run. */
  const [quest, setQuest] = useState<QuestView | null | undefined>(undefined);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [records, setRecords] = useState<QuestRecords>(loadRecords);
  const [meta, setMeta] = useState<QuestMeta>(loadMeta);
  const [seen, setSeen] = useState<Seen>(loadSeen);
  /** The unit picked in the army, to move, look at or dismiss. */
  const [picked, setPicked] = useState<number | null>(null);
  const [choosing, setChoosing] = useState<Choosing | null>(null);
  /** The player asked for the list of modes although a run is over or still going. */
  const [fresh, setFresh] = useState(false);
  const [leaving, setLeaving] = useState(false);
  /** The relics the last step brought: they bounce once. */
  const [gained, setGained] = useState<readonly string[]>([]);
  const shown = useRef<QuestView | null>(null);

  const take = useCallback((res: Response): boolean => {
    if (res.type === 'Quest') {
      setQuest(res.quest ?? null);
      return true;
    }
    setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    return false;
  }, []);

  useEffect(() => {
    void ask({ type: 'QuestCodex' }).then((res) => {
      if (res.type === 'QuestCodex') setCodex(res.codex);
      else setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    });
    void ask({ type: 'QuestState' }).then(take);
  }, [take]);

  // A run that is over is counted once, however often its last page is looked at.
  useEffect(() => {
    if (!quest) return;
    setRecords((before) => {
      const next = withRun(withSight(before, quest), quest);
      if (next !== before) saveRecords(next);
      return next;
    });
  }, [quest]);
  useEffect(() => onFeats(questFeats(records)), [records, onFeats]);
  // So are its shards, its line in the list of runs, and the level it opens (roadmap 60).
  useEffect(() => {
    if (!quest || !codex) return;
    const levels = codex.modes.find((entry) => entry.entry.id === quest.mode)?.levels ?? false;
    setMeta((before) => {
      const next = withEnded(before, quest, levels ? codex.curses.length : 0, new Date());
      if (next !== before) saveMeta(next);
      return next;
    });
  }, [quest, codex]);

  // What a run shows is met: the collection keeps it (roadmap 67).
  useEffect(() => {
    if (!quest) return;
    setSeen((before) => {
      const next = withSeen(before, quest);
      if (next !== before) saveSeen(next);
      return next;
    });
  }, [quest]);

  /** Changes what lasts between runs: a perk bought, the shards of a mission taken. */
  const changeMeta = (change: (before: QuestMeta) => QuestMeta): void => {
    const next = change(meta);
    if (next === meta) return;
    saveMeta(next);
    setMeta(next);
  };

  // What the step just taken brought.
  useEffect(() => {
    const before = shown.current;
    shown.current = quest ?? null;
    if (!before || !quest || before === quest) return;
    const news = runNews(before, quest);
    setGained(news.relics);
    if (news.sound && sound) playSound(news.sound);
  }, [quest, sound]);

  const send = async (request: Parameters<typeof ask>[0]): Promise<boolean> => {
    setBusy(true);
    setError(null);
    const res = await ask(request);
    setBusy(false);
    return take(res);
  };

  const act = (action: QuestAction): void => {
    setChoosing(null);
    void send({ type: 'QuestAct', action });
  };

  const begin = async ({ mode, warband, endless, level, seed: typed }: RunStart): Promise<void> => {
    const now = new Date();
    // A run of the calendar has the seed of its day; any other the one typed, or a fresh one.
    const seed = mode.daily ? dailySeed(now) : mode.weekly ? weeklySeed(now) : (typed ?? freshSeed());
    // A run of the calendar is the same for everybody: the host takes neither a level nor perks.
    const perks = codex && mode.levels ? perksBrought(meta, codex.perks) : [];
    const request = {
      type: 'QuestBegin' as const,
      mode: mode.entry.id,
      warband,
      seed,
      endless,
      ...(mode.levels && level > 0 ? { level } : {}),
      ...(perks.length > 0 ? { perks } : {}),
    };
    if (await send(request)) {
      setFresh(false);
      setPicked(null);
    }
  };

  const abandon = async (): Promise<void> => {
    setLeaving(false);
    await send({ type: 'QuestAbandon' });
  };

  const fight = async (trial?: TrialBrief): Promise<void> => {
    setBusy(true);
    setError(null);
    await onFight(trial);
    setBusy(false);
  };

  if (!codex || quest === undefined) {
    return (
      <section className="quest-page" data-quest="loading">
        {error ? (
          <p className="error" role="alert">
            {strings.errorPrefix}: {error}
          </p>
        ) : (
          <p className="hint">{strings.questLoading}</p>
        )}
      </section>
    );
  }

  const locked = busy || disabled;

  if (quest === null || fresh) {
    return (
      <section className="quest-page" data-quest="start">
        <QuestStart
          codex={codex}
          records={records}
          meta={meta}
          seen={seen}
          pieces={pieces}
          running={quest !== null && quest.stage.at !== 'over'}
          disabled={locked}
          onBegin={(start) => void begin(start)}
          onBuy={(perk) => changeMeta((before) => withPerk(before, perk))}
          onClaim={(mission) => changeMeta((before) => withClaim(before, mission, dayOf(new Date())))}
          onBack={quest ? () => setFresh(false) : undefined}
        />
        {error && (
          <p className="error" role="alert">
            {strings.errorPrefix}: {error}
          </p>
        )}
      </section>
    );
  }

  const mode = codex.modes.find((entry) => entry.entry.id === quest.mode);
  const record = records.modes[recordKey(quest.mode, quest.endless)];
  const stage = quest.stage;
  const fighting = stage.at === 'battle' && stage.started;
  const bySlot = unitsBySlot(quest.roster);
  const pickedUnit = quest.roster.find((unit) => unit.id === picked);

  /** Draws a piece of the catalog; its letter while the catalog loads. */
  const art = (id: string, color: 'White' | 'Black' = 'White'): ReactNode => {
    const info = pieces?.find((entry) => entry.card.info.id === id)?.card.info;
    return info ? (
      <PieceImage piece={info} kind={id} color={color} />
    ) : (
      <span className="quest-letter">{pieceOf(codex, id)?.symbol ?? '?'}</span>
    );
  };

  const pieceName = (id: string): string => {
    const piece = pieceOf(codex, id);
    return piece ? localName(piece) : id;
  };

  /** Races and classes by name, in one line. */
  const traitNames = (ids: readonly string[]): string =>
    codex.traits
      .filter((entry) => ids.includes(entry.id))
      .map(localName)
      .join(' · ');

  const unitTitle = (unit: QuestUnit): string => {
    const gear = unit.gear ? entryOf(codex.gear, unit.gear) : undefined;
    const mark = unit.mark ? entryOf(codex.marks, unit.mark) : undefined;
    const medal = unit.medal ? entryOf(codex.medals, unit.medal) : undefined;
    return [
      pieceName(unit.piece),
      gear ? localName(gear) : '',
      mark ? localName(mark) : '',
      medal ? localName(medal) : '',
      unit.wounded ? strings.questWounded : '',
    ]
      .filter(Boolean)
      .join(' · ');
  };

  /** The trial the run stands at, and what it asks for in words. */
  const trial = stage.at === 'battle' ? codex.trials.find((entry) => entry.entry.id === stage.trial) : undefined;
  const trialGoal = trial && stage.at === 'battle' ? trialGoalText(trial.goal, pieceName(stage.quarry ?? '')) : '';
  const pickedMark = pickedUnit?.mark ? entryOf(codex.marks, pickedUnit.mark) : undefined;
  const pickedMedal = pickedUnit?.medal ? entryOf(codex.medals, pickedUnit.medal) : undefined;

  const pressSlot = (slot: number): void => {
    const unit = bySlot.get(slot);
    if (choosing) {
      if (unit && choosing.allows(unit)) act(choosing.action(unit.id));
      return;
    }
    if (picked !== null && pickedUnit && pickedUnit.slot !== slot && !fighting) {
      setPicked(null);
      act({ kind: 'place', unit: picked, slot });
      return;
    }
    setPicked(unit && unit.id !== picked ? unit.id : null);
  };

  /** Takes or buys something; gear, a mark and a medal first ask which unit gets them. */
  const gain = (loot: QuestLoot, action: (unit?: number) => QuestAction): void => {
    const choose = (prompt: string, allows: Choosing['allows']): void => {
      setPicked(null);
      setChoosing({ prompt, allows, action: (unit) => action(unit) });
    };
    switch (loot.kind) {
      case 'mark': {
        const mark = entryOf(codex.marks, loot.id);
        // Any unit may bear a mark, the leader too; the host refuses one that would gain nothing.
        return choose(strings.questChooseBearer(mark ? localName(mark) : loot.id), () => true);
      }
      case 'medal': {
        const medal = entryOf(codex.medals, loot.id);
        // A medal is about a unit that may fall in a battle: the leader bears none.
        return choose(strings.questChooseDecorated(medal ? localName(medal) : loot.id), (unit) => !unit.leader);
      }
      case 'gear': {
        const gear = entryOf(codex.gear, loot.id);
        return choose(
          strings.questChooseWearer(gear ? localName(gear) : loot.id),
          // An emblem makes a unit one of a race or class: not one that is of it already.
          (unit) => !unit.leader && !(gear?.emblem && pieceOf(codex, unit.piece)?.traits.includes(gear.emblem)),
        );
      }
      case 'unit':
      case 'relic':
      case 'potion':
      case 'gold':
      case 'life':
        return act(action());
    }
  };

  const lootCard = (
    loot: QuestLoot,
    key: string,
    options: { price?: number; gone?: boolean; disabled?: boolean; onTake: () => void },
  ): ReactNode => {
    const face: LootFace = lootFace(codex, loot);
    const unit = loot.kind === 'unit' ? pieceOf(codex, loot.piece) : undefined;
    const lifts = unit ? liftedBy(codex.traits, quest.traits, unit).map(localName) : [];
    return (
      <button
        key={key}
        type="button"
        className={`quest-loot${face.rarity ? ` rarity-${face.rarity}` : ''}${options.gone ? ' gone' : ''}`}
        data-loot={face.kind}
        disabled={locked || options.gone || options.disabled}
        onClick={options.onTake}
      >
        <span className="quest-loot-art">{face.piece ? art(face.piece) : <QuestIcon icon={face.icon} />}</span>
        <span className="quest-loot-kind">{strings.questLootKind[face.kind]}</span>
        <span className="quest-loot-name">{face.name}</span>
        {face.note && <span className="quest-loot-note">{face.note}</span>}
        {unit && unit.traits.length > 0 && <span className="quest-loot-traits">{traitNames(unit.traits)}</span>}
        {lifts.length > 0 && (
          <span className="trait-lifts" data-lifts={lifts.length}>
            ▲ {strings.synergyLifts(lifts)}
          </span>
        )}
        {options.price !== undefined && (
          <span className="quest-price" data-price={options.price}>
            <QuestIcon icon="coin" /> {options.price}
          </span>
        )}
      </button>
    );
  };

  const stagePanel = (): ReactNode => {
    switch (stage.at) {
      case 'path':
        return (
          <div className="quest-stage" data-stage="path">
            <h2>{strings.questChooseStep}</h2>
            <p className="hint">{strings.questChooseStepHint}</p>
          </div>
        );
      case 'battle': {
        const foe = codex.foes.find((entry) => entry.entry.id === stage.foe);
        const arena = codex.arenas.find((entry) => entry.entry.id === stage.arena);
        const twist = stage.twist ? entryOf(codex.twists, stage.twist) : undefined;
        const detour = quest.detour ? entryOf(codex.detours, quest.detour) : undefined;
        // A trial is fought against an enemy of a plain battle: the stage says `battle` of it.
        const fought = trial ? 'trial' : stage.kind;
        return (
          <div className="quest-stage" data-stage="battle" data-battle={fought}>
            <h2>
              <QuestIcon icon={foe?.entry.icon ?? nodeIcon(fought)} /> {strings.questNodeName[fought]}:{' '}
              {foe ? localName(foe.entry) : stage.foe}
            </h2>
            {foe && <p>{localDescription(foe.entry)}</p>}
            {trial && (
              <QuestTrialCard
                trial={trial}
                goal={trialGoal}
                turns={stage.deadline}
                quarry={
                  stage.quarry && (
                    <button
                      type="button"
                      className="quest-enemy-piece"
                      title={pieceName(stage.quarry)}
                      data-quarry={stage.quarry}
                      onClick={() => onOpenPiece(stage.quarry ?? '')}
                    >
                      {art(stage.quarry, 'Black')}
                    </button>
                  )
                }
              />
            )}
            <div className="quest-enemy" aria-label={strings.questEnemyPieces}>
              {stage.enemy.map((id) => (
                <button
                  key={id}
                  type="button"
                  className="quest-enemy-piece"
                  title={pieceName(id)}
                  data-piece={id}
                  onClick={() => onOpenPiece(id)}
                >
                  {art(id, 'Black')}
                </button>
              ))}
            </div>
            <p className="hint">{strings.questEnemyHint}</p>
            {stage.enemy_traits.length > 0 && (
              <div
                className="quest-enemy-traits"
                data-enemy-traits={stage.enemy_traits.filter((count) => count.reached > 0).length}
              >
                <span>{strings.synergyOf(strings.synergyEnemySide)}</span>
                <TraitChips
                  rows={traitRows(codex.traits, stage.enemy_traits)}
                  label={strings.synergyTitle}
                  onlyReached
                />
              </div>
            )}
            {stage.enemy_potions.length > 0 && (
              <div className="quest-enemy-potions" data-enemy-potions={stage.enemy_potions.length}>
                <span>{strings.questEnemyPotions}</span>
                <ul className="quest-items">
                  {stage.enemy_potions.map((id, index) => (
                    <QuestItem key={`${id}-${index}`} entry={entryOf(codex.potions, id)} id={id} kind="enemy-potion" />
                  ))}
                </ul>
              </div>
            )}
            {quest.bans.length > 0 && <QuestBans bans={quest.bans} />}
            <ul className="quest-facts">
              {foe?.rules && (
                <li data-foe-rules="">
                  <QuestIcon icon="scroll" /> <b>{strings.questEnemyRules(localName(foe.rules))}</b>:{' '}
                  {localDescription(foe.rules)}
                </li>
              )}
              {twist && (
                <li data-twist={twist.id}>
                  <QuestIcon icon="die" /> <b>{strings.questTwist(localName(twist))}</b>: {localDescription(twist)}
                </li>
              )}
              {arena && (
                <li data-arena={stage.arena}>
                  <QuestIcon icon={arena.entry.icon} /> <b>{localName(arena.entry)}</b>: {localDescription(arena.entry)}
                  {arena.width > SLOT_FILES && ` ${strings.questBoardSize(arena.width, arena.height)}`}
                </li>
              )}
              {stage.sides > 2 && (
                <li data-sides={stage.sides}>
                  <QuestIcon icon="banner" /> {strings.questThreeSides}
                </li>
              )}
              {(foe?.ranks === HORDE_RANKS || mode?.horde) && (
                <li data-ranks={HORDE_RANKS}>
                  <QuestIcon icon="horn" /> {strings.questThreeRanks}
                </li>
              )}
              <li>
                <QuestIcon icon="book" /> {strings.questBotLevel(stage.level)}
              </li>
              {!trial && (
                <li data-deadline={stage.deadline || undefined}>
                  <QuestIcon icon={stage.survive > 0 || stage.deadline > 0 ? 'hourglass' : 'crown'} />{' '}
                  {stage.survive > 0
                    ? strings.questSurvive(stage.survive)
                    : stage.deadline > 0
                      ? strings.questDeadline(stage.deadline)
                      : strings.questTakeLeader}
                </li>
              )}
              {stage.tries > 0 && (
                <li>
                  <QuestIcon icon="skull" /> {strings.questTries(stage.tries)}
                </li>
              )}
            </ul>
            {mode?.stakes && (
              <div className="quest-stake" data-stake={stage.stake}>
                <span>
                  <QuestIcon icon="coin" /> <b>{strings.questStake(stage.stake)}</b>
                </span>
                <button
                  type="button"
                  data-raise=""
                  disabled={locked || !stage.raises}
                  onClick={() => act({ kind: 'raise' })}
                >
                  {strings.questRaise}
                </button>
                <p className="hint">{strings.questStakeNote}</p>
              </div>
            )}
            {detour && <QuestDetourCard detour={detour} disabled={locked} onTake={() => act({ kind: 'detour' })} />}
            {quest.auto && <p className="notice">{strings.questAutoBattle}</p>}
            <button
              type="button"
              className="primary quest-fight"
              data-auto={quest.auto || undefined}
              disabled={locked}
              onClick={() =>
                void fight(
                  trial && {
                    text: strings.questTrialBadge(localName(trial.entry), trialGoal),
                    turns: stage.deadline,
                  },
                )
              }
            >
              {quest.auto
                ? stage.started
                  ? strings.questWatchResume
                  : strings.questWatchBattle
                : stage.started
                  ? strings.questResumeBattle
                  : trial
                    ? strings.questTrialStart
                    : strings.questStartBattle}
            </button>
            {!stage.started && <p className="hint">{strings.questFormationHint}</p>}
          </div>
        );
      }
      case 'reward':
        return (
          <div className="quest-stage" data-stage="reward">
            <h2>{strings.questRewardTitle}</h2>
            {stage.gold > 0 && (
              <p className="quest-gain">
                <QuestIcon icon="coin" /> {strings.questGoldGained(stage.gold)}
              </p>
            )}
            {stage.groups.map((group, at) => (
              <div key={at} className={`quest-group${group.taken ? ' taken' : ''}`} data-group={at}>
                <p className="quest-group-title">{group.taken ? strings.questGroupTaken : strings.questGroupChoose}</p>
                <div className="quest-loots">
                  {group.loot.map((loot, index) =>
                    lootCard(loot, `${at}-${index}`, {
                      gone: group.taken,
                      onTake: () =>
                        gain(loot, (unit) => ({
                          kind: 'take',
                          group: at,
                          index,
                          ...(unit !== undefined ? { unit } : {}),
                        })),
                    }),
                  )}
                </div>
              </div>
            ))}
            <button
              type="button"
              className="primary quest-next"
              disabled={locked}
              onClick={() => act({ kind: 'next' })}
            >
              {strings.questGoOn}
            </button>
          </div>
        );
      case 'shop':
        return (
          <div className="quest-stage" data-stage="shop">
            <h2>
              <QuestIcon icon="shop" /> {strings.questNodeName.shop}
            </h2>
            <p className="hint">{strings.questShopHint}</p>
            {quest.coupons > 0 && (
              <p className="notice" data-coupon-note="">
                {strings.questCouponNote(quest.coupons)}
              </p>
            )}
            <div className="quest-loots">
              {stage.stock.map((ware, index) =>
                lootCard(ware.loot, String(index), {
                  price: ware.price,
                  gone: ware.sold,
                  disabled: ware.price > quest.gold,
                  onTake: () =>
                    gain(ware.loot, (unit) => ({ kind: 'buy', index, ...(unit !== undefined ? { unit } : {}) })),
                }),
              )}
            </div>
            <div className="quest-restock">
              <button
                type="button"
                data-restock={stage.restock}
                disabled={locked || stage.restock > quest.gold}
                onClick={() => act({ kind: 'restock' })}
              >
                {strings.questRestock(stage.restock)}
              </button>
              <span className="hint">{strings.questRestockNote}</span>
            </div>
            <button
              type="button"
              className="primary quest-next"
              disabled={locked}
              onClick={() => act({ kind: 'next' })}
            >
              {strings.questLeave}
            </button>
          </div>
        );
      case 'camp': {
        const options: [string, string, boolean, () => void][] = [
          ['rest', 'heart', stage.rest, () => act({ kind: 'camp', option: 'rest' })],
          [
            'train',
            'anvil',
            quest.roster.some((unit) => unit.trains),
            () => {
              setPicked(null);
              setChoosing({
                prompt: strings.questChooseTrainee,
                allows: (unit) => unit.trains,
                action: (unit) => ({ kind: 'camp', option: 'train', unit }),
              });
            },
          ],
          ['brew', 'flask', stage.brew, () => act({ kind: 'camp', option: 'brew' })],
          ['muster', 'banner', stage.muster, () => act({ kind: 'camp', option: 'muster' })],
        ];
        return (
          <div className="quest-stage" data-stage="camp">
            <h2>
              <QuestIcon icon="camp" /> {strings.questNodeName.camp}
            </h2>
            <p className="hint">{strings.questCampHint}</p>
            <div className="quest-options">
              {options.map(([id, icon, open, run]) => (
                <button
                  key={id}
                  type="button"
                  className="quest-option"
                  data-camp={id}
                  disabled={locked || !open}
                  onClick={run}
                >
                  <QuestIcon icon={icon} />
                  <b>{strings.questCampOption[id]?.[0]}</b>
                  <span>{strings.questCampOption[id]?.[1]}</span>
                </button>
              ))}
            </div>
            <button type="button" className="quest-next" disabled={locked} onClick={() => act({ kind: 'next' })}>
              {strings.questLeave}
            </button>
          </div>
        );
      }
      case 'event': {
        const event = entryOf(codex.events, stage.id);
        return (
          <div className="quest-stage" data-stage="event" data-event={stage.id}>
            <h2>
              <QuestIcon icon={event?.icon ?? 'event'} /> {event ? localName(event) : stage.id}
            </h2>
            {event && <p className="quest-story">{text(event)}</p>}
            <div className="quest-answers">
              {event?.options.map((option, index) => (
                <button
                  key={index}
                  type="button"
                  className="quest-answer"
                  data-answer={index}
                  disabled={locked || stage.affordable[index] === false}
                  onClick={() => act({ kind: 'answer', option: index })}
                >
                  {language() === 'en' && option.label_en ? option.label_en : option.label}
                </button>
              ))}
            </div>
          </div>
        );
      }
      case 'upgrade': {
        const unit = quest.roster.find((entry) => entry.id === stage.unit);
        return (
          <div className="quest-stage" data-stage="upgrade">
            <h2>
              <QuestIcon icon="anvil" /> {strings.questUpgradeTitle(unit ? pieceName(unit.piece) : '')}
            </h2>
            <div className="quest-loots">
              {stage.options.map((id, index) =>
                lootCard({ kind: 'unit', piece: id }, id, { onTake: () => act({ kind: 'promote', index }) }),
              )}
            </div>
            <button type="button" className="quest-next" disabled={locked} onClick={() => act({ kind: 'next' })}>
              {strings.questKeepAsIs}
            </button>
          </div>
        );
      }
      case 'puzzle':
        return (
          <QuestPuzzleStage
            stage={stage}
            settings={settings}
            disabled={locked}
            onRun={take}
            onSkip={() => act({ kind: 'next' })}
          />
        );
      case 'over':
        return (
          <div className={`quest-stage quest-over${stage.won ? ' won' : ''}`} data-stage="over" data-won={stage.won}>
            <h2>
              <QuestIcon icon={stage.won ? 'crown' : 'skull'} /> {stage.won ? strings.questWon : strings.questLost}
            </h2>
            <p className="quest-score">
              {strings.questScore(quest.score)}
              {quest.heat > 0 && <span className="quest-heat">{strings.questLevelHeat(quest.heat)}</span>}
            </p>
            <p className="quest-gain" data-shards={quest.shards}>
              <QuestIcon icon="crystal" /> {strings.questShardsGained(quest.shards)}
            </p>
            <ul className="quest-facts">
              <li>{strings.questStatSteps(quest.stats.steps)}</li>
              <li>{strings.questStatBattles(quest.stats.battles, quest.stats.elites, quest.stats.bosses)}</li>
              {quest.stats.trials + quest.stats.puzzles > 0 && (
                <li data-side-steps="">{strings.questStatSide(quest.stats.trials, quest.stats.puzzles)}</li>
              )}
              {quest.stats.detours > 0 && <li data-detours="">{strings.questStatDetours(quest.stats.detours)}</li>}
              <li>{strings.questStatLost(quest.stats.lost)}</li>
              <li>{strings.questStatGold(quest.stats.gold)}</li>
              <li>{strings.questBest(record?.best ?? quest.score)}</li>
              {quest.acts === 0 && <li>{strings.questFar(record?.far ?? quest.stats.steps)}</li>}
            </ul>
            {stage.continues && (
              <>
                <button
                  type="button"
                  className="primary quest-continue"
                  disabled={locked}
                  onClick={() => act({ kind: 'continue' })}
                >
                  <QuestIcon icon="infinity" /> {strings.questContinue}
                </button>
                <p className="hint">{strings.questContinueNote}</p>
              </>
            )}
            <button
              type="button"
              className={`quest-new${stage.continues ? '' : ' primary'}`}
              disabled={locked}
              onClick={() => setFresh(true)}
            >
              {strings.questNewRun}
            </button>
          </div>
        );
    }
  };

  const daily = mode?.daily ? dailyDate(quest.seed) : mode?.weekly ? weeklyName(quest.seed) : null;

  return (
    <section className="quest-page" data-quest="run" data-stage-at={stage.at}>
      <header className="quest-bar" data-endless={quest.endless}>
        <div className="quest-bar-title">
          <QuestIcon icon={mode?.entry.icon ?? 'tower'} />
          <div>
            <h1>
              {mode ? localName(mode.entry) : quest.mode}
              {quest.endless ? ` · ${strings.questEndless}` : ''}
            </h1>
            <p>
              {quest.acts > 1
                ? strings.questActOf(quest.act, quest.acts)
                : quest.acts === 0
                  ? strings.questAct(quest.act)
                  : ''}{' '}
              {strings.questFloor(quest.floor)}
              {daily ? ` · ${daily}` : ''}
              {!daily && (
                <span className="quest-seed" data-quest-seed={quest.seed}>
                  {' · '}
                  {strings.questSeedOf(quest.seed)}
                </span>
              )}
            </p>
          </div>
        </div>
        <div className="quest-bar-stats">
          <span
            className="quest-lives"
            data-lives={quest.lives}
            title={strings.questLives(quest.lives, quest.max_lives)}
          >
            {Array.from({ length: quest.max_lives }, (_, index) => (
              <QuestIcon key={index} icon="heart" className={index < quest.lives ? 'full' : 'empty'} />
            ))}
          </span>
          <span className="quest-gold" data-gold={quest.gold} title={strings.questGold}>
            <QuestIcon icon="coin" /> {quest.gold}
          </span>
          <span className="quest-points" title={strings.questScoreTitle}>
            <QuestIcon icon="flag" /> {quest.score}
          </span>
          {quest.heat > 0 && (
            <span className="quest-heat" data-heat={quest.heat} title={strings.questLevelName(quest.level)}>
              {strings.questLevelHeat(quest.heat)}
            </span>
          )}
          {quest.coupons > 0 && (
            <span className="quest-owed" data-coupons={quest.coupons} title={strings.questCouponsTitle}>
              <QuestIcon icon="scroll" /> {strings.questCoupons(quest.coupons)}
            </span>
          )}
          {quest.pledged > 0 && (
            <span className="quest-owed" data-pledged={quest.pledged} title={strings.questPledgedTitle}>
              <QuestIcon icon="hourglass" /> {strings.questPledged(quest.pledged)}
            </span>
          )}
        </div>
        {stage.at !== 'over' &&
          (leaving ? (
            <span className="quest-leave">
              {strings.questAbandonAsk}
              <button
                type="button"
                className="danger"
                data-abandon="yes"
                disabled={locked}
                onClick={() => void abandon()}
              >
                {strings.questAbandonYes}
              </button>
              <button type="button" onClick={() => setLeaving(false)}>
                {strings.questAbandonNo}
              </button>
            </span>
          ) : (
            <button
              type="button"
              className="quest-abandon"
              data-abandon="ask"
              disabled={locked}
              onClick={() => setLeaving(true)}
            >
              {strings.questAbandon}
            </button>
          ))}
      </header>

      {error && (
        <p className="error" role="alert">
          {strings.errorPrefix}: {error}
        </p>
      )}

      <div className="quest-columns">
        <div className="quest-main">
          {stagePanel()}
          {quest.table.length > 0 && <QuestTable codex={codex} table={quest.table} />}
          <QuestMap quest={quest} disabled={locked || stage.at !== 'path'} onGo={(node) => act({ kind: 'go', node })} />
          {quest.notes.length > 0 && (
            <ul className="quest-notes" aria-label={strings.questNotes}>
              {quest.notes.map((note, index) => (
                <li key={index}>{text(note)}</li>
              ))}
            </ul>
          )}
        </div>

        <aside className="quest-side">
          <h3>
            {strings.questArmy} <small>{strings.questArmyWorth(quest.roster.length, costText(quest.worth))}</small>
            {quest.roster_cap < SLOTS && (
              <small data-roster-cap={quest.roster_cap}> · {strings.questArmyCap(quest.roster_cap)}</small>
            )}
          </h3>
          {choosing && (
            <p className="quest-choosing" role="status">
              {choosing.prompt}{' '}
              <button type="button" onClick={() => setChoosing(null)}>
                {strings.questCancel}
              </button>
            </p>
          )}
          <div className={`quest-formation${choosing ? ' choosing' : ''}`}>
            {slotRows().map((row, rank) => (
              <div key={rank} className="quest-rank">
                {row.map((slot) => {
                  const unit = bySlot.get(slot);
                  const open = choosing ? unit !== undefined && choosing.allows(unit) : true;
                  return (
                    <button
                      key={slot}
                      type="button"
                      className={`quest-slot${unit ? ' held' : ''}${unit?.id === picked ? ' picked' : ''}${unit?.wounded ? ' wounded' : ''}${unit?.leader ? ' leader' : ''}${choosing && open ? ' offered' : ''}`}
                      data-slot={slotSquare(slot)}
                      data-unit={unit?.piece}
                      title={unit ? unitTitle(unit) : slotSquare(slot)}
                      disabled={locked || !open}
                      onClick={() => pressSlot(slot)}
                    >
                      {unit && art(unit.piece)}
                      {unit?.gear && (
                        <QuestIcon
                          icon={entryOf(codex.gear, unit.gear)?.icon ?? 'shield'}
                          className="quest-gear-mark"
                        />
                      )}
                      {unit?.mark && (
                        <QuestIcon icon={entryOf(codex.marks, unit.mark)?.icon ?? 'seal'} className="quest-engraving" />
                      )}
                      {unit?.medal && (
                        <QuestIcon
                          icon={entryOf(codex.medals, unit.medal)?.icon ?? 'trophy'}
                          className="quest-medal-mark"
                        />
                      )}
                      {unit?.wounded && <QuestIcon icon="cross" className="quest-wound-mark" />}
                    </button>
                  );
                })}
              </div>
            ))}
          </div>
          {pickedUnit ? (
            <div className="quest-unit" data-picked={pickedUnit.piece}>
              <b>{pieceName(pickedUnit.piece)}</b>
              <span className="quest-unit-traits">
                {traitNames([
                  ...(pieceOf(codex, pickedUnit.piece)?.traits ?? []),
                  entryOf(codex.gear, pickedUnit.gear ?? '')?.emblem ?? '',
                ])}
              </span>
              {pickedUnit.gear && (
                <span>
                  {strings.questWears(
                    localName(
                      entryOf(codex.gear, pickedUnit.gear) ?? { name: pickedUnit.gear, name_en: pickedUnit.gear },
                    ),
                  )}
                </span>
              )}
              {pickedUnit.leader && quest.allies.length > 0 && (
                <span data-allies={quest.allies.length}>{strings.questAlliesOf(traitNames(quest.allies))}</span>
              )}
              {pickedMark && (
                <span data-unit-mark={pickedMark.id} title={localDescription(pickedMark)}>
                  {strings.questBears(localName(pickedMark))}
                </span>
              )}
              {pickedUnit.fades_in > 0 && (
                <span className="hint" data-fades-in={pickedUnit.fades_in}>
                  {strings.questFadesIn(pickedUnit.fades_in)}
                </span>
              )}
              {pickedMedal && (
                <span data-unit-medal={pickedMedal.id} title={localDescription(pickedMedal)}>
                  {strings.questMedalOf(localName(pickedMedal))}
                </span>
              )}
              {pickedUnit.trains_in > 0 && (
                <span className="hint" data-trains-in={pickedUnit.trains_in}>
                  {strings.questTrainsIn(pickedUnit.trains_in)}
                </span>
              )}
              {pickedUnit.wounded && <span className="quest-unit-wounded">{strings.questWoundedNote}</span>}
              {!fighting && <span className="hint">{strings.questMoveHint}</span>}
              <span className="quest-unit-actions">
                <button type="button" onClick={() => onOpenPiece(pickedUnit.piece)}>
                  {strings.questSeePiece}
                </button>
                {!pickedUnit.leader && !fighting && (
                  <button
                    type="button"
                    className="danger"
                    data-dismiss=""
                    disabled={locked}
                    onClick={() => {
                      setPicked(null);
                      act({ kind: 'dismiss', unit: pickedUnit.id });
                    }}
                  >
                    {strings.questDismiss}
                  </button>
                )}
              </span>
            </div>
          ) : (
            <p className="hint">
              {fighting ? strings.questArmyLocked : strings.questArmyHint(strings.questCasualties[quest.casualties])}
            </p>
          )}

          {quest.merges.length > 0 && !fighting && (
            <div className="quest-merges">
              {quest.merges.map((id) => (
                <button
                  key={id}
                  type="button"
                  className="quest-merge"
                  data-merge={id}
                  disabled={locked}
                  onClick={() => {
                    setPicked(null);
                    act({ kind: 'merge', piece: id });
                  }}
                >
                  {art(id)} {strings.questMerge(pieceName(id))}
                </button>
              ))}
              <p className="hint">{strings.questMergeHint}</p>
            </div>
          )}

          <h3>{strings.synergyTitle}</h3>
          <div data-quest-traits={quest.traits.filter((count) => count.reached > 0).length}>
            <TraitList rows={traitRows(codex.traits, quest.traits)} pieceName={pieceName} />
          </div>
          <p className="hint">{strings.synergyQuestHint}</p>

          <h3>
            {strings.questPotions}{' '}
            <small>
              {quest.potions.length}/{quest.potion_slots}
            </small>
          </h3>
          {quest.potions.length === 0 ? (
            <p className="hint">{strings.questNoPotions}</p>
          ) : (
            <ul className="quest-items">
              {quest.potions.map((id, index) => (
                <QuestItem key={`${id}-${index}`} entry={entryOf(codex.potions, id)} id={id} kind="potion">
                  {!fighting && codex.tonics.includes(id) && (
                    <button
                      type="button"
                      className="quest-drink"
                      data-drink={id}
                      title={strings.questDrinkTitle}
                      disabled={locked}
                      onClick={() => act({ kind: 'drink', potion: index })}
                    >
                      {strings.questDrink}
                    </button>
                  )}
                  {stage.at === 'shop' && (
                    <button
                      type="button"
                      className="quest-sell"
                      data-sell={id}
                      title={strings.questSellTitle}
                      disabled={locked}
                      onClick={() => act({ kind: 'sell', potion: index })}
                    >
                      {strings.questSell(stage.sells[index] ?? 0)}
                    </button>
                  )}
                  {!fighting && (
                    <button
                      type="button"
                      className="quest-discard"
                      title={strings.questDiscard}
                      aria-label={strings.questDiscard}
                      disabled={locked}
                      onClick={() => act({ kind: 'discard', potion: index })}
                    >
                      ×
                    </button>
                  )}
                </QuestItem>
              ))}
            </ul>
          )}
          <p className="hint">
            {strings.questPotionsHint}
            {quest.potions.some((id) => codex.tonics.includes(id)) && ` ${strings.questTonicsHint}`}
          </p>

          <h3>
            {strings.questRelics} <small>{quest.relics.length}</small>
          </h3>
          {quest.relics.length === 0 ? (
            <p className="hint">{strings.questNoRelics}</p>
          ) : (
            <ul className="quest-items">
              {quest.relics.map((id) => (
                <QuestItem
                  key={id}
                  entry={entryOf(codex.relics, id)}
                  id={id}
                  kind="relic"
                  fresh={gained.includes(id)}
                />
              ))}
            </ul>
          )}

          {quest.curses.length > 0 && (
            <>
              <h3>
                {strings.questCurses} <small>{quest.curses.length}</small>
              </h3>
              <ul className="quest-items" data-curses={quest.curses.length}>
                {quest.curses.map((id) => (
                  <QuestItem
                    key={id}
                    entry={codex.curses.find((curse) => curse.entry.id === id)?.entry}
                    id={id}
                    kind="curse"
                  />
                ))}
              </ul>
            </>
          )}
          {quest.perks.length > 0 && (
            <>
              <h3>
                {strings.questPerks} <small>{quest.perks.length}</small>
              </h3>
              <ul className="quest-items" data-perks={quest.perks.length}>
                {quest.perks.map((id) => (
                  <QuestItem
                    key={id}
                    entry={codex.perks.find((perk) => perk.entry.id === id)?.entry}
                    id={id}
                    kind="perk"
                  />
                ))}
              </ul>
            </>
          )}
        </aside>
      </div>
    </section>
  );
}

/** A relic or a potion in the lists beside the run. */
function QuestItem({
  entry,
  id,
  kind,
  fresh = false,
  children,
}: {
  entry: QuestEntry | undefined;
  id: string;
  kind: string;
  /** Just gained: it bounces once. */
  fresh?: boolean;
  children?: ReactNode;
}) {
  return (
    <li
      className={`quest-item${entry?.rarity ? ` rarity-${entry.rarity}` : ''}${fresh ? ' quest-fresh' : ''}`}
      data-item={id}
      data-item-kind={kind}
    >
      <QuestIcon icon={entry?.icon ?? ''} />
      <span>
        <b>{entry ? localName(entry) : id}</b>
        {entry && <small>{localDescription(entry)}</small>}
      </span>
      {children}
    </li>
  );
}

/** The way of the act: floors from the bottom up, the steps that may be taken now as buttons. */
function QuestMap({ quest, disabled, onGo }: { quest: QuestView; disabled: boolean; onGo: (node: number) => void }) {
  const floors = quest.map;
  if (floors.length === 0) return null;
  const node = (step: QuestNode, floor: number, index: number): ReactNode => {
    const here = floor === quest.floor - 1 && index === quest.at;
    const next = floor === quest.floor && quest.reachable.includes(index);
    const state = here ? 'here' : next ? 'next' : floor < quest.floor ? 'past' : 'ahead';
    const label = strings.questNodeName[step.kind];
    const body = <QuestIcon icon={nodeIcon(step.kind)} />;
    const props = {
      className: `quest-node ${state}${isFight(step.kind) ? ' fight' : ''}`,
      'data-node': step.kind,
      'data-node-state': state,
      'data-floor': floor,
      title: label,
      'aria-label': label,
    };
    return next ? (
      <button key={`${floor}-${index}`} type="button" {...props} disabled={disabled} onClick={() => onGo(index)}>
        {body}
      </button>
    ) : (
      <span key={`${floor}-${index}`} {...props}>
        {body}
      </span>
    );
  };

  if (quest.layout === 'line') {
    return (
      <div className="quest-map line" aria-label={strings.questMap}>
        {floors.map((steps, floor) => steps.map((step, index) => node(step, floor, index)))}
      </div>
    );
  }

  const height = floors.length * FLOOR;
  const x = (index: number, count: number): number => ((index + 0.5) / count) * 100;
  const y = (floor: number): number => height - (floor + 0.5) * FLOOR;
  return (
    <div className="quest-map branch" aria-label={strings.questMap} style={{ height }}>
      <svg className="quest-ways" viewBox={`0 0 100 ${height}`} preserveAspectRatio="none" aria-hidden="true">
        {floors.flatMap((steps, floor) =>
          steps.flatMap((step, index) =>
            step.next.map((to) => {
              const above = floors[floor + 1];
              if (!above) return null;
              const taken = floor === quest.floor - 1 && index === quest.at;
              return (
                <line
                  key={`${floor}-${index}-${to}`}
                  className={taken ? 'open' : ''}
                  x1={x(index, steps.length)}
                  y1={y(floor)}
                  x2={x(to, above.length)}
                  y2={y(floor + 1)}
                />
              );
            }),
          ),
        )}
      </svg>
      {floors.map((steps, floor) =>
        steps.map((step, index) => (
          <span
            key={`${floor}-${index}`}
            className="quest-node-place"
            style={{ left: `${x(index, steps.length)}%`, top: y(floor) }}
          >
            {node(step, floor, index)}
          </span>
        )),
      )}
    </div>
  );
}

/** The parts of the first page. */
const START_TABS = ['modes', 'perks', 'missions', 'history', 'collection'] as const;
type StartTab = (typeof START_TABS)[number];

/** What a run is begun with. `seed` is the one the player typed, null for one drawn. */
interface RunStart {
  mode: QuestModeInfo;
  warband: string;
  endless: boolean;
  level: number;
  seed: number | null;
}

/** The first page: the ways to play, then how far to go and the army to start with; and what lasts
 * between runs (roadmap 60). */
function QuestStart({
  codex,
  records,
  meta,
  seen,
  pieces,
  running,
  disabled,
  onBegin,
  onBuy,
  onClaim,
  onBack,
}: {
  codex: QuestCodex;
  records: QuestRecords;
  meta: QuestMeta;
  /** What the player has met in the runs so far, for the collection. */
  seen: Seen;
  pieces: PieceEntry[] | null;
  /** A run is still going: a new one takes its place. */
  running: boolean;
  disabled: boolean;
  onBegin: (start: RunStart) => void;
  onBuy: (perk: QuestPerk) => void;
  onClaim: (mission: QuestMission) => void;
  onBack: (() => void) | undefined;
}) {
  const [tab, setTab] = useState<StartTab>('modes');
  const tabNames: Record<StartTab, string> = {
    modes: strings.questTabModes,
    perks: strings.questTabPerks,
    missions: strings.questTabMissions,
    history: strings.questTabHistory,
    collection: strings.questTabCollection,
  };
  const [wanted, setWanted] = useState(0);
  // What is locked is shown, so that the player knows what there is to open, but cannot be chosen.
  const open = codex.modes.filter((entry) => isOpen(entry.unlock, records));
  const [chosen, setChosen] = useState<string>('');
  const mode = open.find((entry) => entry.entry.id === chosen) ?? open[0];
  const warbands = codex.warbands.filter((warband) => mode?.warbands.includes(warband.entry.id));
  const offered = warbands.filter((entry) => isOpen(entry.unlock, records));
  const [army, setArmy] = useState<string>('');
  const warband = offered.find((entry) => entry.entry.id === army) ?? offered[0];
  const [unending, setUnending] = useState(false);
  /** The seed the player typed (roadmap 64); empty draws one. */
  const [seedText, setSeedText] = useState('');
  // A mode without a last act has nothing to choose: it is endless as it is. A league ends with
  // its last round.
  const lengths = mode !== undefined && mode.acts !== 0 && !mode.league;
  const endless = unending && lengths;
  const level = mode?.levels ? Math.min(wanted, openLevel(meta, mode.entry.id)) : 0;
  const seeded = mode !== undefined && !mode.daily && !mode.weekly && seedText.trim() !== '';
  const seed = seeded ? typedSeed(seedText) : null;
  const brought = perksBrought(meta, codex.perks).length;
  const twists = (mode?.twists ?? [])
    .map((id) => entryOf(codex.twists, id))
    .filter((entry): entry is QuestEntry => entry !== undefined)
    .map((entry) => localName(entry));
  const recordOf = (entry: QuestModeInfo, past: boolean): string | null =>
    recordLine(records.modes[recordKey(entry.entry.id, past)], past || entry.acts === 0);
  const record = mode ? recordOf(mode, endless) : null;

  const art = (id: string): ReactNode => {
    const info = pieces?.find((entry) => entry.card.info.id === id)?.card.info;
    return info ? (
      <PieceImage piece={info} kind={id} color="White" />
    ) : (
      <span className="quest-letter">{pieceOf(codex, id)?.symbol ?? '?'}</span>
    );
  };

  return (
    <>
      <header className="quest-head">
        <h1>{strings.questTitle}</h1>
        <p>{strings.questIntro}</p>
        {onBack && (
          <button type="button" className="quest-back" onClick={onBack}>
            {running ? strings.questBackToRun : strings.questBackToEnd}
          </button>
        )}
      </header>
      <div className="quest-tabs">
        <div className="segmented" role="tablist" aria-label={strings.questTabs}>
          {START_TABS.map((id) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={id === tab}
              className={id === tab ? 'active' : ''}
              data-quest-tab={id}
              onClick={() => setTab(id)}
            >
              {tabNames[id]}
            </button>
          ))}
        </div>
        <span className="quest-shards" data-shards={meta.shards} title={strings.questShardsTitle}>
          <QuestIcon icon="crystal" /> {strings.questShards(meta.shards)}
        </span>
      </div>
      {tab === 'perks' && <QuestPerkShop codex={codex} meta={meta} onBuy={onBuy} />}
      {tab === 'missions' && <QuestMissions codex={codex} meta={meta} today={dayOf(new Date())} onClaim={onClaim} />}
      {tab === 'history' && <QuestHistory codex={codex} meta={meta} />}
      {tab === 'collection' && <QuestCollection codex={codex} seen={seen} />}
      {tab === 'modes' && (
        <QuestModes codex={codex} records={records} open={open} mode={mode} recordOf={recordOf} onChoose={setChosen} />
      )}
      {tab === 'modes' && mode && (
        <div className="quest-setup" data-setup={mode.entry.id}>
          {lengths && (
            <>
              <h2>{strings.questChooseLength}</h2>
              <div className="quest-options" role="radiogroup" aria-label={strings.questChooseLength}>
                {[false, true].map((past) => (
                  <button
                    key={String(past)}
                    type="button"
                    role="radio"
                    aria-checked={past === endless}
                    className={`quest-option${past === endless ? ' active' : ''}`}
                    data-length={past ? 'endless' : 'acts'}
                    onClick={() => setUnending(past)}
                  >
                    <QuestIcon icon={past ? 'infinity' : 'flag'} />
                    <b>{past ? strings.questEndless : strings.questLengthActs}</b>
                    <span>{past ? strings.questLengthEndlessNote : strings.questLengthActsNote(mode.acts)}</span>
                  </button>
                ))}
              </div>
            </>
          )}
          {mode.levels && codex.curses.length > 0 && (
            <LevelPicker codex={codex} level={level} open={openLevel(meta, mode.entry.id)} onChoose={setWanted} />
          )}
          <h2>{strings.questChooseArmy}</h2>
          <div className="quest-warbands" role="radiogroup" aria-label={strings.questChooseArmy}>
            {warbands.map((entry) => (
              <button
                key={entry.entry.id}
                type="button"
                role="radio"
                aria-checked={entry === warband}
                className={`quest-warband${entry === warband ? ' active' : ''}${offered.includes(entry) ? '' : ' quest-locked'}`}
                data-warband={entry.entry.id}
                data-locked={!offered.includes(entry) || undefined}
                disabled={!offered.includes(entry)}
                onClick={() => setArmy(entry.entry.id)}
              >
                <span className="quest-warband-head">
                  <QuestIcon icon={offered.includes(entry) ? entry.entry.icon : 'lock'} />
                  <b>{localName(entry.entry)}</b>
                </span>
                <span>{localDescription(entry.entry)}</span>
                {entry.unlock && !offered.includes(entry) && (
                  <small className="quest-lock-note">{unlockText(entry.unlock, records, codex)}</small>
                )}
                <span className="quest-warband-units">
                  {[entry.leader, ...entry.units].map((id, index) => (
                    <span
                      key={`${id}-${index}`}
                      className="quest-warband-unit"
                      title={localName(pieceOf(codex, id) ?? { name: id, name_en: id })}
                    >
                      {art(id)}
                    </span>
                  ))}
                </span>
                {(entry.relics.length > 0 || entry.potions.length > 0) && (
                  <small>
                    {strings.questStartsWith(
                      [
                        ...entry.relics.map((id) => entryOf(codex.relics, id)),
                        ...entry.potions.map((id) => entryOf(codex.potions, id)),
                      ]
                        .filter((item): item is QuestEntry => item !== undefined)
                        .map((item) => localName(item)),
                    )}
                  </small>
                )}
              </button>
            ))}
          </div>
          <ul className="quest-facts">
            <li>
              <QuestIcon icon="heart" /> {strings.questModeLives(mode.lives)}
            </li>
            <li>
              <QuestIcon icon="cross" /> {strings.questCasualties[mode.casualties]}
            </li>
            {mode.daily && (
              <li>
                <QuestIcon icon="calendar" /> {strings.questDailyNote}
              </li>
            )}
            {mode.weekly && (
              <li>
                <QuestIcon icon="calendar" /> {strings.questWeeklyNote}
              </li>
            )}
            {mode.curses > 0 && (
              <li>
                <QuestIcon icon="skull" /> {strings.questCursesDrawn(mode.curses)}
              </li>
            )}
            {mode.deadline > 0 && (
              <li>
                <QuestIcon icon="hourglass" /> {strings.questDeadlineNote(mode.deadline)}
              </li>
            )}
            {mode.horde && (
              <li>
                <QuestIcon icon="horn" /> {strings.questHordeNote}
              </li>
            )}
            {mode.roster > 0 && (
              <li>
                <QuestIcon icon="shield" /> {strings.questRosterNote(mode.roster)}
              </li>
            )}
            {mode.auto && (
              <li>
                <QuestIcon icon="gear" /> {strings.questAutoNote}
              </li>
            )}
            {twists.length > 0 && (
              <li>
                <QuestIcon icon="die" /> {strings.questTwistsNote(twists)}
              </li>
            )}
            {mode.league && (
              <li>
                <QuestIcon icon="trophy" /> {strings.questLeagueNote}
              </li>
            )}
            {mode.stakes && (
              <li>
                <QuestIcon icon="coin" /> {strings.questStakesNote}
              </li>
            )}
            {mode.levels ? (
              brought > 0 && (
                <li data-perks-brought={brought}>
                  <QuestIcon icon="crystal" /> {strings.questPerksBrought(brought)}
                </li>
              )
            ) : (
              <li>
                <QuestIcon icon="lock" /> {strings.questCalendarNote}
              </li>
            )}
            {mode.draft > 0 && (
              <li>
                <QuestIcon icon="cards" /> {strings.questDraftNote(mode.draft)}
              </li>
            )}
            {mode.merge && (
              <li data-merges="">
                <QuestIcon icon="anvil" /> {strings.questMergeNote}
              </li>
            )}
            {record && (
              <li>
                <QuestIcon icon="flag" /> {record}
              </li>
            )}
          </ul>
          {!mode.daily && !mode.weekly && (
            <label className="field quest-seed-field">
              <span>{strings.questSeedLabel}</span>
              <input
                name="quest-seed"
                className="quest-seed-input"
                type="text"
                inputMode="numeric"
                maxLength={10}
                placeholder={strings.questSeedPlaceholder}
                value={seedText}
                onChange={(event) => setSeedText(event.target.value)}
              />
              <span className="hint">{seeded && seed === null ? strings.questSeedBad : strings.questSeedHint}</span>
            </label>
          )}
          {running && <p className="notice">{strings.questReplaces}</p>}
          <button
            type="button"
            className="primary quest-begin"
            disabled={disabled || !warband || (seeded && seed === null)}
            onClick={() => warband && onBegin({ mode, warband: warband.entry.id, endless, level, seed })}
          >
            {strings.questBegin}
          </button>
        </div>
      )}
    </>
  );
}

/** The ways to play; what is locked is shown with what opens it. */
function QuestModes({
  codex,
  records,
  open,
  mode,
  recordOf,
  onChoose,
}: {
  codex: QuestCodex;
  records: QuestRecords;
  open: readonly QuestModeInfo[];
  mode: QuestModeInfo | undefined;
  recordOf: (entry: QuestModeInfo, past: boolean) => string | null;
  onChoose: (id: string) => void;
}) {
  return (
    <div className="quest-modes" role="radiogroup" aria-label={strings.questModes}>
      {codex.modes.map((entry) => {
        const best = recordOf(entry, false);
        const bestEndless = recordOf(entry, true);
        const shut = !open.includes(entry);
        return (
          <button
            key={entry.entry.id}
            type="button"
            role="radio"
            aria-checked={entry === mode}
            className={`quest-mode${entry === mode ? ' active' : ''}${shut ? ' quest-locked' : ''}`}
            data-quest-mode={entry.entry.id}
            data-locked={shut || undefined}
            disabled={shut}
            onClick={() => onChoose(entry.entry.id)}
          >
            <QuestIcon icon={shut ? 'lock' : entry.entry.icon} />
            <b>{localName(entry.entry)}</b>
            <span>{localDescription(entry.entry)}</span>
            {shut && entry.unlock && (
              <small className="quest-lock-note">{unlockText(entry.unlock, records, codex)}</small>
            )}
            {best && <small>{best}</small>}
            {bestEndless && (
              <small data-record="endless">
                {strings.questEndless}: {bestEndless}
              </small>
            )}
          </button>
        );
      })}
    </div>
  );
}
