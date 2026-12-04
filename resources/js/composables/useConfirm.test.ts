import { beforeEach, describe, expect, it, vi } from 'vitest';

async function load() {
    vi.resetModules();
    return import('./useConfirm');
}

describe('useConfirm', () => {
    beforeEach(() => vi.resetModules());

    it('opens with the given copy and resolves true when confirmed', async () => {
        const { useConfirm, confirmState } = await load();
        const answer = useConfirm()({
            title: 'Delete note?',
            body: '"Plan" will be removed.',
            confirmLabel: 'Delete note',
            tone: 'danger',
        });
        expect(confirmState.open).toBe(true);
        expect(confirmState.options?.title).toBe('Delete note?');
        confirmState.settle(true);
        await expect(answer).resolves.toBe(true);
        expect(confirmState.open).toBe(false);
    });

    it('resolves false when dismissed', async () => {
        const { useConfirm, confirmState } = await load();
        const answer = useConfirm()({ title: 'Leave?' });
        confirmState.settle(false);
        await expect(answer).resolves.toBe(false);
    });

    it('cancels a pending question when a new one is asked', async () => {
        const { useConfirm, confirmState } = await load();
        const ask = useConfirm();
        const first = ask({ title: 'One' });
        const second = ask({ title: 'Two' });
        await expect(first).resolves.toBe(false);
        expect(confirmState.options?.title).toBe('Two');
        confirmState.settle(true);
        await expect(second).resolves.toBe(true);
    });
});
