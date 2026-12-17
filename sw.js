// Paintsane offline: every file the page loads is kept; the page itself is fetched fresh when
// the network is there (so updates arrive) and taken from the cache when it is not.
const CACHE = "grazysai-v3";

// The page may share memory with web workers (the build with threads, docs: index.html's
// loader) only when it is cross-origin isolated. GitHub Pages cannot send those headers, so
// they are added here, to everything this worker answers. Cross-origin files the page loads
// still work when they come with CORS.
function isolated(res) {
  if (!res || res.type === "opaque" || res.status === 0) return res;
  const h = new Headers(res.headers);
  h.set("Cross-Origin-Embedder-Policy", "require-corp");
  h.set("Cross-Origin-Opener-Policy", "same-origin");
  h.set("Cross-Origin-Resource-Policy", "same-origin");
  return new Response(res.body, { status: res.status, statusText: res.statusText, headers: h });
}

self.addEventListener("install", (e) => {
  e.waitUntil(caches.open(CACHE).then((c) => c.addAll(["./", "./index.html", "./manifest.webmanifest"])).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (e) => {
  e.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});

self.addEventListener("fetch", (e) => {
  const req = e.request;
  if (req.method !== "GET" || new URL(req.url).origin !== location.origin) return;
  const page = req.mode === "navigate";
  if (page) {
    // network first, cache when offline
    e.respondWith(
      fetch(req)
        .then((res) => {
          const copy = res.clone();
          caches.open(CACHE).then((c) => c.put("./index.html", copy));
          return isolated(res);
        })
        .catch(() => caches.match("./index.html").then(isolated))
    );
    return;
  }
  // program files: fresh from the network when there is one (a new build always arrives),
  // from the cache when offline; old builds are dropped from the cache
  e.respondWith(
    fetch(req)
      .then((res) => {
        if (res.ok) {
          const copy = res.clone();
          caches.open(CACHE).then(async (c) => {
            await c.put(req, copy);
            const kind = (u) => { const m = new URL(u).pathname.match(/\/Paintsane(-mt)?-[0-9a-f]+(_bg\.wasm|\.js)$/); return m && (m[1] || "") + m[2]; };
            const mine = kind(req.url);
            if (!mine) return;
            for (const old of await c.keys()) {
              if (old.url !== req.url && kind(old.url) === mine) await c.delete(old);
            }
          });
        }
        return isolated(res);
      })
      .catch(() => caches.match(req).then(isolated))
  );
});
