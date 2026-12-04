export type NavDirection = 'forward' | 'back' | 'lateral';

function segments(url: string): string[] {
    const path = new URL(url, 'http://soul.local').pathname;
    return path.split('/').filter(Boolean);
}

/**
 * Which way a navigation moves through the page hierarchy. Drives the page
 * transition: deeper pages enter from the right, ancestors from the left,
 * everything else crossfades in place.
 */
export function navDirection(from: string, to: string): NavDirection {
    const a = segments(from);
    const b = segments(to);
    const shared = a.findIndex((s, i) => s !== b[i]);
    const prefix = shared === -1 ? Math.min(a.length, b.length) : shared;

    if (prefix === a.length && b.length > a.length) return 'forward';
    if (prefix === b.length && a.length > b.length) return 'back';
    return 'lateral';
}
