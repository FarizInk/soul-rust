import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createSkeletonController, isPageChange } from './navigationSkeleton';

const from = 'http://soul.local/notes';

describe('isPageChange', () => {
    it('is true for a GET visit to another path', () => {
        expect(isPageChange(from, { url: 'http://soul.local/tags', method: 'get' })).toBe(true);
        expect(isPageChange(from, { url: 'http://soul.local/notes/abc/edit', method: 'get' })).toBe(true);
    });

    it('is false for partial reloads (opening a note, filters)', () => {
        expect(isPageChange(from, { url: 'http://soul.local/notes/abc', method: 'get', only: ['note'] })).toBe(false);
        expect(isPageChange(from, { url: 'http://soul.local/tags', method: 'get', except: ['tags'] })).toBe(false);
    });

    it('is false on the same path, ignoring the query and a trailing slash', () => {
        expect(isPageChange(from, { url: 'http://soul.local/notes/?tag=1', method: 'get' })).toBe(false);
    });

    it('is false for form submissions', () => {
        expect(isPageChange(from, { url: 'http://soul.local/tags', method: 'post' })).toBe(false);
    });
});

describe('createSkeletonController', () => {
    beforeEach(() => vi.useFakeTimers());
    afterEach(() => vi.useRealTimers());

    it('stays hidden when the page arrives before the delay', () => {
        const skeleton = createSkeletonController(250);

        skeleton.start();
        vi.advanceTimersByTime(200);
        skeleton.finish();
        vi.advanceTimersByTime(500);

        expect(skeleton.visible.value).toBe(false);
    });

    it('shows after the delay and hides when the visit finishes', () => {
        const skeleton = createSkeletonController(250);

        skeleton.start();
        vi.advanceTimersByTime(250);
        expect(skeleton.visible.value).toBe(true);

        skeleton.finish();
        expect(skeleton.visible.value).toBe(false);
    });

    it('restarts the delay when a new visit cancels the previous one', () => {
        const skeleton = createSkeletonController(250);

        skeleton.start();
        vi.advanceTimersByTime(200);
        skeleton.start();
        vi.advanceTimersByTime(100);

        expect(skeleton.visible.value).toBe(false);
        vi.advanceTimersByTime(150);
        expect(skeleton.visible.value).toBe(true);
    });
});
