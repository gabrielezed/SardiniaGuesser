# M2 — Classic mode

Owner-authorized administrative Classic implementation and playtest. [M1](m1-geographic-foundation.md) is integrated. [M0 native gates](m0-technical-feasibility.md) remain open. The [gameplay defaults](../specifications/gameplay.md) are provisional.

| Gate | Required evidence | Status |
| --- | --- | --- |
| M2-01 | Administrative scope selection | PASS — eight official areas, all Sardinia, multiple groups and disabled start for an empty scope |
| M2-02 | Deterministic and valid question selection | PASS — seeded scope-union simulation over 377 municipalities |
| M2-03 | Complete Classic session state machine | PASS — guarded transitions, double-submission and stale-question tests |
| M2-04 | Geographic highlighting and camera integration | PASS in app camera tests and headless rendering |
| M2-05 | Typed-answer validation | PASS — real ISTAT names, NFC, case, spacing and apostrophe coverage |
| M2-06 | Correct and incorrect answer feedback | PASS in core and headless gameplay |
| M2-07 | Question progression and session completion | PASS — keyboard progression in the browser, completion and restart in the core |
| M2-08 | Responsive desktop and Android-oriented interface | PASS for web viewport layout. Native keyboard and insets remain open in M2-15 |
| M2-09 | Core and headless gameplay tests | PASS locally |
| M2-10 | Windows, web and Android builds | PASS — Windows, web and separate signed debug packages for both Android ABIs |
| M2-11 | Historical group compatibility and sourced review proposal | PASS for synthetic overlap compatibility and sourced taxonomy research. The owner later adopted a conventional partition in the active expansion. |
| M2-12 | Local owner playtest package | PASS — complete Windows output, both APKs, reviewed screenshots, instructions and verified manifest |
| M2-13 | Documentation and Git continuity | PASS — archived M1, updated contracts, verification evidence and focused commits |
| M2-14 | Conventional historical groups integrated into gameplay | PASS in the [active expansion](active-milestone.md) with municipal aggregation |
| M2-15 | Native owner playtest and visual acceptance | NOT RUN — Windows owner session and physical Android pending. Android emulator acceleration BLOCKED |

See the [M2 verification record](../agents/m2-verification.md) and [handoff](../agents/handoff.md).
