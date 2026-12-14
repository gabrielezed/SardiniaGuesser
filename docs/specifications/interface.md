# Interface specification

Status: visual direction approved; layout details proposed.

## Visual direction

A minimal vector-atlas aesthetic: white-dominant surface, strong black borders, restrained typography and no unnecessary visual decoration. SVG is the proposed implementation. Preserve geographic proportions and use sufficient contrast. Color must not be the only indication of the target or answer state.

## Proposed screens

- Scope selection: administrative and historical groupings, multi-selection, clear start action.
- Classic question: map with distinguishable target municipality, contextual Sardinian geometry, typed-answer field and submission action. Keep input and question context usable when the Android keyboard opens.

Scoring, progress indicators, skipping and answer feedback depend on product decisions. Do not add them as established requirements.

## Interaction and validation

Responsive portrait and desktop layouts; no horizontal page overflow; touch-friendly controls; accessible labels; keyboard navigation and visible focus; Enter submission where appropriate. Avoid clipping under system insets and keyboard, respect text scaling. Preserve readable map geometry without stretching. Camera zoom, extent and animation remain proposals requiring visual review.

M0 may show only an explicitly labeled synthetic SVG fixture and one text-input interaction. No fabricated municipality shapes should be presented as real geography. M0 is not a production screen design approval.
