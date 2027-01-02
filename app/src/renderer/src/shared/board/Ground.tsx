import type { Color, PlayerView, VariantInfo } from '../../../../shared/protocol/index';
import { type GroundNote, mapNotes } from '../lib/logic';
import { strings } from '../i18n/strings';

/** Portals are told apart by colour and by number; the colours repeat after this many. */
export const PORTAL_COLOURS = 6;

/** A square of the board as small as an icon: the tile, or the portal, a note is about. */
export function GroundSwatch({ note }: { note: GroundNote }) {
  if (note.portals.length > 0 || note.id === 'portal') {
    return (
      <span className="swatch" aria-hidden="true">
        <span className={`portal portal-${(note.portals[0] ?? 0) % PORTAL_COLOURS}`}>{note.symbol}</span>
      </span>
    );
  }
  return (
    <span className={`swatch has-tile tile-${note.id}`} aria-hidden="true">
      <span className="terrain">{note.symbol}</span>
    </span>
  );
}

/** What lies on one square, in full: beside the board, for the square pointed at (roadmap 34). */
export function GroundLines({ notes }: { notes: readonly GroundNote[] }) {
  return (
    <ul className="ground-lines">
      {notes.map((note) => (
        <li key={note.id} data-ground={note.id}>
          <GroundSwatch note={note} />
          <span>
            <strong>{note.name}</strong>
            {note.id === 'portal' && <span className="ground-brief">{note.brief}.</span>}
            <span className="hint">{note.tip}</span>
          </span>
        </li>
      ))}
    </ul>
  );
}

/** The things on the board of this game besides the pieces, each with what it does: a player who
 * has never seen one learns it here, without looking for it. */
export function MapNotes({ info, view, bottom }: { info: VariantInfo; view: PlayerView; bottom: Color }) {
  const notes = mapNotes(info, view, bottom);
  if (notes.length === 0) return null;
  return (
    <details className="map-notes" open>
      <summary>{strings.mapNotesTitle}</summary>
      <ul>
        {notes.map((note) => (
          <li key={note.id} data-map-note={note.id}>
            <GroundSwatch note={note} />
            <span>
              <strong>{note.name}</strong>: {note.brief}
            </span>
          </li>
        ))}
      </ul>
      <p className="hint">{strings.mapNotesHint}</p>
    </details>
  );
}
