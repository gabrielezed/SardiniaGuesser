# Gameplay

The standard mechanic is to read a geographic name and select the corresponding polygon. Each answer is checked against a stable geographic ID. See [Classic](classic.md), [Historical](historical.md), [Subregions](subregions.md) and [Borders](borders.md).

Classic and Historical shuffle the deduplicated municipality pool once per session using an injected seed. Each active municipality remains a map choice throughout the session. Subregions shuffles the eligible historical IDs in the same way. These modes evaluate one eligible selection per question. A correct selection is green. An incorrect one is red and reveals the intended polygon. The player explicitly advances and receives a session summary. Classic and Historical also offer replay and area selection.

Borders presents the neighbouring municipalities by name in a seeded order. A mistake reveals the requested polygon and requires an explicit retry. The player continues after a successful selection and completes all neighbours before moving to the next starting municipality. See the [Borders specification](borders.md).

The core owns eligibility, selection scoring, question order and progression. Stale or duplicate actions leave the current state intact. The UI supplies the seed and maps SVG controls to core operations. Session length, feedback and retry behavior remain playtest defaults.
