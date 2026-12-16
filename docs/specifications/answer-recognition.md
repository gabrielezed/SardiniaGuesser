# Answer recognition

Unicode lowercase and NFC are applied after removing Unicode whitespace and straight, right-curly and modifier-letter apostrophes. Accents and other punctuation remain significant. Canonical display names are preserved. Normalized names and approved aliases must be unambiguous in the full vocabulary for a mode. Separator-only input leaves the question open.

General typo recognition is an M2E experiment requiring owner approval. Damerau–Levenshtein counts insertion, deletion, substitution and adjacent transposition. An evaluation should compare full vocabulary candidates, reject exact matches for another entity and reject ties or poor separation. Short names need stricter evidence. Evaluate corrections on realistic typing samples, with explicit Pula/Tula and Ulassai/Ussassai negatives. Record acceptance and rejection rates before proposing thresholds. [Damerau, 1964](https://doi.org/10.1145/363958.363994).
