/* Reduced-motion guard. Decision A: motion is always-on except for reduced-motion. */

let reducedMotion = false;
if (typeof window !== 'undefined' && typeof window.matchMedia === 'function') {
    const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    reducedMotion = mq.matches;
    mq.addEventListener('change', (e) => {
        reducedMotion = e.matches;
    });
}

export function prefersReducedMotion(): boolean {
    return reducedMotion;
}

/** True when decorative motion should run. */
export function motionAllowed(): boolean {
    return !reducedMotion;
}

/** Fariz DS token durations in ms (keep in sync with fariz-tokens.css). */
export const DURATION = { instant: 90, fast: 140, base: 200, slow: 240, stagger: 35 } as const;

/** Fariz DS easings as CSS timing functions (Vue transitions are CSS-driven). */
export const EASE = {
    soft: 'cubic-bezier(0.2, 0.8, 0.2, 1)',
    spring: 'cubic-bezier(0.34, 1.56, 0.64, 1)',
    smooth: 'cubic-bezier(0.4, 0, 0.2, 1)',
    exit: 'cubic-bezier(0.4, 0, 1, 1)',
} as const;

/** Duration that collapses to 0 under reduced motion — use for every JS-timed transition. */
export function dur(ms: number): number {
    return reducedMotion ? 0 : ms;
}
