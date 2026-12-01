"""Build the raw Android assets, a static site, and a self-contained offline page."""
import base64
import gzip
import hashlib
import shutil
from pathlib import Path

root = Path(__file__).resolve().parents[1]
dist = root / "dist"
web = dist / "web"
site = dist / "site"
shutil.copytree(root / "web", web, dirs_exist_ok=True)
wasm = root / "target/wasm32-unknown-unknown/release/game-hub.wasm"
shutil.copy2(wasm, web / "game-hub.wasm")
module = wasm.read_bytes()
template = (web / "index.html").read_text(encoding="utf-8")

# Raw WASM stays available for browsers without gzip streams and for Android.
shutil.copytree(web, site, dirs_exist_ok=True)
(site / "game-hub.gzip.bin").write_bytes(gzip.compress(module, compresslevel=9, mtime=0))
hosted = template.replace('src="host.js"', 'src="host.js" data-packed="game-hub.gzip.bin"')
hosted = hosted.replace("connect-src 'self'", "connect-src 'self' blob:")
(site / "index.html").write_text(hosted, encoding="utf-8")


def csp_hash(source):
    digest = hashlib.sha256(source.encode("utf-8")).digest()
    return "'sha256-" + base64.b64encode(digest).decode("ascii") + "'"


html = template
hashes = []
for name in ["vendor/mq_js_bundle.js", "host.js"]:
    js = (web / name).read_text(encoding="utf-8")
    if name == "host.js":
        js = "const GAME_HUB_WASM='" + base64.b64encode(module).decode("ascii") + "';\n" + js
    html = html.replace(f'<script src="{name}"></script>', "<script>" + js + "</script>")
    hashes.append(csp_hash(js))
css = (web / "hub.css").read_text(encoding="utf-8")
html = html.replace('<link rel="stylesheet" href="hub.css">', "<style>" + css + "</style>")
html = html.replace("script-src 'self'", "script-src " + " ".join(hashes))
html = html.replace("style-src 'self'", "style-src " + csp_hash(css))
html = html.replace("connect-src 'self'", "connect-src blob:")
(dist / "GAME-HUB-Offline.html").write_text(html, encoding="utf-8")
