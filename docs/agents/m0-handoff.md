# M0 handoff (archived)

The local M0 baseline contains the two Cargo crates, pinned toolchain and dependency lock, Dioxus configuration, and Windows/web CI. The fixture accepts text and calls the core's deterministic trimmed Unicode scalar count. See [current state](current-state.md) and [M0 gates](../roadmap/m0-technical-feasibility.md) for command results.

1. Visual Studio Build Tools is installed. MSVC checks, Windows and web builds, and headless web submission passed locally. The desktop executable is available for the owner playtest in the [README](../../README.md).
2. The signed x86-64 Android debug APK passed package and signature checks. Gradle generated the standard local debug keystore with owner approval. Complete the isolated emulator test once hardware acceleration is available. See [current state](current-state.md) for the path, hash and host blocker.
3. The baseline is on the authorized [public repository](https://github.com/gabrielezed/SardiniaGuesser). The [first CI run](https://github.com/gabrielezed/SardiniaGuesser/actions/runs/49259642819) passed on Windows.

The code license and product decisions remain open. M0 runtime gates remain open.
