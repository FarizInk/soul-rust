import { describe, expect, it } from 'vitest';
import { listStep } from './listStep';

const ids = ['a', 'b', 'c'];

describe('listStep', () => {
    it('moves to the next and previous item', () => {
        expect(listStep(ids, 'a', 1)).toBe('b');
        expect(listStep(ids, 'c', -1)).toBe('b');
    });

    it('stays on the ends instead of wrapping', () => {
        expect(listStep(ids, 'c', 1)).toBe('c');
        expect(listStep(ids, 'a', -1)).toBe('a');
    });

    it('starts from the first item going down, the last going up', () => {
        expect(listStep(ids, null, 1)).toBe('a');
        expect(listStep(ids, null, -1)).toBe('c');
        expect(listStep(ids, 'gone', 1)).toBe('a');
    });

    it('returns null for an empty list', () => {
        expect(listStep([], null, 1)).toBeNull();
    });
});
