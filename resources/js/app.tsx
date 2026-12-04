import '../css/app.css';
import { createInertiaApp } from '@inertiajs/react';
import { setNonce } from 'get-nonce';
import type { ComponentType } from 'react';

// The style nonce of this response (contracts/ui-pages.md Conventions): Radix's scroll lock and
// Inertia's progress bar inject <style> elements, which the CSP allows only with it.
const nonce =
    document.querySelector<HTMLMetaElement>('meta[name="csp-nonce"]')
        ?.content || undefined;

if (nonce) {
    setNonce(nonce);
}

// Each page is its own chunk, loaded when first visited (research R24).
const pages = import.meta.glob<{ default: ComponentType }>('./pages/**/*.tsx');

createInertiaApp({
    title: (title) => (title ? `${title} · Wattlark` : 'Wattlark'),
    resolve: async (name) => {
        const page = pages[`./pages/${name}.tsx`];

        if (!page) {
            throw new Error(`Unknown page: ${name}`);
        }

        return (await page()).default;
    },
    nonce,
    strictMode: true,
    progress: {
        color: 'var(--color-primary)',
    },
});
