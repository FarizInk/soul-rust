import { afterEach, beforeEach, vi } from 'vitest';

type Listener = (event: { matches: boolean; media: string }) => void;

const listeners = new Map<string, Set<Listener>>();
let state: Record<string, boolean> = {};

/**
 * Install a controllable `window.matchMedia` (jsdom has none).
 * Queries missing from `matches` report `false`.
 */
export function mockMatchMedia(matches: Record<string, boolean> = {}): void {
    state = { ...matches };
    listeners.clear();
    if (typeof window === 'undefined') return;
    window.matchMedia = ((query: string) => {
        const set = listeners.get(query) ?? new Set<Listener>();
        listeners.set(query, set);
        return {
            media: query,
            get matches() {
                return state[query] ?? false;
            },
            onchange: null,
            addEventListener: (_type: string, cb: Listener) => set.add(cb),
            removeEventListener: (_type: string, cb: Listener) => set.delete(cb),
            addListener: (cb: Listener) => set.add(cb),
            removeListener: (cb: Listener) => set.delete(cb),
            dispatchEvent: () => true,
        };
    }) as unknown as typeof window.matchMedia;
}

/** Flip a media query and notify its listeners, like the OS changing a preference. */
export function setMediaQuery(query: string, matches: boolean): void {
    state[query] = matches;
    listeners.get(query)?.forEach((cb) => cb({ matches, media: query }));
}

beforeEach(() => {
    mockMatchMedia();
});

afterEach(() => {
    vi.restoreAllMocks();
    if (typeof document === 'undefined') return;
    localStorage.clear();
    const html = document.documentElement;
    [...html.attributes].forEach((a) => {
        if (a.name !== 'lang') html.removeAttribute(a.name);
    });
    document.head.innerHTML = '';
});
