import { Link } from "@tanstack/react-router";
import { Button } from "../ui/button";
import { RelativeTime } from "../ui/format-date";
type ActivityEvent = {
  id: string;
  topic: string;
  timestamp: string;
  outcome?: string | null;
  severity?: string | null;
  correlation?: { correlation_id?: string | null } | null;
};
type Destination = { to: string; params?: Record<string, string> };
export function groupRecords<T extends ActivityEvent>(
  events: T[],
  resolve: (event: T) => Destination | null | undefined,
) {
  const groups = new Map<
    string,
    { key: string; route: Destination | null | undefined; entries: T[] }
  >();
  for (const event of events) {
    const route = resolve(event);
    const key = route
      ? JSON.stringify([route.to, route.params])
      : event.correlation?.correlation_id || event.id;
    const group = groups.get(key) ?? { key, route, entries: [] as T[] };
    group.entries.push(event);
    groups.set(key, group);
  }
  return [...groups.values()];
}
export function ActivityList<T extends ActivityEvent>({
  events,
  resolve,
  describe,
  compact,
  isError,
  isFetching,
  refetch,
}: {
  events: T[];
  resolve: (event: T) => Destination | null | undefined;
  describe: (topic: string) => string;
  compact?: boolean;
  isError: boolean;
  isFetching: boolean;
  refetch: () => void;
}) {
  const groups = groupRecords(events, resolve);
  return (
    <>
      <div className="flex items-center justify-between gap-2 text-muted-foreground">
        <span>
          {isError ? "Refresh failed. Showing previous results. " : null}Grouped
          by record · {events.length} recent events
        </span>
        <Button
          size="sm"
          variant="link"
          disabled={isFetching}
          onClick={() => void refetch()}
        >
          Refresh
        </Button>
      </div>
      {!groups.length && (
        <p className="py-2 text-muted-foreground">No recent events.</p>
      )}
      <div className="divide-y divide-line">
        {(compact ? groups.slice(0, 5) : groups).map(
          ({ key, route, entries }) => {
            const latest = entries[0];
            const id = route && Object.values(route.params ?? {})[0];
            return (
              <div key={key} className="flex items-start gap-3 py-2">
                <details className="min-w-0 flex-1">
                  <summary className="cursor-pointer font-medium">
                    {describe(latest.topic)}{" "}
                    <span className="text-muted-foreground">
                      ({entries.length})
                    </span>
                  </summary>
                  <ol className="mt-1 pl-4">
                    {entries.map((e) => (
                      <li key={e.id} className="flex flex-wrap gap-3 py-1">
                        <time
                          className="tabular-nums text-muted-foreground"
                          dateTime={e.timestamp}
                        >
                          {new Date(e.timestamp).toLocaleString()}
                        </time>
                        <span>{describe(e.topic)}</span>
                        <span>{e.outcome ?? e.severity}</span>
                      </li>
                    ))}
                  </ol>
                </details>
                {route && id && (
                  <Link
                    className="font-mono hover:underline"
                    title={id}
                    to={route.to}
                    params={route.params}
                  >
                    {id.split(":").pop()?.slice(0, 8)} ↗
                  </Link>
                )}
                <RelativeTime
                  date={latest.timestamp}
                  className="whitespace-nowrap text-muted-foreground"
                />
              </div>
            );
          },
        )}
      </div>
    </>
  );
}
