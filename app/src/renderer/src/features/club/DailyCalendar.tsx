import { DAILY_HEARTS, type Progress, dailyResult } from '../../shared/lib/progress';
import { strings } from '../../shared/i18n/strings';
import { monthCells } from './daily';

/** The hearts of the puzzle of the day and the days of this month (roadmap 65). */
export function DailyCalendar({ progress, day }: { progress: Progress; day: string }) {
  const today = dailyResult(progress, day);
  const { days } = progress.puzzles.daily;
  const state = (result: { hearts: number; solved: boolean } | undefined): string =>
    result === undefined ? 'none' : result.solved ? 'solved' : result.hearts === 0 ? 'lost' : 'open';
  return (
    <div className="daily" data-daily={state(days[day])}>
      <p
        className="daily-hearts"
        data-hearts={today.hearts}
        role="img"
        aria-label={strings.dailyHearts(today.hearts)}
        title={strings.dailyHeartsHint}
      >
        {Array.from({ length: DAILY_HEARTS }, (_, index) => (
          <span key={index} className={index < today.hearts ? '' : 'gone'}>
            ♥
          </span>
        ))}
      </p>
      {today.solved && <p className="notice">{strings.dailySolved(today.hearts)}</p>}
      {!today.solved && today.hearts === 0 && <p className="notice">{strings.dailyLost}</p>}
      <div className="daily-month" aria-label={strings.dailyMonth}>
        {strings.dailyWeekdays.map((name) => (
          <span key={name} className="daily-weekday">
            {name}
          </span>
        ))}
        {monthCells(day).map((cell, index) =>
          cell === null ? (
            <span key={index} />
          ) : (
            <span
              key={cell}
              className={`daily-day${cell === day ? ' today' : ''}`}
              data-day={cell}
              data-day-state={state(days[cell])}
              title={days[cell]?.solved ? strings.dailySolved(days[cell].hearts) : undefined}
            >
              {Number(cell.slice(8))}
            </span>
          ),
        )}
      </div>
    </div>
  );
}
