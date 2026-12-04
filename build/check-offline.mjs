// Fails when public/build holds any external http(s) URL (research R19, T068): the owner
// screens run with no internet, so no font, icon, script or style may come from elsewhere.
//
// Allowed: XML namespace names (identifiers the DOM compares, never fetched) and loopback
// addresses (a URL parsing base, never a request target). A bare `http://` with no host, as in
// `startsWith('https://')`, is not a URL. Usage: node build/check-offline.mjs [dir]

import { readdirSync, readFileSync, statSync } from 'node:fs';
import { extname, join, relative } from 'node:path';

const dir = process.argv[2] ?? 'public/build';

const NAMESPACES = new Set([
    'http://www.w3.org/1999/xhtml',
    'http://www.w3.org/2000/svg',
    'http://www.w3.org/1999/xlink',
    'http://www.w3.org/1998/Math/MathML',
    'http://www.w3.org/XML/1998/namespace',
    'http://www.w3.org/2000/xmlns/',
]);
const LOOPBACK = /^(localhost|127\.\d+\.\d+\.\d+|\[::1\])(:\d+)?$/i;
const TEXT = new Set([
    '.js',
    '.mjs',
    '.css',
    '.json',
    '.html',
    '.svg',
    '.map',
    '.txt',
    '.webmanifest',
    '.xml',
]);
const URL_RE =
    /https?:\/\/([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*(?::\d+)?|\[[0-9A-Fa-f:]+\](?::\d+)?)[^\s"'`<>()\\]*/gi;

function* files(d) {
    for (const name of readdirSync(d)) {
        const p = join(d, name);

        if (statSync(p).isDirectory()) {
            yield* files(p);
        } else {
            yield p;
        }
    }
}

let exists = true;

try {
    statSync(dir);
} catch {
    exists = false;
}

if (!exists) {
    console.error(
        `check-offline: ${dir} does not exist; run npm run build first`,
    );
    process.exit(1);
}

const found = [];
let checked = 0;

for (const file of files(dir)) {
    if (!TEXT.has(extname(file).toLowerCase())) {
        continue;
    }

    checked++;
    const text = readFileSync(file, 'utf8');

    for (const m of text.matchAll(URL_RE)) {
        const url = m[0].replace(/[.,;:]+$/, '');

        if (
            NAMESPACES.has(url.replace(/\/$/, '')) ||
            NAMESPACES.has(url) ||
            LOOPBACK.test(m[1])
        ) {
            continue;
        }

        found.push(`${relative(process.cwd(), file)}: ${url}`);
    }
}

if (found.length > 0) {
    console.error(`check-offline: ${found.length} external URL(s) in ${dir}:`);

    for (const f of found) {
        console.error(`  ${f}`);
    }

    process.exit(1);
}

console.log(
    `check-offline: ok, no external URL in ${checked} file(s) under ${dir}`,
);
