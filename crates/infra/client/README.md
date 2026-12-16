# ymir-client

The shared outbound HTTP client: `ClientTrait` and its extensions, `ClientService` with retries,
circuit breakers and metrics, the process-wide pools, and with `ssrf` a client limited to public IPs.

**Depends on:** ymir-core, ymir-cache (`ssrf`) · **Used by:** ymir-events, -http, -oauth, -crypto and
-vc (`client`), -trust, -boot, -wallet-client; heimdall, ds-agent

## Features

| Feature | Enables | Default |
|---|---|---|
| `ssrf` | `SsrfSafeClient`, `SsrfSafeDnsResolver`, `DnsSafetyError`: an outbound client limited to public IPs (DNS pinning against rebinding, safe redirects, bounded reads) | no |

## Contents

| Module | What it holds |
|---|---|
| (root) | `ClientTrait` (`request`, `stream`), `ClientExt` (`get_json`, `post_json`…), `HttpBody`, `StreamBody`, `ResponseExt`, `TraceContext` |
| `service` | `ClientService` and `ClientConfig`: per-host bulkheads, circuit breakers (`BreakerState`), jittered retries, a client span and metrics; `http_client()`, `protocol_client()` and `stream_client()`, the process-wide pools |
| `ssrf` | (`ssrf`) `SsrfSafeClient`; `SsrfSafeDnsResolver`, which only lets public IPs through and keeps each answer `DNS_CACHE_TTL` in a `TtlMap`; `HostDnsLookup`; `DnsSafetyError` (4310, 4320, 1110) |

Both folders are private; every type is re-exported at the root.

**Entry points:** `http_client()` for outbound calls; `SsrfSafeClient` for a URL someone else
gave you.
