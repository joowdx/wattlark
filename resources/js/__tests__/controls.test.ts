import { readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';

// Every control of the website is one of `components/ui` (016 SC-010, research R10). A hidden
// input is not a control: it only carries a value with its form.

const ROOT = join(import.meta.dirname, '..');

const RAW = /<(button|select|textarea|table|dialog|details)\b/g;
const INPUT = /<input\b(?![^>]*type="hidden")/g;
const HAND_MADE =
    /<[a-z][a-z0-9]*\b[^>]*\brole="(button|checkbox|combobox|dialog|listbox|menu|menuitem|option|radio|radiogroup|slider|spinbutton|switch|tab|textbox)"/g;

function sources(folder: string): string[] {
    return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
        const path = join(folder, entry.name);

        if (entry.isDirectory()) {
            return ['__tests__', 'ui'].includes(entry.name)
                ? []
                : sources(path);
        }

        return entry.name.endsWith('.tsx') ? [path] : [];
    });
}

function controls(path: string): string[] {
    const code = readFileSync(path, 'utf8')
        .replace(/\/\*[\s\S]*?\*\//g, '')
        .replace(/^\s*\/\/.*$/gm, '');

    return [RAW, INPUT, HAND_MADE].flatMap((kind) =>
        [...code.matchAll(kind)].map(([found]) => found.split(/\s/)[0]),
    );
}

describe('controls', () => {
    it('f016 SC-010 finds no control outside the one set', () => {
        const found = sources(ROOT)
            .map((path) => [relative(ROOT, path), controls(path)] as const)
            .filter(([, raw]) => raw.length > 0);

        expect(found).toEqual([]);
    });
});
