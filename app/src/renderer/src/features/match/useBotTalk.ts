import { useEffect, useState } from 'react';
import type { Color, MoveRecord, Outcome } from '../../../../shared/protocol/index';
import { strings } from '../../shared/i18n/strings';
import { botEvent, pickLine } from './botTalk';

const SHOWN_MS = 6000;

/** What the bot `bot` says about the game as it stands, for a moment; null when it says nothing, and
 * when no bot talks. */
export function useBotTalk(
  moves: readonly MoveRecord[],
  outcome: Outcome | undefined,
  bot: Color | null,
): string | null {
  const [line, setLine] = useState<string | null>(null);
  const event = bot ? botEvent(moves, outcome, bot) : null;
  const turn = moves.length;
  useEffect(() => {
    setLine(event && pickLine(strings.botLines[event], turn));
    if (!event) return undefined;
    const timer = setTimeout(() => setLine(null), SHOWN_MS);
    return () => clearTimeout(timer);
  }, [event, turn]);
  return line;
}
