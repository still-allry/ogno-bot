/** Reads a CSS custom property off :root, so the palette stays in one place. */
export function token(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

/** Reads a duration token and converts it to the seconds GSAP expects. */
export function duration(name: string): number {
  const raw = token(name);
  const value = Number.parseFloat(raw);
  if (Number.isNaN(value)) return 0.3;
  return raw.endsWith("ms") ? value / 1000 : value;
}
