// Builds ../brand.html:
//   node specs/020-shop-icon/mockups/brand/build.mjs
import { resolve } from 'node:path';
import { buildPage } from '../../../019-setup-pages/mockups/page.mjs';

const root = import.meta.dirname;
await buildPage(root, {
    '@inertiajs/react': resolve(root, 'inertia.tsx'),
    '@/components/PictureWall': resolve(root, '../../../011-owner-web-look/mockups/login/PictureWall.tsx'),
    '@/layouts/AuthLayout': resolve(root, 'AuthLayout.tsx'),
    '@/layouts/ShopSwitcher': resolve(root, 'ShopSwitcher.tsx'),
    '@/layouts/SidePanel': resolve(root, 'SidePanel.tsx'),
});
