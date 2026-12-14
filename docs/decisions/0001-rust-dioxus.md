# ADR 0001 — Rust and Dioxus for the initial application

Status: proposed initial path, subject to M0 feasibility.

## Context

The game needs accurate vector geography, text input and simple state on Android and PC. The owner prefers learning Rust and using coding agents, with no urgent delivery deadline.

## Decision

Trial stable Rust (MSVC on Windows), Dioxus 0.7, SVG/CSS, and a Cargo workspace with `guesser-core` and `guesser-app`. Use platform features deliberately; avoid enabling incompatible desktop and web/mobile backends together. Domain code stays UI- and platform-independent. Prefer offline local assets and JSON when needed. Web is an auxiliary build/test target. Pin verified toolchain, CLI and application dependency versions and commit Cargo.lock.

## Alternatives

Leptos + Tauri 2 adds an explicit frontend/shell boundary; TypeScript + Capacitor reduces Rust exposure; Bevy adds game-engine abstractions unnecessary for the present mechanics. None is ruled out permanently.

## Consequences

Rust domain tests can run headless; SVG and conventional input controls benefit from WebView/browser capabilities. Android SDK/NDK/JDK compatibility and software keyboard behavior are material risks. A successful web build does not prove mobile viability. Use M0 to obtain actual evidence; if Android is blocked, record root cause and alternatives, and seek approval before switching stack.
