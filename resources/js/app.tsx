import '../css/app.css';
import { createInertiaApp } from '@inertiajs/react';
import { setNonce } from 'get-nonce';
import type { ComponentType } from 'react';
import AppLayout from '@/layouts/AppLayout';
import { watchVisits } from '@/lib/refresh';
import type { SharedProps } from '@/types';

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

/** The pages before there is an owner or a shop, which stand alone. */
const ALONE = ['Login', 'Setup', 'Error'];

watchVisits();

createInertiaApp({
    title: (title) => (title ? `${title} · Wattlark` : 'Wattlark'),
    resolve: async (name) => {
        const page = pages[`./pages/${name}.tsx`];

        if (!page) {
            throw new Error(`Unknown page: ${name}`);
        }

        return (await page()).default;
    },
    // One frame around every page, so it keeps its live connection and its scroll. A page says
    // what it is with `Page.layout = { title, section, tint }`.
    layout: (name, page) => {
        const { shops } = page.props as unknown as SharedProps;
        const first = name === 'Shops/Create' && shops.length === 0;

        return ALONE.includes(name) || first ? null : AppLayout;
    },
    nonce,
    strictMode: true,
    progress: {
        color: 'var(--color-primary)',
    },
});
