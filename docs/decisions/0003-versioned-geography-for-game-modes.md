# ADR 0003 — Versioned geography for game modes

**Status**: Accepted for the M2 expansion.

The ISTAT atlas supplies the geographic identity and rendering of municipalities. Borders additionally needs shared-edge topology, while the historical modes need a classification that can disagree with administrative boundaries and change on its own schedule.

The ISTAT schema now stores ordered, canonical pairs of stable municipality IDs. The importer takes the pair set from the unsimplified official detail profile and requires both rendering profiles to preserve that set. A schema 1 atlas still loads with adjacency unavailable. A schema 2 atlas requires explicit validated adjacency. Borders creates an undirected lookup index for its sessions.

Historical geography has its own version and stable region IDs. Region identity and hierarchy, municipality membership assertions, and rendered geometry are separate records. Proposed and approved records can coexist and membership never follows implicitly from geometry. The playtest reviews candidate geometry and intersections outside the product. Review status and license verification are required before historical material is bundled.

Classic and Historical share the same municipality session. Classic, Historical and Subregions compare selected geographic IDs. Subregions reuse the Classic result and summary types. Borders owns selection, retry, discovery and reveal in a dedicated state machine. All four modes keep their geographic rendering and platform behavior at the app edge.
