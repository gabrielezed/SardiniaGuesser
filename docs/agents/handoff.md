# Development handoff

The expansion remains on `codex/gameplay-expansion` in [draft PR #3](https://github.com/gabrielezed/SardiniaGuesser/pull/3), stacked on [draft PR #2](https://github.com/gabrielezed/SardiniaGuesser/pull/2). Keep both open for owner review.

The 2026-12-16 owner decision specifies one conventional primary subregion per municipality and contemporary ISTAT footprints. All four modes run in ordinary builds. To revise a classification, edit [historical-sardinia-1.json](../../data/historical-sardinia-1.json), keep existing IDs stable, then run [the historical importer](../../data/README.md#reproduce-the-historical-partition). See the [geography specification](../specifications/historical-geography.md) for exceptions and evidence.

The Windows playtest executable is `.local/playtest/historical/windows/guesser-app.exe`. Run it with the copied app directory intact. The bundle was built and its executable hashed. Interactive native playtest is pending. Android device checks and APK builds were deferred. The official emulator previously reported acceleration status 6.

See [current state](current-state.md) for the build and headless checks and [expansion verification](gameplay-expansion-verification.md) for earlier prototype evidence.
