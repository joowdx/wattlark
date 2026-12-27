import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import PickTiles from '@/components/pick/PickTiles';
import SaleLineFields from '@/components/SaleLineFields';
import { useSaleLines } from '@/hooks/useSaleLines';
import { startingAsks } from '@/lib/asks';
import type { CounterItem, PackagePart } from '@/types';

// One way of picking (024 US7): tiles for the choices of a package, and for add-ons.

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const sold = (
    id: string,
    kind: CounterItem['kind'],
    name: string,
    more: Partial<CounterItem> = {},
): CounterItem => ({
    id,
    kind,
    name,
    price: { minor: 10_000, text: '₱100.00' },
    ...startingAsks(kind),
    tracked: false,
    icon: null,
    colour: null,
    unit: null,
    on_hand: null,
    low: null,
    ...more,
});
const product = (id: string, name: string, on_hand: number) =>
    sold(id, 'product', name, { unit: 'sachet', on_hand, low: false });
const DETERGENT: PackagePart = {
    name: 'Detergent',
    quantity: 1,
    items: ['ariel', 'surf', 'tide', 'hand'],
    usual: 'ariel',
};
const WASH: PackagePart = {
    name: null,
    quantity: 1,
    items: ['wash'],
    usual: 'wash',
};
const FULL = sold('full', 'package', 'Full', { parts: [WASH, DETERGENT] });
const RUG = sold('rug', 'service', 'Rug', { asks_photo: 'optional' });
const OTHERS = [
    RUG,
    sold('wash', 'washer', 'Wash'),
    product('ariel', 'Ariel', 34),
    product('surf', 'Surf', 12),
    product('tide', 'Tide', 0),
    sold('hand', 'service', 'Hand soap'),
];

/** The lines of a sale, with a button that adds each of the first two items. */
function Lines({ full = FULL }: { full?: CounterItem }) {
    const items = [full, ...OTHERS];
    const sale = useSaleLines(items);

    return (
        <>
            {[full, RUG].map((item) => (
                <button key={item.id} onClick={() => sale.add(item)}>
                    Add {item.name}
                </button>
            ))}
            <p>{sale.picked ? 'All picked' : 'Not picked'}</p>
            <ul aria-label="This sale">
                {sale.lines.map((line) => (
                    <SaleLineFields
                        key={line.key}
                        shopId="shop-1"
                        line={line}
                        items={items}
                        families={[]}
                        currency="PHP"
                        error={() => undefined}
                        photoLimit={{ bytes: 1, message: '' }}
                        hasMore
                        canPick={(at, id) => sale.canPick(line, at, id)}
                        onQuantity={() => {}}
                        onQuantityDone={() => {}}
                        onTakeOff={() => {}}
                        onPick={(at, id) => sale.pick(line, at, id)}
                        left={sale.leftOf}
                        canBecome={() => true}
                        onVariant={() => {}}
                        onTake={sale.take}
                        onErase={sale.erase}
                        addOnLimits={(addOn) => sale.addOnLimits(line, addOn)}
                        onAddOn={() => {}}
                        onRemove={() => {}}
                    />
                ))}
            </ul>
        </>
    );
}

const press = (name: string | RegExp) =>
    fireEvent.click(screen.getByRole('button', { name }));
const opened = () => {
    render(<Lines />);
    press('Add Full');
    press(/^Detergent/);

    return within(screen.getByRole('dialog'));
};
const tile = (name: RegExp) =>
    screen.getByRole<HTMLButtonElement>('radio', { name });
const picture = (el: Element) => el.querySelector('[data-picture]')!;

describe('what there is to pick from', () => {
    it('f024 AS7-1 is a tile for each, with its picture, its name and the units of a product', () => {
        const dialog = opened();
        const tiles = dialog.getAllByRole('radio');
        expect(tiles.map((t) => t.textContent)).toEqual([
            'Ariel34 on hand',
            'Surf12 on hand',
            'TideNone on hand',
            'Hand soap',
        ]);
        expect(
            tiles.map((t) => picture(t).getAttribute('data-picture')),
        ).toEqual(['product', 'product', 'product', 'service']);
        // One size at every width, and three in a row where the window is too narrow for it.
        const { classList } = dialog.getByRole('radiogroup', {
            name: 'Detergent',
        });
        expect(classList).toContain('grid-cols-[repeat(auto-fill,6.75rem)]');
        expect(classList).toContain('max-[420px]:grid-cols-3');
    });

    it('f024 AS7-3 has a ring and a tick on what is picked, and says so', () => {
        opened();
        const ariel = tile(/^Ariel/);
        expect(ariel.getAttribute('aria-checked')).toBe('true');
        expect(ariel.querySelector('.ring-primary')).toBeTruthy();
        expect(ariel.querySelector('svg.lucide-check')).toBeTruthy();
        const surf = tile(/^Surf/);
        expect(surf.getAttribute('aria-checked')).toBe('false');
        expect(surf.querySelector('.ring-primary, .lucide-check')).toBeNull();
    });

    it('f024 AS7-4 is dimmed in its place and says why when it cannot be picked', () => {
        opened();
        const tide = tile(/None on hand$/);
        expect(tide.disabled).toBe(true);
        expect(picture(tide).classList).toContain('opacity-40');
        expect(screen.getAllByRole('radio')[2]).toBe(tide);
    });

    it('f024 AS7-9 is in a dialog from 768 px, and comes from the bottom below that', () => {
        const at = (width: number) => {
            vi.stubGlobal('matchMedia', (media: string) => ({
                matches: width >= Number(/min-width: (\d+)px/.exec(media)![1]),
                addEventListener: () => {},
                removeEventListener: () => {},
            }));
            opened();
            const { slot } = screen.getByRole('dialog').dataset;
            cleanup();

            return slot;
        };
        expect(at(768)).toBe('dialog-content');
        expect(at(767)).toBe('sheet-content');
    });

    it('f024 AS7-10 cuts off no name, value or price', () => {
        opened();

        for (const el of screen
            .getByRole('dialog')
            .querySelectorAll('[role=radio], [role=radio] *')) {
            expect(el.getAttribute('class') ?? '').not.toMatch(
                /truncate|line-clamp/,
            );
        }

        expect(tile(/^Hand/).classList).toContain('whitespace-normal');
        expect(
            screen.getByText('Hand soap').classList.contains('wrap-anywhere'),
        ).toBe(true);
    });
});

describe('a choice in the line of a package', () => {
    it('f024 AS7-5 is a button with its name, its pick and the picture of that', () => {
        render(<Lines />);
        press('Add Full');
        const button = screen.getByRole('button', {
            name: 'Detergent: Ariel, change',
        });
        expect(button.textContent).toBe('DetergentAriel');
        expect(picture(button)).toBeTruthy();
    });

    it('f024 AS7-5 a tap opens that choice alone, and a tap on a tile picks and closes', () => {
        const dialog = opened();
        expect(dialog.getByRole('heading').textContent).toBe('Detergent');
        expect(dialog.getByText('In Full, at the same price')).toBeTruthy();
        fireEvent.click(tile(/^Surf/));
        expect(screen.queryByRole('dialog')).toBeNull();
        press('Detergent: Surf, change');
        fireEvent.click(tile(/^Surf/));
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(
            screen.getByRole('button', { name: 'Detergent: Surf, change' }),
        ).toBeTruthy();
    });

    it('f024 AS7-6 says what to choose when its pick is gone', () => {
        const { rerender } = render(<Lines />);
        press('Add Full');
        const without = { ...DETERGENT, items: ['surf', 'hand'] };
        rerender(<Lines full={{ ...FULL, parts: [WASH, without] }} />);
        const button = screen.getByRole('button', { name: 'Choose detergent' });
        expect(button.querySelector('.text-warning')).toBeTruthy();
        expect(screen.getByText('Not picked')).toBeTruthy();
        fireEvent.click(button);
        fireEvent.click(tile(/^Hand/));
        expect(screen.getByText('All picked')).toBeTruthy();
    });

    it('f024 AS7-11 every line has its picture level with its name, and one indent below', () => {
        render(<Lines />);
        press('Add Full');
        press('Add Rug');
        const lines = [
            ...screen.getByRole('list', { name: 'This sale' }).children,
        ];
        expect(lines).toHaveLength(2);

        for (const line of lines) {
            const [head, below] = line.children;
            expect(head.classList).toContain('items-start');
            expect(below.classList).toContain('pl-5');
            expect(below.outerHTML).not.toMatch(/(phone|tablet):pl-/);
        }
    });
});

/** Add-ons as they are picked: Laces can be more than one, Rush only once. */
function Several({ most = 99 }: { most?: number }) {
    const [laces, setLaces] = useState(0);
    const [rush, setRush] = useState(false);

    return (
        <PickTiles
            label="Add-ons"
            several
            tiles={[
                {
                    item: product('laces', 'Laces', 9),
                    picked: laces > 0,
                    count: laces || undefined,
                    about: ['₱99.00', '9 on hand'],
                    counter:
                        laces > 0
                            ? {
                                  onLess: () => setLaces(laces - 1),
                                  onMore:
                                      laces < most
                                          ? () => setLaces(laces + 1)
                                          : undefined,
                              }
                            : undefined,
                },
                {
                    item: sold('rush', 'service', 'Rush'),
                    picked: rush,
                    about: ['₱150.00'],
                },
            ]}
            onTap={(id) =>
                id === 'rush' ? setRush(!rush) : setLaces(laces || 1)
            }
        />
    );
}

describe('several to pick', () => {
    const laces = () => screen.getAllByRole('button', { name: /Laces/ })[0];

    it('f024 AS7-1 have their price too', () => {
        render(<Several />);
        expect(laces().textContent).toBe('Laces₱99.009 on hand');
    });

    it('f024 AS7-3 are each on or off', () => {
        render(<Several />);
        press(/^Rush/);
        press(/^Laces/);
        const pressed = screen.getAllByRole('button', { pressed: true });
        expect(pressed.map((b) => b.textContent)).toEqual([
            '1 takenLaces₱99.009 on hand',
            'Rush₱150.00',
        ]);
        press(/^Rush/);
        expect(screen.getAllByRole('button', { pressed: true })).toHaveLength(
            1,
        );
    });

    it('f024 AS7-12 show how many on the picture, with one less and one more at its foot', () => {
        render(<Several most={3} />);
        expect(screen.queryByRole('button', { name: /^One/ })).toBeNull();
        press(/^Laces/);
        press('One more Laces');
        expect(laces().textContent).toMatch(/^2 taken/);
        fireEvent.keyDown(laces(), { key: '+' });
        expect(laces().textContent).toMatch(/^3 taken/);
        expect(
            screen.getByRole<HTMLButtonElement>('button', {
                name: 'One more Laces',
            }).disabled,
        ).toBe(true);
        fireEvent.keyDown(laces(), { key: '-' });
        press('One less Laces');
        press('One less Laces');
        expect(laces().getAttribute('aria-pressed')).toBe('false');
        expect(screen.queryByRole('button', { name: /^One/ })).toBeNull();
    });
});
