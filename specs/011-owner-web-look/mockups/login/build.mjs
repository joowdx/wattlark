// Builds ../login.html:
//   node specs/011-owner-web-look/mockups/login/build.mjs
import { resolve } from 'node:path';
import { buildPage } from '../../../019-setup-pages/mockups/page.mjs';

const root = import.meta.dirname;
await buildPage(root, {
    '@inertiajs/react': resolve(root, 'inertia.tsx'),
    '@/components/PictureWall': resolve(root, 'PictureWall.tsx'),
});
