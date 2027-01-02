import { useMemo, useState } from 'react';
import type { ArmySlot, Color, PieceInfo } from '../../../../shared/protocol/index';
import { ArmyBuilder, Palette, type PaletteEntry, PieceNote, pieceName } from '../setup/ArmyBuilder';
import { colorName, playerColors } from '../../shared/lib/logic';
import type { OnlineRoom } from './OnlinePanel';
import { PieceImage } from '../../shared/board/PieceIcon';
import { colorClass } from '../../shared/board/pieces';
import { useGround } from '../setup/PrepareStep';
import { type Prepare, armyFaults, banSlots, buildKey, points, usableArmy } from '../../shared/lib/prepare';
import { strings } from '../../shared/i18n/strings';
import { ask } from '../../shared/lib/transport';

interface RoomDraftProps {
  room: OnlineRoom;
  /** Every piece of the catalog, once it has been asked for. */
  library: readonly PieceInfo[] | null;
  prepare: Prepare;
  updatePrepare: (patch: Partial<Prepare>) => void;
  busy: boolean;
  onBan: (piece: string | null) => void;
  onBring: (army: ArmySlot[]) => void;
}

/**
 * The room before a match (roadmap 31): the players ban pieces in turns, then everybody confirms
 * the army they play. The room decides; this only shows it and sends what this person chose. The
 * army is built with this computer's own host, as before a game against a bot.
 */
export function RoomDraft({ room, library, prepare, updatePrepare, busy, onBan, onBring }: RoomDraftProps) {
  const draft = room.view.prepare;
  const mode = draft?.mode ?? '';
  const board = draft?.board ?? '';
  const budget = draft?.budget ?? 100;
  const ground = useGround(mode, board, budget, draft !== undefined);
  const [chosen, setChosen] = useState<string | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const rules = ground !== null && typeof ground !== 'string' ? ground.rules : null;
  const bans = useMemo(() => (draft?.bans ?? []).filter((id): id is string => id !== null), [draft]);

  const palette = useMemo<PaletteEntry[]>(() => {
    if (!rules || !library) return [];
    const found = new Map(library.map((piece) => [piece.id, piece]));
    return [...rules.pool]
      .filter((piece) => piece.may_ban)
      .sort((a, b) => b.cost - a.cost || a.id.localeCompare(b.id))
      .flatMap((piece) => {
        const entry = found.get(piece.id);
        if (!entry) return [];
        return [
          {
            info: entry,
            note: strings.armyCost(points(piece.cost)),
            blocked: bans.includes(piece.id) ? strings.armyBanned : undefined,
          },
        ];
      });
  }, [library, rules, bans]);

  if (!draft) return null;
  const colors = playerColors(room.view.variant.players);
  const slots = banSlots(draft.bans, colors, draft.ban_turns);
  const me = room.view.people.find((person) => person.you);
  const banning = draft.banning;
  const myTurn = banning !== undefined && banning === room.view.color;
  const host = room.role === 'host';
  // The creator's army is everybody's who brings none; the guests bring their own only when the
  // room lets them.
  const brings = draft.own_armies || host;
  const key = buildKey(mode, board);
  const army = rules ? usableArmy(rules, prepare.builds[key]) : [];
  const faults = rules ? armyFaults(rules, army, bans) : [];
  const nameOf = (color: Color): string => {
    const person = room.view.people.find((entry) => entry.color === color);
    return person ? person.name || colorName(color) : strings.draftBot;
  };
  const costs = new Map(rules?.pool.map((piece) => [piece.id, piece.cost]) ?? []);
  const shown = library?.find((piece) => piece.id === chosen);
  const setArmy = (next: ArmySlot[]): void => updatePrepare({ builds: { ...prepare.builds, [key]: next } });
  const random = async (): Promise<void> => {
    setFailed(null);
    const seed = crypto.getRandomValues(new Uint32Array(1))[0];
    const res = await ask({ type: 'DrawArmy', mode, board, budget, bans, seed });
    if (res.type === 'Army') setArmy(res.army);
    else setFailed(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
  };

  return (
    <div
      className="draft room-draft"
      data-room-draft={banning ? 'banning' : 'arming'}
      data-draft-turn={draft.bans.length}
    >
      <h2 className="panel-title">{strings.roomDraftTitle}</h2>
      {draft.problem && <p className="notice warning room-draft-problem">{strings.roomDraftProblem(draft.problem)}</p>}
      {typeof ground === 'string' && <p className="hint warning">{ground}</p>}
      {(ground === null || library === null) && <p className="hint">{strings.prepareLoading}</p>}

      {draft.ban_turns > 0 && (
        <div className="draft-bans">
          {colors.map((color, index) => (
            <div key={color} className={`draft-side${banning === color ? ' active' : ''}`} data-draft-side={color}>
              <span className="draft-name">
                <span className={`color-chip ${colorClass(color)}`} aria-hidden="true" />
                {strings.draftBans(nameOf(color))}
              </span>
              <span className="draft-slots">
                {slots[index].map((id, slot) => (
                  <span
                    key={slot}
                    className={`draft-slot${id ? ' banned' : id === null ? ' skipped' : ''}`}
                    data-banned={id ?? undefined}
                    title={id && library ? pieceName(library, id) : undefined}
                  >
                    {id && <PieceImage piece={library?.find((piece) => piece.id === id)} kind={id} color="White" />}
                  </span>
                ))}
              </span>
            </div>
          ))}
        </div>
      )}

      {banning && (
        <>
          <p className="notice draft-status">
            {myTurn ? strings.roomDraftYourBan : strings.roomDraftWaitBan(nameOf(banning))}
          </p>
          {myTurn && rules && library && (
            <>
              {shown && <PieceNote piece={shown} library={library} />}
              <div className="builder-tools">
                <button
                  type="button"
                  className="primary"
                  data-draft-ban=""
                  disabled={!chosen || busy}
                  onClick={() => {
                    onBan(chosen);
                    setChosen(null);
                  }}
                >
                  {strings.draftBan(chosen ? pieceName(library, chosen) : '…')}
                </button>
                <button type="button" data-draft-skip="" disabled={busy} onClick={() => onBan(null)}>
                  {strings.draftSkip}
                </button>
              </div>
              <Palette
                entries={palette}
                color="White"
                chosen={chosen}
                costs={(id) => costs.get(id) ?? 0}
                disabled={busy}
                onChoose={(id) => {
                  if (!bans.includes(id)) setChosen(chosen === id ? null : id);
                }}
              />
            </>
          )}
          {brings && <p className="hint">{strings.roomBansFirst}</p>}
        </>
      )}

      {!banning &&
        (brings ? (
          rules &&
          library &&
          ground !== null &&
          typeof ground !== 'string' && (
            <section className="room-army" data-ready={me?.ready ? 'yes' : 'no'}>
              <h3 className="board-group-title">{strings.roomArmyTitle}</h3>
              <p className="hint">
                {me?.ready
                  ? strings.roomArmyReady
                  : draft.own_armies
                    ? strings.roomArmyIntro
                    : strings.roomArmyEverybody}
              </p>
              <ArmyBuilder
                rules={rules}
                board={ground.board}
                library={library}
                army={army}
                bans={bans}
                disabled={busy}
                onChange={setArmy}
                onRandom={() => void random()}
              />
              {failed && <p className="hint warning">{failed}</p>}
              <div className="builder-tools">
                <button
                  type="button"
                  className="primary big"
                  data-bring-army=""
                  disabled={busy || faults.length > 0}
                  onClick={() => onBring(army)}
                >
                  {strings.roomBringArmy}
                </button>
                <button type="button" data-bring-nothing="" disabled={busy} onClick={() => onBring([])}>
                  {host ? strings.roomBringUsual : strings.roomBringCreators}
                </button>
              </div>
            </section>
          )
        ) : (
          <p className="notice room-army" data-ready={me?.ready ? 'yes' : 'no'}>
            {strings.roomArmyCreatorOnly}
          </p>
        ))}
      {!banning && <p className="hint room-draft-wait">{strings.roomWaitOthers}</p>}
    </div>
  );
}
