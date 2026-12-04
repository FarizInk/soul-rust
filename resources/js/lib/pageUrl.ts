/** Flags that open a modal or focus a field once; they never belong in a link. */
const ONE_SHOT = ['new', 'edit', 'compose'];

/**
 * Pagination link built from Inertia's page.url (SSR-safe: no window access),
 * keeping filters and dropping one-shot flags.
 */
export function pageUrl(currentUrl: string, page: number): string {
    const [path, search = ''] = currentUrl.split('?');
    const params = new URLSearchParams(search);
    ONE_SHOT.forEach((k) => params.delete(k));
    if (page > 1) params.set('page', String(page));
    else params.delete('page');
    const q = params.toString();
    return q ? `${path}?${q}` : path;
}
