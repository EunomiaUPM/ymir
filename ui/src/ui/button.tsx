import * as React from "react";
import { Loader2 } from "lucide-react";
import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "../lib/utils";

// Square-ish, flat buttons: one fill for the main action, hairline outlines for the rest.
const buttonVariants = cva(
  "inline-flex items-center flex-nowrap min-w-fit !leading-none justify-center gap-1.5 whitespace-nowrap rounded-sm text-xs font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-brand-sky/40 focus-visible:ring-offset-1 focus-visible:ring-offset-surface-0 disabled:pointer-events-none disabled:opacity-40 disabled:cursor-not-allowed [&_svg]:pointer-events-none [&_svg]:size-4 [&_svg]:shrink-0",
  {
    variants: {
      variant: {
        default: "bg-primary-700 text-white border border-primary-700 hover:bg-primary-600 hover:border-primary-600",
        destructive:
          "border border-danger-500/40 bg-danger-500/10 text-danger-700 dark:text-danger-300 hover:bg-danger-500/20",
        outline: "border border-line-strong bg-surface-1 text-text hover:bg-surface-2",
        outline_destructive:
          "border border-danger-500/40 bg-transparent text-danger-700 dark:text-danger-300 hover:bg-danger-500/10",
        secondary: "border border-line bg-surface-2 text-text hover:border-line-strong",
        ghost: "text-foreground-300 hover:text-text hover:bg-surface-2",
        success:
          "border border-success-500/40 bg-success-500/10 text-success-700 dark:text-success-300 hover:bg-success-500/20",
        icon_destructive:
          "flex border border-danger-500/30 bg-transparent text-danger-700 dark:text-danger-400 hover:bg-danger-500/10 p-1.5",
        link: "!px-0 flex-nowrap normal-case text-brand-sky underline-offset-4 hover:underline transition-colors",
      },
      size: {
        default: "h-8 px-3",
        sm: "h-7 px-2.5",
        xs: "h-6 px-2 text-2xs [&_svg]:size-3.5",
        lg: "h-9 px-4 text-sm",
        icon: "h-8 w-8 p-0",
        icon_sm: "h-7 w-7 p-0 [&_svg]:size-3.5",
      },
      policy: {
        default: "",
        permission: "bg-success-500/10 border-success-500/40 text-success-700 dark:text-success-300 hover:bg-success-500/20",
        obligation: "bg-warn-500/10 border-warn-500/40 text-warn-700 dark:text-warn-300 hover:bg-warn-500/20",
        prohibition: "bg-danger-500/10 border-danger-500/40 text-danger-700 dark:text-danger-300 hover:bg-danger-500/20",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
      policy: "default",
    },
  },
);

export type ButtonSizes = VariantProps<typeof buttonVariants>["size"];

export interface ButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement>,
    VariantProps<typeof buttonVariants> {
  asChild?: boolean;
  isLoading?: boolean;
}

/**
 * Displays a button or a component that looks like a button.
 */
const Button = React.forwardRef<HTMLButtonElement, ButtonProps>(
  ({ className, variant, size, policy, asChild = false, isLoading, ...props }, ref) => {
    const Comp = asChild ? Slot : "button";
    return (
      <Comp
        className={cn(buttonVariants({ variant, size, policy, className }))}
        ref={ref}
        disabled={isLoading || props.disabled}
        {...props}
      >
        {/* Slot takes exactly one child, so `asChild` renders the child alone. */}
        {asChild ? (
          props.children
        ) : (
          <>
            {isLoading && <Loader2 className="animate-spin" />}
            {props.children}
          </>
        )}
      </Comp>
    );
  },
);
Button.displayName = "Button";

export { Button, buttonVariants };
