"""Run from root with shapely 2.2.0, resvg-py 0.5.0 and Pillow 13."""
import io
import json
import re
from pathlib import Path
import shapely as geo
from resvg_py import svg_to_bytes
from PIL import Image

out = Path("branding")
out.mkdir(exist_ok=True)
atlas = json.loads(Path("data/runtime/historical-sardinia-2026.json").read_text("utf8"))


def shape(path):
    polys = []
    for part in path.split("M")[1:]:
        numbers = iter(map(float, re.findall(r"-?[\d.]+", part)))
        x = y = 0
        points = []
        for dx, dy in zip(numbers, numbers):
            x += dx
            y += dy
            points.append((x, y))
        polys.append(geo.Polygon(points).buffer(0))
    return geo.union_all(polys)


regions = {r["region"]: shape(r["geometry"]["svg_path"]) for r in atlas["geometries"]}
island = geo.union_all(list(regions.values()), grid_size=.000001)


def path(area):
    return "".join("M" + " ".join(f"{x:.1f},{y:.1f}" for x, y in p.simplify(2.4).exterior.coords) + "Z"
                   for p in geo.get_parts(area) if p.area > 80)


def svg(size, ids=(17,), adaptive=False, mono=False):
    base = "" if adaptive else '<rect width="320" height="320" fill="white"/>'
    transform = "translate(160 160) scale(.63) translate(-72 -136)" if adaptive else "translate(88 24)"
    fills = "" if mono else "".join(f'<path fill="{color}" d="{path(regions[i])}"/>' for i, color in zip(ids, ["#ffda38", "#42cd83"]))
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 320 320">
<title>SardiniaGuesser · adapted from ISTAT 2026, CC BY 4.0</title>
{base}<g transform="{transform}" stroke="#111" stroke-width="{17 if size <= 32 else 9}" stroke-linejoin="round">
<clipPath id="land"><path d="{path(island)}"/></clipPath>
<path fill="{'black' if mono else 'white'}" d="{path(island)}"/>
<g clip-path="url(#land)">{fills}</g>
<path fill="none" d="{path(island)}"/></g></svg>'''


def render(source):
    return Image.open(io.BytesIO(svg_to_bytes(svg_string=source))).convert("RGBA")


(out / "master.svg").write_text(svg(512), encoding="utf8")
render(svg(512)).save(out / "play.png")
sizes = [16, 24, 32, 48, 64, 128, 256]
icons = [render(svg(n)) for n in sizes]
icons[-1].save(out / "windows.ico", sizes=[i.size for i in icons], append_images=icons[:-1])
icons[2].save("crates/guesser-app/favicon.png")
icons[2].save(out / "favicon.png")
sheet = Image.new("RGB", (630, 242), "#eeeeee")
for i, ids in enumerate([(17,), (31, 40), (30, 17)]):
    for size, x, y in [(186, 12, 8), (32, 65, 201), (16, 117, 209)]:
        sheet.paste(render(svg(size, ids)), (210*i+x, y))
sheet.save(out / "options.png")
for density, n in zip("mdpi hdpi xhdpi xxhdpi xxxhdpi".split(), [48, 72, 96, 144, 192]):
    folder = out / "res" / ("mipmap-" + density)
    folder.mkdir(parents=True, exist_ok=True)
    render(svg(n)).save(folder / "ic_launcher.png")
    for mono, name in [(True, "mono"), (False, "foreground")]:
        render(svg(n*9//4, adaptive=True, mono=mono)).save(folder / (name+".png"))
for level in [26, 33]:
    folder = out / "res" / f"mipmap-anydpi-v{level}"
    folder.mkdir(parents=True, exist_ok=True)
    layer = '    <monochrome android:drawable="@mipmap/mono"/>\n' if level == 33 else ""
    (folder / "ic_launcher.xml").write_text(f'''<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@android:color/white"/>
    <foreground android:drawable="@mipmap/foreground"/>
{layer}</adaptive-icon>''')
feature = f'''<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="500">
<rect width="1024" height="500" fill="white"/>
<g transform="translate(40 50)">{svg(400)}</g>
<g font-family="Arial" font-weight="bold" font-size="108" fill="#141414">
<text x="445" y="232">Sardinia</text><rect x="441" y="264" width="463" height="99" fill="#ffda38"/>
<text x="445" y="348">Guesser</text></g></svg>'''
(out / "feature.svg").write_text(feature, encoding="utf8")
render(feature).convert("RGB").save(out / "feature.png")
