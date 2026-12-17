# Gameplay

The standard mechanic is to read a geographic name and select the corresponding polygon. Each answer is checked against a stable geographic ID. See [Administrative](classic.md), [Historical](historical.md), [Subregions](subregions.md) and [Borders](borders.md).

Administrative and Historical shuffle the deduplicated municipality pool once per session using an injected seed. Each active municipality remains a map choice throughout the session. Subregions shuffles the eligible historical IDs in the same way. These modes evaluate one eligible selection per question. A correct selection is green. An incorrect one is red and reveals the intended polygon. The player explicitly advances and receives a session summary. Administrative and Historical also offer replay and area selection.

Borders presents the neighbouring municipalities by name in a seeded order. A mistake reveals the requested polygon and requires an explicit retry. The player continues after a successful selection and completes all neighbours before moving to the next starting municipality. See the [Borders specification](borders.md).

The core owns eligibility, selection scoring, question order and progression. Stale or duplicate actions leave the current state intact. The UI supplies the seed and maps SVG controls to core operations. Session length, feedback and retry behavior remain playtest defaults.

## M3 experimental defaults

The core records the first accepted selection for each prompt in order. A first hit earns 100 points and extends the streak. A miss earns zero and breaks the streak. Accuracy divides first hits by evaluated targets. In Borders the target is an ordered origin and neighbour pair. Finding a missed neighbour on retry advances the game without scoring it again. The active clock starts at play, includes foreground feedback and ends on the results action. Visibility, page lifecycle and focus events pause it where available.

Only completed sessions enter the local profile. A review draws exactly the previous first-attempt errors while keeping the original answer choices and geographic context. Reviews count toward learning and history. Personal records exclude them. Standard records group by mode, grouping type, sorted unique area IDs, ISTAT vintage, historical version and scoring revision. Rank accuracy first and break ties with lower active time. Keep independent maxima for points and streak and the minimum perfect time. Revisit these defaults after playtest.

The version 1 JSON profile stores preferences and completed games with random session IDs, UTC completion dates, elapsed milliseconds and ordered stable target IDs with first results. Derive scores, accuracy and streaks from that ledger. Recognition counts unique first hits on the current atlas. Area progress divides recognized member municipalities by membership size. It measures recorded practice only.

The platform adapter uses origin-local storage under `sardiniaguesser.player`. Windows uses a dedicated WebView2 data directory under local application data. Android uses Wry's app-private WebView DOM storage. The browser uses its own origin. Missing data starts empty. Incompatible, malformed, concurrently changed or unwritable storage triggers an in-memory warning. Reset requires confirmation and preserves settings. Clearing site or application data removes progress. There is no remote copy.

## M4 learning rules

Study has no session, score, timer or ledger writes. Its area actions preselect the corresponding administrative or historical scope in setup. Opening a game from there uses the normal rules.

The schema 1 reader defaults a missing settings.language to automatic selection. It preserves all existing games and settings. There is no separate achievement store or schema rewrite. Replay completed games in ledger order on load, completion and reset. Geographic measures use the active atlas version. A missing completion date leaves the unlock undated. Reset removes the ledger and therefore the unlocks.

- No evaluations means unseen. A last miss needs review. A last hit means recognised. A last hit plus first-try hits in at least three distinct sessions means mastered. Multiple origins in Borders can evaluate the same municipality several times, with at most one session credit. Revealed retries never enter the ledger.
- Current area coverage counts recognised municipalities including mastered ones. Aggregate colours represent unseen, partial, all recognised and all mastered. The subregion target layer uses only Subregions answers. Area practice restricts the normal review engine to current misses. Reviews contribute to learning and goals and remain excluded from personal bests.
- Lifetime thresholds count distinct first hits. Area goals use simultaneous current coverage and remain earned after subsequent misses. Streaks are per game. Borders goals count validated unordered edges once. The active atlas produces 117 goals. Unlock notices are grouped on the results screen and share the existing completion sound.

These experimental levels describe recorded practice only. They cannot establish lasting knowledge.
