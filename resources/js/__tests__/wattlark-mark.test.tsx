import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { render } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import AppLogoIcon from '@/components/AppLogoIcon';

// Wattlark's mark is one drawing in three files (020 FR-025).

const ROOT = join(import.meta.dirname, '../../..');
const RES = 'android/app/src/main/res';
const read = (path: string) => readFileSync(join(ROOT, path), 'utf8');

function onTheSite(): (string | null)[] {
    const { container } = render(<AppLogoIcon />);

    return [...container.querySelectorAll('path')].map((path) =>
        path.getAttribute('d'),
    );
}

const drawn = (file: string, attribute: string) =>
    [...file.matchAll(new RegExp(` ${attribute}="([^"]+)"`, 'g'))].map(
        (found) => found[1],
    );

describe('Wattlark’s mark', () => {
    it('f020 AS5-2 is the same in the browser tab, black on white', () => {
        const picture = read('public/favicon.svg');

        expect(drawn(picture, 'd')).toEqual(onTheSite());
        expect(drawn(picture, 'fill')).toEqual(['#ffffff', '#111111']);
    });

    it('f020 AS5-3 is the same as the app’s icon, black on white', () => {
        const icon = read(`${RES}/drawable/ic_launcher_foreground.xml`);
        const colours = read(`${RES}/values/colors.xml`);

        expect(drawn(icon, 'android:pathData')).toEqual(onTheSite());
        expect(drawn(icon, 'android:fillColor')).toEqual([
            '@color/launcher_foreground',
            '@color/launcher_foreground',
        ]);
        expect(colours).toContain('"launcher_background">#FFFFFFFF<');
        expect(colours).toContain('"launcher_foreground">#FF111111<');
    });
});
