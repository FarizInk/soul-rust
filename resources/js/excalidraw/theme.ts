/** Theme switch for the Excalidraw pages — same DOM contract as composables/useTheme. */
export function applyTheme(dark: boolean): void {
    const root = document.documentElement;
    if (dark) delete root.dataset.theme;
    else root.dataset.theme = 'light';
    root.classList.toggle('dark', dark);

    let meta = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
    if (!meta) {
        meta = document.createElement('meta');
        meta.name = 'theme-color';
        document.head.appendChild(meta);
    }
    meta.content = dark ? '#09070f' : '#f0edf7';

    try {
        localStorage.setItem('theme', dark ? 'dark' : 'light');
    } catch {
        /* storage blocked — the page still switches for this visit */
    }
}
