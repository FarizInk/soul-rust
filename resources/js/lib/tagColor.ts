/**
 * Tag colors are user data stored as #rrggbb. Presets mirror the Fariz DS
 * palette (accent, tiles, live/negative) plus two extra hues so tags can
 * still be told apart.
 */
export const TAG_COLOR_PRESETS = [
    '#9b6bff',
    '#6a4bf0',
    '#c3b0ff',
    '#d6ff3d',
    '#3ccf7a',
    '#ff7a8a',
    '#63bbff',
    '#ffb86b',
] as const;

/** A tag's color, or the theme accent when the tag has none. */
export const resolveTagColor = (color: string | null | undefined): string =>
    color && /^#[0-9a-f]{6}$/i.test(color) ? color : 'var(--accent)';

/** URL-safe tag slug from a display name (matches the backend's 50-char limit). */
export function slugifyTag(name: string): string {
    return name
        .normalize('NFKD')
        .replace(/[\u0300-\u036f]/g, '')
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '')
        .slice(0, 50);
}
