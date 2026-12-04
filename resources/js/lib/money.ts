const grouping = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 0 });

/** "Rp 214.000"; `sign` prefixes ledger amounts ("+Rp …" / "−Rp …"). */
export function formatIDR(amount: number, opts: { sign?: '+' | '−' } = {}): string {
    const sign = opts.sign ?? (amount < 0 ? '−' : '');
    return `${sign}Rp ${grouping.format(Math.abs(amount))}`;
}

/**
 * Whole rupiah from whatever was typed, id-ID style: dots group thousands and a
 * comma starts decimals ("Rp 1.500.000" → 1500000; "1.500.000,00" → 1500000).
 */
export function parseAmount(input: string): number {
    const digits = input.replace(/,\d*\s*$/, '').replace(/\D/g, '');
    return digits ? Number(digits) : 0;
}

interface LedgerItem {
    id: string;
    type: 'income' | 'expense';
    amount: number;
    transaction_date: string;
}

/** Ledger days, in list order, each with its net (income − expense). */
export function groupByDay<T extends LedgerItem>(items: T[]): Array<{ date: string; items: T[]; net: number }> {
    const days = new Map<string, { date: string; items: T[]; net: number }>();
    for (const item of items) {
        const date = item.transaction_date.slice(0, 10);
        const day = days.get(date) ?? { date, items: [], net: 0 };
        day.items.push(item);
        day.net += item.type === 'income' ? item.amount : -item.amount;
        days.set(date, day);
    }
    return [...days.values()];
}

/** "2026-10" → first and last day as YYYY-MM-DD. */
export function monthRange(month: string): { from: string; to: string } {
    const [y, m] = month.split('-').map(Number);
    const last = new Date(Date.UTC(y, m, 0)).getUTCDate();
    return { from: `${month}-01`, to: `${month}-${String(last).padStart(2, '0')}` };
}

/** Move a "YYYY-MM" month by `delta` months. */
export function shiftMonth(month: string, delta: number): string {
    const [y, m] = month.split('-').map(Number);
    const d = new Date(Date.UTC(y, m - 1 + delta, 1));
    return `${d.getUTCFullYear()}-${String(d.getUTCMonth() + 1).padStart(2, '0')}`;
}
