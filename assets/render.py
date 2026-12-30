"""Rebuilds icon.png, icon.ico and the installer picture from icon.svg. Needs: pip install pillow playwright."""
import io
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

here = Path(__file__).parent
svg = (here / "icon.svg").read_text("utf-8")
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
with sync_playwright() as p:
    page = p.chromium.launch(channel="chrome").new_page(viewport={"width": 1024, "height": 1024})
    page.set_content(f"<style>*{{margin:0}}svg{{width:1024px;display:block}}</style>{svg}")
    big = Image.open(io.BytesIO(page.screenshot(omit_background=True)))
frames = [big.resize((s, s), Image.LANCZOS) for s in sizes]
frames[-1].save(here / "icon.png")
frames[-1].save(here / "icon.ico", sizes=[(s, s) for s in sizes], append_images=frames[:-1])

# Side picture of the installer; NSIS stretches it on high-density displays.
side = Image.new("RGB", (328, 628), "#101012")
logo = big.resize((200, 200), Image.LANCZOS)
side.paste(logo, (64, 200), logo)
side.save(here.parent / "installer" / "side.bmp")
