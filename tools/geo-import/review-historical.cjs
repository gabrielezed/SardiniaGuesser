// Generate a private review atlas from planar source geometry and official ISTAT input.
const fs = require("node:fs/promises");
const path = require("node:path");
const mapshaper = require("mapshaper");

const [referenceFile, historicalFile, runtimeFile, output] = process.argv.slice(2);
if (!output || !path.resolve(output).startsWith(path.resolve(".local") + path.sep)) {
    throw new Error("Usage: node tools/geo-import/review-historical.cjs <ISTAT EPSG:32632 GeoJSON> <Mori EPSG:32632 GeoJSON> <runtime atlas> <.local/output>");
}

const collection = features => ({ type: "FeatureCollection", features });
const byName = (a, b) => a.localeCompare(b, "it");
const json = value => JSON.stringify(value, null, 2) + "\n";

// The 2018 regional planning report p. 6 and the Comune di Ossi describe different scopes.
const comparisons = [
    {
        name: "Coros",
        source: "Regione Sardegna, P.S.T. Anglona–Coros, p. 6",
        url: "https://www.regione.sardegna.it/documenti/1_73_20180419152514.pdf#page=6",
        note: "Elenco del documento di pianificazione. La geometria mostrata è l'impronta dei comuni ISTAT 2026.",
        municipalities: ["Cargeghe", "Codrongianos", "Florinas", "Ittiri", "Muros", "Olmedo", "Ossi", "Ploaghe", "Putifigari", "Tissi", "Uri", "Usini"],
    },
    {
        name: "Coros-Figulinas",
        source: "Comune di Ossi, Coros Figulinas",
        url: "https://www.comune.ossi.ss.it/it/page/coros-figulinas",
        note: "Raggruppamento combinato del Comune di Ossi. La geometria mostrata è l'impronta dei comuni ISTAT 2026.",
        municipalities: ["Usini", "Uri", "Tissi", "Ossi", "Codrongianos", "Romana", "Osilo", "Putifigari"],
    },
    {
        name: "Figulinas",
        source: "SIUSA, Comune di Florinas",
        url: "https://siusa-archivi.cultura.gov.it/cgi-bin/siusa/pagina.pl?Chiave=36719&RicDimF=2&RicProgetto=reg-sar&TipoPag=prodente",
        note: "La fonte documenta la villa medievale di Florinas nella curatoria di Figulina. I confini e le appartenenze dei comuni moderni restano da verificare.",
        municipalities: [],
    },
];

async function intersect(reference, feature) {
    const files = await mapshaper.applyCommands([
        "-i", "municipalities.json", "-each", "TOTAL=$.area",
        "-clip", "region.json", "-each", "PART=$.area",
        "-drop", "geometry", "-o", "format=json", "result.json",
    ], { "municipalities.json": reference, "region.json": collection([feature]) });
    return JSON.parse(files["result.json"]).filter(row => row.PART > 0).map(row => ({
        code: row.PRO_COM_T,
        name: row.COMUNE,
        area_m2: row.PART,
        municipality_m2: row.TOTAL,
        percent: row.PART / row.TOTAL * 100,
    })).sort((a, b) => b.percent - a.percent || byName(a.name, b.name));
}

function renderGeometry(geometry, origin) {
    const polygons = geometry.type === "Polygon" ? [geometry.coordinates] : geometry.coordinates;
    const points = polygons.flat(2);
    const x = value => +((value - origin.min_x) / 1000).toFixed(3);
    const y = value => +((origin.max_y - value) / 1000).toFixed(3);
    const rings = polygons.flat();
    const d = rings.map(ring => "M" + ring.map(([a, b]) => x(a) + " " + y(b)).join("L") + "z").join("");
    const [west, south, east, north] = points.reduce(([w, s, e, n], [a, b]) =>
        [Math.min(w, a), Math.min(s, b), Math.max(e, a), Math.max(n, b)], [Infinity, Infinity, -Infinity, -Infinity]);
    return { d, label: [x((west + east) / 2), y((south + north) / 2)] };
}

async function main() {
    const [reference, source, runtime] = await Promise.all(
        [referenceFile, historicalFile, runtimeFile].map(async file => JSON.parse(await fs.readFile(file, "utf8"))),
    );
    if (source.features.length !== 35 || runtime.provenance.projected_crs !== "EPSG:32632") {
        throw new Error("Expected the 35-feature Mori comparison and the projected ISTAT atlas");
    }
    const regions = [];
    for (const feature of source.features) {
        const name = feature.properties.REGSTOR;
        const overlaps = await intersect(reference, feature);
        regions.push({
            name,
            sourceMunicipalityCount: feature.properties.NUMCOMUNI,
            ...renderGeometry(feature.geometry, runtime.projected_bounds),
            overlaps,
        });
        console.log(name + " " + overlaps.length);
    }
    regions.sort((a, b) => byName(a.name, b.name));
    const municipalities = runtime.municipalities.map(item => ({
        code: item.istat_code,
        name: item.name,
        d: item.geometry.svg_path,
        label: [
            (item.geometry.render_bounds.min_x + item.geometry.render_bounds.max_x) / 2,
            (item.geometry.render_bounds.min_y + item.geometry.render_bounds.max_y) / 2,
        ],
    }));
    const officialNames = new Set(municipalities.map(item => item.name));
    for (const comparison of comparisons) {
        for (const name of comparison.municipalities) {
            if (!officialNames.has(name)) throw new Error("Unresolved comparison municipality: " + name);
        }
    }
    const rowsByCode = new Map(municipalities.map(item => [item.code, []]));
    for (const region of regions) {
        for (const row of region.overlaps) {
            rowsByCode.get(row.code).push({ region: region.name, percent: row.percent });
        }
    }
    const splits = municipalities.map(item => {
        const rows = rowsByCode.get(item.code);
        return {
            code: item.code,
            name: item.name,
            intersections: rows.sort((a, b) => b.percent - a.percent),
            summed_percent: rows.reduce((total, row) => total + row.percent, 0),
        };
    });
    const data = { provenance: "GeoNue training archive – 35 Mori-labelled polygons, reprojected in 2010; ISTAT 2026. Local candidate evidence.",
        regions, comparisons, splits };
    const template = await fs.readFile(path.join(__dirname, "review-historical.html"), "utf8");
    // Prevent any source name from closing the embedded JSON script element.
    const embedded = JSON.stringify({ ...data, municipalities }).replace(/</g, "\\u003c");
    await fs.mkdir(output, { recursive: true });
    await fs.writeFile(path.join(output, "atlas.html"), template.replace("/* ATLAS_DATA */", () => embedded));
    await fs.writeFile(path.join(output, "review.json"), json({
        ...data,
        regions: regions.map(({ d, ...region }) => region),
    }));
    await fs.writeFile(path.join(output, "overlaps.csv"),
        "region,istat_code,municipality,intersection_m2,municipality_m2,percent\n" +
        regions.flatMap(region => region.overlaps.map(row => [
            region.name, row.code, row.name, row.area_m2, row.municipality_m2, row.percent,
        ].map(value => '"' + String(value).replaceAll('"', '""') + '"').join(","))).join("\n") + "\n");
}

main().catch(error => {
    console.error(error);
    process.exitCode = 1;
});
