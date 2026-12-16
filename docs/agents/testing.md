# Verification policy

During prototype iterations, prioritize formatting, core tests, relevant builds and representative desktop and mobile web interactions. Windows is the primary native playtest platform. Build an ARM64 APK only for a specific playtest. Run release packaging checks when preparing a release or investigating a packaging issue.

## Tiers

1. Static: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` with the documented host feature set.
2. Domain: `cargo test -p guesser-core --locked`; no GUI or device required. Use deterministic inputs and seeded randomness when introduced.
3. Build: separate Dioxus Windows, web and Android builds with explicitly selected compatible features and targets. Commands must match the installed CLI help and workspace layout.
4. Runtime: serve the web fixture on loopback; assert the actual visible application behavior with a headless browser when feasible. Stop the owned process. Check desktop and Android separately; build success is not runtime evidence.
5. Visual/device: verify SVG scaling, input focus, text entry, keyboard visibility and layout using the actual target. Use an isolated headless Android emulator when practical; otherwise supply instructions for an owner-run device test. No unattended desktop interaction.

## Evidence

For each check record PASS, FAIL, NOT RUN or BLOCKED, exact command, exit result, source revision and relevant artifact path/hash. A PASS requires observed evidence. Report emulator and physical-device results separately. Do not mark milestone complete with mandatory gates blocked. For bootstrap work distinguish local setup from CI and from owner visual acceptance.

## Later gameplay checks

Validate dataset schema, unique stable IDs, valid geometries, memberships and references; verify selection from the union of selected areas without duplicate weighting, empty selection, deterministic sampling, answer validation and question advancement according to approved rules. These tests are future work, not implemented in the starter kit.
