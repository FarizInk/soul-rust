import type { VariantProps } from 'class-variance-authority';
import { cva } from 'class-variance-authority';

export { default as Button } from './Button.vue';

export const buttonVariants = cva(
    "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-pill text-sm font-medium transition-[background-color,color,transform,opacity] duration-fast ease-spring active:scale-[0.96] disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4 shrink-0 [&_svg]:shrink-0",
    {
        variants: {
            variant: {
                default: 'bg-accent text-ink-on-accent hover:bg-accent-hover',
                destructive: 'bg-negative text-ink-on-accent hover:opacity-90',
                outline: 'bg-control text-ink hover:bg-control-hover',
                secondary: 'bg-control text-ink hover:bg-control-hover',
                ghost: 'text-ink-muted hover:bg-control hover:text-ink',
                link: 'text-accent-text underline-offset-4 hover:underline',
            },
            size: {
                default: 'h-11 px-6 has-[>svg]:px-5',
                sm: 'h-9 gap-1.5 px-4 has-[>svg]:px-3.5',
                lg: 'h-12 px-7 has-[>svg]:px-6',
                icon: 'size-11 rounded-pill',
                'icon-sm': 'size-9 rounded-pill',
                'icon-lg': 'size-12 rounded-pill',
            },
        },
        defaultVariants: {
            variant: 'default',
            size: 'default',
        },
    },
);
export type ButtonVariants = VariantProps<typeof buttonVariants>;
