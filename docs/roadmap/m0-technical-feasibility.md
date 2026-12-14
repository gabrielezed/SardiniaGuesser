# M0 — Technical feasibility and bootstrap

Status: IN PROGRESS. Scope: the experimental SVG and text-submission fixture.

## Deliverables

1. Local Git repository and the owner's authorized GitHub remote. Preserve existing files and remote history.
2. Verified Windows Rust/MSVC, Dioxus and Android toolchain; record versions and exact commands. Pin Rust and Dioxus after verification. Commit Cargo.lock.
3. Two-crate workspace: `guesser-core` pure Rust library and `guesser-app` Dioxus application. A tiny deterministic domain operation and test; UI shows an explicitly synthetic SVG and input with a submit action that calls the core and displays a result. No production geography, scoring or new game rules.
4. `.gitignore`, reproducible PowerShell setup/doctor/check scripts as justified, concise verified README commands, CI for core/static checks and web/Windows builds with correct platform features. Add Android build CI if feasible with verified SDK versions; otherwise record the blocker and exact local build procedure. No signed release or deployment.
5. Actual Windows and web build artifacts, Android debug APK, and runtime acceptance evidence when available. Keep artifacts local and ignored unless explicitly approved for publication.

## Acceptance gates

| Gate | Required evidence | Status |
| --- | --- | --- |
| M0-01 | Tool versions and native Rust link success | PASS — Build Tools 17.14.46, MSVC 14.44.35230.0 and SDK 10.0.26100.0 verified. Native Rust tests linked and ran. |
| M0-02 | Workspace fmt, clippy, locked tests | PASS locally with MSVC and in Windows CI. |
| M0-03 | Windows application build | PASS locally with Dioxus/MSVC and in Windows CI. Local x64 executable identified and hashed. |
| M0-04 | Web build and actual headless input/SVG smoke test | PASS — build with MSVC host and Firefox headless verified on loopback. |
| M0-05 | Android debug APK produced, identified and hashed | PASS — x86-64 debug APK assembled locally, signature verified and artifact hashed. |
| M0-06 | Android launch, SVG, focus, software keyboard and submission on isolated emulator or device | BLOCKED — emulator acceleration unavailable on the host. Physical device NOT RUN. |
| M0-07 | Desktop runtime/visual smoke evidence, owner playtest if needed | NOT RUN — owner playtest pending. |
| M0-08 | Git baseline, authorized GitHub remote, push and CI status | PASS — public remote and upstream `main` verified. All three CI jobs passed on the first pushed revision. |

See [current state](../agents/current-state.md) for versioned command and artifact evidence.

When a check needs owner interaction, distinguish BLOCKED from NOT RUN and provide exact next steps. M0 remains incomplete until required gates pass; a partial bootstrap is valid progress. Document any necessary feature selection for each target and ensure no cross-platform dependency accidentally leaks into core. Do not advance to M1 automatically.

## M1 follow-up

The Android acceleration check still exits 6. The M0 ARM64-capable debug APK passed package, ABI and debug signature inspection. See the [follow-up evidence](../agents/m1-verification.md#m0-follow-up). M0-06 and M0-07 remain open independently of M1.
