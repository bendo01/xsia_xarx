import { existsSync, readFileSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { fileRoutes } from 'filesystem-routing/vite';
import { defineConfig } from 'vitest/config';
import solid from '@solidjs/vite-plugin';
import tailwindcss from '@tailwindcss/vite';

/** Maps `@lucide/solid` icon & alias export names to their `@lucide/solid/icons/<slug>` subpath. */
function loadLucideIconMap(root: string): Map<string, string> {
  const base = path.join(root, 'node_modules/@lucide/solid/dist/source');
  const files = ['icons/index.jsx', 'aliases/aliases.jsx', 'aliases/prefixed.jsx', 'aliases/suffixed.jsx'];
  const map = new Map<string, string>();
  for (const rel of files) {
    const full = path.join(base, rel);
    if (!existsSync(full)) continue;
    const text = readFileSync(full, 'utf8');
    const vars = new Map<string, string>();
    for (const m of text.matchAll(
      /import\s*\{\s*default\s+as\s+(\w+)\s*\}\s*from\s*["'](?:\.|\.\.\/icons)\/([^"']+)["']/g,
    )) {
      vars.set(m[1], m[2]);
    }
    const expMatch = text.match(/export\s*\{([\s\S]*?)\}/);
    if (expMatch) {
      for (const m of expMatch[1].matchAll(/(\w+)\s+as\s+(\w+)/g)) {
        const slug = vars.get(m[1]);
        if (slug && !map.has(m[2])) map.set(m[2], slug);
      }
    }
  }
  return map;
}

export default defineConfig({
  // Turnkey streaming SSR: no index.html and no entry files — the plugin
  // generates the entries around src/App.tsx, wrapped in src/Document.tsx.
  // `vite build` emits client assets to dist/client and the request handler
  // to dist/server, plus the Node server (dist/server/node.js) `npm start` runs.
  plugins: [
    // Dev-only: `@lucide/solid` is excluded from Vite optimizeDeps (Solid JSX),
    // so barrel imports (`import { X } from '@lucide/solid'`) pull all 2,182+
    // icon `.jsx` files over HTTP on every page load, blocking route hydration
    // for 30+ seconds and causing a blank/black screen. Rewrite icon imports
    // directly to `@lucide/solid/icons/<slug>`.
    (() => {
      let iconMap: Map<string, string> | null = null;
      return {
        name: 'lucide-direct-imports',
        enforce: 'pre' as const,
        apply: 'serve' as const,
        configResolved(config: { root: string }) {
          iconMap = loadLucideIconMap(config.root);
        },
        transform(code: string, id: string) {
          if (!iconMap?.size || id.includes('node_modules') || !code.includes('@lucide/solid')) return null;
          let changed = false;
          const rewritten = code.replace(
            /import\s*\{([^}]+)\}\s*from\s*(['"])@lucide\/solid\2\s*;?/g,
            (full, specifiers: string) => {
              const direct: string[] = [];
              const rest: string[] = [];
              for (const raw of specifiers.split(',')) {
                const spec = raw.trim();
                if (!spec) continue;
                if (spec.startsWith('type ')) {
                  rest.push(spec);
                  continue;
                }
                const m = spec.match(/^(\w+)(?:\s+as\s+(\w+))?$/);
                const slug = m ? iconMap!.get(m[1]) : undefined;
                if (m && slug) {
                  direct.push(`import ${m[2] ?? m[1]} from '@lucide/solid/icons/${slug}';`);
                } else {
                  rest.push(spec);
                }
              }
              if (!direct.length) return full;
              changed = true;
              if (rest.length) direct.push(`import { ${rest.join(', ')} } from '@lucide/solid';`);
              return direct.join('\n');
            },
          );
          return changed ? { code: rewritten, map: null } : null;
        },
      };
    })(),
    // Dev-only workaround for @solidjs/start-devtools: its error viewer fetches
    // server stack frames via `GET /@fs/<abs-path>` without `?raw`, causing Vite
    // to run client import-analysis on server-only modules (`virtual:solid-env/server`)
    // and pop up a Vite error overlay that hides the actual server error.
    {
      name: 'devtools-raw-server-frames',
      apply: 'serve',
      configureServer(server) {
        const root = server.config.root.replace(/\\/g, '/').replace(/\/+$/, '');
        const serverPaths = [`${root}/src/server/`, `${root}/src/routes/api/`, `${root}/src/middleware.ts`];
        const isServerFile = (p: string) =>
          serverPaths.some((prefix) => (prefix.endsWith('/') ? p.startsWith(prefix) : p === prefix));

        server.middlewares.use((req, res, next) => {
          if (req.method !== 'GET' || !req.url?.startsWith('/@fs/')) return next();
          if (req.headers['sec-fetch-dest'] === 'script') return next();
          let fsPath: string;
          try {
            fsPath = decodeURIComponent(req.url.split('?')[0]).slice('/@fs'.length);
          } catch {
            return next();
          }
          const resolved = path.resolve(fsPath).replace(/\\/g, '/');
          if (!isServerFile(resolved)) return next();

          readFile(resolved, 'utf8')
            .then((content) => {
              res.setHeader('Content-Type', 'text/plain; charset=utf-8');
              res.end(content);
            })
            .catch(() => next());
        });
      },
    },
    tailwindcss(),
    solid({
      start: {
        middleware: './src/middleware.ts',
        // Emit dist/server/node.js: a ready-to-run Node server (static
        // assets + the handler). Other platforms import dist/server/server.js.
        nodeServer: true,
        // Typed env is on by convention: ./env.ts is probed automatically.
        // (Set the top-level `env: false` option to opt out.)
      },
      // Set to false for a static shell + API server: pages render on the
      // client while server functions, sessions, and API routes keep working.
      ssr: true,
      // Dev-only: capture control at /__solid/diagnostics (see AGENTS.md).
      diagnostics: true,
      // The serverSetup module runs in the handler graph before any dispatch:
      // it registers the router's single-flight collector.
      serverFunctions: { serverSetup: './src/server-config.ts' },
      // `extensions` makes @solidjs/vite-plugin also compile the `?pick=` route
      // modules the fileRoutes plugin emits (their ids end in a query string).
      extensions: ['.jsx', '.tsx'],
    }),
    // `httpMethods` also scans route modules for GET/POST/... exports (API
    // routes); handler modules never enter the client bundle.
    fileRoutes({ httpMethods: true, types: true }),
  ],
  server: {
    port: 3000,
  },
  // Pre-bundle all non-Solid client dependencies up front. Because routes are
  // discovered via virtual modules (`filesystem-routing`), Vite's startup dep
  // scan only crawls App.tsx/Document.tsx; discovering a dep lazily on first
  // navigation triggers a mid-session re-optimize that changes Rolldown chunk
  // hashes inside `@solidjs/start-devtools` (causing 504 Outdated Optimize Dep
  // and a blank/black screen on hydration).
  optimizeDeps: {
    include: [
      'preline/non-auto',
      'chart.js',
      'qrcode',
      'class-variance-authority',
      'clsx',
      'tailwind-merge',
    ],
  },
  // Pre-bundle all non-Solid client dependencies up front. Because routes are
  // discovered via virtual modules (`filesystem-routing`), Vite's startup dep
  // scan only crawls App.tsx/Document.tsx; discovering a dep lazily on first
  // navigation triggers a mid-session re-optimize that changes Rolldown chunk
  // hashes inside `@solidjs/start-devtools` (causing 504 Outdated Optimize Dep
  // and a blank/black screen on hydration).
  optimizeDeps: {
    include: [
      'preline/non-auto',
      'chart.js',
      'qrcode',
      'class-variance-authority',
      'clsx',
      'tailwind-merge',
    ],
  },
  test: {
    globals: false,
    // Overlay/dialog tests wait on real timers; a loaded machine (dev servers, builds) can exceed the 5s default.
    testTimeout: 15_000,
    setupFiles: ['./vitest-setup.ts'],
    // Two projects because they need different halves of the framework:
    // component tests run in a DOM against the browser build, server-runtime
    // tests (the session suite) run in node against the real server build.
    projects: [
      {
        extends: true,
        test: {
          name: 'client',
          environment: 'jsdom',
          include: ['src/**/*.test.tsx'],
          exclude: ['src/**/*.ssr.test.tsx', '**/node_modules/**'],
        },
      },
      {
        extends: true,
        test: {
          name: 'server',
          // environment:'node' projects get the server posture from the
          // plugin automatically (server conditions, framework inlined).
          environment: 'node',
          include: ['src/server/**/*.test.ts', 'src/lib/**/*.test.ts', 'src/**/*.ssr.test.tsx'],
          alias: [
            // Tests run outside the turnkey server: the plugin's env module
            // is stubbed with the same contract (live process.env reads).
            {
              find: 'virtual:solid-env/server',
              replacement: fileURLToPath(
                new URL('./vitest-env-server-stub.ts', import.meta.url),
              ),
            },
          ],
        },
      },
    ],
  },
  build: {
    target: 'esnext',
    assetsInlineLimit: 0,
  },
});
