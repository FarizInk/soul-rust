import { describe, expect, it } from 'vitest';
import { sanitizeHtml } from './sanitize';

describe('sanitizeHtml', () => {
    it('drops scripts and event handler attributes', () => {
        const clean = sanitizeHtml('<p>Hi</p><img src=x onerror=alert(1)><script>alert(2)</script>');
        expect(clean).not.toMatch(/onerror|<script|alert/);
        expect(clean).toContain('<p>Hi</p>');
    });

    it('drops javascript: links but keeps the link text', () => {
        const clean = sanitizeHtml('<p><a href="javascript:alert(1)">click</a></p>');
        expect(clean).not.toContain('javascript:');
        expect(clean).toContain('click');
    });

    it('keeps the formatting the note editor produces', () => {
        const html = [
            '<h1>One</h1><h2>Two</h2><h3>Three</h3>',
            '<p><strong>bold</strong> <em>italic</em> <s>gone</s> <code>x = 1</code></p>',
            '<ul><li><p>a</p></li></ul><ol><li><p>b</p></li></ol>',
            '<blockquote><p>quoted</p></blockquote>',
            '<pre><code>let a = 1;</code></pre>',
            '<p><a href="https://example.com/a" target="_blank" rel="noopener noreferrer nofollow">https</a> ',
            '<a href="http://example.com/b">http</a><br></p><hr>',
        ].join('');
        expect(sanitizeHtml(html)).toBe(html);
    });

    it('returns an empty string for missing html', () => {
        expect(sanitizeHtml(null)).toBe('');
        expect(sanitizeHtml(undefined)).toBe('');
    });
});
