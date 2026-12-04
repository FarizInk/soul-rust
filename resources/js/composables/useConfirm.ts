import { reactive } from 'vue';

export interface ConfirmOptions {
    title: string;
    body?: string;
    confirmLabel?: string;
    cancelLabel?: string;
    tone?: 'danger' | 'default';
}

interface ConfirmState {
    open: boolean;
    options: ConfirmOptions | null;
    settle: (answer: boolean) => void;
}

let pending: ((answer: boolean) => void) | null = null;

/** Shared state rendered by <ConfirmHost /> (mounted once in the shell). */
export const confirmState: ConfirmState = reactive({
    open: false,
    options: null,
    settle(answer: boolean) {
        const resolve = pending;
        pending = null;
        confirmState.open = false;
        resolve?.(answer);
    },
});

/** `await confirm({...})` → true when the person confirms, false otherwise. */
export function useConfirm(): (options: ConfirmOptions) => Promise<boolean> {
    return (options) => {
        if (pending) confirmState.settle(false);
        return new Promise<boolean>((resolve) => {
            pending = resolve;
            confirmState.options = options;
            confirmState.open = true;
        });
    };
}
