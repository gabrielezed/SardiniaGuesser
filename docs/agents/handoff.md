# Development handoff

## RC2 physical acceptance · feature freeze

Use .local/playtest/m5/SardiniaGuesser-1.0.0-rc.2-arm64.apk. Export first, then update RC1 in place. Keep the unsigned AAB private. See [Play steps](../release.md) and [hashes](current-state.md).

- Check language, sound, existing Administrative records and no repeat guide. On separate clean profiles test Italian, English and unsupported locale, manual override and restart. Watch for a language flash.
- Repeat with three buttons and gestures. Cancel a partial swipe, then commit. Verify Home exits normally, About and reopened guide return to Settings, goals and mastery to Progress, Study setup to Study. Back first dismisses keyboard, file picker and confirmation.
- Try each quiz and review offline. Zoom, drag rapidly, answer, open confirmation, background and resume. Back cancels with feedback, score, streak, camera and question intact. Check time excludes the pause. Confirm abandonment and verify unchanged history.
- Finish a short game and return to setup. Try targeted practice from mastery and return there. Check rotation, safe areas, sound, backup and recovery across Windows and Android. Verify 16 KB hardware and release traffic before Play approval.

## RC1 archive

Use .local/playtest/m5/windows/SardiniaGuesser.exe or extract the ZIP. Keep the ARM64 APK and unsigned AAB separate. [Release notes and signing](../release.md) · [Evidence](current-state.md).

- Update M4 in place with the matching debug APK. Check records, language and sound. Verify first launch on a separate clean installation.
- In airplane mode play each mode, search in Study, review errors and check audio, focus, back, rotation, gesture bars, keyboard, rapid drags and resume timing.
- Export on Windows and restore on Android, then reverse. Cancel a preview and try corrupt JSON. Verify settings, goals and records, reopen and recover the previous profile. Keep external copies.
- Inspect launcher masks and themed icons. Check real 16 KB hardware, network behavior, permissions and native file dialogs. Rebuild Android from reviewed HEAD before production.
- Approve branding, author credit, privacy/contact, listing, dependency notices, code license and signing plan separately.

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
