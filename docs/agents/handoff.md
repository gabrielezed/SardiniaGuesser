# Development handoff

The local M0 baseline contains the two Cargo crates, pinned toolchain and dependency lock, Dioxus configuration, and Windows/web CI. The fixture accepts text and calls the core's deterministic trimmed Unicode scalar count. See [current state](current-state.md) and [M0 gates](../roadmap/active-milestone.md) for command results.

1. Visual Studio Build Tools is installed. MSVC checks, Windows and web builds, and headless web submission passed locally. The desktop executable is available for the owner playtest in the [README](../../README.md).
2. Review and accept any applicable Android SDK and package terms, then follow the [environment guide](environment.md). The owner will supply an existing debug signing setup. Verify which keystore Gradle will use and that it exists before assembling the installable APK. Hash the APK and test it on an isolated emulator.
3. The baseline is on the authorized [public repository](https://github.com/gabrielezed/SardiniaGuesser). The [first CI run](https://github.com/gabrielezed/SardiniaGuesser/actions/runs/49259642819) passed on Windows.

The code license and product decisions remain open. M0 remains active.
