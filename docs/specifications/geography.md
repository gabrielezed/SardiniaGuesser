# Geographic data contract

The administrative dataset uses the official ISTAT Sardinia snapshot for 1 January 2026. It joins the municipality boundary layer and the official code crosswalk on the six-digit municipality code and checks the name and three-digit `COD_UTS` membership. That last field carries codes such as 312 and 318 for metropolitan cities. The [data manifest and reproduction steps](../../data/README.md) identify sources, license and resolution profiles.

## Identity and groups

The checked-in [ID registry](../../data/istat-2026-ids.json) binds the 2026 ISTAT codes to opaque positive integers in separate municipality and group namespaces. Initial numbers were allocated once in source-code order. The registry is an input to future imports. Carry an ID forward based on documented administrative continuity, including official recoding crosswalks. Allocate a new unused ID for new entities, record predecessors for splits or mergers during vintage review, and retire IDs without recycling them. Code changes, renames and reordering never trigger automatic ID allocation.

Each municipality has exactly one administrative group. Historical gameplay has a separate versioned partition with one primary subregion per municipality. Group queries return selected memberships without repetitions. The runtime dataset has schema and reference versions, provenance, municipal names and vintage-specific codes, attributes of geographic groups, projected and SVG bounds, and a compound SVG path per municipality.

See the [historical geography specification](historical-geography.md) for the partition, source references and dissolve method.

## Geometry and preview

The projected CRS is WGS 84 / UTM zone 32N (EPSG:32632), supplied in metres by ISTAT. SVG coordinates use the west and north extent as origin, retain the same scale on both axes, invert northing and express positions in kilometres at millimetre precision. Compound paths use even-odd filling to preserve interior rings. ISTAT has no interior rings in these municipality layers for Sardinia. Importer tests exercise a synthetic hole.

The preview highlights an administrative area and scopes the municipality control to that area. Selections keep regional context visible, distinguish the target by fill and stroke weight, and draw it last. The SVG component has no municipality labels. The prototype camera adds a 2.5% region-height margin per side, centers the municipality's complete bounds, and uses a view of 1.45 times its bounds along the limiting axis, capped between 1× and 9× of the full view. The camera can show white space beyond the regional extent. Reset restores the full map and clears selections. The camera remains a reversible preview choice.

## Shared-boundary topology

Schema 2 adds an undirected graph as sorted pairs `[lower_id, higher_id]`. Each endpoint is an existing stable municipality ID. Schema 1 loads without adjacency. Export starts from the unsimplified ISTAT detailed layer and requires the general and detailed rendering profiles to match it exactly. A shared, oppositely traversed segment with positive length contributes one edge per pair. Shared points and nearby separated footprints contribute no edge. Rings from all components are included. The observed graph contains 1,062 pairs, with La Maddalena and Carloforte as its only isolated municipalities.