import { cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import MachineCard from '@/components/MachineCard';
import Picture, { MachinePicture } from '@/components/Picture';

// 011 AS3-2 to AS3-4: a machine's picture moves only while the server says Running, whatever its
// watts are, and the word that says the same is always beside it.

const CODES = {
    running: 'Running',
    finished: 'Finished',
    idle: 'Idle',
    offline: 'Offline',
    no_reading: 'No reading',
    connecting: 'Connecting',
    switched_off: 'Switched off',
    disabled: 'Disabled',
    no_plug: 'No plug',
};

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        props: { labels: { causes: {}, states: {}, statuses: CODES } },
    }),
    Link: ({ href, children }: { href: string; children: ReactNode }) => (
        <a href={href}>{children}</a>
    ),
}));

afterEach(cleanup);

const STILL = Object.keys(CODES).filter((c) => c !== 'running');

function moving(root: Element, layer?: 'water' | 'heat') {
    return root.querySelectorAll(
        layer ? `[data-moves=${layer}]` : '[data-moves]',
    );
}

function card(kind: string, code: string, watts = 900) {
    render(
        <MachineCard
            name="Machine 1"
            kind={kind}
            status={{ code, since_ms: 0 }}
            watts={watts}
            nowMs={60_000}
            tz="UTC"
            strip={[]}
        />,
    );

    return screen.getByRole('article', { name: 'Machine 1' });
}

describe('Picture', () => {
    it('f011 AS3-2 the water of a running washer moves, each layer on its own', () => {
        const { container } = render(<Picture kind="washer" running />);
        const water = [...moving(container, 'water')];

        expect(water.length).toBeGreaterThanOrEqual(2);
        expect(moving(container, 'heat')).toHaveLength(0);
        // One moving <svg> per layer: a transform inside an <svg> repaints on every frame.
        expect(water.every((el) => el.tagName.toLowerCase() === 'svg')).toBe(
            true,
        );
    });

    it('f011 AS3-3 the heat of a running dryer rises, each layer on its own', () => {
        const { container } = render(<Picture kind="dryer" running />);
        const heat = [...moving(container, 'heat')];

        expect(heat).toHaveLength(3);
        expect(moving(container, 'water')).toHaveLength(0);
        expect(heat.every((el) => el.tagName.toLowerCase() === 'svg')).toBe(
            true,
        );
    });

    it('f011 AS3-4 is still in every state but Running, and dim when Offline', () => {
        for (const kind of ['washer', 'dryer'] as const) {
            for (const code of STILL) {
                const { container, unmount } = render(
                    <MachinePicture
                        kind={kind}
                        status={{ code, since_ms: 0 }}
                    />,
                );

                expect(moving(container), `${kind} ${code}`).toHaveLength(0);
                expect(
                    container.querySelector('[data-dimmed]') !== null,
                    `${kind} ${code}`,
                ).toBe(code === 'offline');
                unmount();
            }
        }
    });

    it('f011 AS3-4 is hidden from screen readers, with the word beside it', () => {
        for (const [code, word] of Object.entries(CODES)) {
            const shown = card('washer', code);
            const picture = shown.querySelector('[data-picture]');

            expect(picture?.getAttribute('aria-hidden'), code).toBe('true');
            expect(shown.querySelector('[data-status]')?.textContent).toBe(
                word,
            );
            expect(moving(shown, 'water').length > 0, code).toBe(
                code === 'running',
            );
            cleanup();
        }
    });

    it('f011 AS3-4 does not move for watts alone', () => {
        expect(moving(card('dryer', 'idle', 1800))).toHaveLength(0);
    });

    it('draws twelve products in different colours, and never fails on a number it does not know', () => {
        const colours = Array.from({ length: 12 }, (_, colour) => {
            const { container } = render(
                <Picture kind="product" colour={colour} />,
            );

            return container.querySelector<HTMLElement>('[data-picture]')!.style
                .backgroundImage;
        });

        expect(new Set(colours).size).toBe(12);
        const { container } = render(<Picture kind="product" colour={99} />);
        expect(container.querySelector('[data-picture=product]')).toBeTruthy();
    });
});
