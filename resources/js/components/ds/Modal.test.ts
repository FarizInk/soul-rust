// @vitest-environment node
/// <reference types="node" />
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

// The desktop modal is centred with Tailwind's `-translate-x-1/2 -translate-y-1/2`, i.e. the CSS
// `translate` property. A keyframe that also sets `transform: translate(-50%, -50%)` adds the
// offset twice, so the modal flew in from the top-left corner.
const source = readFileSync('resources/js/components/ds/Modal.vue', 'utf8');
const keyframes = [...source.matchAll(/@keyframes\s+([\w-]+)\s*\{([\s\S]*?)\n\}/g)];

describe('Modal animations', () => {
    it('defines keyframes', () => {
        expect(keyframes.length).toBeGreaterThan(0);
    });

    it('never re-applies the centring offset or overrides `translate`', () => {
        for (const [, name, body] of keyframes) {
            expect(body, name).not.toMatch(/-50%/);
            expect(body, name).not.toMatch(/(^|[\s;{])translate\s*:/);
        }
    });
});
