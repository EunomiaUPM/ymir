import { useEffect, useState, type ReactNode } from "react";
import { ChevronRight } from "lucide-react";

export function DisclosureArrow({ open }: { open: boolean }) {
  return <ChevronRight className="ymir-arrow" aria-hidden="true" data-open={open} />;
}

/** Mount on first use. Keep nested state when reversing or reopening the panel. */
export function DisclosurePanel({
  open,
  id,
  unmountOnClose = false,
  children,
}: {
  open: boolean;
  id: string;
  unmountOnClose?: boolean;
  children: ReactNode;
}) {
  const [visited, setVisited] = useState(open);
  useEffect(() => {
    if (open) setVisited(true);
    else if (visited && unmountOnClose) {
      // Also dispose in reduced motion mode, where transitionend never fires.
      const timeout = window.setTimeout(() => setVisited(false), 180);
      return () => window.clearTimeout(timeout);
    }
  }, [open, visited, unmountOnClose]);
  // React 18 forwards inert as an HTML attribute when given the empty string.
  return (
    <div
      id={id}
      className="ymir-panel"
      data-open={open}
      aria-hidden={!open}
      {...(open ? {} : { inert: "" })}
    >
      <div>{(visited || open) && children}</div>
    </div>
  );
}

/** Bulk actions affect just the filtered set. Hidden sections retain their state. */
export function useSectionExpansion(keys: string[]) {
  const [expanded, setExpanded] = useState(() => new Set<string>());
  const allOpen = (current: Set<string>) =>
    keys.length > 0 && keys.every((key) => current.has(key));
  function update(targets: string[], open?: boolean) {
    setExpanded((current) => {
      const next = new Set(current);
      const show = open ?? !allOpen(current);
      for (const key of targets) {
        if (show) next.add(key);
        else next.delete(key);
      }
      return next;
    });
  }
  return {
    allExpanded: allOpen(expanded),
    toggleAll: () => update(keys),
    isExpanded: (key: string) => expanded.has(key),
    setSection: (key: string, open: boolean) => update([key], open),
  };
}
