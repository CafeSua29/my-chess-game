import { Component, type ReactNode } from 'react';
import { strings } from '../shared/i18n/strings';
import { online } from '../shared/lib/transport';

/** The last net under the whole page: without it one bad value, for example from the room of a
 * stranger, leaves an empty window. */
export class Boundary extends Component<{ children: ReactNode }, { message: string | null }> {
  override state: { message: string | null } = { message: null };

  static getDerivedStateFromError(error: unknown): { message: string } {
    return { message: error instanceof Error ? error.message : String(error) };
  }

  override render(): ReactNode {
    const { message } = this.state;
    if (message === null) return this.props.children;
    return (
      <div className="page-crashed" role="alert">
        <h1>{strings.crashedTitle}</h1>
        <p>{strings.crashedText}</p>
        <pre>{message}</pre>
        <button
          type="button"
          className="primary"
          onClick={() => void online({ type: 'leave' }).finally(() => window.location.reload())}
        >
          {strings.crashedReload}
        </button>
      </div>
    );
  }
}
