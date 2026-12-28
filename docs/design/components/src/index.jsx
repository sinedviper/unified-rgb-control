import React from 'react';
import { createRoot } from 'react-dom/client';
export * from './ui.jsx'; export * from './parts.jsx'; export * from './lamps.jsx'; export { App, TrayPanel } from './app.jsx';
import * as data from './data.js'; import { App } from './app.jsx';
import * as icons from './icons.js';
export { data, icons };
export const mount = (el, node) => createRoot(el).render(node);
export const mountApp = (el, props) => mount(el, <App {...props} />);
