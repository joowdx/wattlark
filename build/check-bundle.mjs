// Fails when the status page's first-load JavaScript exceeds 250 KB gzipped (research R24,
// T069): the app entry plus the Status page chunk and every chunk they import statically, from
// public/build/manifest.json. Until the Status page exists, the entry alone is checked.
// Fails too when the font files together exceed 120 KB (011 plan, T076).
// Usage: node build/check-bundle.mjs [dir]

import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';

const LIMIT = 250 * 1000;
const FONT_LIMIT = 120 * 1000;
const ENTRY = 'resources/js/app.tsx';
const PAGE = 'resources/js/pages/Status.tsx';

const dir = process.argv[2] ?? 'public/build';
const manifestPath = join(dir, 'manifest.json');

if (!existsSync(manifestPath)) {
    console.error(
        `check-bundle: ${manifestPath} does not exist; run npm run build first`,
    );
    process.exit(1);
}

const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));

if (!manifest[ENTRY]) {
    console.error(`check-bundle: ${ENTRY} is not in the manifest`);
    process.exit(1);
}

const roots = [ENTRY];

if (manifest[PAGE]) {
    roots.push(PAGE);
} else {
    console.warn(
        `check-bundle: ${PAGE} is not built yet; checking ${ENTRY} alone`,
    );
}

// Static imports only: dynamic ones (other pages) load later, not on first load.
const chunks = new Set();
const visit = (key) => {
    if (chunks.has(key) || !manifest[key]) {
        return;
    }

    chunks.add(key);

    for (const dep of manifest[key].imports ?? []) {
        visit(dep);
    }
};

roots.forEach(visit);

let total = 0;

for (const key of chunks) {
    const file = manifest[key].file;

    if (!file.endsWith('.js')) {
        continue;
    }

    const size = gzipSync(readFileSync(join(dir, file)), { level: 9 }).length;
    total += size;
    console.log(`  ${(size / 1000).toFixed(1).padStart(7)} KB  ${file}`);
}

// Font files are compressed already, so their own size is what a browser downloads.
const fonts = readdirSync(dir, { recursive: true })
    .filter((file) => /\.(woff2?|ttf|otf)$/.test(file))
    .reduce((sum, file) => sum + statSync(join(dir, file)).size, 0);

const report = (size, limit, what) => {
    const verdict = size <= limit ? 'ok' : 'too large';
    const line = `check-bundle: ${verdict}, ${(size / 1000).toFixed(1)} KB ${what} of ${limit / 1000} KB`;

    if (size > limit) {
        console.error(line);
        process.exitCode = 1;
    } else {
        console.log(line);
    }
};

report(total, LIMIT, 'gzipped');
report(fonts, FONT_LIMIT, 'of fonts');
