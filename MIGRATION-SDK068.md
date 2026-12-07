# AVM SDK 0.6.8 local qualification

[Official pinned SDK](https://github.com/gosh-sh/avm-sdk/releases/tag/avm-dev-11451d4a83c8-sdk-072352bac1c6); Rust 1.99.1. Vendored guest Rust source matches the release byte for byte. Historical SDK 0.6.7 results remain separate.

Reproduce with:

    bash scripts/install-sdk068.sh
    bash scripts/check-sdk068.sh

All WASM and wallet journeys run locally with synthetic balances. This does not qualify network deployment, real funds, production FUEL or funded migration.

## Local evidence

132 workspace tests passed. Hub and receiver WASM built. The existing
two-asset lifecycle and capacity scenarios passed with 115 and 806 replay
inputs respectively. The capacity scenario hit 16 active subscriptions
and 128 receipts, then verified full exit and replay.
