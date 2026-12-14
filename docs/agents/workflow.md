# Development workflow

## Git

Use `main` for the initial baseline. For subsequent substantive work use focused branches (e.g. `feat/classic-quiz`, `fix/android-keyboard`), inspect diffs, and prefer PR-based integration where useful. Do not switch a dirty worktree blindly. Never rewrite shared history or force push. Do not invent author name/email. Initial private remote creation must target the verified owner account; public visibility and release publishing require explicit approval.

Commit the Cargo.lock, pinned rust-toolchain.toml, manifests, application code, docs and intentional generated assets with verified licensing. Exclude target, transient CLI outputs, local logs, SDK paths, Gradle caches, tokens, private keys and signing files. Check `.gitignore` and staged changes before the first push.

## Continuity

Begin each task by reading the vision, state, handoff and milestone. Record significant architecture decisions in docs/decisions with context, decision, consequences and status. Update contracts when behavior changes. Update current state and handoff after significant work, citing actual evidence. Keep reports short enough to remain useful to another agent.

## Host usage

Use a normal Windows shell; no WSL requirement. Prefer idempotent scripts, local user-scope configuration, explicit paths and bounded processes. Never globally upgrade unrelated toolchains, reset PATH, alter an existing default Rust toolchain unnecessarily, delete SDKs, or silently accept legal terms. Stop only the processes started by the task; preserve owner applications. Interactive desktop launches are owner-requested only. Headless emulator runs are permitted when isolated, supported and not disruptive.
