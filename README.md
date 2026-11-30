# Rust EVM State Watcher

A small asynchronous Rust CLI that reads the latest EVM block through JSON-RPC, validates the response shape, and emits a minimal structured block summary.

## What it demonstrates

- Async HTTP JSON-RPC calls with explicit request timeouts.
- Bounded polling intervals and simple duplicate-block suppression.
- Defensive parsing of block quantities and response fields.
- Minimal structured output that omits endpoint and credential data.
- Generic error messages that do not print configured endpoint details.

## Quick start

Requirements: stable Rust toolchain and a reachable local EVM JSON-RPC service.

```bash
cargo test
RPC_URL=http://localhost:8545 cargo run --
RPC_URL=http://localhost:8545 POLL_SECONDS=6 cargo run -- --watch
```

The default endpoint is local-only. Configure a different endpoint through the environment when testing; do not commit real endpoint values or credentials.

## Scope and limitations

This is a reference watcher, not a production indexer. It does not provide durable checkpoint storage, chain-reorganization recovery, subscription transport, ABI decoding, or a finality oracle. Those features require explicit chain-specific design and testing before operational use.

## License

MIT. See [LICENSE](LICENSE).