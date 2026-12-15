import type { ReactNode } from "react";
import { NavigationProgress } from "./NavigationProgress";
export function AdminWorkspace({ children }: { children: ReactNode }) {
  return (
    <>
      <NavigationProgress />
      <div className="admin-workspace flex flex-1 flex-col items-start justify-start w-full min-w-0">
        {children}
      </div>
    </>
  );
}
