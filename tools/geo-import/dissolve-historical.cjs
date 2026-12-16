// Join stable municipality IDs to the ISTAT import and dissolve its shared arcs.
const fs = require("node:fs");
const mapshaper = require("mapshaper");

async function main() {
    const [assignmentsPath, atlasPath, municipalPath, outputPath] = process.argv.slice(2);
    const load = path => JSON.parse(fs.readFileSync(path, "utf8"));
    const { memberships, regions } = load(assignmentsPath);
    const atlas = load(atlasPath);
    const municipalities = new Map(atlas.municipalities.map(item => [item.istat_code, item.id]));
    const membershipsById = new Map(memberships.map(row => [row.municipality, row.region]));
    const names = new Map(regions.map(row => [row.id, row.name]));
    const boundaries = load(municipalPath);
    for (const feature of boundaries.features) {
        const municipality = municipalities.get(feature.properties.PRO_COM_T);
        const region = membershipsById.get(municipality);
        if (!names.has(region)) throw new Error(`Missing historical region for municipality ${municipality}`);
        feature.properties = { PRO_COM_T: String(region), COD_UTS: region, COMUNE: names.get(region) };
    }
    const files = await mapshaper.applyCommands(
        "-i municipalities.json -dissolve PRO_COM_T copy-fields=COD_UTS,COMUNE -o format=geojson regions.json",
        { "municipalities.json": boundaries },
    );
    fs.writeFileSync(outputPath, files["regions.json"]);
}

main().catch(error => {
    console.error(error);
    process.exitCode = 1;
});
