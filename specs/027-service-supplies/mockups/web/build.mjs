// Builds ../web.html, one file that opens without a server, from the site's own components:
//   node specs/027-service-supplies/mockups/web/build.mjs
// web.html#Stock opens a page, web.html#Prices/shoes the form of an item on it.
import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { build } from 'vite';

const root = import.meta.dirname;
const { output } = await build({
    root,
    configFile: false,
    logLevel: 'warn',
    plugins: [react(), tailwindcss()],
    resolve: { alias: { '@': resolve(root, '../../../../resources/js') } },
    build: {
        write: false,
        assetsInlineLimit: 1e8,
        cssCodeSplit: false,
        modulePreload: false,
    },
});
const text = (end) => {
    const file = output.find((f) => f.fileName.endsWith(end));
    return file.code ?? String(file.source);
};
const js = text('.js').replaceAll('</script', '<\\/script');
writeFileSync(
    resolve(root, '../web.html'),
    text('.html')
        .replace(/<script[^>]*><\/script>/, '')
        .replace(/<link[^>]*>/g, '')
        .replace('</head>', () => `<style>${text('.css')}</style></head>`)
        .replace(
            '</body>',
            () => `<script type="module">${js}</script></body>`,
        ),
);
