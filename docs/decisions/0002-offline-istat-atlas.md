# ADR 0002 — Offline ISTAT administrative atlas

Status: accepted for M1.

## Context

The 2026 codes took effect after a reorganization and full recoding of Sardinia. Windows, web and Android need consistent offline boundaries and stable identities across source revisions.

## Decision

Use the matched 1 January 2026 ISTAT boundaries and code crosswalk. Keep the supplied metric UTM projection, explicit per-vintage ID mapping and a validated compound SVG path per municipality. Generate a single compact JSON asset and embed it at compile time. Asset metadata and runtime queries live in pure Rust. Node and Mapshaper handle shared topology in the separate import process, with Rust checking polygons, administrative references and projected extents. Use the ISTAT generalized layer for the default and preserve the 5 m detailed profile for comparison.

## Consequences

The application can render and query local data with no map downloads or GIS tooling. Geometry is duplicated at shared edges in SVG, while the import compares shared-edge neighbours against the detailed reference and checks for interior overlaps. Future vintages must review administrative identity and record exact input digests before asset generation. Historical classifications have their own review and can overlap administrative boundaries and one another.
