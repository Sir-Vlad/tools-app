import type { VariantProps } from 'class-variance-authority';
import { cva } from 'class-variance-authority';

export { default as Kbd } from './Kbd.vue';
export { default as KbdGroup } from './KbdGroup.vue';

export const kbdVariants = cva(
  'pointer-events-none inline-flex w-fit items-center justify-center gap-1 font-sans select-none [&_svg:not([class*=\'size-\'])]:size-3',
  {
    variants: {
      variant: {
        default:
          'bg-muted text-muted-foreground font-medium [[data-slot=tooltip-content]_&]:bg-background/20 [[data-slot=tooltip-content]_&]:text-background dark:[[data-slot=tooltip-content]_&]:bg-background/10',
        // tasti delle scorciatoie come in PowerToys
        accent: 'bg-primary text-primary-foreground font-semibold',
      },
      size: {
        default: 'h-5 min-w-5 rounded-sm px-1 text-xs',
        md: 'h-6 min-w-8 rounded-md px-2 text-xs',
        lg: 'h-12 min-w-14 rounded-md px-4 text-lg',
      },
    },
    defaultVariants: {
      variant: 'default',
      size: 'default',
    },
  },
);

export type KbdVariants = VariantProps<typeof kbdVariants>;
