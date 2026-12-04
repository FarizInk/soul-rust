import { describe, expect, it, vi } from 'vitest';
import { mockMatchMedia } from '@/test/setup';
import { DURATION, EASE, dur } from './motion';

describe('motion tokens', () => {
    it('exposes Fariz DS durations', () => {
        expect(DURATION).toEqual({ instant: 90, fast: 140, base: 200, slow: 240, stagger: 35 });
    });

    it('exposes easings as CSS cubic-bezier strings', () => {
        expect(EASE.soft).toBe('cubic-bezier(0.2, 0.8, 0.2, 1)');
        expect(EASE.spring).toBe('cubic-bezier(0.34, 1.56, 0.64, 1)');
        expect(EASE.smooth).toBe('cubic-bezier(0.4, 0, 0.2, 1)');
        expect(EASE.exit).toBe('cubic-bezier(0.4, 0, 1, 1)');
    });

    it('dur returns the duration when motion is allowed', () => {
        expect(dur(200)).toBe(200);
    });

    it('dur collapses to 0 under prefers-reduced-motion', async () => {
        mockMatchMedia({ '(prefers-reduced-motion: reduce)': true });
        vi.resetModules();
        const m = await import('./motion');
        expect(m.dur(200)).toBe(0);
        expect(m.motionAllowed()).toBe(false);
    });
});
