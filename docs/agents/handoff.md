# Development handoff

## M4

Stacked on PR #4 at `cddd290`. See [verification](current-state.md) and [learning rules](../specifications/gameplay.md#m4-learning-rules). Keep the M3 base until integration.

- Windows — keep `.local/playtest/m4/windows/guesser-app.exe` with its assets.
- Android — install `.local/playtest/m4/SardiniaGuesser-M4-arm64-v8a.apk` over M3 without clearing data. Check history, audio preferences and existing records before playing.
- Firefox — `.local/playtest/m4/screens/phone-{study,mastery,goals}-{it,en}.png` use a synthetic M3 ledger in isolated browser storage.

Change language, reopen and check settings. Search for Cagliari, inspect a neighbour and open Borders from Romangia. Confirm that Study alone leaves progress intact. Try reviewing misses in the historical aggregate view. Compare the independent subregion map. Check screen rotation, pinch, small targets, keyboard clearance, reduced motion and sound on real hardware.

## M3 archive

M3 starts at main `0564d13`. The playtest code is `2b01f13` on `feat/m3-player-experience`. See [current state](current-state.md) for hashes and verification. Keep the existing [geography](../specifications/historical-geography.md) and adjacency assets intact.

- Windows — run `.local/playtest/m3/windows/guesser-app.exe` with its assets directory.
- Android — `.local/playtest/m3/SardiniaGuesser-M3-arm64-v8a.apk` uses the existing debug signing workflow with optimized Rust. Preserve application data when updating.
- Firefox reference images — `.local/playtest/m3/screens/phone-{menu,game,records}.png`.

Try Storica with Romangia for a two-target game. Miss one, finish, review, then reopen and verify the standard record. In Confini choose multiple historical areas and retry a neighbour. Test pinch, drag and rotation with gesture and three-button navigation. Check the active clock across backgrounding and whether the audio is comfortable. Physical Android and interactive Windows acceptance are still open.

Profiles are local to the app/browser origin. Preserve unreadable or newer JSON. Bump the scoring revision before incompatible rule changes. See [gameplay](../specifications/gameplay.md) for the experimental defaults.
