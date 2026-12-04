const INTERACTIVE =
    'input, textarea, select, [contenteditable="true"], [role="dialog"], [role="menu"], [role="listbox"], [role="radiogroup"]';

/** True when a single-key page shortcut must not fire (typing, menus, dialogs, modifiers). */
export function ignoreShortcut(e: KeyboardEvent): boolean {
    if (e.defaultPrevented || e.metaKey || e.ctrlKey || e.altKey) return true;
    const target = e.target as HTMLElement | null;
    return !!target?.closest?.(INTERACTIVE);
}
