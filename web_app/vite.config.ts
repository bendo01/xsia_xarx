import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { fileRoutes } from 'filesystem-routing/vite';
import { defineConfig } from 'vitest/config';
import solid from '@solidjs/vite-plugin';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
  // Turnkey streaming SSR: no index.html and no entry files — the plugin
  // generates the entries around src/App.tsx, wrapped in src/Document.tsx.
  // `vite build` emits client assets to dist/client and the request handler
  // to dist/server, plus the Node server (dist/server/node.js) `npm start` runs.
  plugins: [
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
  // Loaded lazily after hydration; pre-bundle so first use does not trigger a dev reload.
  optimizeDeps: { include: ['preline/non-auto'] },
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
