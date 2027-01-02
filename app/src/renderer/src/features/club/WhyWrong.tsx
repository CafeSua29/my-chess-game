// Why a move was wrong (roadmap 49): the best answer of the other side, from the engine of the host.
import { useState } from 'react';
import type { Color, Request, StudyLine, TriedMove } from '../../../../shared/protocol/index';
import { scoreText } from '../../shared/lib/logic';
import { strings } from '../../shared/i18n/strings';
import { textOf } from '../../shared/lib/study';
import { ask } from '../../shared/lib/transport';

/** From here on a move is as good as the one that was asked for (`verdict` in crates/host/src/study.rs). */
const FINE = 80;

const lineOf = (line: StudyLine, traditional: boolean): string =>
  line.moves.map((mv) => textOf(mv, traditional)).join(' ');

/** What the answer to a move says of it; `color` played it. */
export function whyText(tried: TriedMove, color: Color, traditional: boolean): string {
  const move = textOf(tried.mv, traditional);
  if (tried.points >= FINE) return strings.whyFine(move, tried.points);
  if (!tried.reply) return tried.score === 0 ? strings.whyDraws(move) : strings.whyLoses(move);
  return strings.whyReply(
    move,
    lineOf(tried.reply, traditional),
    scoreText(color === 'White' ? tried.score : -tried.score),
  );
}

interface WhyWrongProps {
  /** `StudyTry` or `PuzzleTry` with the move. */
  request: Request;
  color: Color;
  traditional: boolean;
}

/** The question and its answer. Give it a `key` of the move: another move is another question. */
export function WhyWrong({ request, color, traditional }: WhyWrongProps) {
  const [told, setTold] = useState<{ text: string; bad?: boolean } | null>(null);
  const [busy, setBusy] = useState(false);
  const find = async (): Promise<void> => {
    setBusy(true);
    const res = await ask(request);
    setBusy(false);
    if (res.type === 'Tried') setTold({ text: whyText(res.tried, color, traditional) });
    else setTold({ text: res.type === 'Error' ? res.message : strings.errorUnexpectedReply, bad: true });
  };
  if (told) {
    return (
      <p className={told.bad ? 'error' : 'notice'} role="status" data-why={told.bad ? 'failed' : 'told'}>
        {told.text}
      </p>
    );
  }
  return (
    <button type="button" data-why-button="" disabled={busy} onClick={() => void find()}>
      {busy ? strings.quizJudging : strings.whyWrong}
    </button>
  );
}
