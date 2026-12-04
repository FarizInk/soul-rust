// @vitest-environment node
/// <reference types="node" />
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

// Legacy shadcn inputs are `bg-transparent border-input`, so the bridged --input colour
// is the only thing outlining a form field. WCAG 1.4.11 asks for 3:1 against the card.
const tokens = readFileSync('resources/css/fariz-tokens.css', 'utf8');
const bridge = readFileSync('resources/css/bridge.css', 'utf8');

function block(selectorStart: string): string {
    const i = tokens.indexOf(selectorStart);
    return tokens.slice(i, tokens.indexOf('}', i));
}
const themes = { dark: block(':root, [data-theme="dark"]'), light: block('[data-theme="light"] {') };

function hex(theme: keyof typeof themes, name: string): [number, number, number] {
    const m = themes[theme].match(new RegExp(`--${name}:\\s*(#[0-9a-fA-F]{6})`));
    if (!m) throw new Error(`--${name} missing in ${theme}`);
    return [1, 3, 5].map((i) => parseInt(m[1].slice(i, i + 2), 16)) as [number, number, number];
}

function resolveInput(theme: keyof typeof themes, over: [number, number, number]): [number, number, number] {
    const decl = bridge.match(/--input:\s*([^;]+);/)![1].trim();
    const mix = decl.match(/color-mix\(in \w+,\s*var\(--([\w-]+)\)\s*(\d+)%,\s*transparent\)/);
    if (mix) {
        const c = hex(theme, mix[1]);
        const a = Number(mix[2]) / 100;
        return c.map((v, i) => Math.round(v * a + over[i] * (1 - a))) as [number, number, number];
    }
    return hex(theme, decl.match(/var\(--([\w-]+)\)/)![1]);
}

const lum = (rgb: number[]) => {
    const [r, g, b] = rgb.map((v) => {
        const s = v / 255;
        return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const contrast = (a: number[], b: number[]) => {
    const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x);
    return (hi + 0.05) / (lo + 0.05);
};

describe('bridged input outline', () => {
    it.each(['dark', 'light'] as const)('reaches 3:1 against the card in %s', (theme) => {
        const card = hex(theme, 'bg-card');
        expect(contrast(resolveInput(theme, card), card)).toBeGreaterThanOrEqual(3);
    });
});
