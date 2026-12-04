import { describe, expect, it } from 'vitest';
import { excerpt, linkHost } from './noteText';

describe('excerpt', () => {
    it('turns note HTML into readable plain text', () => {
        expect(excerpt('<p>Hello <strong>there</strong></p><p>Second&nbsp;line &amp; more</p>')).toBe(
            'Hello there Second line & more',
        );
    });

    it('treats list items and line breaks as word boundaries', () => {
        expect(excerpt('<ul><li>one</li><li>two</li></ul>a<br>b')).toBe('one two a b');
    });

    it('cuts long text at a word boundary with an ellipsis', () => {
        expect(excerpt('<p>alpha beta gamma delta</p>', 12)).toBe('alpha beta…');
    });

    it('returns an empty string for empty or missing HTML', () => {
        expect(excerpt(null)).toBe('');
        expect(excerpt('<p></p>')).toBe('');
    });
});

describe('linkHost', () => {
    it('shows the host without www', () => {
        expect(linkHost('https://www.github.com/a/b')).toBe('github.com');
    });

    it('falls back to the raw value for invalid URLs', () => {
        expect(linkHost('not a url')).toBe('not a url');
        expect(linkHost(null)).toBe('');
    });
});
