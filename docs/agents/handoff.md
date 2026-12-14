# Development handoff

The local M0 baseline contains the two Cargo crates, pinned toolchain and dependency lock, Dioxus configuration, and Windows/web CI. The fixture accepts text and calls the core's deterministic trimmed Unicode scalar count. See [current state](current-state.md) and [M0 gates](../roadmap/active-milestone.md) for command results.

1. Complete elevated Visual Studio Build Tools setup with MSVC v143 and Windows SDK 26100. Rerun the MSVC checks and builds in the [README](../../README.md).
2. Review and accept any applicable Android SDK and package terms, then follow the [environment guide](environment.md). The owner will supply an existing debug signing setup. Verify which keystore Gradle will use and that it exists before assembling the installable APK. Hash the APK and test it on an isolated emulator. Desktop visual acceptance requires the owner playtest.
3. Authenticate GitHub CLI using `gh auth login --hostname github.com --web` and check `gh api user --jq .login`. Inspect the target repository and local staged/committed contents before an authorized private creation or normal push. Observe the workflow result after pushing.

The code license and product decisions remain open. M0 remains active.
