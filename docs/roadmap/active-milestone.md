# M1 — Geographic foundation

The active scope is the offline Sardinian administrative atlas. [M0 evidence and open runtime gates](m0-technical-feasibility.md) are retained separately. The owner authorized M1 to proceed independently. M2 requires an explicit next milestone decision.

| Gate | Required evidence | Status |
| --- | --- | --- |
| M1-01 | Verified official geographic sources | PASS — ISTAT boundary layers and code table, 1 January 2026 |
| M1-02 | Documented licensing, provenance and vintage | PASS — CC BY 4.0, URLs and verified source hashes in the [data manifest](../../data/README.md) |
| M1-03 | Reproducible geographic import | PASS — pinned Mapshaper and Rust validation, byte reproduction recorded |
| M1-04 | Complete municipality dataset validated | PASS — 377 municipalities, 584 polygons, 1,062 shared-edge neighbour pairs |
| M1-05 | Verified administrative groups | PASS — six provinces and two metropolitan cities |
| M1-06 | Historical group model and sourced research | PASS — overlap model and [review proposal](../specifications/historical-geography.md); definitive taxonomy and assignments remain open |
| M1-07 | Actual SVG atlas rendered | PASS locally — [verification record](../agents/m1-verification.md) |
| M1-08 | Municipality highlighting and centering | PASS locally — [verification record](../agents/m1-verification.md) |
| M1-09 | Automatic geographic and headless tests | PASS locally — [verification record](../agents/m1-verification.md) |
| M1-10 | Windows, web and both Android builds | PASS locally — [verification record](../agents/m1-verification.md) |
| M1-11 | Documentation and Git continuity | PASS — [handoff](../agents/handoff.md) and [draft PR #1](https://github.com/gabrielezed/SardiniaGuesser/pull/1) |
