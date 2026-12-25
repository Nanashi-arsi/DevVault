/**
 * Reduce-motion state. The in-app setting sets `data-motion` on <html>. Without an in-app
 * value the attribute is absent and the CSS `prefers-reduced-motion` media query applies.
 */

const SYSTEM_QUERY = "(prefers-reduced-motion: reduce)";
const systemQuery = window.matchMedia(SYSTEM_QUERY);
let override: boolean | null = null;

function applyAttribute(): void {
  const root = document.documentElement;
  if (override === null) {
    root.removeAttribute("data-motion");
  } else {
    root.dataset.motion = override ? "reduce" : "full";
  }
}

/** Applies the saved in-app override (null for the system default). */
export function applyMotion(value: boolean | null): void {
  override = value;
  applyAttribute();
}

/** True when the system asks for reduced motion. */
export function systemPrefersReduce(): boolean {
  return systemQuery.matches;
}

/** Effective reduce-motion state: the in-app override, or the system value. */
export function isReduceMotion(): boolean {
  return override ?? systemQuery.matches;
}
