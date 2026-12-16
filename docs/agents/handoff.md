# Development handoff

The current baseline combines the [Classic milestone](https://github.com/gabrielezed/SardiniaGuesser/pull/2) and the [gameplay expansion](https://github.com/gabrielezed/SardiniaGuesser/pull/3).

The 2026-12-16 owner decision specifies one conventional primary subregion per municipality and contemporary ISTAT footprints. All four modes run in ordinary builds. To revise a classification, edit [historical-sardinia-1.json](../../data/historical-sardinia-1.json), keep existing IDs stable, then run [the historical importer](../../data/README.md#reproduce-the-historical-partition). See the [geography specification](../specifications/historical-geography.md) for exceptions and evidence.

The Windows playtest executable is `.local/playtest/historical/windows/guesser-app.exe`. Run it with the copied app directory intact. The bundle was built and its executable hashed. Interactive native playtest is pending. The signed Android ARM64 playtest APK for `efb9880` is `.local/playtest/historical/android-optimized/sardiniaguesser-arm64-v8a-optimized.apk` (14.91 MB, min API 24). See the [APK size audit](android-apk-size-audit.md) for reproduction and packaging evidence. Physical device playtest is pending.

See [current state](current-state.md) for the build and headless checks and [expansion verification](gameplay-expansion-verification.md) for earlier prototype evidence.
