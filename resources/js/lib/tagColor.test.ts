import { describe, expect, it } from 'vitest';
import { resolveTagColor, slugifyTag, TAG_COLOR_PRESETS } from './tagColor';

describe('slugifyTag', () => {
    it('lowercases and joins words with hyphens', () => {
        expect(slugifyTag('Pieces Of Life')).toBe('pieces-of-life');
        expect(slugifyTag('  In   Review ')).toBe('in-review');
    });

    it('drops characters a URL slug cannot carry', () => {
        expect(slugifyTag('WIP!? (v2)')).toBe('wip-v2');
        expect(slugifyTag('Café crème')).toBe('cafe-creme');
    });

    it('caps the slug at the 50 characters the backend accepts', () => {
        expect(slugifyTag('a'.repeat(80))).toHaveLength(50);
    });
});

describe('tag colors', () => {
    it('offers presets the backend accepts (#rrggbb)', () => {
        for (const c of TAG_COLOR_PRESETS) expect(c).toMatch(/^#[0-9a-f]{6}$/i);
    });

    it('falls back to the accent for missing colors', () => {
        expect(resolveTagColor(null)).toBe('var(--accent)');
        expect(resolveTagColor('#63bbff')).toBe('#63bbff');
    });
});
