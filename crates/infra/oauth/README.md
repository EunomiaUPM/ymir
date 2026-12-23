# ymir-oauth

Who the caller is and what it may touch: the token validators, the HTTP middleware that puts the
caller's `UserInfo` in the request, record ownership over the role tree and, with `grpc`, the same
for gRPC calls. The `built_in` provider (an OAuth server of our own) is not operational.

**Depends on:** ymir-core, ymir-client, ymir-crypto · **Used by:**
ymir-module-loader, -events, -keystore; heimdall, ds-agent

## Features

| Feature | Enables | Default |
|---|---|---|
| `grpc` | `GrpcAuth`: the caller from tonic metadata | no |
| `mock` | `MockOauthTokenValidatorTrait` (mockall), for other crates' tests | no |

## Contents

| Module | What it holds |
|---|---|
| `token_validator` | `OauthTokenValidatorTrait` and its providers: `FixedUserValidator` (`static`), `NoUsersValidator` (`service`: only the service token gets in), `ProxiedTokenValidator` (`keycloak`, decodes what oauth2-proxy verified), `VerifiedTokenValidator` (`keycloak` with `strict`: signature against the realm's JWKS, issuer, expiry, audience), and `ServiceTokenValidator`, which lets in the deployment's service token (`SERVICE_TOKEN` in the vault, 32+ characters) as the system user and hands any other token to the validator it wraps |
| `config` | `OauthConfig` (the `oauth` block: built-in, Keycloak, only services or a static user), `KeycloakConfig`, and `OauthConfigTrait` (with `token_validator`, the validator that block describes, behind the service token) |
| `middleware` | `OauthHttpMiddleware::run` (route layer), `bearer` and `token` (the user's token of a request) |
| `session` | `SessionRouter` (`GET /me`: who is signed in, for the consoles) and its `SessionRoutes` |
| `ownership` | `Owner`, `OwnerScope` (who may read or act on what; its `WHERE` is `OwnerScopeExt` in ymir-data), `OwnershipTrait`, `acting_as`, `impl_owned!` |
| `grpc` | `GrpcAuth` |

**Entry points:** the boot builds the validator once with
`config.token_validator(is_prod, service_token)` and keeps it in the root context. Routers add
`route_layer(from_fn_with_state(validator, OauthHttpMiddleware::run))` and handlers take
`user: UserInfo`; services pass `OwnerScope::seeing(&user)` or `OwnerScope::acting(&user)` to the
repositories.

The token comes from the validator's user header (where the proxy forwards it), else from the
`Authorization` bearer (scheme in any case); never from the query string. `static` in production
only warns: every request would be its fixed user. `service` without a service token does not start. The realm's keys stay in memory and are fetched
again at most once a minute.

## Tests

`cargo test -p ymir-oauth --all-features` — no services needed.
