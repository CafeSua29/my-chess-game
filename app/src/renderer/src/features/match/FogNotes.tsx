import type { PlayerView, VariantInfo } from '../../../../shared/protocol/index';
import { strings } from '../../shared/i18n/strings';
import { cellAt, squareName } from '../../shared/lib/logic';
import type { Sighting } from './fogAids';
import { kindName } from './obstacle';
import type { FogAids } from './useFogAids';

interface FogNotesProps {
  info: VariantInfo;
  view: PlayerView;
  aids: FogAids;
  /** The player wants the news of each turn: what came into sight, what the fog took back. */
  news: boolean;
}

/** The help of roadmap 64 in words, beside the board: the news of the turn, and what the marks on
 * the squares mean while they are shown. */
export function FogNotes({ info, view, aids, news }: FogNotesProps) {
  const listed = (pieces: readonly Sighting[]): string =>
    strings.joinList(pieces.map((piece) => strings.aidPieceOn(kindName(info, piece.kind), squareName(piece.square))));
  const { appeared, vanished } = news && aids.memory ? aids.memory.news : { appeared: [], vanished: [] };
  const reached = aids.reach ? cellAt(view, aids.reach.from) : null;
  return (
    <>
      {appeared.length > 0 && (
        <p className="meta aid-news" data-aid-news="appeared">
          {strings.aidNewsAppeared(listed(appeared))}
        </p>
      )}
      {vanished.length > 0 && (
        <p className="meta aid-news" data-aid-news="vanished">
          {strings.aidNewsVanished(listed(vanished))}
        </p>
      )}
      {aids.dangerOn && (
        <p className="meta aid-danger-note" data-aid-danger={aids.danger?.length ?? ''}>
          {aids.danger ? strings.aidDangerNote(aids.danger.length) : strings.aidDangerUnknown}
        </p>
      )}
      {aids.reach && reached?.type === 'Piece' && (
        <p className="meta aid-reach-note" data-aid-reach={squareName(aids.reach.from)}>
          {strings.aidReachNote(kindName(info, reached.kind), squareName(aids.reach.from))}
        </p>
      )}
    </>
  );
}
