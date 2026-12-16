# Historical geography research

Status: M2 source review. The 2026 administrative asset contains no historical assignments. Classic supports combined, overlapping administrative and historical groups in the core. The player can currently select the official administrative areas.

| Source | Contribution | Review needed |
| --- | --- | --- |
| [Regione Autonoma della Sardegna, PPR historic and cultural sheets](https://www.isresardegna.it/documenti/1_274_20131029174249.pdf#page=5) | Descriptive sheets and map of historical regions. The work distinguishes historical regions from 35 broader cultural complexes. | Transcribe labels with page references and distinguish the two classifications. |
| [Regione Autonoma della Sardegna, PPR data dictionary](https://www.regione.sardegna.it/documenti/1_274_20131030205337.pdf#page=146) | AS03_A1 defines polygon perimeters based on the 2006 PPR, corrected to the regional limit, with region name and 1:25,000 acquisition scale. | Obtain the exact layer release and terms through the [regional geoportal](https://www.sardegnageoportale.it/accessoaidati/). Confirm lineage against the descriptive sheets before use. |
| [Regione Autonoma della Sardegna, Tavola 3](https://www.regione.sardegna.it/documenti/1_46_20051209180827.pdf) | The historic and cultural planning map shows concepts such as Sistema delle Baronie and Territorio della Nurra. | Use as contextual evidence. Thematic labels require interpretation before any comparison with AS03_A1. |

Proposed review dataset: version the taxonomy independently, with group ID, label, source locator and vintage. Record one sourced municipality/group assertion per row with a rationale and review status. As candidate evidence, intersect official municipality boundaries with PPR polygons in a common planar CRS, record coverage fractions and manual source notes for boundary crossings. Intersection is evidence only. A centroid, a small sliver or a majority-area calculation does not determine membership.

Two initial taxonomy questions have concrete source evidence:

- Barbagia can be offered as a family, as separate groupings, or both. The regional PPR map labels Barbagia di Ollolai, Barbagia di Belvì and Barbagia di Seulo separately. Any aggregate needs its own definition and can overlap approved subdivisions. [Regional PPR map](https://agenziaregionaleperillavoro.regione.sardegna.it/documenti/1_274_20131029134124.pdf#page=1)
- Campidano is a broader label on that PPR map. The regional cultural portal describes several distinct Campidano-named medieval curatorie in the Giudicato d'Arborea. Keep those documented medieval units separate from the modern landscape concept when reviewing names and possible overlaps. [SardegnaCultura, Giudicato d'Arborea](https://virtualarchaeology.sardegnacultura.it/index.php/it/siti-archeologici/eta-medievale/monreale/schede-di-dettaglio/494-il-giudicato-d-arborea)

## AS03_A1 availability

The PPR dictionary identifies a whole-region polygon class at 1:25,000, derived from the 2006 PPR and corrected against the regional boundary. This verifies the classification and documented lineage. The public [PPR package page](https://www.sardegnageoportale.it/index.php?c=14482&esp=1&n=10&na=1&s=40&tb=14401.&v=9&xsl=2420) links the [AssettoStoricoCulturale archive](https://webgis.regione.sardegna.it/scaricocartografiaETL/ppr/CDPPR/AssettoStoricoCulturale.zip). The ZIP downloaded successfully and SHA-256 was `7afaf83201dcc6972ff1d8648bb82e4a53f3eb6e5a15246d4070c15fd2b1eae7`. Its shapefiles cover distinct classes, including heritage assets, reclamation areas and historic saltworks. The inventory contains no AS03_A1 or historical-region shapefile.

The [active regional WFS capabilities](https://webgis2.regione.sardegna.it/geoserver/ows?service=WFS&version=1.1.0&request=GetCapabilities) listed 362 feature types, including PPR06 landscape and heritage layers. The AS03_A1 code and historical-region title were absent. The 2006 workspace URL in older guidance and the workspace URL from the national metadata entry for the PPR map-sheet grid returned HTTP 404. The [regional terms](https://www.sardegnageoportale.it/documentazione/notelegali/) apply CC BY 4.0 to regional datasets whose record declares no use restrictions. An exact AS03_A1 release and its dataset-level terms remain unverified. Ask the Geoportal for the vector layer, its metadata identifier, CRS, release date and use restrictions. The [regional map of historical regions](https://agenziaregionaleperillavoro.regione.sardegna.it/documenti/1_274_20131029134124.pdf) remains the review reference.

## Owner review

| Case | Sourced distinction | Review decision |
| --- | --- | --- |
| Barbagia | The regional map names Barbagia di Ollolai, di Belvì and di Seulo separately. | Review each subdivision first. Decide whether a parent group is useful and define its scope. |
| Campidano | The regional map includes the broad Campidano label. Medieval Campidano-named curatorie use a different classification. | Confirm candidate subdivisions and their sources before proposing any modern aliases or membership. |
| Municipalities crossing regions | A 2026 municipality can cross a 2006 perimeter. Intersection candidates await the exact vector layer. | Review each substantial crossing and every unexplained residual area. |
| Overlap | Multiple historical assertions can apply to one municipality. A layer overlap can also reflect geometry errors, hierarchy or distinct source vintages. | Record the reason independently for each approval and keep disputed cases pending. |
| Cultural complexes | The descriptive sheets distinguish historical regions from 35 broader complexes. | Keep these classifications and future IDs independent. |

Once the shapefile and its terms are verified, record its SHA-256 and preserve the original CRS. In a separate review workspace, reproject the layer and the unsimplified 2026 ISTAT Sardinia boundaries to EPSG:32632. Validate both layers, retain original source feature IDs, dissolve fragments with the same region ID, and intersect with municipal polygons. For each municipality and region export the intersection area, total municipal area, percentage and geometry component count. Record coverage gaps and overlapping claims using both the union of intersections and the sum of individual intersections. Keep slivers visible as flagged evidence. Export a review map showing both outlines, with separate highlights for split municipalities and overlap, and a table with source vintage, code, name, candidate group, fractions, rationale and review status. Keep any boundary corrections traceable in the review workspace.

The vector layer is required for measured overlaps, a derived map and municipality candidates. No crossing percentages or cultural memberships have been inferred from the source PDF. M2-14 requires owner approval of the taxonomy and individual disputed or overlapping memberships before runtime integration.
