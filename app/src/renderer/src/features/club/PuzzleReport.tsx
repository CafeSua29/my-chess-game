import type { Progress } from '../../shared/lib/progress';
import { strings } from '../../shared/i18n/strings';
import { themeScores, weakestTheme } from './themeScores';

interface PuzzleReportProps {
  progress: Progress;
  busy: boolean;
  /** Rated puzzles about one theme. */
  onTrain: (theme: string) => void;
  /** The oldest puzzle that went wrong, once more. */
  onRetry: () => void;
}

/** What the rated puzzles say so far (roadmap 65): how each theme goes, the one to train, and the
 * puzzles that went wrong, to be solved again. */
export function PuzzleReport({ progress, busy, onTrain, onRetry }: PuzzleReportProps) {
  const scores = themeScores(progress.puzzles.themes);
  const weakest = weakestTheme(scores);
  const missed = progress.puzzles.missed.length;
  return (
    <div className="puzzle-report" data-missed={missed}>
      <button type="button" className="primary" data-puzzle-retry="" disabled={busy || missed === 0} onClick={onRetry}>
        {strings.reportRetry(missed)}
      </button>
      <p className="hint">{strings.reportRetryHint}</p>
      {weakest !== null && (
        <button type="button" data-puzzle-train={weakest} disabled={busy} onClick={() => onTrain(weakest)}>
          {strings.reportTrain(strings.puzzleTheme(weakest))}
        </button>
      )}
      {scores.length === 0 ? (
        <p className="hint">{strings.reportEmpty}</p>
      ) : (
        <table className="report-themes">
          <thead>
            <tr>
              <th scope="col">{strings.puzzlesTheme}</th>
              <th scope="col">{strings.reportSolved}</th>
              <th scope="col">%</th>
            </tr>
          </thead>
          <tbody>
            {scores.map((score) => (
              <tr key={score.theme} data-theme={score.theme} data-rate={score.rate}>
                <th scope="row">
                  <button type="button" className="ghost" disabled={busy} onClick={() => onTrain(score.theme)}>
                    {strings.puzzleTheme(score.theme)}
                  </button>
                </th>
                <td>
                  {score.solved}/{score.tried}
                </td>
                <td>
                  <span className="report-bar" style={{ inlineSize: `${score.rate}%` }} />
                  {score.rate}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
