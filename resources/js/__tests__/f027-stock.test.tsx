import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import ClosingTile from '@/components/ClosingTile';
import PackAmount from '@/components/PackAmount';
import SaleList from '@/components/SaleList';
import StockUnits from '@/components/StockUnits';
import { Collapsible } from '@/components/ui/collapsible';
import UsedTile from '@/components/uses/UsedTile';
import { NOTHING_TYPED, comesInText, typedUnits } from '@/lib/packs';
import { entryUseText } from '@/lib/usesText';
import type { Pack, Sale, SaleUse, StockEntryRow } from '@/types';

// What was used, in the stock and in a sale (027 US5), and units with packs (US6).

vi.mock('@inertiajs/react', () => ({
    Link: ({ href, children }: { href: string; children: React.ReactNode }) => (
        <a href={href}>{children}</a>
    ),
    usePage: () => ({
        props: { role: 'owner', currentShop: { time_zone: 'Asia/Manila' } },
    }),
}));

afterEach(cleanup);

const JUG: Pack = { name: 'jug', units: 4_000 };
const USED = [
    { item_id: 'wash', name: 'Wash', units: 252, put_back: 3 },
    { item_id: 'hot', name: 'Hot wash', units: 1_058, put_back: 0 },
];

describe('f027 AS5-1 the units used', () => {
    it('f027 AS5-1 are a figure of their own', () => {
        render(
            <Collapsible>
                <dl>
                    <UsedTile
                        units={0}
                        used={[]}
                        unit="sachet"
                        shown={null}
                        onShow={() => {}}
                    />
                </dl>
            </Collapsible>,
        );
        expect(screen.getByText('Used').nextSibling?.textContent).toBe('0');
        expect(screen.queryByRole('button')).toBeNull();
    });
});

describe('f027 AS5-2 how much each service used', () => {
    function Tile({ onShow }: { onShow: (id: string | null) => void }) {
        const [shown, setShown] = useState<string | null>(null);

        return (
            <Collapsible>
                <dl>
                    <UsedTile
                        units={-1_307}
                        used={USED}
                        unit="sachet"
                        shown={shown}
                        onShow={(id) => {
                            onShow(id);
                            setShown(id);
                        }}
                    />
                </dl>
            </Collapsible>
        );
    }

    it('f027 AS5-2 opens to each service, with what voids put back', () => {
        render(<Tile onShow={() => {}} />);
        expect(screen.getByText('−1,307')).toBeTruthy();
        expect(screen.queryByRole('list')).toBeNull();

        const open = screen.getByRole('button', { name: 'By service' });
        fireEvent.click(open);
        expect(open.getAttribute('aria-expanded')).toBe('true');
        expect(
            within(screen.getByRole('list', { name: 'Used by service' }))
                .getAllByRole('listitem')
                .map((row) => row.textContent),
        ).toEqual([
            'Wash252 sachet, 3 put backEntries',
            'Hot wash1,058 sachetEntries',
        ]);
    });

    it('f027 AS5-2 leads to the entries of one service, and back to all', () => {
        const onShow = vi.fn();
        render(<Tile onShow={onShow} />);
        fireEvent.click(screen.getByRole('button', { name: 'By service' }));
        const entries = screen.getByRole('button', { name: 'Entries of Wash' });
        fireEvent.click(entries);
        expect(onShow).toHaveBeenLastCalledWith('wash');
        expect(entries.getAttribute('aria-pressed')).toBe('true');
        fireEvent.click(entries);
        expect(onShow).toHaveBeenLastCalledWith(null);
    });
});

describe('f027 AS5-3 what a sale used', () => {
    const NOW = Date.UTC(2026, 11, 27, 2);
    const sale = (used: SaleUse[] | undefined, state: Sale['state']) =>
        ({
            id: 'sale1',
            order: null,
            ts_ms: NOW,
            arrived_ms: NOW,
            time_certain: true,
            recorded_by: 'ana',
            payment: 'cash',
            method: null,
            photo: 'none',
            total: { minor: 6_000, text: '₱60.00' },
            lines: [],
            state,
            voids: [],
            can_request_void: false,
            owed: false,
            payments: [],
            photo_changes: [],
            used,
        }) as unknown as Sale;
    const list = (used?: SaleUse[], state: Sale['state'] = 'recorded') =>
        render(<SaleList sales={[sale(used, state)]} tz="Asia/Manila" />);
    const ONE: SaleUse = {
        product_id: 'ariel',
        name: 'Ariel',
        unit: 'sachet',
        units: 2,
        by: 'Wash',
    };
    const open = () => {
        fireEvent.click(screen.getByRole('button', { name: 'Used' }));

        return within(screen.getByRole('list', { name: 'Used' }))
            .getAllByRole('listitem')
            .map((row) => row.textContent);
    };

    it('f027 AS5-3 is closed at first, and says how much by which item', () => {
        list([ONE]);
        expect(screen.queryByText('2 sachet Ariel')).toBeNull();
        expect(open()).toEqual(['2 sachet Ariel, by Wash']);
    });

    it('f027 AS5-3 is marked as put back in a voided sale', () => {
        list([ONE], 'voided');
        expect(open()).toEqual(['2 sachet Ariel, by WashPut back']);
    });

    it('f027 AS5-3 is not there when nothing was used', () => {
        list([]);
        list();
        expect(screen.queryByRole('button', { name: 'Used' })).toBeNull();
    });

    it('f027 AS5-3 an entry of the stock names the item', () => {
        const entry = (type: string, used_by_name: string | null) =>
            entryUseText({ type, used_by_name } as StockEntryRow['entry']);
        expect(entry('used', 'Wash')).toBe('By Wash');
        expect(entry('voided_back', 'Wash')).toBe('Void, used by Wash');
        expect(entry('voided_back', null)).toBeNull();
        expect(entry('sold', null)).toBeNull();
    });
});

describe('f027 AS6-2 typing packs and units', () => {
    const typed = { now: NOTHING_TYPED };

    function Amount({ pack, error }: { pack: Pack | null; error?: string }) {
        const [value, setValue] = useState(NOTHING_TYPED);

        return (
            <PackAmount
                id="units"
                label="Units received"
                unit="ml"
                pack={pack}
                value={value}
                onChange={(to) => {
                    typed.now = to;
                    setValue(to);
                }}
                error={error}
            />
        );
    }
    const type = (name: string, value: string) =>
        fireEvent.change(screen.getByRole('textbox', { name }), {
            target: { value },
        });

    it('f027 AS6-2 says together what two fields make', () => {
        render(<Amount pack={JUG} />);
        expect(
            screen.getByRole('group', { name: 'Units received' }),
        ).toBeTruthy();
        expect(screen.getByText('1 jug is 4,000 ml')).toBeTruthy();
        type('Jugs', '2');
        expect(screen.getByText('Together 8,000 ml')).toBeTruthy();
        type('ml', '1500');
        expect(screen.getByText('Together 9,500 ml')).toBeTruthy();
        expect(typedUnits(JUG, typed.now)).toBe(9_500);
    });

    it('f027 AS6-2 is one field without a pack', () => {
        render(<Amount pack={null} error="Type how many." />);
        expect(screen.getAllByRole('textbox')).toHaveLength(1);
        type('Units received', '12');
        expect(typedUnits(null, typed.now)).toBe(12);
        expect(screen.getByText('Type how many.')).toBeTruthy();
    });

    it('f027 AS6-2 empty is not 0', () => {
        expect(typedUnits(JUG, NOTHING_TYPED)).toBeNull();
        expect(typedUnits(null, { packs: '2', units: '' })).toBeNull();
        expect(typedUnits(JUG, { packs: '', units: '0' })).toBe(0);
    });
});

describe('f027 AS6-3 units with their packs', () => {
    const text = (element: React.ReactElement) =>
        render(element).container.textContent;

    it('f027 AS6-3 are in the list and at the end of the days', () => {
        expect(text(<StockUnits units={5_500} unit="ml" pack={JUG} />)).toBe(
            '5,500 ml1 jug and 1,500 ml',
        );
        expect(text(<StockUnits units={40} unit={null} pack={null} />)).toBe(
            '40',
        );
        expect(text(<ClosingTile units={8_000} unit="ml" pack={JUG} />)).toBe(
            'Closing8,0002 jugs',
        );
        expect(comesInText(JUG, 'ml')).toBe('Comes in: jug of 4,000 ml');
    });

    it('f027 AS2-8 below zero is marked, without packs', () => {
        expect(text(<StockUnits units={-30} unit="ml" pack={JUG} />)).toBe(
            '−30 ml',
        );
        expect(text(<ClosingTile units={-30} unit="ml" pack={JUG} />)).toBe(
            'Closing−30Below zero',
        );
    });
});
