/**
 * Width (0–100) of a tag's usage bar relative to the most used tag.
 * Used tags get at least 3% so they never read as empty.
 */
export function usageShare(count: number, max: number): number {
    if (count <= 0 || max <= 0) return 0;
    return Math.max(3, (count / max) * 100);
}
