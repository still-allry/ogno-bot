import type { RefObject } from "react";
import { gsap, useGSAP, reducedMotion } from "./gsap";

/**
 * Every `.reveal` element inside `scope` rises into place as it scrolls into view.
 * Runs again when `ready` flips to true, so it works after data loads.
 */
export function useReveal(scope: RefObject<HTMLElement | null>, ready: boolean) {
  useGSAP(
    () => {
      if (!ready || reducedMotion()) return;
      const items = Array.from(scope.current?.querySelectorAll<HTMLElement>(".reveal") ?? []);
      items.forEach((item) => {
        gsap.from(item, {
          y: 28,
          opacity: 0,
          duration: 0.75,
          ease: "power3.out",
          clearProps: "transform,opacity",
          scrollTrigger: { trigger: item, start: "top 92%", once: true },
        });
      });
    },
    { scope, dependencies: [ready] },
  );
}
