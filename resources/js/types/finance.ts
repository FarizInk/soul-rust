import type { NoteTag } from './notes';

export interface Transaction {
    id: string;
    type: 'income' | 'expense';
    amount: number;
    description: string | null;
    transaction_date: string;
    tags: NoteTag[];
}
