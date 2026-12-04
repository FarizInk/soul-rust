/* Ref-counted body scroll lock — keeps background page in place when a modal
   (Sheet/Dialog) opens. Count is balanced even with nested overlays. */

let lockDepth = 0;

export function lockScroll(): void {
    if (typeof document === 'undefined') return;
    lockDepth++;
    if (lockDepth === 1) {
        document.body.style.overflow = 'hidden';
    }
}

export function unlockScroll(): void {
    if (typeof document === 'undefined') return;
    if (lockDepth > 0) lockDepth--;
    if (lockDepth === 0) {
        document.body.style.overflow = '';
    }
}
