import type { VariantProps } from 'class-variance-authority';
import { cva } from 'class-variance-authority';

export { default as Badge } from './Badge.vue';

export const badgeVariants = cva(
    'inline-flex items-center justify-center rounded-full border px-2 py-0.5 text-xs font-medium w-fit whitespace-nowrap shrink-0 [&>svg]:size-3 gap-1 [&>svg]:pointer-events-none focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px] aria-invalid:ring-destructive/20 aria-invalid:border-destructive transition-[color,box-shadow] overflow-hidden',
    {
        variants: {
            variant: {
                default: 'border-transparent bg-primary text-primary-foreground [a&]:hover:bg-primary-hover',
                secondary: 'border-transparent bg-secondary text-secondary-foreground [a&]:hover:bg-muted',
                destructive:
                    'border-transparent bg-destructive text-white [a&]:hover:brightness-110 focus-visible:ring-destructive/20',
                outline: 'border border-input text-foreground [a&]:hover:bg-muted [a&]:hover:text-foreground',
                live: 'border-transparent bg-destructive text-white gap-1.5 [a&]:hover:brightness-110',
            },
        },
        defaultVariants: {
            variant: 'default',
        },
    },
);
export type BadgeVariants = VariantProps<typeof badgeVariants>;
