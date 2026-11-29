import { flushSync } from "react-dom";

export type Direction = "forward" | "backward";

type StartViewTransition = (options: { update: () => void; types?: string[] }) => { finished: Promise<void> };

/**
 * Runs a route change inside a View Transition when the browser has one.
 * `flushSync` makes sure the new route is on screen before the browser snapshots it.
 */
export function startRouteTransition(update: () => void, direction: Direction): void {
  const start = (document as unknown as { startViewTransition?: StartViewTransition }).startViewTransition;
  if (!start) {
    update();
    return;
  }
  start.call(document, { update: () => flushSync(update), types: [direction] });
}
