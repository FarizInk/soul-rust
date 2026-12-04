import { mount } from '@vue/test-utils';
import { describe, expect, it, vi } from 'vitest';
import { defineComponent, h } from 'vue';

vi.mock('@inertiajs/vue3', () => ({
    Link: defineComponent({
        props: ['href'],
        setup:
            (_p, { slots }) =>
            () =>
                h('a', slots.default?.()),
    }),
    router: { patch: vi.fn(), delete: vi.fn(), post: vi.fn(), reload: vi.fn() },
}));

import type { NoteDetail } from '@/types/notes';
import NoteReader from './NoteReader.vue';

const note = (overrides: Partial<NoteDetail> = {}): NoteDetail => ({
    id: 'n1',
    name: 'A note',
    link: 'https://example.com/post',
    description: null,
    link_summarize: null,
    is_public: false,
    is_favorite: false,
    is_pinned: false,
    created_at: '2026-12-01T10:00:00+00:00',
    updated_at: '2026-12-01T10:00:00+00:00',
    tags: [],
    files: [],
    ...overrides,
});

const render = (overrides: Partial<NoteDetail>) =>
    mount(NoteReader, {
        props: { note: note(overrides), summarizeStatus: 'done', backHref: '/notes' },
        global: { stubs: { DockMenu: true } },
    });

describe('NoteReader', () => {
    it('shows the link summary as text, keeping its line breaks', () => {
        const w = render({ link_summarize: 'Overview line\n- point <img src=x onerror=alert(1)>' });
        const summary = w.get('#note-summary');
        expect(summary.find('img').exists()).toBe(false);
        expect(summary.text()).toContain('- point <img src=x onerror=alert(1)>');
        expect(summary.element.textContent).toContain('Overview line\n- point');
        expect(summary.classes()).toContain('whitespace-pre-line');
    });

    it('sanitizes the note body before rendering it', () => {
        const w = render({
            description:
                '<p>Kept <strong>bold</strong></p><img src=x onerror=alert(1)><a href="javascript:alert(2)">x</a>',
        });
        const body = w.get('[data-test="note-body"]');
        expect(body.html()).toContain('<strong>bold</strong>');
        expect(body.html()).not.toMatch(/onerror|javascript:/);
    });
});
