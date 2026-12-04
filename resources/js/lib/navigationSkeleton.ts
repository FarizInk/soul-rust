import { router } from '@inertiajs/vue3';
import type { Ref } from 'vue';
import { ref } from 'vue';

interface VisitLike {
    url: string;
    method: string;
    only?: string[];
    except?: string[];
}

/**
 * A GET visit to another page. Partial reloads and same-path visits (filters, opening a note,
 * pin) keep the current page on screen with their own loading state instead.
 */
export function isPageChange(currentUrl: string, visit: VisitLike): boolean {
    if (visit.method.toLowerCase() !== 'get') return false;
    if ((visit.only?.length ?? 0) > 0 || (visit.except?.length ?? 0) > 0) return false;
    const path = (url: string) => new URL(url, 'http://soul.local').pathname.replace(/\/$/, '');
    return path(currentUrl) !== path(visit.url);
}

export interface SkeletonController {
    visible: Ref<boolean>;
    start(): void;
    finish(): void;
}

/** Shows the skeleton only when a visit takes longer than `delayMs`, so fast pages just appear. */
export function createSkeletonController(delayMs: number): SkeletonController {
    const visible = ref(false);
    let timer: ReturnType<typeof setTimeout> | undefined;

    const clear = () => {
        if (timer !== undefined) clearTimeout(timer);
        timer = undefined;
    };

    return {
        visible,
        start() {
            clear();
            visible.value = false;
            timer = setTimeout(() => (visible.value = true), delayMs);
        },
        finish() {
            clear();
            visible.value = false;
        },
    };
}

/** Same delay as Inertia's progress bar. */
export const navigationSkeleton = createSkeletonController(250);

let installed = false;

export function installNavigationSkeleton(): void {
    if (installed || typeof window === 'undefined') return;
    installed = true;
    router.on('start', (event) => {
        const visit = event.detail.visit;
        const pageChange = isPageChange(window.location.href, {
            url: visit.url.toString(),
            method: visit.method,
            only: visit.only,
            except: visit.except,
        });
        if (pageChange) navigationSkeleton.start();
    });
    router.on('finish', () => navigationSkeleton.finish());
}
