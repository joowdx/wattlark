import { cleanup, render, screen, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import DataTable from '@/components/DataTable';
import Empty from '@/components/Empty';
import Mosaic from '@/components/Mosaic';
import PageHeader from '@/components/PageHeader';
import StatTile from '@/components/StatTile';
import Tabs from '@/components/Tabs';

// The parts every page of the new look is built from (011 contracts/web-ui.md "Parts").

vi.mock('@inertiajs/react', () => ({
    Link: ({
        href,
        children,
        ...rest
    }: {
        href: string;
        children: ReactNode;
    }) => (
        <a href={href} {...rest}>
            {children}
        </a>
    ),
}));

afterEach(cleanup);

describe('PageHeader', () => {
    it('says the section, the title once as the heading, and the facts', () => {
        render(
            <PageHeader label="Status" title="2 running">
                3 ready · 1 offline
            </PageHeader>,
        );

        expect(
            screen.getAllByRole('heading').map((h) => h.textContent),
        ).toEqual(['2 running']);
        expect(screen.getByText('Status')).toBeTruthy();
        expect(screen.getByText('3 ready · 1 offline')).toBeTruthy();
    });
});

describe('Mosaic', () => {
    const tiles = (count: number) => {
        const of = Array.from({ length: count }, (_, colour) => ({
            kind: 'product' as const,
            colour,
        }));
        const { container } = render(<Mosaic of={of} />);

        return container.firstElementChild!.childElementCount;
    };

    it.each([
        [1, 1],
        [2, 4],
        [3, 4],
        [6, 4],
    ])('leaves no empty square with %i pictures', (count, shown) => {
        expect(tiles(count)).toBe(shown);
    });
});

describe('Tabs', () => {
    it('marks the current page and says what each count is', () => {
        render(
            <Tabs
                label="Sales"
                items={[
                    { href: '/shifts', label: 'Shifts', current: true },
                    {
                        href: '/voids',
                        label: 'Voids',
                        count: 1,
                        countLabel: '1 waiting',
                    },
                    { href: '/stock', label: 'Stock', count: 0 },
                ]}
            />,
        );
        const nav = screen.getByRole('navigation', { name: 'Sales' });
        const links = within(nav).getAllByRole('link');

        expect(links.map((a) => a.getAttribute('aria-current'))).toEqual([
            'page',
            null,
            null,
        ]);
        expect(
            screen.getByRole('link', { name: 'Voids, 1 waiting' }),
        ).toBeTruthy();
        expect(links[2].textContent).toBe('Stock');
    });
});

describe('StatTile', () => {
    it('names its number', () => {
        render(
            <dl>
                <StatTile label="Power now" value="1,235 W" />
            </dl>,
        );

        expect(screen.getByRole('term').textContent).toBe('Power now');
        expect(screen.getByRole('definition').textContent).toBe('1,235 W');
    });
});

describe('DataTable', () => {
    const rows = [
        { id: 'a', who: 'jun', cash: '₱ 120.00' },
        { id: 'b', who: 'ana', cash: '' },
    ];

    function table() {
        render(
            <DataTable
                label="Shifts"
                rows={rows}
                rowKey={(r) => r.id}
                columns={[
                    { key: 'who', label: 'Attendant', cell: (r) => r.who },
                    {
                        key: 'cash',
                        label: 'Cash',
                        align: 'end',
                        cell: (r) => r.cash,
                    },
                ]}
            />,
        );

        return screen.getByRole('table', { name: 'Shifts' });
    }

    it('stays a table to a screen reader when it is drawn as cards', () => {
        const t = table();

        expect(
            within(t)
                .getAllByRole('columnheader')
                .map((h) => h.textContent),
        ).toEqual(['Attendant', 'Cash']);
        expect(within(t).getAllByRole('row')).toHaveLength(3);

        // `display` other than table takes the roles away, so each part states its own.
        for (const [tag, role] of [
            ['table', 'table'],
            ['thead', 'rowgroup'],
            ['tbody', 'rowgroup'],
            ['tr', 'row'],
            ['th', 'columnheader'],
            ['td', 'cell'],
        ]) {
            const parts = [...document.querySelectorAll(tag)];

            expect(parts.length, tag).toBeGreaterThan(0);
            expect(
                parts.every((p) => p.getAttribute('role') === role),
                tag,
            ).toBe(true);
        }
    });

    it('puts the column name in each cell for the eye only', () => {
        const cells = within(table()).getAllByRole('cell');
        const name = cells[1].querySelector('[data-column]');

        expect(name?.textContent).toBe('Cash');
        expect(name?.getAttribute('aria-hidden')).toBe('true');
        expect(cells[1].textContent).toContain('₱ 120.00');
    });
});

describe('Empty', () => {
    it('says what is missing and offers to add it', () => {
        render(
            <Empty action={{ href: '/meters', label: 'Add meters' }}>
                No machines yet.
            </Empty>,
        );

        expect(screen.getByText('No machines yet.')).toBeTruthy();
        expect(
            screen
                .getByRole('link', { name: 'Add meters' })
                .getAttribute('href'),
        ).toBe('/meters');
    });
});
