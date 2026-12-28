import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { HashRouter } from 'react-router';
import { App } from './App';
import { ErrorBoundary } from './components/ErrorBoundary';
import { setPageLanguage } from './i18n';
import { getLanguage } from './services/backend';
import './index.css';

async function start() {
  // Before anything is drawn, so that no other language flashes up.
  await getLanguage().then(
    ({ language }) => setPageLanguage(language),
    console.error,
  );
  createRoot(document.getElementById('root')!).render(
    <StrictMode>
      <HashRouter>
        {/* For errors outside the pages, which have their own. */}
        <ErrorBoundary>
          <App />
        </ErrorBoundary>
      </HashRouter>
    </StrictMode>,
  );
}

void start();
