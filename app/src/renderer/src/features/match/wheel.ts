// The mouse wheel over the board goes through the moves of a game (roadmap 65).
import { type RefObject, useEffect, useRef } from 'react';

/** What one notch of a mouse wheel scrolls, in pixels: a touch pad sends many smaller steps instead. */
const NOTCH = 100;
/** A wheel left alone for this long starts counting anew, in milliseconds. */
const REST_MS = 300;

/** How many moves `delta` more pixels of wheel make with the `carried` ones, and what is left over. */
export function wheelSteps(carried: number, delta: number): { steps: number; carried: number } {
  // Turned the other way: what was carried is dropped.
  const total = carried * delta < 0 ? delta : carried + delta;
  // Never the -0 of a small step back.
  const steps = Math.trunc(total / NOTCH) || 0;
  return { steps, carried: total - steps * NOTCH };
}

/** Calls `step` with the moves to go on (or back, below zero) as the wheel turns over `target`; null
 * leaves the wheel to the page. */
export function useWheelSteps(target: RefObject<HTMLElement | null>, step: ((moves: number) => void) | null): void {
  const stepNow = useRef(step);
  stepNow.current = step;
  const live = step !== null;
  useEffect(() => {
    const element = target.current;
    if (!element || !live) return undefined;
    let carried = 0;
    let last = 0;
    const listener = (event: WheelEvent): void => {
      // With Ctrl the wheel changes the size of the page.
      if (event.ctrlKey || event.deltaY === 0) return;
      event.preventDefault();
      const turned = wheelSteps(event.timeStamp - last > REST_MS ? 0 : carried, event.deltaY);
      last = event.timeStamp;
      carried = turned.carried;
      if (turned.steps !== 0) stepNow.current?.(turned.steps);
    };
    // Not passive: the page under the board must not scroll as well.
    element.addEventListener('wheel', listener, { passive: false });
    return () => element.removeEventListener('wheel', listener);
  }, [target, live]);
}
