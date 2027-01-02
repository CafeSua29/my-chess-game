import { useEffect, useMemo, useState } from 'react';
import type { ArmyRules, ArmySource, Color, ModeInfo, PieceInfo, PositionDef } from '../../../../shared/protocol/index';
import { ArmyBuilder, type EmptyBoard } from './ArmyBuilder';
import { arrangingRules, playerColors, sideName } from '../../shared/lib/logic';
import { PositionEditor } from './PositionEditor';
import {
  BAN_COUNTS,
  BUDGETS,
  type Prepare,
  type PrepareKind,
  buildKey,
  dropSaved,
  keepSaved,
  positionKey,
  positionOf,
  usableArmy,
} from '../../shared/lib/prepare';
import { localName, strings } from '../../shared/i18n/strings';
import { ask } from '../../shared/lib/transport';

/** What the host says about the game being set up: the rules of its armies, and its board. */
export interface Ground {
  key: string;
  /** Absent where the host builds no army. */
  rules: ArmyRules | null;
  board: EmptyBoard;
  usual: PositionDef;
}

function groundKey(mode: string, board: string, budget: number): string {
  return `${mode}|${board}|${budget}`;
}

/** Reads the ground of `mode` on `board`; the reason as text when there is none. */
export async function loadGround(mode: string, board: string, budget: number): Promise<Ground | string> {
  const [rules, preview] = await Promise.all([
    ask({ type: 'GetArmyRules', mode, board, budget }),
    ask({ type: 'PreviewGame', mode, board, seed: 0 }),
  ]);
  if (preview.type !== 'Preview') return preview.type === 'Error' ? preview.message : strings.errorUnexpectedReply;
  const { info, cells } = preview;
  // The map of a mode is drawn from the seed: the editor only shows which squares there are.
  const tiles = preview.tiles.map((tile) => (info.tiles[tile]?.id === 'void' ? tile : 0));
  return {
    key: groundKey(mode, board, budget),
    rules: rules.type === 'ArmyRules' ? rules.rules : null,
    board: { info: { ...info, portals: [], portal_cycle: undefined, events: [] }, tiles },
    usual: positionOf(cells, info.width, 'White'),
  };
}

/** The ground of a game, asked for when the game changes. */
export function useGround(mode: string, board: string, budget: number, wanted: boolean): Ground | string | null {
  const [ground, setGround] = useState<{ key: string; found: Ground | string } | null>(null);
  const key = groundKey(mode, board, budget);
  useEffect(() => {
    if (!wanted) return undefined;
    let cancelled = false;
    void loadGround(mode, board, budget).then((found) => {
      if (!cancelled) setGround({ key: groundKey(mode, board, budget), found });
    });
    return () => {
      cancelled = true;
    };
  }, [mode, board, budget, wanted]);
  return ground?.key === key ? ground.found : null;
}

/** The names of saved armies or positions, to open or delete, and a box to save the present one. */
function SavedList({
  kind,
  title,
  nameLabel,
  saveLabel,
  names,
  canSave,
  disabled,
  onOpen,
  onDelete,
  onSave,
}: {
  /** For the tests: `data-saved`. */
  kind: string;
  title: string;
  nameLabel: string;
  saveLabel: string;
  names: readonly string[];
  canSave: boolean;
  disabled: boolean;
  onOpen: (index: number) => void;
  onDelete: (index: number) => void;
  onSave: (name: string) => void;
}) {
  const [name, setName] = useState('');
  return (
    <div className="saved-list" data-saved={kind}>
      <div className="save-row">
        <input
          type="text"
          maxLength={60}
          value={name}
          placeholder={nameLabel}
          aria-label={nameLabel}
          disabled={disabled}
          onChange={(event) => setName(event.target.value)}
        />
        <button
          type="button"
          disabled={disabled || !canSave || name.trim() === ''}
          data-saved-save=""
          onClick={() => {
            onSave(name.trim());
            setName('');
          }}
        >
          {saveLabel}
        </button>
      </div>
      {names.length > 0 && (
        <>
          <h3 className="board-group-title">{title}</h3>
          <ul>
            {names.map((entry, index) => (
              <li key={entry}>
                <button
                  type="button"
                  className="saved-open"
                  data-saved-name={entry}
                  disabled={disabled}
                  onClick={() => onOpen(index)}
                >
                  {entry}
                </button>
                <button
                  type="button"
                  className="ghost"
                  title={strings.armyDelete}
                  aria-label={`${strings.armyDelete}: ${entry}`}
                  disabled={disabled}
                  onClick={() => onDelete(index)}
                >
                  ×
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}

interface PrepareStepProps {
  mode: string;
  modes: readonly ModeInfo[];
  board: string;
  /** The people at this computer: each builds an army of their own. */
  people: readonly Color[];
  library: readonly PieceInfo[] | null;
  prepare: Prepare;
  update: (patch: Partial<Prepare>) => void;
  disabled: boolean;
  /** An online room: the creator's army is the army of everybody who brings none, and the bans are
   * chosen in the room (roadmap 31). */
  room?: boolean;
  /** In a room: the guests bring armies of their own. */
  ownArmies?: boolean;
  onOwnArmies?: (ownArmies: boolean) => void;
  onNext?: () => void;
}

/** Whose pieces the game is played with (roadmap 28): those of the mode, armies the players build,
 * or a position; and whether pieces are banned first. */
export function PrepareStep({
  mode,
  modes,
  board,
  people,
  library,
  prepare,
  update,
  disabled,
  room = false,
  ownArmies = false,
  onOwnArmies,
  onNext,
}: PrepareStepProps) {
  const ground = useGround(mode, board, prepare.budget, true);
  const [person, setPerson] = useState(0);
  const [checked, setChecked] = useState<{ position: PositionDef; error: string | null } | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const ready = ground !== null && typeof ground !== 'string' && library !== null;
  const rules = ready ? ground.rules : null;
  const canPlace = rules !== null && rules.placeable.length > 0;
  const shownPerson = person < people.length ? person : 0;
  const key = buildKey(mode, board, room ? 0 : shownPerson);
  const army = useMemo(() => (rules ? usableArmy(rules, prepare.builds[key]) : []), [rules, prepare.builds, key]);
  const place = positionKey(mode, board);
  const position = prepare.positions[place] ?? (ready ? ground.usual : null);

  const cards: [PrepareKind, string, string, boolean][] = [
    ['usual', strings.prepareUsual, strings.prepareUsualHint, true],
    ['army', strings.prepareArmy, strings.prepareArmyHint, rules?.builds === true],
    ['position', strings.preparePosition, strings.preparePositionHint, canPlace],
  ];
  const kind = ready && cards.some(([id, , , open]) => id === prepare.kind && open) ? prepare.kind : 'usual';

  // Rules that draw or shuffle the pieces themselves: say which, so that the player can leave them out.
  const arranging = arrangingRules(mode, modes);
  const notHere =
    arranging.length > 0 ? strings.prepareArranged(arranging.map(localName).join(', ')) : strings.prepareNotHere;

  const setArmy = (next: typeof army): void => update({ builds: { ...prepare.builds, [key]: next } });
  const setPosition = (next: PositionDef): void => update({ positions: { ...prepare.positions, [place]: next } });
  const random = async (): Promise<void> => {
    setFailed(null);
    const seed = crypto.getRandomValues(new Uint32Array(1))[0];
    const res = await ask({ type: 'DrawArmy', mode, board, budget: prepare.budget, bans: [], seed });
    if (res.type === 'Army') setArmy(res.army);
    else setFailed(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
  };
  const check = async (): Promise<void> => {
    if (!position) return;
    const res = await ask({ type: 'PreviewGame', mode, board, seed: 0, prepare: { position } });
    setChecked({
      position,
      error: res.type === 'Preview' ? null : res.type === 'Error' ? res.message : strings.errorUnexpectedReply,
    });
  };

  const armies = prepare.savedArmies.filter((entry) => entry.mode === mode && entry.board === board);
  const positions = prepare.savedPositions.filter((entry) => entry.mode === mode && entry.board === board);
  return (
    <div className="setup-step" data-setup-step="prepare" data-prepare={kind}>
      <p className="hint">{strings.prepareIntro}</p>
      {typeof ground === 'string' && <p className="hint warning">{ground}</p>}
      <div className="prepare-kinds" role="radiogroup" aria-label={strings.setupStepPrepare}>
        {cards.map(([id, title, hint, open]) => (
          <button
            key={id}
            type="button"
            role="radio"
            aria-checked={kind === id}
            className={`mode-card${kind === id ? ' active' : ''}`}
            data-prepare-kind={id}
            title={open || !ready ? undefined : notHere}
            disabled={disabled || !open}
            onClick={() => update({ kind: id })}
          >
            <span className="mode-name">{title}</span>
            <span className="mode-description">{ready && !open ? notHere : hint}</span>
          </button>
        ))}
      </div>
      {ground === null && <p className="hint">{strings.prepareLoading}</p>}

      {kind === 'army' && ready && rules && (
        <>
          <div className="field-row">
            <div className="field">
              <span>{strings.armyBudget}</span>
              <div className="segmented many" role="radiogroup" aria-label={strings.armyBudget}>
                {BUDGETS.map((percent) => (
                  <button
                    key={percent}
                    type="button"
                    role="radio"
                    aria-checked={prepare.budget === percent}
                    className={prepare.budget === percent ? 'active' : ''}
                    data-budget={percent}
                    disabled={disabled}
                    onClick={() => update({ budget: percent })}
                  >
                    {strings.armyBudgetOption(percent)}
                  </button>
                ))}
              </div>
            </div>
            {!room && (
              <div className="field">
                <span>{strings.armyOpponent}</span>
                <div className="segmented many" role="radiogroup" aria-label={strings.armyOpponent}>
                  {(
                    [
                      ['same', strings.armyOpponentSame],
                      ['random', strings.armyOpponentRandom],
                      ['ordinary', strings.armyOpponentOrdinary],
                    ] as [ArmySource, string][]
                  ).map(([id, label]) => (
                    <button
                      key={id}
                      type="button"
                      role="radio"
                      aria-checked={prepare.others === id}
                      className={prepare.others === id ? 'active' : ''}
                      data-others={id}
                      disabled={disabled}
                      onClick={() => update({ others: id })}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
            )}
          </div>
          {!room && people.length > 1 && (
            <div className="segmented many" role="tablist" aria-label={strings.prepareArmy}>
              {people.map((color, index) => (
                <button
                  key={color}
                  type="button"
                  role="tab"
                  aria-selected={shownPerson === index}
                  className={shownPerson === index ? 'active' : ''}
                  data-army-person={index}
                  onClick={() => setPerson(index)}
                >
                  {strings.armyPerson(index + 1)} ({sideName(ground.board.info, color)})
                </button>
              ))}
            </div>
          )}
          <ArmyBuilder
            key={key}
            rules={rules}
            board={ground.board}
            library={library}
            army={army}
            bans={[]}
            disabled={disabled}
            onChange={setArmy}
            onRandom={() => void random()}
          />
          {failed && <p className="hint warning">{failed}</p>}
          <SavedList
            kind="army"
            title={strings.armySaved}
            nameLabel={strings.armySaveName}
            saveLabel={strings.armySave}
            names={armies.map((entry) => entry.name)}
            canSave
            disabled={disabled}
            onOpen={(index) =>
              update({ budget: armies[index].budget, builds: { ...prepare.builds, [key]: armies[index].army } })
            }
            onDelete={(index) => update({ savedArmies: dropSaved(prepare.savedArmies, armies[index]) })}
            onSave={(name) =>
              update({
                savedArmies: keepSaved(prepare.savedArmies, { name, mode, board, budget: prepare.budget, army }),
              })
            }
          />
        </>
      )}

      {kind === 'position' && ready && rules && position && (
        <>
          <PositionEditor
            key={place}
            board={ground.board}
            library={library}
            placeable={rules.placeable}
            position={position}
            usual={ground.usual}
            disabled={disabled}
            onChange={setPosition}
          />
          <div className="builder-tools">
            <button type="button" data-position-check="" disabled={disabled} onClick={() => void check()}>
              {strings.positionCheck}
            </button>
          </div>
          {checked && checked.position === position && (
            <p className={`hint${checked.error ? ' warning' : ''}`} data-position-valid={checked.error === null}>
              {checked.error ?? strings.positionOk}
            </p>
          )}
          <SavedList
            kind="position"
            title={strings.positionSaved}
            nameLabel={strings.positionSaveName}
            saveLabel={strings.positionSave}
            names={positions.map((entry) => entry.name)}
            canSave={position.pieces.length > 0}
            disabled={disabled}
            onOpen={(index) => setPosition(positions[index].position)}
            onDelete={(index) => update({ savedPositions: dropSaved(prepare.savedPositions, positions[index]) })}
            onSave={(name) =>
              update({ savedPositions: keepSaved(prepare.savedPositions, { name, mode, board, position }) })
            }
          />
        </>
      )}

      {room && onOwnArmies && kind !== 'position' && ready && rules?.builds && (
        <div className="field">
          <span>{strings.roomArmiesTitle}</span>
          <div className="segmented many" role="radiogroup" aria-label={strings.roomArmiesTitle}>
            {(
              [
                [false, strings.roomArmiesCreator],
                [true, strings.roomArmiesOwn],
              ] as [boolean, string][]
            ).map(([own, label]) => (
              <button
                key={label}
                type="button"
                role="radio"
                aria-checked={ownArmies === own}
                className={ownArmies === own ? 'active' : ''}
                data-own-armies={own}
                disabled={disabled}
                onClick={() => onOwnArmies(own)}
              >
                {label}
              </button>
            ))}
          </div>
          <p className="hint">{ownArmies ? strings.roomArmiesOwnHint : strings.roomArmiesCreatorHint}</p>
        </div>
      )}
      {kind !== 'position' && ready && rules && (
        <div className="field">
          <span>{strings.bansTitle}</span>
          <div className="segmented many" role="radiogroup" aria-label={strings.bansTitle}>
            {BAN_COUNTS.filter((count) => count * playerColors(ground.board.info.players).length <= rules.max_bans).map(
              (count) => (
                <button
                  key={count}
                  type="button"
                  role="radio"
                  aria-checked={prepare.bans === count}
                  className={prepare.bans === count ? 'active' : ''}
                  data-bans={count}
                  disabled={disabled}
                  onClick={() => update({ bans: count })}
                >
                  {count === 0 ? strings.bansNone : strings.bansEach(count)}
                </button>
              ),
            )}
          </div>
          <p className="hint">{room ? strings.roomBansHint : strings.bansHint}</p>
        </div>
      )}
      {onNext && (
        <button type="button" className="setup-next" disabled={disabled} onClick={onNext}>
          {strings.prepareNext}
        </button>
      )}
    </div>
  );
}

/** Which kind of preparation a game can really take: what the setup shows and `NewGame` is sent. */
export function usableKind(kind: PrepareKind, ground: Ground): PrepareKind {
  if (kind === 'army' && ground.rules?.builds) return 'army';
  if (kind === 'position' && ground.rules && ground.rules.placeable.length > 0) return 'position';
  return 'usual';
}
