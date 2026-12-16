# Development handoff

The active branch is `feat/m2-classic-mode`. It starts at the M1 merge commit `96cf0c6`. See the [active gates](../roadmap/active-milestone.md), [M1 evidence](m1-verification.md), [M2 verification and artifact digests](m2-verification.md) and [geographic import guide](../../data/README.md).

Classic uses the official administrative dataset and reversible defaults. The core accepts overlapping historical groups, demonstrated with synthetic memberships. See the [owner source review](../specifications/historical-geography.md) for AS03_A1 availability, the missing release metadata and the acceptance gate for actual historical assignments.

Android emulator acceleration still reports status 6 and ADB listed no devices. The Android runtime and Windows visual gates of M0 remain open. M2 needs owner native playtesting before merge. The code license remains an owner decision.

The owner playtest package is in the ignored `.local/playtest/m2/` directory. The code used for those binaries is recorded in its manifest. Keep the M2 pull request open for owner review before merging.
