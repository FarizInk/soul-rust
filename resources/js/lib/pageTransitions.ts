import { router } from '@inertiajs/vue3';
import type { NavDirection } from './navDirection';
import { navDirection } from './navDirection';

export type TransitionKind = NavDirection | 'inplace';

interface VisitLike {
    url: string;
    only?: string[];
    except?: string[];
}

/** Which page transition a visit should play (see resources/css/transitions.css). */
export function transitionKind(currentUrl: string, visit: VisitLike): TransitionKind {
    if ((visit.only?.length ?? 0) > 0 || (visit.except?.length ?? 0) > 0) return 'inplace';
    const a = new URL(currentUrl, 'http://soul.local').pathname.replace(/\/$/, '');
    const b = new URL(visit.url, 'http://soul.local').pathname.replace(/\/$/, '');
    if (a === b) return 'inplace';
    return navDirection(currentUrl, visit.url);
}

let installed = false;

/** Tag <html data-nav> before every Inertia visit so CSS can pick the motion. */
export function installPageTransitions(): void {
    if (installed || typeof window === 'undefined') return;
    installed = true;
    router.on('before', (event) => {
        const visit = event.detail.visit;
        document.documentElement.dataset.nav = transitionKind(window.location.href, {
            url: visit.url.toString(),
            only: visit.only,
            except: visit.except,
        });
    });
}
