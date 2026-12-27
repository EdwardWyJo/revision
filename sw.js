// Keeps the app on the phone so it opens without the internet.
const V = 'revision-88919e5aeea9', FILES = ['./', 'app.js', 'app.css', 'engine.wasm', 'pdf.wasm', 'manifest.webmanifest', 'icon-180.png', 'icon-512.png'];
addEventListener('install', e => e.waitUntil(caches.open(V).then(c => c.addAll(FILES.map(f => new Request(f, { cache: 'reload' })))).then(() => skipWaiting())));
addEventListener('activate', e => e.waitUntil(caches.keys().then(k => Promise.all(k.filter(n => n.startsWith('revision-') && n !== V).map(n => caches.delete(n)))).then(() => clients.claim())));
addEventListener('fetch', e => { if (e.request.method === 'GET' && new URL(e.request.url).origin === location.origin) e.respondWith(caches.match(e.request, { ignoreSearch: true }).then(r => r ?? fetch(e.request))); });
