import DOMPurify from 'dompurify';

/**
 * Note HTML made safe for `v-html`: scripts, event handlers and `javascript:` URLs go, the
 * editor's formatting stays. Without a DOM (SSR) DOMPurify would return its input untouched,
 * so nothing is rendered there instead.
 */
export function sanitizeHtml(html: string | null | undefined): string {
    if (!html || !DOMPurify.isSupported) return '';
    return DOMPurify.sanitize(html, { ADD_ATTR: ['target'] });
}
