# Historical geography research

Status: candidate sources and review procedure. The 2026 administrative asset contains no historical assignments.

| Source | Contribution | Review needed |
| --- | --- | --- |
| [Regione Autonoma della Sardegna, PPR historic and cultural sheets](https://www.isresardegna.it/documenti/1_274_20131029174249.pdf#page=5) | Descriptive sheets and map of historical regions. The work distinguishes historical regions from 35 broader cultural complexes. | Transcribe labels with page references and distinguish the two classifications. |
| [Regione Autonoma della Sardegna, PPR data dictionary](https://www.regione.sardegna.it/documenti/1_274_20131030205337.pdf#page=146) | AS03_A1 defines polygon perimeters based on the 2006 PPR, corrected to the regional limit, with region name and 1:25,000 acquisition scale. | Obtain the exact layer release and terms through the [regional geoportal](https://www.sardegnageoportale.it/accessoaidati/). Confirm lineage against the descriptive sheets before use. |
| [Regione Autonoma della Sardegna, Tavola 3](https://www.regione.sardegna.it/documenti/1_46_20051209180827.pdf) | The historic and cultural planning map shows concepts such as Sistema delle Baronie and Territorio della Nurra. | Use as contextual evidence. Thematic labels require interpretation before any comparison with AS03_A1. |

Proposed review dataset: version the taxonomy independently, with group ID, label, source locator and vintage. Record one sourced municipality/group assertion per row with a rationale and review status. As candidate evidence, intersect official municipality boundaries with PPR polygons in a common planar CRS, record coverage fractions and manual source notes for boundary crossings. Intersection is evidence only. A centroid, a small sliver or a majority-area calculation does not determine membership.

Review the scope of broad names such as Barbagia and Campidano and their possible subdivision. Record municipalities crossing perimeters as separate unresolved assertions, since a modern boundary can cross a regional perimeter and contemporary usage can differ from a planning map. Multiple approved assertions can coexist. Owner review must approve the taxonomy, the interpretation of fragmented or split territories, and unresolved assignments before the production asset includes them.

