import { Title } from '@solidjs/meta';
import { Loading } from 'solid-js';
// Typed client env, validated and baked in at build time (see env.ts).
import { env } from 'virtual:solid-env/client';
import { Toaster } from 'solid-sonner';
import PageSkeleton from './components/ui/page-skeleton';
import { Router } from './router';
import './App.css';

export default function App() {
  // Wrapper element isolates Router's streamed <Loading> children from
  // sibling client-only nodes injected directly into <body> (e.g. DevToolbar),
  // preventing reconcileArrays on <body> from detaching SSR route DOM before
  // lazy route chunks finish hydrating.
  return (
    <div id="app">
      <Router>
        {(props) => (
          <>
            <Title>{env.VITE_APP_NAME}</Title>
            <Toaster position="top-right" richColors closeButton />
            <Loading fallback={<main class="p-6"><PageSkeleton /></main>}>{props.children}</Loading>
          </>
        )}
      </Router>
    </div>
  );
}
