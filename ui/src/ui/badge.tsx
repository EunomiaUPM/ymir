/**
 * badge.tsx
 *
 * Versatile badge component with multiple visual variants for different contexts.
 * Supports status indicators, role badges, size variations, and custom styling.
 *
 * Variants:
 * - `default`: Standard badge with subtle styling
 * - `info`: Monospace badge for IDs and technical values, case preserved
 * - `infoLighter`: Lighter version of info badge
 * - `role`: Role indicator with role-specific coloring
 * - `status`: Process state badge with colored dot indicator
 *
 * @example
 * // Simple badge
 * <Badge>Label</Badge>
 *
 * @example
 * // Status badge with state coloring
 * <Badge variant="status" state="ACTIVE">Active</Badge>
 *
 * @example
 * // Role badge
 * <Badge variant="role" dsrole="Provider">Provider</Badge>
 */

import * as React from "react";
import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "../lib/utils";

// =============================================================================
// STYLE VARIANTS
// =============================================================================

const normalizeStatus = (status?: string): BadgeState => {
  switch ((status || "").toLowerCase()) {
    case "active":
    case "accepted":
    case "verified":
    case "started":
    case "approved":
    case "agreed":
    case "in_progress":
    case "running":
    case "valid":
      return "process";

    case "offered":
    case "requested":
    case "pending":
    case "processing":
    case "waiting":
    case "expiring":
    case "warning":
      return "warn";

    case "finalized":
    case "completed":
    case "success":
    case "confirmed":
    case "delivered":
    case "delivered_confirmed":
    case "ok":
      return "success";

    case "inactive":
    case "suspended":
    case "pause":
    case "paused":
    case "by_provider":
    case "by_consumer":
    case "on_request":
    case "stop":
    case "stopped":
    case "idle":
      return "pause";

    case "terminated":
    case "rejected":
    case "failed":
    case "error":
    case "revoked":
    case "dead_letter":
    case "dlq":
    case "expired":
      return "danger";

    default:
      return "default";
  }
};

/**
 * Badge style variants using class-variance-authority.
 * Consolidated palette supporting states, roles, and enterprise semantics.
 */
// Every badge is the same 20px chip: a 2px corner, a hairline and one tone; nothing glows.
const badgeVariants = cva(
  "inline-flex w-fit shrink-0 items-center gap-1 whitespace-nowrap rounded-sm border font-medium leading-none",
  {
    variants: {
      variant: {
        default: "bg-surface-2 text-foreground-300 border-line",
        secondary:
          "bg-secondary-500/10 text-secondary-700 dark:text-secondary-300 border-secondary-500/30",
        outline: "bg-transparent text-foreground-300 border-line-strong",
        destructive: "bg-danger-500/10 text-danger-700 dark:text-danger-300 border-danger-500/30",
        danger: "bg-danger-500/10 text-danger-700 dark:text-danger-300 border-danger-500/30",
        success: "bg-success-500/10 text-success-700 dark:text-success-300 border-success-500/30",
        warning: "bg-warn-500/10 text-warn-700 dark:text-warn-300 border-warn-500/30",
        warn: "bg-warn-500/10 text-warn-700 dark:text-warn-300 border-warn-500/30",
        info: "font-mono bg-brand-sky/10 text-brand-sky border-brand-sky/30",
        infoLighter: "font-mono bg-surface-2 text-foreground-300 border-line",
        role: "bg-surface-2 text-foreground-300 border-line",
        status: "bg-transparent text-foreground-300 border-line",
        detail: "max-w-[140px] bg-brand-sky/10 text-brand-sky border-brand-sky/30",
        code: "font-mono bg-surface-2 text-foreground-300 border-line",
        wizard:
          "bg-secondary-500/10 text-secondary-700 dark:text-secondary-300 border-secondary-500/30",
        wizardSuccess:
          "bg-success-500/10 text-success-700 dark:text-success-300 border-success-500/30",
      },

      state: {
        default: "",
        process:
          "bg-process-500/10 text-process-800 dark:text-process-300 border-process-500/30 [&>span]:bg-process-500",
        warn: "bg-warn-500/10 text-warn-700 dark:text-warn-300 border-warn-500/30 [&>span]:bg-warn-500",
        success:
          "bg-success-500/10 text-success-700 dark:text-success-300 border-success-500/30 [&>span]:bg-success-500",
        pause:
          "bg-pause-500/10 text-pause-700 dark:text-pause-300 border-pause-500/30 [&>span]:bg-pause-500",
        danger:
          "bg-danger-500/10 text-danger-700 dark:text-danger-300 border-danger-500/30 [&>span]:bg-danger-500",
      },

      dsrole: {
        Provider: "bg-roles-provider/10 text-roles-provider border-roles-provider/30",
        Consumer: "bg-roles-consumer/10 text-roles-consumer border-roles-consumer/30",
        Business: "bg-roles-bussiness/10 text-roles-bussiness border-roles-bussiness/30",
        Customer: "bg-roles-customer/10 text-roles-customer border-roles-customer/30",
      },

      size: {
        xs: "h-4 px-1 text-2xs",
        sm: "h-5 px-1.5 text-2xs",
        default: "h-5 px-1.5 text-2xs",
        lg: "h-6 px-2 text-xs",
      },
    },
    defaultVariants: {
      variant: "default",
      state: "default",
      size: "default",
    },
  },
);

// =============================================================================
// TYPES
// =============================================================================

/** Available badge states for status variant */
export type BadgeState = VariantProps<typeof badgeVariants>["state"];

/** Available role types for role variant */
export type BadgeRole = VariantProps<typeof badgeVariants>["dsrole"];

/**
 * Props for the Badge component.
 * Extends span attributes with variant options.
 */
export interface BadgeProps
  extends React.ComponentProps<"span">,
    Omit<VariantProps<typeof badgeVariants>, "state"> {
  /** Accept API status directly */
  state?: string;
  /** Explicit dot indicator */
  dot?: boolean;
  asChild?: boolean;
}

// =============================================================================
// COMPONENT
// =============================================================================

/**
 * Consolidated Badge component for statuses, roles, tags, and micro-labels.
 */
function Badge({
  className,
  variant,
  state,
  size,
  dsrole,
  dot,
  asChild = false,
  children,
  ...props
}: BadgeProps) {
  const Comp = asChild ? Slot : "span";

  // Roles arrive in any case (PROVIDER, provider); the tone and the label use one form.
  const roleOf = (value: unknown): BadgeRole | undefined => {
    const key = typeof value === "string" ? value.trim().toLowerCase() : "";
    return ROLES[key];
  };
  const resolvedRole =
    roleOf(dsrole) ?? (variant === "role" ? roleOf(children) : undefined) ?? undefined;
  // API states and roles are shouted (FINALIZED, dsp:REQUESTED); show them as words.
  const label =
    (variant === "role" || variant === "status") && typeof children === "string"
      ? Badge.words(children)
      : children;

  const showDot = variant === "status" || dot === true;
  const stateStyle = normalizeStatus(state);

  return (
    <Comp
      data-slot="badge"
      className={cn(
        badgeVariants({ variant, size, state: stateStyle, dsrole: resolvedRole }),
        className,
      )}
      {...props}
    >
      {showDot && (
        <span className="inline-block h-1.5 w-1.5 shrink-0 rounded-full bg-current" />
      )}
      {label}
    </Comp>
  );
}

/** "dspace:FINALIZED" or "IN_PROGRESS" as "Finalized" or "In progress". */
Badge.words = (value: string): string => {
  const bare = value.includes(":") ? value.slice(value.lastIndexOf(":") + 1) : value;
  const text = bare.replace(/[_-]+/g, " ").trim().toLowerCase();
  return text.charAt(0).toUpperCase() + text.slice(1);
};

const ROLES: Record<string, BadgeRole> = {
  provider: "Provider",
  consumer: "Consumer",
  business: "Business",
  customer: "Customer",
};

export { Badge, badgeVariants };
