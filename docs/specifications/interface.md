# Interface specification

The five-mode start screen and game UI support Italian and English. The map uses SVG, a white background, black outlines and functional feedback colors. Historical and Subregions show a short note explaining the conventional municipal aggregation.

Administrative and Historical frame the union of the selected areas, including disconnected parts. Subregions frames the whole island and shows the dissolved region outlines without internal municipal lines. The named target has the same styling as every other eligible choice before the answer. Borders frames the origin and all its neighbours and marks the origin in yellow.

Eligible polygons use black outlines and white fills. Outside polygons use light grey with muted strokes and are excluded from pointer and keyboard selection. The island toggle preserves this distinction. Green indicates correct selections, red marks a mistake, and yellow with a dashed outline indicates a revealed solution.

Mouse and touch hit-test the SVG polygon interiors, including multipart geometry and holes. Keyboard users can move between map choices with Tab and activate with Enter or Space. A selection locks the map until the next or retry action. The layout puts the prompt above the map in narrow portrait and beside it in wider viewports.

The M1 atlas preview and M0 synthetic form remain available through the development fixture feature. Windows is the primary native acceptance platform. Android touch and insets need device playtesting.

## M3 playtest defaults

The compact mode rows open a common setup screen. Historical methodology appears there and in settings. Gameplay reserves space for the prompt, score, streak, camera and feedback. The dynamic viewport uses safe areas and Android requests system window fitting on the native content view. Setup and records remain scrollable.

Zoom and pan transform the SVG group without changing the polygon paths. The wheel and two-pointer gestures zoom around the pointer or midpoint. Six pixels of movement, a second pointer or a cancelled contact suppresses tap selection. Reset restores the current frame. Whole-island and local framing preserve eligibility. Text accompanies feedback, and both reduced motion and the player preference suppress animations.

The in-process Web Audio synthesizer uses short oscillator envelopes after user activation. Control, answer, completion and record events trigger distinct tones. Record sound replaces ordinary completion. Failure leaves the visual interaction available. Sound defaults to 45% and optional transitions start enabled.

## M5 navigation and storage

Android uses the existing AndroidX Activity dispatcher with one lifecycle callback enabled off Home. [Predictive Back](https://developer.android.com/guide/navigation/custom-back/predictive-back-gesture) commits invoke the same controls as the arrow. Android owns the Home exit animation. Internal pages have no custom gesture animation. Dismiss overlays before changing pages. Setup returns to its source, results and confirmed exits return to setup or direct mastery practice’s source. A manually opened guide returns to Settings.

The modal pauses active time and keeps the game mounted. Back, Escape or Continue dismiss it. Only explicit abandonment discards the active run. Completed games remain in history. Historical comes first. Administrative keeps the serialized Classic key.

A missing profile opens a single skippable guide. Existing profiles enter Home directly. Both exits save tutorial_seen without recording answers. Settings reopens the guide and links to About with the embedded privacy draft. Storage uses the existing schema 1 ledger. The export envelope adds exported_at in UTC and dataset. Accept bare M3/M4 profiles and current envelopes up to 8 MiB. Require the current atlas and rules, unique session IDs, legal scopes, valid targets and complete non-review pools. Reviews may be subsets.

After explicit confirmation, check origin storage for conflicts, write the prior profile to sardiniaguesser.player.previous, then replace the main entry. Failure leaves the active profile in place. Recovery uses the same preview. Quota must accommodate both profiles. Reset clears the recovery slot. Platform pickers and storage live in the app. Validation and record derivation live in core.

## M4 atlas and localization

Study and My Sardinia share the SVG gesture handler, camera, territory cards and local lookup. The province layer removes paired municipal edges on the embedded millimetre grid once per process. Other layers borrow existing paths. Label candidates must lie inside a polygon and have room on screen. Zoom to reveal more names. Search and cards work independently of label visibility.

The browser or WebView supplies navigator.language when there is no explicit choice. Unrecognised languages fall back to Italian. Settings stores the language code in the existing local profile. Keep geographic names as supplied.

To add a locale, extend the typed catalog macro and each keyed row in `crates/guesser-app/src/catalog.rs`. Preserve the `{0}` placeholder. Update language selection, number, date, percentage and plural rules in `i18n.rs`, the shell language and the settings selector. Extend the catalog test and the Firefox `-Learning` language loop. No runtime network requests or language-specific IDs are needed.
