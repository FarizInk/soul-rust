import { describe, expect, it } from 'vitest';
import { defineRoute } from './index';

describe('defineRoute', () => {
    it('keeps the root path absolute when a query is added', () => {
        const home = defineRoute('get', '/');

        expect(home.url()).toBe('/');
        expect(home.url({ query: { ref: 'x' } })).toBe('/?ref=x');
    });

    it('fills parameters and appends the query', () => {
        const show = defineRoute('get', '/notes/{note}');

        expect(show.url('abc', { query: { compose: 1 } })).toBe('/notes/abc?compose=1');
        expect(defineRoute('get', '/search').url({ query: { q: 'a b', scope: 'all' } })).toBe(
            '/search?q=a+b&scope=all',
        );
    });
});
