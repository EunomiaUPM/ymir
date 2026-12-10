import React from "react";
import { cn } from "../lib/utils";

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
  /** Tooltip explaining the option. */
  hint?: string;
}

/** A small set of mutually exclusive options shown side by side. */
export function SegmentedControl<T extends string>({
  value,
  onChange,
  options,
  className,
  ariaLabel,
}: {
  value: T;
  onChange: (value: T) => void;
  options: SegmentedOption<T>[];
  className?: string;
  ariaLabel?: string;
}) {
  return (
    <div
      role="radiogroup"
      aria-label={ariaLabel}
      className={cn("inline-flex h-8 rounded-sm border border-line-strong bg-surface-1 dark:bg-surface-0", className)}
    >
      {options.map((o) => (
        <button
          key={o.value}
          type="button"
          role="radio"
          aria-checked={value === o.value}
          title={o.hint}
          onClick={() => onChange(o.value)}
          className={cn(
            "px-3 text-xs transition-colors [&:not(:first-child)]:border-l [&:not(:first-child)]:border-line",
            value === o.value
              ? "bg-surface-2 font-semibold text-text"
              : "text-muted-foreground hover:text-text",
          )}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}
