#!/usr/bin/env python3
"""The browser build with threads, next to trunk's ordinary one.

Run after `trunk build` (which made the ordinary build in DIST):

    python3 build_threads.py DIST WASM WASM_BINDGEN WASM_OPT

WASM is the module cargo built with atomics (see the web workflow for the flags), WASM_BINDGEN
the same wasm-bindgen version trunk used, WASM_OPT binaryen's optimiser. The glue and module go
to DIST/mt/ under a name with their hash, and index.html loads them when the page may share
memory with workers (cross-origin isolated, which the service worker arranges): else, or when
they fail to start, the ordinary build. The ordinary module is no longer preloaded (with
threads it is not needed).
"""
import hashlib
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

FEATURES = [
    "--enable-threads", "--enable-bulk-memory", "--enable-bulk-memory-opt", "--enable-simd",
    "--enable-nontrapping-float-to-int", "--enable-sign-ext", "--enable-mutable-globals",
    "--enable-reference-types", "--enable-multivalue",
]


def main() -> None:
    dist, wasm, bindgen, wasm_opt = (pathlib.Path(a) for a in sys.argv[1:5])
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        subprocess.run([str(bindgen), "--target", "web", "--no-typescript", "--out-dir", str(tmp), "--out-name", "Paintsane-mt", str(wasm)], check=True)
        raw = tmp / "Paintsane-mt_bg.wasm"
        opt = tmp / "opt.wasm"
        subprocess.run([str(wasm_opt), "-O3", *FEATURES, str(raw), "-o", str(opt)], check=True)
        glue = (tmp / "Paintsane-mt.js").read_text(encoding="utf-8")
        h = hashlib.sha256(opt.read_bytes() + glue.encode()).hexdigest()[:16]
        name = f"Paintsane-mt-{h}"
        out = dist / "mt"
        shutil.rmtree(out, ignore_errors=True)
        out.mkdir(parents=True)
        shutil.copy(opt, out / f"{name}_bg.wasm")
        (out / f"{name}.js").write_text(glue.replace("Paintsane-mt_bg.wasm", f"{name}_bg.wasm"), encoding="utf-8")

    page = dist / "index.html"
    html = page.read_text(encoding="utf-8")
    m = re.search(r"<script type=\"module\">\s*import init, \* as bindings from '([^']+)';\s*const wasm = await init\(\{ module_or_path: '([^']+)' \}\);.*?</script>", html, re.S)
    if not m:
        # already ours (run again on the same build): only the threads build's name changes
        html, n = re.subn(r"'([^']*)mt/Paintsane-mt-[0-9a-f]+(_bg\.wasm|\.js)'", lambda k: f"'{k.group(1)}mt/{name}{k.group(2)}'", html)
        if n != 2:
            sys.exit("index.html: trunk's loader not found")
        page.write_text(html, encoding="utf-8")
        print(f"threads build: mt/{name}")
        return
    js, bg = m.group(1), m.group(2)
    base = js[: js.rindex("/") + 1]
    loader = f"""<script type="module">
// with threads when the page may share memory with workers (the service worker makes it so
// from the second visit on), else, or when that build does not start, the ordinary one
async function boot(js, wasmUrl) {{
  window.__psGlue = new URL(js, location.href).href;
  const m = await import(js);
  const wasm = await m.default({{ module_or_path: wasmUrl }});
  return [m, wasm];
}}
let bindings, wasm;
if (self.crossOriginIsolated && typeof SharedArrayBuffer === 'function' && localStorage.getItem('paintsane-threads') !== 'off') {{
  try {{
    [bindings, wasm] = await boot('{base}mt/{name}.js', '{base}mt/{name}_bg.wasm');
  }} catch (e) {{
    console.warn('Paintsane: the build with threads did not start, the ordinary one does', e);
    window.__psGlue = undefined;
  }}
}}
if (!wasm) [bindings, wasm] = await boot('{js}', '{bg}');
window.wasmBindings = bindings;
dispatchEvent(new CustomEvent("TrunkApplicationStarted", {{detail: {{wasm}}}}));
</script>"""
    html = html[: m.start()] + loader + html[m.end():]
    # the ordinary module is fetched only when it is used
    html = re.sub(r"<link rel=\"preload\" href=\"[^\"]+_bg\.wasm\"[^>]*>", "", html)
    page.write_text(html, encoding="utf-8")
    print(f"threads build: {base}mt/{name}")


if __name__ == "__main__":
    main()
