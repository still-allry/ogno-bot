import { useRef } from "react";
import { gsap, useGSAP, reducedMotion } from "../lib/gsap";

/** Counts from 0 to `value` once it changes. The number is written by GSAP, so React renders no text. */
export function CountUp({ value, className = "" }: { value: number; className?: string }) {
  const ref = useRef<HTMLSpanElement>(null);

  useGSAP(
    () => {
      const el = ref.current;
      if (!el) return;
      if (reducedMotion()) {
        el.textContent = value.toLocaleString();
        return;
      }
      const state = { v: 0 };
      gsap.to(state, {
        v: value,
        duration: 1.1,
        ease: "power2.out",
        onUpdate: () => {
          el.textContent = Math.round(state.v).toLocaleString();
        },
      });
    },
    { dependencies: [value], scope: ref },
  );

  return <span ref={ref} className={`tabular-nums ${className}`} />;
}
