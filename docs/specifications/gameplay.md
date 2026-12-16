# Gameplay — Classic mode

## Owner specification

The player selects one or more Sardinian provinces or metropolitan cities, or smaller historical areas. The game chooses a municipality at random from the selected geographic scope, centers it in the Sardinian map and asks the player to type its name. Play then progresses to another municipality. See the [original specification](../../PROJECT_VISION.md).

## M2 playtest defaults

These defaults are experimental and reversible. The administrative scope exposes the eight official ISTAT areas and a shortcut to select all Sardinia. The session pool is the deduplicated union of selected groups. The underlying group contract supports overlapping historical areas, pending [source and owner review](historical-geography.md).

The core uses a seed and an unbiased shuffle over eligible municipality IDs. Each municipality is presented once per session. A player can return to area selection at any time. A completed session shows the number of correct answers and offers a replay with the same scope or a new selection.

Players type one answer per question. Blank answers leave the question open. The comparison applies Unicode lowercase and canonical NFC normalization, collapses Unicode whitespace, and treats the right curly apostrophe and modifier-letter apostrophe as equivalent to the straight apostrophe. Other punctuation and diacritics remain significant. Only the official ISTAT name is accepted under these rules. Any additional alias requires explicit sourcing and owner approval.

A correct response gets brief positive feedback. An incorrect one reveals the official name. An explicit action advances or ends the session. The correct name stays absent from the interface until evaluation. The session has no timer, hinting, retries within a question, penalties or persistent scores.

## Domain contract

The state machine exposes configuration, unanswered question, evaluated answer and completion. Submission and progression require the current question value and appropriate phase. The UI obtains the seed and maps controls to core operations. The core owns eligibility, question order, validation and the session summary.

The fixed seed in the development web build exercises the same core and gameplay interface. Owner playtesting still governs acceptance of these defaults.
