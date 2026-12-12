# Contributing to Dual UI

A good example starts with an observable task. Describe the initial state, the action a visitor can take and the resulting data change. Use fictional data and keep all example operations local.

1. Add an application specification under `web/examples`. Reuse existing concepts where possible.
2. Add its title, challenge, exercise, path and theme to `web/catalog.json`. Update [the guide](docs/examples.md).
3. Put application-specific rules in `web/workflows.js`. Keep the Rust renderer independent of sample IDs.
4. Rebuild with `npm run build`. Capture the new preview with `node scripts/capture.mjs`.
5. Run `cargo fmt --all --check`, `cargo test --workspace --tests`, `cargo clippy --workspace --all-targets -- -D warnings` and `npm test`. Use the [integration guide](docs/integration.md) for prerequisites.
6. Include desktop and phone screenshots for visual changes. State which browsers, themes and devices you actually tested.

Report issues with a minimal example and reproducible steps. Avoid real customer names, credentials, account details and production records in reports.
