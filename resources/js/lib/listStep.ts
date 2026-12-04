/** j/k navigation over a list of ids: next/previous, clamped at the ends. */
export function listStep(ids: string[], current: string | null, delta: 1 | -1): string | null {
    if (ids.length === 0) return null;
    const i = current ? ids.indexOf(current) : -1;
    if (i === -1) return delta > 0 ? ids[0] : ids[ids.length - 1];
    return ids[Math.min(ids.length - 1, Math.max(0, i + delta))];
}
