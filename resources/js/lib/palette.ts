export type PaletteScope = 'all' | 'notes' | 'tags' | 'money' | 'actions';

const PREFIXES: Record<string, PaletteScope> = { '#': 'tags', $: 'money', '>': 'actions' };

/** "#work" → tags scope, term "work". Without a prefix the fallback scope applies. */
export function parseScope(query: string, fallback: PaletteScope = 'all'): { scope: PaletteScope; term: string } {
    const q = query.trim();
    const scope = PREFIXES[q[0]];
    return scope ? { scope, term: q.slice(1).trim() } : { scope: fallback, term: q };
}

const MULTIPLIERS: Record<string, number> = { k: 1e3, rb: 1e3, ribu: 1e3, jt: 1e6, juta: 1e6 };

/**
 * Quick capture for the ledger: "25k kopi", "+5jt gaji", "-12.500 parkir".
 * A leading "+" is income, anything else an expense. Dots group thousands
 * unless a k/rb/jt suffix makes them decimals ("1.5jt").
 */
export function parseQuickMoney(
    input: string,
): { type: 'income' | 'expense'; amount: number; description: string } | null {
    const m = input.trim().match(/^([+-])?\s*(\d[\d.,]*)\s*(k|rb|ribu|jt|juta)?\s+(\S.*)$/i);
    if (!m) return null;
    const [, sign, num, suffix, description] = m;
    const multiplier = suffix ? MULTIPLIERS[suffix.toLowerCase()] : 1;
    const value = suffix ? Number(num.replace(',', '.')) : Number(num.replace(/[.,]/g, ''));
    const amount = Math.round(value * multiplier);
    if (!Number.isFinite(amount) || amount < 1) return null;
    return { type: sign === '+' ? 'income' : 'expense', amount, description: description.trim() };
}

/** Rank a label against a term: prefix 3, word start 2, substring 1, miss 0. */
export function matchScore(label: string, term: string): number {
    const t = term.trim().toLowerCase();
    if (!t) return 1;
    const l = label.toLowerCase();
    if (l.startsWith(t)) return 3;
    if (l.split(/[\s-]+/).some((w) => w.startsWith(t))) return 2;
    return l.includes(t) ? 1 : 0;
}
