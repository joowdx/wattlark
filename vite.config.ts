import { wayfinder } from '@laravel/vite-plugin-wayfinder';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig } from 'vite';
import type { Plugin } from 'vite';

// Links that libraries put in their output, none of which the app ever loads: React's
// production error messages and Tailwind's licence banner. They keep their text without the
// scheme, so build/check-offline.mjs can refuse every http(s) URL left in public/build (R19).
const UNLOADED_LINKS = ['https://react.dev/errors/', 'https://tailwindcss.com'];

function offlineLinks(): Plugin {
    const strip = (text: string) =>
        UNLOADED_LINKS.reduce(
            (out, url) => out.replaceAll(url, url.replace(/^https?:\/\//, '')),
            text,
        );

    return {
        name: 'wattlark-offline-links',
        apply: 'build',
        generateBundle(_options, bundle) {
            for (const file of Object.values(bundle)) {
                if (file.type === 'chunk') {
                    file.code = strip(file.code);
                } else if (typeof file.source === 'string') {
                    file.source = strip(file.source);
                }
            }
        },
    };
}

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
        offlineLinks(),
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
