// Paintsane offline: every file the page loads is kept; the page itself is fetched fresh when
// the network is there (so updates arrive) and taken from the cache when it is not.
const CACHE = "grazysai-v2";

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
          return res;
        })
        .catch(() => caches.match("./index.html"))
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
            const kind = (u) => { const m = new URL(u).pathname.match(/\/Paintsane-[0-9a-f]+(_bg\.wasm|\.js)$/); return m && m[1]; };
            const mine = kind(req.url);
            if (!mine) return;
            for (const old of await c.keys()) {
              if (old.url !== req.url && kind(old.url) === mine) await c.delete(old);
            }
          });
        }
        return res;
      })
      .catch(() => caches.match(req))
  );
});
