# Interface specification

The four-mode start screen and game UI are in Italian. The map uses SVG, a white background, black outlines and functional feedback colors. Historical and Subregions show a short note explaining the conventional municipal aggregation.

Classic and Historical frame the union of the selected areas, including disconnected parts. Subregions frames the whole island and shows the dissolved region outlines without internal municipal lines. The named target has the same styling as every other eligible choice before the answer. Borders frames the origin and all its neighbours and marks the origin in yellow.

Eligible polygons use black outlines and white fills. Outside polygons use light grey with muted strokes and are excluded from pointer and keyboard selection. The island toggle preserves this distinction. Green indicates correct selections, red marks a mistake, and lavender with a dashed outline indicates a revealed solution.

Mouse and touch hit-test the SVG polygon interiors, including multipart geometry and holes. Keyboard users can move between map choices with Tab and activate with Enter or Space. A selection locks the map until the next or retry action. The layout puts the prompt above the map in narrow portrait and beside it in wider viewports.

The M1 atlas preview and M0 synthetic form remain available through the development fixture feature. Windows is the primary native acceptance platform. Android touch and insets need device playtesting.
