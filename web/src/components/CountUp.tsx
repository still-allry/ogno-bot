import { useRef } from "react";
import { gsap, useGSAP, reducedMotion } from "../lib/gsap";
import { duration } from "../lib/theme";

/**
 * Counts from the value on screen to `value`.
 * The real value stays in the DOM, so the number is correct even if the animation never runs.
 */
export function CountUp({ value, className = "" }: { value: number; className?: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const state = useRef({ v: 0 });
  const last = useRef<number | null>(null);

  useGSAP(
    () => {
      const el = ref.current;
      if (!el) return;
      const from = last.current ?? 0;
      last.current = value;
      if (reducedMotion() || from === value) {
        el.textContent = value.toLocaleString();
        return;
      }
      gsap.killTweensOf(state.current);
      gsap.fromTo(
        state.current,
        { v: from },
        {
          v: value,
          duration: duration("--dur-count"),
          ease: "power2.out",
          onStart: () => {
            el.textContent = Math.round(from).toLocaleString();
          },
          onUpdate: () => {
            el.textContent = Math.round(state.current.v).toLocaleString();
          },
          onComplete: () => {
            el.textContent = value.toLocaleString();
          },
        },
      );
    },
    { dependencies: [value], scope: ref },
  );

  return (
    <span ref={ref} className={`tabular-nums ${className}`}>
      {value.toLocaleString()}
    </span>
  );
}
