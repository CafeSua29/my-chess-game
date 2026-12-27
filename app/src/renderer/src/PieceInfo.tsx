import { useEffect, useState } from 'react';
import type { Color, HandPiece, PieceSheet, Square, VariantInfo } from '../../shared/protocol';
import { GroundLines } from './Ground';
import { MoveDiagram } from './Library';
import { type GroundNote, kindNames, moveLines, pieceTitle, pieceTraits, sideName, underNames } from './logic';
import { PieceIcon } from './PieceIcon';
import { localName, strings } from './strings';
import { ask } from './transport';

/** A piece of the game to tell about: its kind, and the side it plays for. */
export interface Inspected {
  kind: string;
  color: Color;
  /** Where it stands on the board, when it is one of the board: what it carries is read from there. */
  square?: Square;
  /** What it carries (roadmap 23). */
  cargo?: readonly string[];
  /** It lies face down (roadmap 44), and `kind` is only what it moves like: what it may be. */
  under?: readonly HandPiece[];
}

/** What a piece that lies face down may turn out to be. */
function MayBe({ info, under }: { info: VariantInfo; under: readonly HandPiece[] }) {
  return (
    <p className="inspector-under" data-under="">
      {info.covered ? strings.coveredMayBe(underNames(info, under)) : strings.facedownMayBe(underNames(info, under))}
    </p>
  );
}

/**
 * The piece under the pointer, in a few lines beside the board (roadmap 18): so many pieces are
 * new that a player needs to see what one does without leaving the game. So with the tiles and
 * portals: `ground` is what lies on the square pointed at (roadmap 34).
 */
export function PieceInspector({ info, piece, ground = [], onDetails }: {
  info: VariantInfo;
  piece: Inspected | null;
  ground?: readonly GroundNote[];
  onDetails: () => void;
}) {
  const entry = piece ? info.pieces.find((candidate) => candidate.id === piece.kind) : undefined;
  if (!piece || !entry) {
    if (ground.length > 0) {
      return (
        <section className="piece-inspector empty">
          <GroundLines notes={ground} />
        </section>
      );
    }
    return (
      <section className="piece-inspector empty">
        <p className="hint">{strings.pieceInfoHint}</p>
      </section>
    );
  }
  const moves = moveLines(entry, info);
  const traits = pieceTraits(entry, info);
  // Whose a covered piece of banqi is nobody knows.
  const covered = piece.under !== undefined && info.covered !== undefined;
  return (
    <section className="piece-inspector" data-inspect={entry.id}>
      <span className="inspector-art">
        <PieceIcon info={info} kind={entry.id} color={piece.color} down={piece.under !== undefined} />
      </span>
      <div className="inspector-text">
        <p className="inspector-name">
          <strong>{piece.under && !covered ? strings.facedownPiece(localName(entry)) : pieceTitle(entry)}</strong>
          <span className="hint">
            {!covered && ` · ${strings.pieceInfoOwner(sideName(info, piece.color))}`}
            {!piece.under && ` · ${entry.royal ? strings.legendRoyal : entry.value}`}
          </span>
        </p>
        {piece.under && <MayBe info={info} under={piece.under} />}
        {piece.cargo && piece.cargo.length > 0 && (
          <p className="inspector-cargo">{strings.carrying(kindNames(info, piece.cargo))}</p>
        )}
        <ul className="inspector-lines">
          {moves.slice(0, 3).map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
        {traits.length > 0 && <p className="hint inspector-traits">{traits.join('; ')}</p>}
        <StandingOn ground={ground} />
      </div>
      <button type="button" className="link inspector-details" onClick={onDetails}>
        {strings.pieceInfoDetails}
      </button>
    </section>
  );
}

/** What the piece stands on, when it is more than an ordinary square. */
function StandingOn({ ground }: { ground: readonly GroundNote[] }) {
  return ground.map((note) => (
    <p key={note.id} className="inspector-ground" data-ground={note.id}>
      <strong>{strings.standingOn(note.name)}</strong> – {note.brief}.
    </p>
  ));
}

/** Everything about one piece of the game, over the board: its picture, where it goes on an
 * empty board, its moves and abilities as this variant has them. */
export function PieceModal({ info, piece, ground = [], onClose }: {
  info: VariantInfo;
  piece: Inspected;
  ground?: readonly GroundNote[];
  onClose: () => void;
}) {
  const entry = info.pieces.find((candidate) => candidate.id === piece.kind);
  const [sheet, setSheet] = useState<PieceSheet | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  useEffect(() => {
    let cancelled = false;
    setSheet(null);
    setFailed(null);
    void ask({ type: 'PieceSheet', id: piece.kind }).then((res) => {
      if (cancelled) return;
      if (res.type === 'Sheet') setSheet(res.sheet);
      else setFailed(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    });
    return () => {
      cancelled = true;
    };
  }, [piece.kind]);
  useEffect(() => {
    const close = (event: KeyboardEvent): void => {
      if (event.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', close);
    return () => window.removeEventListener('keydown', close);
  }, [onClose]);
  if (!entry) return null;
  const moves = moveLines(entry, info);
  const traits = pieceTraits(entry, info);
  // Whose a covered piece of banqi is nobody knows.
  const covered = piece.under !== undefined && info.covered !== undefined;
  return (
    <div
      className="modal-backdrop"
      onPointerDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className="modal piece-modal" role="dialog" aria-label={localName(entry)} data-piece={entry.id}>
        <div className="modal-head">
          <span className="modal-art">
            <PieceIcon info={info} kind={entry.id} color={piece.color} down={piece.under !== undefined} />
          </span>
          <div>
            <h2>{piece.under && !covered ? strings.facedownPiece(localName(entry)) : pieceTitle(entry)}</h2>
            <p className="hint">
              {!covered && `${strings.pieceInfoOwner(sideName(info, piece.color))} · `}
              {entry.royal ? strings.libraryRoyal : strings.libraryValue(entry.value)}
            </p>
          </div>
          <button type="button" className="ghost modal-close" title={strings.pieceInfoClose} aria-label={strings.pieceInfoClose} onClick={onClose}>
            ×
          </button>
        </div>
        <div className="piece-modal-body">
          <div className="piece-diagram-box">
            {sheet ? <MoveDiagram sheet={sheet} /> : <div className="diagram-placeholder">{failed ?? strings.libraryLoading}</div>}
            <ul className="diagram-legend">
              <li>
                <span className="mark move" />
                {strings.legendMove}
              </li>
              <li>
                <span className="mark capture" />
                {strings.legendCapture}
              </li>
            </ul>
          </div>
          <div>
            <StandingOn ground={ground} />
            <h3>{strings.pieceInfoMoves}</h3>
            <ul className="piece-lines">
              {moves.map((line) => (
                <li key={line}>{line}</li>
              ))}
            </ul>
            <h3>{strings.pieceInfoAbilities}</h3>
            {traits.length === 0 ? (
              <p className="hint">{strings.libraryNoAbilities}</p>
            ) : (
              <ul className="piece-lines">
                {traits.map((line) => (
                  <li key={line}>{line.charAt(0).toUpperCase() + line.slice(1)}.</li>
                ))}
              </ul>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
