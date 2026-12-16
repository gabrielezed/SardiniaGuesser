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

## Four gameplay modes — APPROVED DIRECTION

- **Classic (Classica)** lets the player choose provinces and metropolitan cities, then identify a highlighted municipality by typing its name.
- **Historical (Storica)** lets the player choose historical subregions and identify municipalities drawn from their combined memberships. It shares the Classic rules and engine.
- **Subregions (Subregioni)** asks the player to name a highlighted historical region itself.
- **Borders (Confini)** asks the player to select and name the municipalities sharing a territorial boundary with a named starting municipality drawn from the selected scope.

Progression, feedback, retries, scoring and error tolerance remain open to playtest.

## Product identity — APPROVED DIRECTION

SardiniaGuesser is a minimal geography memorization game about the municipalities of Sardinia. Its main activity is recognizing municipalities on a map and recalling their names. Geographic accuracy, legibility, and a short path from one question to the next matter more than visual ornament or feature quantity.

The Classic mode allows selecting one or more administrative areas, presents a randomly chosen municipality centered within a Sardinian map, accepts a typed municipality name, and proceeds to another question. Smaller historical areas must also be available as geographic groupings. Administrative geography and historical geography are distinct concepts.

The visual direction is an understated vector atlas: prominent black outlines, extensive white space, and simple controls. Android touch input and PC keyboard input are first-class. The interface must remain usable with a mobile software keyboard visible.

## Technical direction — PROPOSAL (accepted as the initial implementation path)

Use Rust, a Cargo workspace, Dioxus 0.7 stable, CSS and SVG. Maintain a platform-independent domain crate and a UI crate. Prefer ordinary declarative controls and deterministic domain tests over custom game-engine infrastructure. Verify the Android toolchain early. A web build is a useful secondary target and test surface, not a replacement for Android acceptance.

The initial implementation should be offline and self-contained, with versioned local geographic assets. No account, server, telemetry, online service or database is planned for the initial scope. These are working assumptions, not permanent product prohibitions.

## Open product decisions

- Exact question progression: finite session or continuous play, repeats, session length, and completion behavior.
- Wrong answers, retries, skipping, feedback, scoring and hints.
- Accepted spelling variations and language aliases, including Sardinian names.
- Camera framing: centering and zoom limits; which contextual borders remain visible.
- Administrative reference date and authoritative sources for historical regions and overlaps.
- Long-term learning statistics, additional modes, localization, and distribution channels.
- Project license and public distribution policy.

Reversible prototype defaults may explore these questions if clearly labeled. Do not silently convert them into approved product rules. Historical grouping is a stated requirement, not merely an optional future game mode.

## Anti-goals for the initial milestone

No game engine, ECS, backend, account system, multiplayer, procedural geography, custom rendering engine, AI-generated boundaries or elaborate extension framework. Do not add a dependency merely to anticipate a possible feature. Do not substitute invented geography for verified production data.
