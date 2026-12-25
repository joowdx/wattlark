// Builds ../plugs.html:
//   node specs/019-setup-pages/mockups/plugs/build.mjs
import { buildPage } from '../page.mjs';

await buildPage(import.meta.dirname);
