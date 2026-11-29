import type { RefObject } from "react";
import { gsap, useGSAP, reducedMotion } from "./gsap";
import { duration } from "./theme";

/**
 * Fallback reveal for browsers without native scroll-driven animations.
 * Modern browsers animate `.reveal` from CSS, so this hook does nothing there.
 */
export function useReveal(scope: RefObject<HTMLElement | null>, ready: boolean) {
  useGSAP(
    () => {
      if (!ready || reducedMotion()) return;
      if (CSS.supports("animation-timeline: view()") && CSS.supports("animation-range: entry")) return;
      const items = Array.from(scope.current?.querySelectorAll<HTMLElement>(".reveal") ?? []);
      items.forEach((item) => {
        gsap.from(item, {
          y: 12,
          opacity: 0,
          duration: duration("--dur-reveal"),
          ease: "power3.out",
          clearProps: "transform,opacity",
          scrollTrigger: { trigger: item, start: "top 92%", once: true },
        });
      });
    },
    { dependencies: [ready] },
  );
}
