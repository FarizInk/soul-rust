import { describe, expect, it } from 'vitest';
import { useCommandPalette } from './useCommandPalette';

describe('useCommandPalette', () => {
    it('owns Ctrl+K: opens the palette and keeps the key from editors that bind it too', () => {
        const { isOpen, close } = useCommandPalette();
        close();
        let editorSawIt = false;
        const editor = () => (editorSawIt = true);
        document.addEventListener('keydown', editor);

        document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', ctrlKey: true, bubbles: true }));

        document.removeEventListener('keydown', editor);
        expect(isOpen.value).toBe(true);
        expect(editorSawIt).toBe(false);
    });
});
