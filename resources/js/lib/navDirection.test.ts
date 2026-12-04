import { describe, expect, it } from 'vitest';
import { navDirection } from './navDirection';

describe('navDirection', () => {
    it('goes forward when the target is deeper in the same section', () => {
        expect(navDirection('/notes', '/notes/abc')).toBe('forward');
        expect(navDirection('/notes/abc', '/notes/abc/edit')).toBe('forward');
    });

    it('goes back when the target is an ancestor', () => {
        expect(navDirection('/notes/abc', '/notes')).toBe('back');
        expect(navDirection('/notes/abc/edit', '/notes/abc')).toBe('back');
    });

    it('is lateral between sibling items and across sections', () => {
        expect(navDirection('/notes/abc', '/notes/def')).toBe('lateral');
        expect(navDirection('/notes', '/finance')).toBe('lateral');
    });

    it('ignores query strings, hashes and trailing slashes', () => {
        expect(navDirection('/notes?tag=1', '/notes/abc?tag=1#top')).toBe('forward');
        expect(navDirection('/notes/', '/notes')).toBe('lateral');
    });

    it('accepts absolute URLs', () => {
        expect(navDirection('http://localhost:8000/notes/abc', 'http://localhost:8000/notes')).toBe('back');
    });
});
