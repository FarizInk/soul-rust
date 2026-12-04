import { describe, expect, it } from 'vitest';
import { transitionKind } from './pageTransitions';

const from = 'http://soul.local/notes';

describe('transitionKind', () => {
    it('holds the page still for partial reloads (opening a note in the notebook)', () => {
        expect(transitionKind(from, { url: 'http://soul.local/notes/abc', only: ['note'] })).toBe('inplace');
    });

    it('holds the page still when staying on the same path (filters, pin, sort)', () => {
        expect(transitionKind(from, { url: 'http://soul.local/notes?tag=1' })).toBe('inplace');
    });

    it('follows the hierarchy for full page visits', () => {
        expect(transitionKind(from, { url: 'http://soul.local/notes/abc/edit' })).toBe('forward');
        expect(transitionKind('http://soul.local/notes/abc/edit', { url: 'http://soul.local/notes/abc' })).toBe('back');
        expect(transitionKind(from, { url: 'http://soul.local/tags' })).toBe('lateral');
    });
});
