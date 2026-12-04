import { computed } from 'vue';

/**
 * Forwards props and emits from a parent component to a child component.
 * Used by UI components like Select, Dialog, etc.
 */
export function useForwardPropsEmits<Props extends Record<string, any>, Emits extends Record<string, any[]>>(
    props: Props,
    emits: Emits,
) {
    const forwarded = computed(() => {
        const result: any = {};

        for (const key in props) {
            if (props[key] !== undefined) {
                result[key] = props[key];
            }
        }

        return result;
    });

    const forwardedEmits = (event: string, ...args: any[]) => {
        if (event in emits) {
            (emits[event] as any)(...args);
        }
    };

    return { forwarded, forwardedEmits };
}

/**
 * Forwards props from a parent component to a child component.
 */
export function useForwardProps<Props extends Record<string, any>>(props: Props) {
    return computed(() => {
        const result: any = {};

        for (const key in props) {
            if (props[key] !== undefined) {
                result[key] = props[key];
            }
        }

        return result;
    });
}
