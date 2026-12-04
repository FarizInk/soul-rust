import { describe, expect, it } from 'vitest';
import { usageShare } from './tagUsage';

describe('usageShare', () => {
    it('is the share of the most used tag, as a percentage', () => {
        expect(usageShare(39, 39)).toBe(100);
        expect(usageShare(2, 39)).toBeCloseTo(5.13, 1);
    });

    it('keeps unused tags visibly empty and never divides by zero', () => {
        expect(usageShare(0, 39)).toBe(0);
        expect(usageShare(0, 0)).toBe(0);
    });

    it('gives a used tag at least a sliver so it never reads as unused', () => {
        expect(usageShare(1, 1000)).toBe(3);
    });
});
