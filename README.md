# llm-gateway

A local LLM gateway in Rust, in progress. I'm building it in stages to learn Rust, using the [Pydantic AI Gateway](https://github.com/pydantic/pydantic-ai-gateway) as the design reference.

**It doesn't forward requests yet.** Today it is a command-line tool that checks a gateway API key against a config file and adds up token costs from a usage log. The proxy comes in stage 7.

## Try it

You need a Rust toolchain. No provider API key is needed.

Check whether a key may use a provider:

```console
$ cargo run -q -- check config.example.toml sk-gw-test-abc123 anthropic
ok: key #0 -> project cpb

$ cargo run -q -- check config.example.toml wrong anthropic
401 key not found
```

Total the cost per project and day:

```console
$ cargo run -q -- cost tests/fixtures/usage_log.jsonl tests/fixtures/prices.json
project    day             cost
gateway    2026-12-05   $2.0000
selfstudy  2026-12-05   $5.0000
selfstudy  2026-12-06   $2.0000
```

The build prints dead-code warnings, because the provider and streaming code isn't connected until the proxy exists. Run the tests with `cargo test`.

The full curriculum, drill scores and session notes live in `~/selfstudy/rust/` (`curriculum.md`, `progress.md`, `sessions/`).

## Progress

**Now:** stage 4 `traits-generics` built (2026-12-13). Next: `/rs-drill` traits-generics, then stage 5 `lifetimes`.

| # | Stage | Status | What's in this repo |
|---|---|---|---|
| 1 | `ownership` | ✅ built 2026-11-24 | `config.rs`: config types from TOML, `find_key`, `project_for`, `allows`, redacted `Debug`; `check` CLI |
| 2 | `enums-errors` | ✅ built 2026-12-03 | `error.rs`: `ConfigError` (thiserror), `GatewayError` → HTTP status, `authorize`; `ProviderId::auth_header`; `sse.rs`: `Event` enum, `parse_line`, `usage` |
| 3 | `iterators-closures` | ✅ built 2026-12-06 | `prices.rs`: `load_prices`, `cost`, `read_log` (JSONL), `daily_totals`, `totals_by`; `cost` subcommand |
| 4 | `traits-generics` | ✅ built 2026-12-13 | `provider.rs`: `Provider` trait + `provider_for` → `Box<dyn Provider>`; `policy.rs`: `Policy` trait, `ModelAllowList`, `DailyCostLimit`, `run_policies`; `sse::events` iterator; `Display for Totals` |
| 5 | `lifetimes` | ⏭ next | zero-copy `Event<'a>`; `Cow` redaction |
| 6 | `smart-pointers` | — | LRU response cache (Rc/RefCell list, then arena) |
| 7 | `threads-sync` | — | blocking proxy, token-bucket rate limiter, shared cost limits |
| 8 | `async` | — | tokio + hyper; timeouts, retries, provider fallback |
| 9 | `streaming-pin` | — | SSE pass-through with live usage tap |
| 10 | `tower-middleware` | — | request pipeline as tower layers |
| 11 | `production` | — | tracing + OTel GenAI spans; SQLite limits |
| 12 | `pyo3` | — | cost/SSE parser exposed to Python |
| 13 | `depth` | optional | — |

**Open items:** `GatewayError::PolicyDenied` (403/429) stretch; `--by` flag for `totals_by`; provider/policy code is unused until the request path exists (stage 7).

## The design source

**[pydantic/pydantic-ai-gateway](https://github.com/pydantic/pydantic-ai-gateway)**: TypeScript on Cloudflare Workers, archived 2026-03.
- It's licensed **AGPL**, so read it for the design and never copy code.
- You don't need to read TypeScript. `/rs-build` translates each file into a Pydantic-style sketch with example data.

| Stage | Pydantic file(s) | What it shows |
|---|---|---|
| 1 `ownership` | `deploy/example.config.ts`, `gateway/src/types.ts` | Config shape: projects, users, API keys, providers |
| 2 `enums-errors` | `gateway/src/providers/base.ts`, `providers/anthropic.ts`, `gateway/src/handler.ts` | Provider auth headers, Anthropic response/usage, error paths |
| 3 `iterators-closures` | `gateway/src/refreshGenaiPrices.ts` | How prices are loaded |
| 4 `traits-generics` | `gateway/src/providers/base.ts`, `gateway/src/cache/adapter.d.ts` | Provider base class, cache interface |
| 6 `smart-pointers` | `gateway/src/cache/index.ts` | Response caching (theirs: Redis/KV; ours: in-memory LRU) |
| 7 `threads-sync` | `gateway/src/rateLimiter.ts` | Rate limiting |
| 8 `async` | `gateway/src/gateway.ts`, `gateway/src/handler.ts`, `proxy-vcr/` | Request flow; record/replay tests without API spend |
| 11 `production` | `gateway/src/otel/` (`attributes.ts`, `genai.d.ts`) | OpenTelemetry GenAI span attributes |

Stages 5, 9, 10, 12 and 13 have no matching Pydantic file.

Fetch any file without cloning:

```sh
gh api repos/pydantic/pydantic-ai-gateway/contents/<path> --jq .content | base64 -d
```

## Other projects

- **[pydantic/genai-prices](https://github.com/pydantic/genai-prices)** (stage 3): per-model token prices. The data is under `prices/`.
- **[pydantic/pydantic-core](https://github.com/pydantic/pydantic-core)** (stage 12): the Rust core with a Python API that stage 12 copies. The repo is archived, but the layout still applies. Rust is in `src/`, the Python package is in `python/`, and it builds with maturin.
- **[Anthropic Messages API: streaming](https://docs.anthropic.com/en/api/messages-streaming)** (stages 2, 9): SSE event types and where token usage appears.

## Rust reading by stage

| Stage | Reading |
|---|---|
| 0 `basics` | Rust Book ch. 1–3; Rustlings `intro` → `vecs` |
| 1 `ownership` | Rust Book ch. 4, 5, 8 |
| 2 `enums-errors` | Rust Book ch. 6, 9; [serde docs](https://serde.rs) |
| 3 `iterators-closures` | Rust Book ch. 13 |
| 4 `traits-generics` | Rust Book ch. 10, 17, 19.2 |
| 5 `lifetimes` | Rust Book ch. 10.3; Crust of Rust: Lifetime Annotations |
| 6 `smart-pointers` | Rust Book ch. 15; *Learning Rust With Entirely Too Many Linked Lists* |
| 7 `threads-sync` | Rust Book ch. 16; Mara Bos, *Rust Atomics and Locks* ch. 1–3 |
| 8 `async` | [tokio tutorial](https://tokio.rs/tokio/tutorial); Crust of Rust: async/await |
| 9 `streaming-pin` | *Asynchronous Programming in Rust* (Pin chapter); fasterthanli.me "Pin and suffering" |
| 10 `tower-middleware` | "Inventing the Service trait" (tokio blog); [tower docs](https://docs.rs/tower) |
| 13 `depth` | *Rust for Rustaceans* |

Links: [Rust Book](https://doc.rust-lang.org/book/) · [Rustlings](https://github.com/rust-lang/rustlings) · [Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/) · [Rust Atomics and Locks](https://marabos.nl/atomics/) · `rustc --explain <code>` for any error code.

## Hooking up traffic (planned, from stage 7)

None of this works yet. Once the proxy exists:

- **Claude Code:** `ANTHROPIC_BASE_URL=http://127.0.0.1:<port>`. Unset it to go direct again. Check in stage 7 or 8 whether this works with your login type.
- **Pydantic AI:** point the Anthropic provider's base URL at the gateway.

The gateway will listen on 127.0.0.1 only and never log API keys or auth headers.
