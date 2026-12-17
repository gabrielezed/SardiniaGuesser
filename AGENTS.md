# Instructions for SardiniaGuesser coding agents

Start with [PROJECT_VISION.md](PROJECT_VISION.md), [current state](docs/agents/current-state.md), [active milestone](docs/roadmap/active-milestone.md) and [handoff](docs/agents/handoff.md). Use the [agent index](docs/agents/README.md) to select additional contracts. Read only what is relevant to the task. Owner direction and approved specifications take precedence over proposals, ADRs and plans; code and tests establish actual behavior.

## Engineering boundaries

- Use a Cargo workspace with `guesser-core` (domain and pure data contracts) and `guesser-app` (Dioxus UI and platform edges). Core must not depend on Dioxus, WebView, browser APIs, native windows, Android APIs or a running graphical session.
- Keep question selection, validation and state transitions in the core. UI maps controls to real domain operations. Keep scoring, review eligibility and record comparison in the core. Keep storage, audio and gesture handling in the app. Inject randomness or use explicit seeds for reproducible tests.
- Geography is versioned data, not hardcoded quiz logic. Preserve identity independently of array indices, labels and changing administrative codes. Historical gameplay uses one sourced conventional primary subregion per municipality. Derive subregion geometry by dissolving contemporary ISTAT municipal territories. Record disputed choices and unsupported distinctions. Research assertions may overlap.
- Separate source data, generated assets and import tooling. Record source, vintage, license, checksums and transformation commands. Do not commit raw downloads or redistribute data without verifying terms. Generated runtime assets may be tracked deliberately for offline builds when redistribution is permitted.
- Use SVG/CSS for graphics; keep UI responsive and keyboard/touch accessible. Respect Android software keyboard, system insets, orientation and focus. Avoid unnecessary platform-specific code.
- Prefer simple functions and modules. Add dependencies, crates and infrastructure only for an immediate justified need. Record meaningful architecture changes in ADRs; request owner approval for product scope, fundamental stack changes or licensing.

## Workflow

1. Inspect the repository, branch, status and relevant artifacts before editing. Preserve owner changes and unrelated repositories; do not overwrite or reset them. In a new repository, establish the baseline first.
2. Work against the active milestone and keep changes focused. Label prototype assumptions and unresolved decisions. Do not implement speculative features simply because the vision mentions them.
3. Follow [environment](docs/agents/environment.md), [workflow](docs/agents/workflow.md) and [testing](docs/agents/testing.md). Use native Windows PowerShell for the initial host. Prefer unattended, bounded command-line operations. Never take over the owner's keyboard, mouse or desktop. Do not launch interactive graphical clients unless the owner explicitly requests a playtest.
4. Review the actual diff; run relevant checks and capture evidence. Distinguish PASS, FAIL, NOT RUN and BLOCKED. Build success is not device or visual acceptance. Never claim unexecuted tests passed.
5. Use Windows as the primary development and playtest platform during prototyping. Run relevant core and build checks plus representative desktop and mobile web interaction checks. Produce at most one ARM64 APK when needed for a playtest. Keep additional packaging and platform checks for specific issues or releases.
6. Update current state, handoff and active milestone only with observed results. Keep compact evidence, including revision, versions, commands, exit codes and artifact SHA-256 where relevant. Report outstanding blockers and decisions.
7. Write repository content, identifiers, comments, commits and PRs in English; communicate with the owner in Italian. Preserve primary-source wording. Use focused commits. No secrets, signing keys, machine paths or unrelated local artifacts in Git.

## Safety and publishing

Use official tool sources and preserve existing installed tools. Obtain explicit owner authorization before installing a third-party emulator, system software, or any new global tool. When the official Android emulator is blocked, record the cause and continue on available platforms. Do not disable security protections, change system-wide settings unnecessarily, accept legal terms on behalf of the owner, or invent Git identities. Ask only for necessary interactive authentication, license approval, elevation or product decisions. Continue independent work when a step is blocked. Never make a repository public, force-push, or publish a release without explicit approval. The initial private repository creation is authorized by the bootstrap task if the intended GitHub account is verified.
