import { wayfinder } from '@laravel/vite-plugin-wayfinder';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig } from 'vite';

// Built at release time into public/build and embedded in the binary (research R19): no SSR,
// no font or icon CDN. Pages are code-split by the lazy import.meta.glob in app.tsx (R24).
export default defineConfig({
    plugins: [
        laravel({
            input: ['resources/css/app.css', 'resources/js/app.tsx'],
            refresh: true,
        }),
        react({ compiler: true }),
        tailwindcss(),
        wayfinder({
            formVariants: true,
        }),
    ],
    build: {
        // Fonts and icons stay files, never data: URLs inlined into CSS or JS.
        assetsInlineLimit: 0,
    },
    server: {
        watch: {
            ignored: [
                '**/.agents/**',
                '**/.claude/**',
                '**/.cursor/**',
                '**/.junie/**',
                '**/vendor/**',
                '**/crates/**',
                '**/target/**',
                '**/data/**',
            ],
        },
    },
});
