import { describe, expect, it } from 'vitest';
import { ignoreShortcut } from './shortcuts';

function keydown(target: HTMLElement, init: KeyboardEventInit = {}) {
    const e = new KeyboardEvent('keydown', { key: 'j', bubbles: true, cancelable: true, ...init });
    Object.defineProperty(e, 'target', { value: target });
    return e;
}

describe('ignoreShortcut', () => {
    it('lets plain keys on the page through', () => {
        expect(ignoreShortcut(keydown(document.body))).toBe(false);
    });

    it('ignores keys typed into fields and the editor', () => {
        const input = document.createElement('input');
        const editor = document.createElement('div');
        editor.setAttribute('contenteditable', 'true');
        expect(ignoreShortcut(keydown(input))).toBe(true);
        expect(ignoreShortcut(keydown(editor))).toBe(true);
    });

    it('ignores keys inside menus, dialogs and radio groups', () => {
        for (const role of ['menu', 'dialog', 'listbox', 'radiogroup']) {
            const box = document.createElement('div');
            box.setAttribute('role', role);
            const item = document.createElement('button');
            box.appendChild(item);
            expect(ignoreShortcut(keydown(item))).toBe(true);
        }
    });

    it('ignores modified and already-handled keys', () => {
        expect(ignoreShortcut(keydown(document.body, { metaKey: true }))).toBe(true);
        const handled = keydown(document.body);
        handled.preventDefault();
        expect(ignoreShortcut(handled)).toBe(true);
    });
});
