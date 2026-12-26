import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Bought from '@/components/Bought';
import SoldParts from '@/components/SoldParts';
import type { SaleLine } from '@/types';
import { bought } from './queueRows';

// What was sold has the name of its item with the values, wherever it is named (025 US6).

vi.mock('@inertiajs/react', () => ({ usePage: () => ({ props: {} }) }));

afterEach(cleanup);

const names = (list: string) =>
    [...screen.getByRole('list', { name: list }).children].map(
        (row) => row.textContent,
    );

describe('a variant that was sold', () => {
    it('f025 AS6-1 has its whole name in a package', () => {
        const part = { icon: null, colour: null, quantity: 1 };
        const line = {
            item_name: 'Care set',
            quantity: 1,
            parts: [
                { ...part, item_name: 'Linen Spray, 200 ml' },
                { ...part, item_name: 'Wire, Red, 10 m', quantity: 2 },
            ].map((p) => ({ ...p, item_kind: 'product' })),
        } as SaleLine;
        render(<SoldParts line={line} />);
        expect(names('In Care set')).toEqual([
            'Linen Spray, 200 ml× 1',
            'Wire, Red, 10 m× 2',
        ]);
    });

    it('f025 AS6-2 is named in the order, apart from another one', () => {
        render(
            <>
                <h2 id="bought">Bought</h2>
                <Bought
                    items={[
                        bought('service', 'Deep Cleaning, White'),
                        bought('service', 'Deep Cleaning, Colored', {
                            line: 2,
                            quantity: 2,
                        }),
                    ]}
                    labelledBy="bought"
                    tz="Asia/Manila"
                />
            </>,
        );
        expect(names('Bought')).toEqual([
            'Deep Cleaning, White× 1',
            'Deep Cleaning, Colored× 2',
        ]);
    });
});
