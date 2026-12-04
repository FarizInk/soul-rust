import { describe, expect, it } from 'vitest';
import { colSpanClass, labelClass, rowSpanClass, tileClass, toneClass } from './tones';

describe('tone maps', () => {
    it('pairs every tone with its ink', () => {
        expect(toneClass.surface).toBe('bg-card text-ink');
        expect(toneClass.lime).toBe('bg-tile-lime text-ink-on-bright');
        expect(toneClass.void).toBe('bg-tile-void text-ink-on-dark');
        expect(toneClass.accent).toBe('bg-accent text-ink-on-accent');
    });

    it('mutes eyebrow labels only on neutral grounds', () => {
        expect(labelClass.surface).toBe('text-ink-muted');
        expect(labelClass.lilac).toBe('text-ink-on-bright');
    });

    it('maps tile squares to a fill and matching ink', () => {
        expect(tileClass.deep).toBe('bg-tile-deep text-ink-on-dark');
    });

    it('collapses spans above 2 to full width on mobile', () => {
        expect(colSpanClass[3]).toBe('col-span-2 md:col-span-3');
        expect(colSpanClass[4]).toBe('col-span-2 md:col-span-4');
    });
});

describe('row spans', () => {
    it('exposes single and double row spans', () => {
        expect(rowSpanClass).toEqual({ 1: 'row-span-1', 2: 'row-span-2' });
    });
});
