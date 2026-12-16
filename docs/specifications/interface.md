# Interface specification

## Owner direction

Use a white-dominant vector atlas, strong black boundaries and simple controls. Geographic proportions, legibility, keyboard and touch interactions are first-class. See the [original specification](../../PROJECT_VISION.md).

## M2 layout

The Italian start screen offers Classic, Historical, Subregions and Borders. The availability labels reflect the embedded data. Classic opens its area selector. Official ISTAT names, checkboxes, a whole-island shortcut and one start action sit beside an overview. In the question view, the detailed map centers the complete municipal bounds. A strong outline and amber fill distinguish the target. An inset marks its location on the whole island using the same SVG geometry. There is no camera animation.

The M1 preview allows up to 9× zoom. Classic uses 3.2× so that nearby coast and municipalities remain visible, especially for small targets. Large or multipart targets can use a wider view to fit their bounds. Narrow portrait places the map above the answer, and landscape places them side by side when width permits. These are provisional choices for owner playtesting.

The text field receives focus on a new question. Enter submits, and focus moves to the explicit progression button after evaluation. Repeated Enter keydown is suppressed. Submit and Next have separate hit areas. Standard Tab navigation, visible focus, native checkboxes and 44 CSS pixel controls support keyboard and touch. The correct name is exposed in the result only when needed. The input requests no autocomplete, autocorrection, autocapitalization or spellcheck.

The Android activity requests keyboard resize. The shared HTML declares Italian, resizable viewport behavior and edge insets. The layout uses dynamic viewport units for the playing map and scrollable content when space is limited. WebView support and keyboard behavior can vary. Third-party Android keyboards may still offer dictionary or learned-text suggestions despite the field attributes. Verify the input, confirm action, visible map and system insets in portrait and landscape on a physical device.

The M1 atlas preview and M0 synthetic form are available in builds with the explicit development fixture feature. They are outside the ordinary player navigation.

## Expansion playtest

Borders shows an amber starting municipality, a blue candidate, green discoveries and lavender revealed answers. Select municipalities on the SVG paths with mouse, touch or keyboard focus. A full-island toggle can locate outlying components. The map clips the focused view and uses the same SVG geometry for painting and hit testing. The distinct Subregions fixture map attenuates municipal outlines and draws independent region geometry with an optional centered view.