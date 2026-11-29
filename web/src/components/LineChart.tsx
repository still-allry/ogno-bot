import { useEffect, useRef } from "react";
import { Chart, CategoryScale, Filler, Legend, LineController, LineElement, LinearScale, PointElement, Tooltip } from "chart.js";
import { ScrollTrigger, reducedMotion } from "../lib/gsap";
import { token } from "../lib/theme";

Chart.register(CategoryScale, Filler, Legend, LineController, LineElement, LinearScale, PointElement, Tooltip);

export interface Series {
  label: string;
  data: number[];
  color: string;
  fill?: string;
}

/** A line chart that is built and drawn the first time it scrolls into view. */
export function LineChart({ labels, series, label }: { labels: string[]; series: Series[]; label: string }) {
  const canvas = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const el = canvas.current;
    if (!el) return;
    let chart: Chart | null = null;

    const trigger = ScrollTrigger.create({
      trigger: el,
      start: "top 90%",
      once: true,
      onEnter: () => {
        const grid = token("--chart-grid");
        const text = token("--chart-label");
        chart = new Chart(el, {
          type: "line",
          data: {
            labels,
            datasets: series.map((s) => ({
              label: s.label,
              data: s.data,
              borderColor: s.color,
              backgroundColor: s.fill ?? s.color,
              fill: true,
              tension: 0.35,
              pointRadius: 0,
              pointHoverRadius: 4,
              borderWidth: 2,
            })),
          },
          options: {
            responsive: true,
            maintainAspectRatio: false,
            animation: reducedMotion() ? false : { duration: 600, easing: "easeOutQuart" },
            interaction: { mode: "index", intersect: false },
            plugins: { legend: { labels: { color: text, boxWidth: 10, usePointStyle: true } } },
            scales: {
              x: { grid: { color: grid }, ticks: { color: text, maxRotation: 0, autoSkip: true } },
              y: { grid: { color: grid }, ticks: { color: text }, beginAtZero: true },
            },
          },
        });
      },
    });

    return () => {
      trigger.kill();
      chart?.destroy();
    };
  }, [labels, series]);

  return (
    <div className="relative h-64 w-full min-w-0">
      <canvas ref={canvas} role="img" aria-label={label} className="block max-w-full" />
    </div>
  );
}
