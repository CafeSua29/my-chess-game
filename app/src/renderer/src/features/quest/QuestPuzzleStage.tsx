// The puzzle a run stands at (roadmap 63). The host sets it on the board (`QuestPuzzle`), judges
// every move (`PuzzleMove`) and tells the run what came of it; this shows the board and hands the
// run back to the page.
import { useEffect, useState } from 'react';
import type { Move, PuzzleView, QuestStage, Response, VariantInfo } from '../../../../shared/protocol/index';
import { QuestIcon } from '../../shared/board/QuestIcon';
import { TrialBoard } from '../../shared/board/TrialBoard';
import { localName, strings } from '../../shared/i18n/strings';
import { type Flight, flightsBetween, puzzleStory } from '../../shared/lib/logic';
import type { Settings } from '../../shared/lib/settings';
import { playSound } from '../../shared/lib/sound';
import { ask } from '../../shared/lib/transport';

interface QuestPuzzleStageProps {
  stage: Extract<QuestStage, { at: 'puzzle' }>;
  settings: Settings;
  /** The page is busy with something else. */
  disabled: boolean;
  /** The answer to `QuestState`, after a move the host told the run of. */
  onRun: (res: Response) => void;
  /** Leaves the puzzle unsolved. */
  onSkip: () => void;
}

interface Shown {
  info: VariantInfo;
  puzzle: PuzzleView;
  flights: Flight[];
}

const NO_FLIGHTS: Flight[] = [];

export function QuestPuzzleStage({ stage, settings, disabled, onRun, onSkip }: QuestPuzzleStageProps) {
  const [shown, setShown] = useState<Shown | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let left = false;
    void ask({ type: 'QuestPuzzle' }).then((res) => {
      if (left) return;
      if (res.type === 'Puzzle') setShown({ info: res.info, puzzle: res.puzzle, flights: NO_FLIGHTS });
      else setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    });
    return () => {
      left = true;
    };
  }, []);

  const backToRun = async (): Promise<void> => {
    setBusy(true);
    onRun(await ask({ type: 'QuestState' }));
    setBusy(false);
  };

  const move = async (mv: Move): Promise<void> => {
    if (!shown || busy) return;
    setBusy(true);
    const res = await ask({ type: 'PuzzleMove', mv });
    if (res.type !== 'PuzzleBoard') {
      setBusy(false);
      setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
      return;
    }
    const puzzle = res.puzzle;
    const wrong = puzzle.state === 'wrong';
    if (settings.sound) playSound(puzzle.state === 'solved' ? 'end' : wrong ? 'lowtime' : 'move');
    setError(null);
    setShown({
      info: shown.info,
      puzzle,
      flights: settings.animation && !wrong ? flightsBetween(shown.puzzle.board.view, puzzle.board.view) : NO_FLIGHTS,
    });
    // A wrong move counts at once, and may have closed the puzzle. The prize of a solved one waits
    // until the player has looked at the end.
    if (wrong) await backToRun();
    else setBusy(false);
  };

  const puzzle = shown?.puzzle;
  const solved = puzzle?.state === 'solved';
  const tone = solved ? ' good' : puzzle?.state === 'wrong' ? ' bad' : '';
  return (
    <div
      className="quest-stage"
      data-stage="puzzle"
      data-quest-puzzle={puzzle?.id}
      data-quest-puzzle-state={puzzle?.state}
    >
      <h2>
        <QuestIcon icon="puzzle" /> {strings.questNodeName.puzzle}
      </h2>
      <p>{strings.questPuzzleIntro(stage.gold)}</p>
      <div className="quest-puzzle-board">
        {shown ? (
          <TrialBoard
            info={shown.info}
            view={shown.puzzle.board.view}
            orientation={shown.puzzle.solver}
            interactive={!solved && !busy && !disabled}
            onMove={(mv) => void move(mv)}
            autoPromote={settings.autoPromote}
            flights={shown.flights}
            coordinates={settings.coordinates}
            showLegal={settings.showLegal}
          />
        ) : (
          !error && <p className="hint">{strings.prepareLoading}</p>
        )}
      </div>
      {shown && (
        <p className={`quest-puzzle-story${tone}`} role="status">
          {puzzleStory(shown.puzzle, shown.info)}
        </p>
      )}
      <ul className="quest-facts">
        {shown && (
          <li>
            <QuestIcon icon="book" /> {localName(shown.info)} · {strings.puzzleRating(shown.puzzle.rating)}
          </li>
        )}
        {!solved && (
          <li data-puzzle-tries={stage.tries - stage.wrong}>
            <QuestIcon icon="skull" /> {strings.questPuzzleTries(stage.tries - stage.wrong)}
          </li>
        )}
        <li>
          <QuestIcon icon="heart" /> {strings.questPuzzleSafe}
        </li>
      </ul>
      {error && (
        <p className="error" role="alert">
          {strings.errorPrefix}: {error}
        </p>
      )}
      {solved ? (
        <button
          type="button"
          className="primary quest-next"
          disabled={busy || disabled}
          onClick={() => void backToRun()}
        >
          {strings.questGoOn}
        </button>
      ) : (
        <button type="button" className="quest-next" data-puzzle-skip="" disabled={busy || disabled} onClick={onSkip}>
          {strings.questPuzzleSkip}
        </button>
      )}
    </div>
  );
}
