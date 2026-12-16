# Geographic assets and provenance

The Sardinian administrative snapshot is dated 2026-01-01. Use the [source manifest](istat-2026-sources.json) for the exact archive URLs, download and reference dates, publisher, filenames, original CRS and SHA-256 digests. The two boundary archives supply the municipality layers. The separate ISTAT code ZIP provides official names, administrative membership and 2025-to-2026 code correspondence. See the [boundary publication](https://www.istat.it/notizia/confini-delle-unita-amministrative-a-fini-statistici-al-1-gennaio-2018-2/) and [codes publication](https://www.istat.it/classificazione/codici-dei-comuni-delle-province-e-delle-regioni/).

ISTAT's [legal notice](https://www.istat.it/note-legali/) and [boundary documentation](https://www.istat.it/wp-content/uploads/2024/04/Descrizione-dati-Confini-unita-amministrative-fini-statistici.pdf) identify CC BY 4.0. ISTAT's [open data terms](https://www.istat.it/dati/open-data/) also cover the codes publication. The license permits redistribution and adaptations, including commercial use, with attribution, a license link, disclosure of changes and no additional restrictions. Preserve the following attribution with the data.

> Source: Istituto nazionale di statistica (Istat), administrative boundaries and territorial codes, 1 January 2026, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Adapted for SardiniaGuesser by extracting Sardinia, joining official codes and names, encoding the outlines as SVG paths, and deriving shared-boundary adjacency from the unsimplified boundaries.

Raw archives, spreadsheets and intermediates belong under ignored local storage. The data license covers these geographic assets. Project code licensing remains an owner decision.

## Reproduce the runtime atlas

Use PowerShell 7 from a clean checkout with the pinned Rust toolchain, Node 26.13.0 and npm 11.20.0. Mapshaper 0.8.23 and its dependency tree come from the checked-in npm lockfile. The script pulls the three official archives into `data/raw/`, verifies their SHA-256 before extraction, and puts comparison files in `.local/geography/`.

~~~powershell
pwsh -NoProfile -File tools/Import-Geography.ps1
pwsh -NoProfile -File tools/Import-Geography.ps1 -Profile general -Output .local/reproduced-atlas.json
Get-FileHash data/runtime/sardinia-2026.json,.local/reproduced-atlas.json
cargo test --locked -p guesser-core -p geo-import
~~~

Both variants start in metric UTM zone 32N. Mapshaper filters region 20 across the entire municipal mosaic. For the detailed comparison it applies shared-arc Douglas–Peucker simplification at 5 m with intersection repair. The generalized variant uses the official ISTAT generalized layer without another simplification pass. The local GeoJSON-shaped intermediate retains projected coordinates and is outside RFC 7946. Rust compares ring counts and shared-edge adjacency to the unsimplified reference, verifies polygon validity and absence of municipal interior overlaps, checks each code, label and group against the official table, and encodes SVG geometry and bounds in stable ID order.

| Profile | Municipalities | Polygons | Interior rings | Vertices excluding closure | Runtime JSON bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Generalized (embedded) | 377 | 584 | 0 | 47,230 | 963,525 |
| Detailed (5 m) | 377 | 584 | 0 | 164,925 | 2,863,780 |
| Unsimplified reference | 377 | 584 | 0 | 506,452 | — |

Schema 2 includes all 1,062 shared-edge neighbour pairs from the unsimplified reference. Both rendering profiles preserve the same pair set. The generalized JSON SHA-256 is `3396ff9c80dfb76fcbfeeed6005b398ebdab786180908383cb10b768b229fe90`. A 15 m experiment dropped one component of Cuglieri and was excluded. The [visual verification](../docs/agents/m1-verification.md) describes the two remaining profiles. A comparison build is generated with `-Profile detailed -Output .local/sardinia-detailed.json`; ordinary application builds use the asset already checked in.

## Reproduce the historical partition

The [versioned classification](historical-sardinia-1.json) contains the independent region registry and the primary memberships keyed by stable municipality IDs. The [methodology and sources](../docs/specifications/historical-geography.md) document conventional and disputed choices. Edit the classification and rebuild the derived runtime asset whenever membership changes.

Run the regular ISTAT importer once to create `.local/geography/general.json` and install the pinned local npm dependencies. Then regenerate or compare the historical asset:

~~~powershell
pwsh -NoProfile -File tools/Import-Historical.ps1
pwsh -NoProfile -File tools/Import-Historical.ps1 -Output .local/geography/historical-reproduced.json
Get-FileHash data/runtime/historical-sardinia-2026.json,.local/geography/historical-reproduced.json
~~~

Mapshaper 0.8.23 dissolves by region ID without further simplification. The Rust importer requires the input polygons to reproduce the municipal atlas SVG and the dissolved boundaries to match all uncancelled edges from the assigned municipalities. It encodes the output with the same SVG projection, scale and bounds as the ISTAT atlas.

Version `sardinia-historical-1.0.0` contains 42 regions covering 377 municipalities, represented by 227 polygon components and 22,000 vertices excluding closure. The generated JSON SHA-256 is `c66de46dc3e191444c1d1ff34c2f2b89197976c92a5d0b53b1fe18ed5785b19a`. The classification source SHA-256 is `c16820144048ffd4149cd3fd3d99aeedc86ae9635bc11d551843a6b82a0df3be`.

> Source: Istituto nazionale di statistica (Istat), administrative boundaries, 1 January 2026, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Adapted for SardiniaGuesser by classifying whole municipalities, dissolving internal boundaries and encoding the resulting outlines as SVG paths. No third-party historical vector is distributed.
