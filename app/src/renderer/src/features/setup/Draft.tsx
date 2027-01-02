import { useEffect, useMemo, useRef, useState } from 'react';
import type { ArmyRules, ArmySlot, Color, PieceInfo } from '../../../../shared/protocol/index';
import { ArmyBuilder, type EmptyBoard, Palette, type PaletteEntry, PieceNote, pieceName } from './ArmyBuilder';
import { colorName } from '../../shared/lib/logic';
import { PieceImage } from '../../shared/board/PieceIcon';
import { colorClass } from '../../shared/board/pieces';
import { armyFaults, banTurn, points } from '../../shared/lib/prepare';
import { strings } from '../../shared/i18n/strings';

/** A side that bans: a person at this computer, or a bot. */
export interface DraftSide {
  color: Color;
  person: boolean;
}

/** The army a person brings into the draft. */
export interface DraftArmy {
  color: Color;
  army: ArmySlot[];
}

interface DraftProps {
  rules: ArmyRules;
  board: EmptyBoard;
  library: readonly PieceInfo[];
  /** Who bans, in turn. */
  sides: readonly DraftSide[];
  /** How many pieces each of them bans. */
  each: number;
  /** The armies built before; empty when the game is played with other pieces. */
  armies: readonly DraftArmy[];
  /** The piece a bot bans after `bans`; null when it has none left to ban. */
  askBot: (bans: string[]) => Promise<string | null>;
  busy: boolean;
  onStart: (bans: string[], armies: DraftArmy[]) => void;
  onCancel: () => void;
}

/** How long a bot seems to think about its ban, in milliseconds. */
const BOT_PAUSE_MS = 450;

/**
 * The ban phase (roadmap 28), as before a game with heroes: the sides ban pieces in turns, then
 * whoever has a banned piece in their army changes it, and the game starts.
 */
export function Draft({ rules, board, library, sides, each, armies, askBot, busy, onStart, onCancel }: DraftProps) {
  /** One entry a turn; null when the turn was let go. */
  const [turns, setTurns] = useState<(string | null)[]>([]);
  const [chosen, setChosen] = useState<string | null>(null);
  const [mine, setMine] = useState<DraftArmy[]>(() => armies.map((entry) => ({ ...entry })));
  const bans = useMemo(() => turns.filter((id): id is string => id !== null), [turns]);
  const turn = banTurn(turns.length, each, sides.length);
  const side = turn < 0 ? null : sides[turn];
  const people = sides.filter((entry) => entry.person).length;
  const nameOf = (entry: DraftSide): string =>
    people > 1 || sides.length > 2 ? colorName(entry.color) : entry.person ? strings.draftYou : strings.draftBot;

  // A bot bans by itself. The question is asked once a turn, whatever renders meanwhile.
  const asked = useRef(-1);
  const ask = useRef(askBot);
  ask.current = askBot;
  useEffect(() => {
    if (!side || side.person || asked.current === turns.length) return;
    const number = turns.length;
    asked.current = number;
    void Promise.all([ask.current(bans), new Promise((resolve) => setTimeout(resolve, BOT_PAUSE_MS))]).then(([id]) => {
      setTurns((list) => (list.length === number ? [...list, id && !list.includes(id) ? id : null] : list));
    });
  }, [side, turns.length, bans]);

  const palette = useMemo<PaletteEntry[]>(() => {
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

  const take = (id: string | null): void => {
    setTurns((list) => [...list, id]);
    setChosen(null);
  };
  const shown = library.find((piece) => piece.id === chosen);
  const costs = new Map(rules.pool.map((piece) => [piece.id, piece.cost]));
  // Only armies the bans have hit are shown again.
  const hit = armies.map((entry) => entry.army.some((slot) => bans.includes(slot.piece)));
  const ready = mine.every((entry) => armyFaults(rules, entry.army, bans).length === 0);
  return (
    <div className="draft" data-draft={side ? 'banning' : 'done'} data-draft-turn={turns.length}>
      <h2 className="panel-title">{strings.draftTitle}</h2>
      <div className="draft-bans">
        {sides.map((entry, index) => (
          <div
            key={entry.color}
            className={`draft-side${side === entry ? ' active' : ''}`}
            data-draft-side={entry.color}
          >
            <span className="draft-name">
              <span className={`color-chip ${colorClass(entry.color)}`} aria-hidden="true" />
              {strings.draftBans(nameOf(entry))}
            </span>
            <span className="draft-slots">
              {Array.from({ length: each }, (_, slot) => {
                const id = turns[index + slot * sides.length];
                const piece = id ? library.find((other) => other.id === id) : undefined;
                return (
                  <span
                    key={slot}
                    className={`draft-slot${id ? ' banned' : id === null ? ' skipped' : ''}`}
                    data-banned={id ?? undefined}
                    title={id ? pieceName(library, id) : undefined}
                  >
                    {id && <PieceImage piece={piece} kind={id} color="White" />}
                  </span>
                );
              })}
            </span>
          </div>
        ))}
      </div>

      {side && (
        <>
          <p className="notice draft-status">
            {side.person
              ? people > 1
                ? strings.draftTurnOf(colorName(side.color))
                : strings.draftYourTurn(Math.floor(turns.length / sides.length) + 1, each)
              : strings.draftBotTurn}
          </p>
          {shown && side.person && <PieceNote piece={shown} library={library} />}
          <div className="builder-tools">
            <button
              type="button"
              className="primary"
              data-draft-ban=""
              disabled={!side.person || !chosen || busy}
              onClick={() => take(chosen)}
            >
              {strings.draftBan(chosen ? pieceName(library, chosen) : '…')}
            </button>
            <button type="button" data-draft-skip="" disabled={!side.person || busy} onClick={() => take(null)}>
              {strings.draftSkip}
            </button>
            <button type="button" className="ghost" data-draft-cancel="" disabled={busy} onClick={onCancel}>
              {strings.draftCancel}
            </button>
          </div>
          <Palette
            entries={palette}
            color="White"
            chosen={chosen}
            costs={(id) => costs.get(id) ?? 0}
            disabled={!side.person || busy}
            onChoose={(id) => {
              if (!bans.includes(id)) setChosen(chosen === id ? null : id);
            }}
          />
        </>
      )}

      {!side && (
        <>
          <p className="notice draft-status">
            {strings.draftDone}. {hit.includes(true) ? strings.draftFix : strings.draftDoneHint}
          </p>
          {mine.map((entry, index) =>
            hit[index] ? (
              <section key={entry.color} data-draft-army={entry.color}>
                {mine.length > 1 && <h3 className="board-group-title">{colorName(entry.color)}</h3>}
                <ArmyBuilder
                  rules={rules}
                  board={board}
                  library={library}
                  army={entry.army}
                  bans={bans}
                  disabled={busy}
                  onChange={(army) =>
                    setMine((list) => list.map((other, place) => (place === index ? { ...other, army } : other)))
                  }
                />
              </section>
            ) : null,
          )}
          <div className="builder-tools">
            <button
              type="button"
              className="primary big"
              data-draft-start=""
              disabled={busy || !ready}
              onClick={() => onStart(bans, mine)}
            >
              {strings.draftStart}
            </button>
            <button type="button" className="ghost" data-draft-cancel="" disabled={busy} onClick={onCancel}>
              {strings.draftCancel}
            </button>
          </div>
        </>
      )}
    </div>
  );
}
