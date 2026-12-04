import { flushPromises, mount } from '@vue/test-utils';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { nextTick } from 'vue';

const post = vi.fn();
const visit = vi.fn();
vi.mock('@inertiajs/vue3', () => ({
    router: { post: (...a: unknown[]) => post(...a), visit: (...a: unknown[]) => visit(...a) },
}));

import { useCommandPalette } from '@/composables/useCommandPalette';
import CommandPalette from './CommandPalette.vue';

const { open, close } = useCommandPalette();

async function mountOpen() {
    const w = mount(CommandPalette, { attachTo: document.body });
    open();
    await nextTick();
    await nextTick();
    return { w, input: () => document.body.querySelector('input[role="combobox"]') as HTMLInputElement };
}

async function type(input: HTMLInputElement, value: string) {
    input.value = value;
    input.dispatchEvent(new Event('input'));
    await nextTick();
    await nextTick();
}
const key = async (input: HTMLInputElement, k: string, init: KeyboardEventInit = {}) => {
    input.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true, ...init }));
    await nextTick();
};
const selectedChip = () => document.body.querySelector('[role="tab"][aria-selected="true"]')?.textContent?.trim();

describe('CommandPalette', () => {
    beforeEach(() => {
        localStorage.clear();
        post.mockReset();
        visit.mockReset();
        vi.stubGlobal(
            'fetch',
            vi.fn(async () => new Response(JSON.stringify({ notes: [], tags: [], transactions: [] }))),
        );
    });
    afterEach(() => {
        close();
        document.body.innerHTML = '';
    });

    it('turns a typed prefix into the scope chip and keeps only the term', async () => {
        const { w, input } = await mountOpen();
        await type(input(), '#work');
        expect(selectedChip()).toMatch(/^Tags/);
        expect(input().value).toBe('work');
        await type(input(), '');
        await key(input(), 'Backspace');
        expect(selectedChip()).toBe('Everything');
        w.unmount();
    });

    it('records a quick expense from "25k kopi" with Enter', async () => {
        const { w, input } = await mountOpen();
        await type(input(), '25k kopi');
        await flushPromises();
        const options = [...document.body.querySelectorAll('[role="option"]')].map((o) => o.textContent);
        expect(options[0]).toContain('Record an expense of');
        await key(input(), 'Enter');
        expect(post).toHaveBeenCalledWith(
            '/finance',
            expect.objectContaining({ type: 'expense', amount: 25000, description: 'kopi' }),
            expect.anything(),
        );
        w.unmount();
    });

    it('visits the selected page and remembers it for next time', async () => {
        const { w, input } = await mountOpen();
        await type(input(), 'fin');
        await key(input(), 'Enter');
        expect(visit).toHaveBeenCalledWith('/finance');
        expect(JSON.parse(localStorage.getItem('soul:palette-recent')!)[0].label).toBe('Finance');
        w.unmount();
    });

    it('cycles scopes with Tab instead of leaving the input', async () => {
        const { w, input } = await mountOpen();
        await key(input(), 'Tab');
        expect(selectedChip()).toBe('Notes');
        await key(input(), 'Tab', { shiftKey: true });
        await key(input(), 'Tab', { shiftKey: true });
        expect(selectedChip()).toMatch(/^Actions/);
        w.unmount();
    });
});
