import { ref } from 'vue';

// Module-level singleton: open state is shared across all callers; the keydown
// listener is installed once on the client.
const isOpen = ref(false);
let installed = false;

function onKeydown(e: KeyboardEvent) {
    // Cmd/Ctrl+K toggles the palette. Caught in the capture phase and stopped there so editors
    // that bind it themselves (Excalidraw's link tool) don't act on it too.
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        e.stopPropagation();
        isOpen.value = !isOpen.value;
        return;
    }
    // Esc closes when the palette is the active interaction.
    if (e.key === 'Escape' && isOpen.value) {
        e.preventDefault();
        isOpen.value = false;
    }
}

export function useCommandPalette() {
    if (typeof window !== 'undefined' && !installed) {
        window.addEventListener('keydown', onKeydown, true);
        installed = true;
    }

    const open = () => {
        isOpen.value = true;
    };
    const close = () => {
        isOpen.value = false;
    };
    const toggle = () => {
        isOpen.value = !isOpen.value;
    };

    return { isOpen, open, close, toggle };
}
