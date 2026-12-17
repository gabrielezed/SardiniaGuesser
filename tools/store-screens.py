"""Store the unmodified Firefox RGB pixels as 24-bit PNGs for Play."""
from pathlib import Path
from PIL import Image

dest = Path("branding/screens")
dest.mkdir(exist_ok=True)
for lang in ("it", "en"):
    for scene in ("menu", "practice", "study", "mastery", "progress", "goals"):
        name = f"phone-{scene}-{lang}.png"
        with Image.open(Path(".local/playtest/m5/screens") / name) as frame:
            assert frame.size == (390, 780)
            assert frame.convert("RGBA").getchannel("A").getextrema() == (255, 255)
            frame.convert("RGB").save(dest / name)
