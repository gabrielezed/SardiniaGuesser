# Development handoff

The expansion remains on `codex/gameplay-expansion` in [draft PR #3](https://github.com/gabrielezed/SardiniaGuesser/pull/3), stacked on draft PR #2 at `5e443a0`. Keep both open for owner review.

The owner switched the game to named-target map selection after the first playtest. Classic and Borders are playable in ordinary builds. Historical and Subregions use the existing labeled fixtures via `?dev=historical` and `?dev=subregions` in a `web,dev-fixtures` build. Production historical data remains a separate gate. The candidate review atlas is still at `.local/geography/historical/review/atlas.html`.

Next Windows playtest executable is `.local/playtest/map-selection/windows/guesser-app.exe`. Run it with the copied app directory intact. The new Windows binary awaits owner playtest. This iteration deferred APK builds and Android device testing. The official emulator reported acceleration status 6. BlueStacks and LDPlayer were removed through their registered vendor uninstallers. Windows uninstall records confirm both are absent and the Android SDK, NDK, JDK, ADB and official emulator remain available.

See [current state](current-state.md) for recent checks and [expansion verification](gameplay-expansion-verification.md) for the earlier typed-answer prototype evidence.
