import { describe, expect, it } from 'vitest';
import { matchScore, parseQuickMoney, parseScope } from './palette';

describe('parseScope', () => {
    it('reads a leading prefix as the scope', () => {
        expect(parseScope('#work')).toEqual({ scope: 'tags', term: 'work' });
        expect(parseScope('$ kopi')).toEqual({ scope: 'money', term: 'kopi' });
        expect(parseScope('>theme')).toEqual({ scope: 'actions', term: 'theme' });
        expect(parseScope('  hello ')).toEqual({ scope: 'all', term: 'hello' });
    });

    it('keeps the fallback scope when there is no prefix', () => {
        expect(parseScope('kopi', 'notes')).toEqual({ scope: 'notes', term: 'kopi' });
    });
});

describe('parseQuickMoney', () => {
    it('reads amount shorthands as an expense by default', () => {
        expect(parseQuickMoney('25k kopi')).toEqual({ type: 'expense', amount: 25000, description: 'kopi' });
        expect(parseQuickMoney('25rb kopi susu')).toEqual({ type: 'expense', amount: 25000, description: 'kopi susu' });
        expect(parseQuickMoney('1.5jt sewa')).toEqual({ type: 'expense', amount: 1500000, description: 'sewa' });
        expect(parseQuickMoney('-12.500 parkir')).toEqual({ type: 'expense', amount: 12500, description: 'parkir' });
    });

    it('treats a leading plus as income', () => {
        expect(parseQuickMoney('+5jt gaji')).toEqual({ type: 'income', amount: 5000000, description: 'gaji' });
    });

    it('needs both an amount and a description', () => {
        expect(parseQuickMoney('25000')).toBeNull();
        expect(parseQuickMoney('kopi 25k')).toBeNull();
        expect(parseQuickMoney('0 nothing')).toBeNull();
        expect(parseQuickMoney('2026 plans')).toEqual({ type: 'expense', amount: 2026, description: 'plans' });
    });
});

describe('matchScore', () => {
    it('ranks prefix matches above word and substring matches, and misses at 0', () => {
        expect(matchScore('Notes', 'no')).toBeGreaterThan(matchScore('Temp Upload', 'up'));
        expect(matchScore('Temp Upload', 'up')).toBeGreaterThan(matchScore('Backups', 'up'));
        expect(matchScore('Backups', 'up')).toBeGreaterThan(0);
        expect(matchScore('Finance', 'zz')).toBe(0);
        expect(matchScore('Anything', '')).toBe(1);
    });
});
