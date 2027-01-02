# rspm

[![GitHub License](https://img.shields.io/github/license/pzzld-org/rspm?style=for-the-badge&logo=github)](LICENSE)

***

_**Warning: The library is currently in the early stages of development and is not yet ready for production use.**_

`rspm` is an unofficial Rust SDK for Polymarket and Polymarket US.

## Polymarket US

Use `default-features = false` for a US-only client.

| Cargo feature | API |
| --- | --- |
| `us-rest` | Gateway data and signed requests through `rspm::us::UsClient` |
| `us-ws` | REST plus authenticated private and market streams and `UsPlane` |
| `us` | Backwards-compatible alias for `us-ws` |
| `full` | Both US transports and the full non-US feature set |

The REST client has typed market, order, balance, position and settlement methods.
Additional retail routes for events, price history, best quotes, batch orders,
v2 orders and RFQs expose the venue's JSON envelopes. See the
[US API reference](https://docs.polymarket.us/llms.txt) for their wire fields.
For a complete retail position map, call `all_positions` with a page budget.
A truncated or inconsistent inventory returns an error.
Use `cancel_all_open_orders` for an explicit account-wide cancellation.
The retail client does not send account credentials to the public gateway.

Use `UsWs::subscribe_account()` on a private connection to follow orders, positions and balances. A reconnect replays all four subscriptions, including the open-order snapshot. Deduplicate executions by identity. A portfolio change can trigger a fresh read. Only a matching explicit venue settlement establishes the payout.

For the optional RFQ feed, pass `UsSubscription::RFQ` with no market filters
to the private socket. For prices without full depth, pass
`UsSubscription::MARKET_DATA_LITE` and the market slugs to the markets socket.
Use `event.rfq_event()` and `event.market_data_lite()` for the JSON payloads.
Both retain the original frame for callers that record the wire protocol.

Keep `test-utils` confined to isolated fixtures. It enables endpoint overrides for signed transport tests.

## Features

`rspm` separates pure market primitives from network and SDK clients:

- `alloc,std`: enables SDK-independent types and helpers such as `BookSnapshot`,
  `MarketSnapshot`, `Side`, `ClobSide`, and `OrderType`.
- `sdk`: enables the optional `polymarket_client_sdk_v2` dependency.
- `clob`: enables authenticated HTTP and CLOB clients, their SDK bridges,
  bounded retry handling, and the direct SHA-256 dependency used for credential
  and protocol identities.
- `gamma`: enables the reqwest-based Gamma API without enabling the external SDK.
- `watch`: adds the CLOB WebSocket transport on top of `clob`.
- `serde`: enables serialization using [`serde`](https://serde.rs/).

The default profile enables `clob`, `gamma`, async support, ECDSA, and `std`.
The workspace deliberately contains one canonical production package, `rspm`.
Generated component placeholders are not public architecture and cannot ship;
future crate extraction requires a real dependency graph and an API-compatible
umbrella migration.

`WalletAddress` is a closed value object. It accepts exactly lowercase `0x`
plus 40 ASCII hexadecimal digits, normalizes hexadecimal casing, and applies
that same validation during deserialization.

A workspace clone can consume just the deterministic market primitives.

```toml
[dependencies.rspm]
default-features = false
features = ["alloc", "std"]
path = "crates/rspm"
version = "0.0.2"
```

A downstream workspace must adjust `path` relative to the `Cargo.toml` that
declares the dependency, for example `../clients/rspm/crates/rspm` when that is
where its checkout lives. The compatible `version` pin remains `0.0.2`.

### Native API and temporary SDK compatibility export

New code should use RSPM's canonical native surface, including
`rspm::{clob, auth, gamma, types, retry, watch, ...}`. These modules define the
RSPM contract and may intentionally differ from the upstream SDK.

For callers migrating away from a direct `polymarket_client_sdk_v2` dependency,
the `sdk` feature temporarily exposes the exact upstream crate as
`rspm::polymarket`. This is a public `extern crate` alias, not a wrapper, glob,
or prelude export. Upstream types and macros therefore retain exact identity:

```rust
use rspm::polymarket::{POLYGON, auth::Credentials};
use rspm::polymarket::types::{Address, address};

let wallet: Address = address!("0x1111111111111111111111111111111111111111");
let credentials = Credentials::default();
let _ = (POLYGON, wallet, credentials);
```

Do not introduce new SDK coupling through `rspm::polymarket`. Existing direct
SDK call sites may mechanically move to this alias as a staged migration while
RSPM-owned replacements are built.

The compatibility feature topology is:

| Features | SDK behavior |
| --- | --- |
| `alloc,std` | Pure market primitives only. The external SDK is not activated or exported. |
| `sdk` | Activates the optional SDK, `std` and its `alloc` closure, plus the exact `rspm::polymarket` crate export. |
| `clob` | Includes `sdk`, enables the upstream SDK's `clob` capability, and exposes RSPM's native `auth`, `clob`, and `retry` modules. |
| `clob,ws` | Adds the upstream CLOB WebSocket types and transport. `ws` alone does not enable RSPM's CLOB client. |
| `watch` | Includes `clob`, streaming, and `ws` for RSPM's native watcher. |
| `gamma` | Uses RSPM's reqwest-based Gamma client and does not activate the SDK. |
| `tracing` | Enables RSPM tracing and weak-forwards SDK tracing only when `sdk` is already active. |

### Authenticated raw-frame boundary

With `clob,ws`, `AuthenticatedUserRawFrame` exposes the exact received payload,
frame and transport sequences, socket generation and gap version, encoding and
schema gap, plus the process generation and receipt clocks. Those are transport
receipt facts. RSPM does not assign Axiom owner/session identity or derive an
application evidence key or payload digest from them. Consumers compose such
policy in their own shared contract layer.

Removing `rspm::polymarket` requires all of the following:

1. A repository-wide census finds no direct SDK dependencies outside RSPM.
2. The same census finds no remaining `rspm::polymarket` uses.
3. Native, RSPM-owned contracts replace every supported SDK-typed public escape.
4. The alias removal is scheduled and documented as a versioned breaking change.

These criteria are separate from removal of the vendored upstream SDK patch.
Patch removal follows `patches/polymarket_client_sdk_v2/AXIOM_PATCH.md`; retiring
that patch does not authorize removing the public alias, or the reverse. Until
the alias criteria are met, exact crate identity, feature gates, macros, and the
tracing forward remain compatibility contracts.

## Usage

Add the path-backed crate to your `Cargo.toml` from a workspace clone:

```toml
[dependencies.rspm]
features = []
path = "crates/rspm"
version = "0.0.2"
```

For a separate checkout, change `path` to the relative location of
`clients/rspm/crates/rspm` from the consuming manifest. A Cargo Git dependency
can also pin the complete source tree by revision. RSPM keeps `publish = false`
because its initial order response depends on the vendored SDK patch below.
A registry package would lose that dependency.

With `default-features = false` and `features = ["us-rest"]`, you can
round-trip a market-side identifier locally.

```rust
use rspm::us::{UsOutcome, parse_us_token_id, us_token_id};

let token = us_token_id(UsOutcome::Yes, "example");
assert_eq!(parse_us_token_id(&token), Some((UsOutcome::Yes, "example")));
```

## Getting started

Use the pinned Nix shell or a stable Rust compiler that meets the workspace
`rust-version`. Keep test endpoint overrides out of application builds.

```bash
git clone https://github.com/pzzld-org/rspm.git
cd rspm
nix develop -c cargo build --locked --workspace --features full
nix develop -c cargo test --locked --workspace --features full,test-utils
```

### Upstream SDK patch

The workspace excludes `patches/polymarket_client_sdk_v2` from automatic
workspace membership and selects it exactly once as the direct path-backed
`workspace.dependencies` entry:

```toml
polymarket_client_sdk_v2 = { path = "patches/polymarket_client_sdk_v2", version = "0.7" }
```

This makes standalone clones use the same authenticated submission and
WebSocket lifecycle contracts as downstream consumers without a registry patch
table. See `patches/polymarket_client_sdk_v2/AXIOM_PATCH.md` for provenance and
removal criteria.

## Contributing

### Gates

Run the US feature checks in the pinned stable Rust shell. The flake also
builds the US library and runs the local transport tests without venue access.

```bash
nix develop -c actionlint
nix develop -c cargo check --locked -p rspm --no-default-features --features us-rest
nix develop -c cargo test --locked -p rspm --no-default-features --features us,test-utils --lib --test us_e2e
nix flake check
```

Formatting, clippy, tests, doctests and the build run locally with
[Dagger](https://docs.dagger.io/install), from the shared `pzzld-org/dagger`
rust module that `dagger.toml` installs. They run over the default features and
`full,test-utils`. The module repository is private, so running them needs read
access to pzzld-org:

```bash
dagger check -j 1
```

`git config core.hooksPath .githooks` makes `.githooks/pre-push` run them before
every push. Pull requests no longer run them on GitHub Actions (pzzld-org/root
`CI.md`).

### Rust test placement

Keep private unit tests literally inline with the implementation in a
`#[cfg(test)] mod tests { ... }` block. Put public, black-box behavior in
`crates/rspm/tests/`. Never create a standalone test module below `src` and do
not use `#[path]` as a test-layout workaround. RSPM intentionally rejects every
source-side external-module `#[path]` override, rather than trying to infer why
it exists. The standalone source-layout contract and Axiom's mutation-tested
Shepherd gate enforce these boundaries.

Pull requests are welcome. For major changes, please open an issue first
to discuss what you would like to change.

Please make sure to update tests as appropriate.
