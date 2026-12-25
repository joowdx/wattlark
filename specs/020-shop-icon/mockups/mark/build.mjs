// Builds ../mark.html:
//   node specs/020-shop-icon/mockups/mark/build.mjs
import { buildPage } from '../../../019-setup-pages/mockups/page.mjs';

await buildPage(import.meta.dirname);
