import { describe, expect, it } from 'vitest';
import { formatIDR, groupByDay, monthRange, parseAmount, shiftMonth } from './money';

describe('formatIDR', () => {
    it('formats whole rupiah with Indonesian grouping', () => {
        expect(formatIDR(214000)).toBe('Rp 214.000');
        expect(formatIDR(0)).toBe('Rp 0');
    });

    it('can show the sign for ledger amounts', () => {
        expect(formatIDR(150000, { sign: '+' })).toBe('+Rp 150.000');
        expect(formatIDR(42000, { sign: '−' })).toBe('−Rp 42.000');
    });

    it('shows negative balances with a minus sign', () => {
        expect(formatIDR(-5000)).toBe('−Rp 5.000');
    });
});

describe('parseAmount', () => {
    it('reads digits typed with or without separators', () => {
        expect(parseAmount('12.345')).toBe(12345);
        expect(parseAmount('Rp 1.500.000')).toBe(1500000);
        expect(parseAmount('25000')).toBe(25000);
    });

    it('drops a trailing decimal part instead of multiplying by 100', () => {
        expect(parseAmount('1.500.000,00')).toBe(1500000);
        expect(parseAmount('Rp 2.000,5')).toBe(2000);
    });

    it('treats dots as thousands separators, even mid-edit', () => {
        // Backspacing "1.500" gives "1.50" — that is 150, not 1 rupiah and 50 sen.
        expect(parseAmount('1.50')).toBe(150);
    });

    it('returns 0 for empty input', () => {
        expect(parseAmount('')).toBe(0);
        expect(parseAmount('abc')).toBe(0);
    });
});

describe('groupByDay', () => {
    const tx = (id: string, type: 'income' | 'expense', amount: number, d: string) => ({
        id,
        type,
        amount,
        transaction_date: d,
    });

    it('groups by calendar day, newest first, with the day net', () => {
        const days = groupByDay([
            tx('a', 'income', 150000, '2026-10-26T00:00:00.000000Z'),
            tx('b', 'expense', 42000, '2026-10-26T00:00:00.000000Z'),
            tx('c', 'expense', 2000, '2026-10-24T00:00:00.000000Z'),
        ]);
        expect(days.map((d) => d.date)).toEqual(['2026-10-26', '2026-10-24']);
        expect(days[0].items.map((i) => i.id)).toEqual(['a', 'b']);
        expect(days[0].net).toBe(108000);
        expect(days[1].net).toBe(-2000);
    });
});

describe('months', () => {
    it('gives the first and last day of a month', () => {
        expect(monthRange('2026-10')).toEqual({ from: '2026-10-01', to: '2026-10-31' });
        expect(monthRange('2028-02')).toEqual({ from: '2028-02-01', to: '2028-02-29' });
    });

    it('steps across year boundaries', () => {
        expect(shiftMonth('2026-12', 1)).toBe('2027-01');
        expect(shiftMonth('2026-01', -1)).toBe('2025-12');
    });
});
