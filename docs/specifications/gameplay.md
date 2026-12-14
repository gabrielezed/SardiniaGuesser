# Gameplay — Classic mode

Status: owner requirements plus proposed contracts; no implementation.

## Required behavior

The player selects one or more Sardinian provinces or metropolitan cities, or smaller historical areas. The game chooses a municipality at random from the selected geographic scope, centers it in the Sardinian map and asks the player to type its name. Play then progresses to another municipality.

## Proposed domain contract

- A selection is a set of grouping identifiers; the eligible municipality set is their union, without duplicate weighting.
- An empty selection prevents starting a session and yields an actionable message.
- Core owns session state, eligible IDs, current question and answer evaluation. It accepts a seed or injected randomness for deterministic verification.
- UI renders a snapshot, accepts input and calls core operations. It does not choose answers or derive game rules independently.
- The answer field accepts ordinary Unicode text. Case, whitespace, diacritics, punctuation and aliases require an explicit acceptance policy. A prototype may use documented conservative normalization.

## Open decisions

Session length, repeats, sampling strategy beyond random selection, retries, incorrect-answer behavior, skip, hints, scoring, feedback timing and alias acceptance. Do not treat any prototype implementation as an approved answer to these questions.

## Acceptance (future milestone)

Demonstrate scope selection, geographically accurate centered highlighting, text entry on PC and Android, correct evaluation under an approved policy and transition to another eligible municipality. Include deterministic headless tests and separate visual/device evidence.
