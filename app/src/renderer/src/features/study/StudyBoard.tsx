// The board of the study room (roadmap 47): a position the host plays out from a list of moves.
import { useEffect, useRef, useState } from 'react';
import type { Color, Move, StudyAt, StudyView, VariantInfo } from '../../../../shared/protocol/index';
import { type Flight, flightsBetween, moveSound } from '../../shared/lib/logic';
import type { Settings } from '../../shared/lib/settings';
import { playSound } from '../../shared/lib/sound';
import { strings } from '../../shared/i18n/strings';
import { ask } from '../../shared/lib/transport';
import { TrialBoard } from '../../shared/board/TrialBoard';

export interface Position {
  /** Which question it answers: `keyOf` of a `StudyAt`. */
  key: string;
  info: VariantInfo;
  study: StudyView;
}

const NO_FLIGHTS: readonly Flight[] = [];
/** Positions kept, so that going back and forth does not ask again. */
const KEPT = 400;
const known = new Map<string, Position>();

export function keyOf(at: StudyAt): string {
  return JSON.stringify([at.variant, at.fen ?? '', at.moves ?? []]);
}

/** The position `at`, from the host. */
export async function positionOf(at: StudyAt): Promise<Position | string> {
  const key = keyOf(at);
  const kept = known.get(key);
  if (kept) return kept;
  const res = await ask({ type: 'Study', at });
  if (res.type !== 'Study') return res.type === 'Error' ? res.message : strings.errorUnexpectedReply;
  const position: Position = { key, info: res.info, study: res.study };
  known.set(key, position);
  if (known.size > KEPT) {
    const [oldest] = known.keys();
    known.delete(oldest);
  }
  return position;
}

/** The position on the board: `at` once the host has played it out, the one before until then. */
export function usePosition(at: StudyAt): {
  position: Position | null;
  fresh: boolean;
  flights: readonly Flight[];
  error: string | null;
} {
  const [shown, setShown] = useState<{ position: Position; flights: readonly Flight[] } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const key = keyOf(at);
  const latest = useRef(at);
  latest.current = at;
  useEffect(() => {
    let gone = false;
    void positionOf(latest.current).then((position) => {
      if (gone) return;
      if (typeof position === 'string') {
        setError(position);
        return;
      }
      setError(null);
      setShown((before) => {
        const next = position.study.view;
        const last = before?.position.study.view;
        return { position, flights: last && next.ply === last.ply + 1 ? flightsBetween(last, next) : NO_FLIGHTS };
      });
    });
    return () => {
      gone = true;
    };
  }, [key]);
  return {
    position: shown?.position ?? null,
    fresh: shown?.position.key === key,
    flights: shown?.flights ?? NO_FLIGHTS,
    error,
  };
}

interface StudyBoardProps {
  settings: Settings;
  position: Position | null;
  flights: readonly Flight[];
  /** The side at the bottom. */
  bottom: Color;
  interactive: boolean;
  onMove: (mv: Move) => void;
  /** Moves to point at. */
  hint?: Move | null;
}

export function StudyBoard({ settings, position, flights, bottom, interactive, onMove, hint = null }: StudyBoardProps) {
  // A sound for every step forward, as in a game.
  const ply = position?.study.view.ply ?? 0;
  const before = useRef(ply);
  const over = position?.study.view.outcome !== undefined;
  const last = position?.study.moves.at(-1)?.notation ?? '';
  useEffect(() => {
    if (settings.sound && ply === before.current + 1) playSound(moveSound(last, over));
    before.current = ply;
  }, [ply, over, last, settings.sound]);
  if (!position) return <p className="hint">{strings.studyLoading}</p>;
  return (
    <TrialBoard
      info={position.info}
      view={position.study.view}
      orientation={bottom}
      interactive={interactive && !over}
      onMove={onMove}
      hint={hint}
      autoPromote={settings.autoPromote}
      flights={settings.animation ? flights : NO_FLIGHTS}
      coordinates={settings.coordinates}
      showLegal={settings.showLegal}
    />
  );
}

const ICONS = {
  back: 'M19 12H5M11 6l-6 6l6 6',
  first: 'M6 5v14M18 5l-9 7l9 7z',
  previous: 'M16 5l-9 7l9 7z',
  next: 'M8 5l9 7l-9 7z',
  last: 'M18 5v14M6 5l9 7l-9 7z',
  flip: 'M7 4v15M7 19l-3-3M7 19l3-3M17 20V5M17 5l-3 3M17 5l3 3',
};

export function StudyIcon({ id }: { id: keyof typeof ICONS }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d={ICONS[id]} />
    </svg>
  );
}

/** The head of a part of the study room that has a board: the way back, and what it is about. */
export function StudyHead({ title, onBack }: { title: string; onBack: () => void }) {
  return (
    <header className="study-head">
      <button
        type="button"
        className="ghost study-back"
        title={strings.studyBack}
        aria-label={strings.studyBack}
        onClick={onBack}
      >
        <StudyIcon id="back" />
      </button>
      <h2 className="panel-title">{title}</h2>
    </header>
  );
}
