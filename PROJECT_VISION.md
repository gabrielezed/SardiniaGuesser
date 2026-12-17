# SardiniaGuesser — Project Vision

## Authority and status

The owner’s original specification below is the primary product source. This charter interprets it without silently expanding its scope. Owner decisions override proposals and technical choices. Approved specifications govern implementation; source code and test results establish actual implementation status.

- **APPROVED DIRECTION**: requirement established by the owner.
- **PROPOSAL**: candidate design or technical choice, not a binding product decision.
- **OPEN DECISION**: requires owner approval before fixing product behavior.
- **EXPERIMENTAL PROTOTYPE**: isolated feasibility work, not a product commitment.
- **IMPLEMENTATION STATUS**: observed and verified behavior, never inferred from plans.

## Primary owner specification (Italian)

> SardiniaGuesser: Un gioco mnemonico compatibile android basato sui comuni Sardegna.
> Stile grafico minimale, linee nere marcatee e tanto bianco, stile SVG.
>
> Modalità di gioco - Classica: Si seleziona una o più province della Sardegna, il computer sceglie un comune a caso che appare centrato nella mappa Sarda e si deve scrivere il nome di quel comune. Poi si passa a un altro.
>
> Diviso per provincie e città metropolitane o a scelta anche per aree storiche interne più piccole.

Additional owner direction: the game must be playable on PC as well as Android; Rust is the preferred language and experimentation is welcome. The project is a recreational side project, with no pressure to ship quickly. Its development workflow must be suitable for Codex and other coding agents.

## Four gameplay modes — APPROVED DIRECTION AFTER THE FIRST PLAYTEST

The standard mechanic is to read the name and select the territory on the map. This decision supersedes the typed-name mechanic recorded in the original specification.

- **Administrative (Istituzionale)** lets the player choose provinces and metropolitan cities, then locate the named municipality.
- **Historical (Storica)** asks the player to locate named municipalities from the selected historical subregions. It shares the Administrative session.
- **Subregions (Subregioni)** asks the player to locate the named historical region itself.
- **Borders (Confini)** highlights a starting municipality and asks the player to locate its neighbours by name, one at a time. The selected administrative or conventional historical scope determines the starting municipalities. Territorial neighbours from other areas remain eligible.

## Historical geography — APPROVED DIRECTION

Storica and Subregioni use one conventional primary subregion per municipality. Named territories are mnemonic approximations formed by dissolving the contemporary ISTAT municipal polygons. Published geographic and historical sources inform the classifications. The app explains the approximation and records disputed choices in the [historical geography specification](docs/specifications/historical-geography.md).

## Product identity — APPROVED DIRECTION

SardiniaGuesser is a minimal, offline geography memorization game about the municipalities and historical territories of Sardinia. Geographic accuracy, legibility, and a short path between questions guide the design. The map uses a white background, strong outlines for active territories and a few functional feedback colors. Windows leads development and playtest. Android touch and Windows mouse and keyboard interaction remain supported.

## Technical direction — PROPOSAL (accepted as the initial implementation path)

Use Rust, a Cargo workspace, Dioxus 0.7 stable, CSS and SVG. Maintain a platform-independent domain crate and a UI crate. Prefer ordinary declarative controls and deterministic domain tests over custom game-engine infrastructure. Verify the Android toolchain early. A web build is a useful secondary target and test surface, not a replacement for Android acceptance.

The initial implementation should be offline and self-contained, with versioned local geographic assets. No account, server, telemetry, online service or database is planned for the initial scope. These are working assumptions, not permanent product prohibitions.

## M3 — Approved player experience

The owner authorized compact mobile layouts, SVG gestures, optional synthesized sound and local personal progress. Keep the four modes available offline. Scoring, streaks, active time, review, mastery and interface details are [experimental defaults](docs/specifications/gameplay.md) for the next playtest. Personal bests compare equivalent full sessions only.

## M4 — Approved learning features

The owner added offline English and Italian, a fifth unscored Study mode and a shared progress section with a mastery map, targeted practice and geographic goals. Preserve M3 records and the existing atlas. See [learning rules](docs/specifications/gameplay.md#m4-learning-rules).

## M5 — Release candidate

Keep five offline modes. Provide an optional first-run guide, bilingual local profile transfer, accessible credits and a reversible atlas-derived icon. Prepare Windows ZIP, ARM64 playtest APK and an unsigned Play bundle. Publication, production keys and code licensing require owner decisions.

## Open product decisions

- Exact question progression: finite session or continuous play, repeats, session length, and completion behavior.
- Wrong answers, retries, skipping, feedback, scoring and hints.
- Camera framing: centering and zoom limits; which contextual borders remain visible.
- Future updates to the administrative reference date and conventional historical classifications.
- Further learning metrics, additional languages and distribution channels.
- Project license and public distribution policy.

Reversible prototype defaults may explore these questions if clearly labeled. Do not silently convert them into approved product rules. Historical grouping is a stated requirement, not merely an optional future game mode.

## Anti-goals for the initial milestone

No game engine, ECS, backend, account system, multiplayer, procedural geography, custom rendering engine, AI-generated boundaries or elaborate extension framework. Do not add a dependency merely to anticipate a possible feature. Do not substitute invented geography for verified production data.
