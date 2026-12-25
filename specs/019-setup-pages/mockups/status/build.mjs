// Builds ../status.html:
//   node specs/019-setup-pages/mockups/status/build.mjs
import { resolve } from 'node:path';
import { buildPage } from '../page.mjs';

const root = import.meta.dirname;
await buildPage(root, { '@inertiajs/react': resolve(root, 'inertia.tsx') });
