// Why a piece cannot move (roadmap 28), in words: the host names the rule, this names the pieces.
import type { Obstacle, VariantInfo } from '../../../../shared/protocol/index';
import { squareName } from '../../shared/lib/logic';
import { localName, strings } from '../../shared/i18n/strings';

/** The name of a kind of the game, or its id when the variant does not list it. */
export function kindName(info: Pick<VariantInfo, 'pieces'>, kind: string): string {
  const piece = info.pieces.find((entry) => entry.id === kind);
  return piece ? localName(piece) : kind;
}

/** The sentence for `obstacle`. `names` are the piece that tried to move, the piece it went for and
 * the piece in its way; the last two may be empty. */
export function obstacleText(obstacle: Obstacle, names: { piece: string; target: string; by: string }): string {
  const { piece, target } = names;
  const by = names.by || strings.obstacleSomething;
  switch (obstacle.kind) {
    case 'frozen':
      return strings.obstacleFrozen(piece, by);
    case 'slowed':
      return strings.obstacleSlowed(piece);
    case 'guarded':
      return strings.obstacleGuarded(target, by);
    case 'shielded':
      return strings.obstacleShielded(target, by);
    case 'sanctuary':
      return strings.obstacleSanctuary(target);
    case 'royal_only':
      return strings.obstacleRoyalOnly(target);
    case 'spares_royal':
      return strings.obstacleSparesRoyal(piece);
    case 'not_prey':
      return strings.obstacleNotPrey(piece, target);
    case 'covered':
      return strings.obstacleCovered;
    case 'check':
      return strings.obstacleCheck(names.by);
    case 'must_capture':
      return strings.obstacleMustCapture;
    case 'go_on':
      return strings.obstacleGoOn(obstacle.by ? squareName(obstacle.by) : '');
    case 'trade':
      return strings.obstacleTrade(target);
    case 'turn_spares_royals':
      return strings.obstacleTurnSparesRoyals;
    case 'no_move':
      return strings.obstacleNoMove(piece);
  }
}
