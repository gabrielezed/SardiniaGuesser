# Geographic data contract

Status: proposed implementation contract. No production dataset imported.

Use ISTAT official administrative boundaries and municipality metadata from a consistent dated snapshot. Evaluate the 2026 administrative configuration and verify the actual released files before selecting a vintage. The reference date is a data decision, not a hardcoded assumption. See https://www.istat.it/ and locate the official administrative boundaries and municipality codes pages.

## Logical model

- Municipality: stable internal ID, canonical name, source code and source vintage, optional approved aliases, geometry and bounds.
- Geographic group: stable ID, display name, kind (province, metropolitan city or historical area), member municipality IDs and provenance.
- Dataset: schema version, source version, license and transform provenance. Preserve mapping of changing ISTAT codes where needed; never derive persistent identity from a name or list position.

Historical regions may overlap or have contested membership. Use curated sourced definitions, document unresolved memberships and seek owner review. Do not infer membership from names or generate geography with a language model.

## Proposed offline pipeline

Download official source, record URL/vintage/license/checksum, filter Sardinia, project in a suitable documented CRS, simplify shared boundaries topologically, export GeoJSON, generate deterministic SVG paths and compact metadata. Mapshaper is a candidate build-time tool; a small Rust importer can validate and generate assets. Preserve multipolygons, islands, holes, relative scale, coordinate orientation and shared edges. Do not require GIS tooling at runtime or for ordinary app builds.

Validate counts against the selected authoritative vintage, unique IDs, references, non-empty geometry, finite bounds, polygon topology and deterministic generated output. Inspect samples of coastline, islands and small municipalities visually. Do not assume geographic centroid lies inside a polygon. Document the camera framing algorithm separately.
