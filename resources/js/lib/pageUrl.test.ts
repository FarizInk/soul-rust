import { describe, expect, it } from 'vitest';
import { pageUrl } from './pageUrl';

describe('pageUrl', () => {
    it('sets the page and keeps the other filters', () => {
        expect(pageUrl('/notes?tag=1&search=x', 2)).toBe('/notes?tag=1&search=x&page=2');
    });

    it('drops the page parameter for page 1', () => {
        expect(pageUrl('/finance?from=2026-10-01&page=3', 1)).toBe('/finance?from=2026-10-01');
        expect(pageUrl('/notes?page=2', 1)).toBe('/notes');
    });

    it('never carries one-shot modal flags into pagination links', () => {
        expect(pageUrl('/finance?edit=abc&new=1&from=2026-10-01', 2)).toBe('/finance?from=2026-10-01&page=2');
        expect(pageUrl('/notes/xyz?compose=1', 2)).toBe('/notes/xyz?page=2');
    });
});
