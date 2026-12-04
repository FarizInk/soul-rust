// @vitest-environment node
import { expect, it } from 'vitest';

it('can be imported and used without window or document (SSR)', async () => {
    const { useTheme } = await import('./useTheme');
    const t = useTheme();
    expect(t.mode.value).toBe('dark');
    expect(t.resolved.value).toBe('dark');
});
