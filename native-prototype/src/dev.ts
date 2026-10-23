import { copyFileSync, mkdirSync } from 'node:fs';
mkdirSync('dist', { recursive: true });
copyFileSync('src/index.html', 'dist/index.html');
copyFileSync('src/style.css', 'dist/style.css');
await Bun.build({
  entrypoints: ['src/main.tsx'],
  outdir: 'dist',
  target: 'browser',
  sourcemap: 'inline',
});
Bun.serve({
  port: 1420,
  fetch: async (req) => {
    const u = new URL(req.url);
    const file = u.pathname === '/' ? 'index.html' : u.pathname.slice(1);
    const f = Bun.file('dist/' + file);
    return (await f.exists()) ? new Response(f) : new Response('Not found', { status: 404 });
  },
});
console.log('Frontend preview at http://localhost:1420; Tauri commands require the desktop app');
