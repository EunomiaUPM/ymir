import type { ReactNode } from "react";
import { RefreshCw } from "lucide-react";
import { Button } from "../ui/button";
import { Skeleton } from "../ui/skeleton";
import { PageLayout } from "../layout/PageLayout";
import { PageHeader } from "../layout/PageHeader";
import { RouteTabs } from "../layout/RouteTabs";
const tabs = [
  { label: "Overview", to: "/wallet/info" },
  { label: "Identifiers (DID)", to: "/wallet/did" },
  { label: "Keys", to: "/wallet/keys" },
  { label: "Credentials", to: "/wallet/credentials" },
  { label: "Present credentials (OID4VP)", to: "/wallet/oidc4vp" },
  { label: "Receive credential (OID4VCI)", to: "/wallet/oidc4vci" },
];

export function AdminWallet({
  pending,
  linked,
  linking,
  onLink,
  children,
}: {
  pending: boolean;
  linked: boolean;
  linking: boolean;
  onLink: () => void;
  children: ReactNode;
}) {
  return (
    <PageLayout>
      <PageHeader
        title="Wallet"
        description="Manage your identity, keys and verifiable credentials."
        actions={
          linked && (
            <Button
              onClick={onLink}
              isLoading={linking}
              variant="outline"
              size="sm"
            >
              {!linking && <RefreshCw />}{" "}
              {linking ? "Relinking…" : "Relink wallet"}
            </Button>
          )
        }
      />
      {pending ? (
        <Skeleton className="h-16 w-full" />
      ) : linked ? (
        <>
          <RouteTabs tabs={tabs} />
          {children}
        </>
      ) : (
        <section className="flex flex-wrap items-center gap-3 rounded-md border border-line p-4">
          <p>Link your wallet to start managing your identity.</p>
          <Button onClick={onLink} isLoading={linking}>
            Link wallet
          </Button>
        </section>
      )}
    </PageLayout>
  );
}
