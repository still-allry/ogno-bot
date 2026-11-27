import { useEffect, useRef } from "react";
import { Chart, CategoryScale, Filler, Legend, LineController, LineElement, LinearScale, PointElement, Tooltip } from "chart.js";
import { ScrollTrigger, reducedMotion } from "../lib/gsap";

Chart.register(CategoryScale, Filler, Legend, LineController, LineElement, LinearScale, PointElement, Tooltip);

export interface Series {
  label: string;
  data: number[];
  color: string;
}

/** A line chart that is built and drawn the first time it scrolls into view. */
export function LineChart({ labels, series }: { labels: string[]; series: Series[] }) {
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
        chart = new Chart(el, {
          type: "line",
          data: {
            labels,
            datasets: series.map((s) => ({
              label: s.label,
              data: s.data,
              borderColor: s.color,
              backgroundColor: `${s.color}22`,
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
            animation: reducedMotion() ? false : { duration: 900, easing: "easeOutQuart" },
            interaction: { mode: "index", intersect: false },
            plugins: { legend: { labels: { color: "#b8b3c9", boxWidth: 10, usePointStyle: true } } },
            scales: {
              x: { grid: { color: "rgba(255,255,255,0.05)" }, ticks: { color: "#7d7893", maxRotation: 0, autoSkip: true } },
              y: { grid: { color: "rgba(255,255,255,0.05)" }, ticks: { color: "#7d7893" }, beginAtZero: true },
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
    <div className="relative h-64 w-full">
      <canvas ref={canvas} role="img" aria-label="Line chart of server activity" />
    </div>
  );
}
