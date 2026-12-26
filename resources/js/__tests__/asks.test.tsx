import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { FormEvent, ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import ItemForm from '@/components/ItemForm';
import Catalogue from '@/pages/Catalogue';
import type { CatalogueItem, ItemKind } from '@/types';
import { inShop, item, wideWindow } from './setupPages';

// What an item asks for when it is sold, in its form and in the price list (021 US1). Inertia's
// `<Form>` is stood in for by one that keeps what was sent.

const wire = vi.hoisted(() => ({ sent: [] as Record<string, unknown>[] }));

vi.mock('@inertiajs/react', async () => ({
    ...(await import('./setupPages')).inertia,
    Form: ({ children }: { children: (state: object) => ReactNode }) => (
        <form
            onSubmit={(e: FormEvent<HTMLFormElement>) => {
                e.preventDefault();
                wire.sent.push(
                    Object.fromEntries(new FormData(e.currentTarget)),
                );
            }}
        >
            {children({ errors: {}, processing: false })}
        </form>
    ),
}));

/** A narrow window: its width decides between the rows and the table. */
const narrowWindow = (media: string) => ({
    ...wideWindow(media),
    matches: !wideWindow(media).matches,
});

const pictures = {
    icons: {
        service: [{ icon: 'stars', name: 'Stars' }],
        product: [{ icon: 'sachet', name: 'Sachet' }],
    },
    colours: [{ colour: 0, name: 'Violet' }],
};

beforeEach(() => {
    wire.sent.length = 0;
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
    // The list of kinds is opened with the pointer, which jsdom has little of.
    Element.prototype.hasPointerCapture ??= () => false;
    Element.prototype.scrollIntoView ??= () => {};
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

function form(kinds: ItemKind[], saved?: Partial<CatalogueItem>) {
    render(
        <ItemForm
            onOpen={() => {}}
            families={[]}
            shopId="s1"
            kinds={kinds}
            pictures={pictures}
            suggestedColour={0}
            items={[]}
            currency="PHP"
            item={
                saved &&
                item({ kind: kinds[0], name: 'Shoe cleaning', ...saved })
            }
            onClose={() => {}}
        />,
    );
}

const choices = (label: string) =>
    screen.queryByRole('radiogroup', { name: label });
const on = (label: string) =>
    within(choices(label)!).getByRole('radio', { checked: true }).textContent;
const pick = (label: string, name: string) =>
    fireEvent.click(within(choices(label)!).getByRole('radio', { name }));
const tracked = () => screen.queryByRole('switch', { name: 'Track in Queue' });
const says = (control: HTMLElement) =>
    document.getElementById(control.getAttribute('aria-describedby')!)
        ?.textContent;
function send(button: string) {
    fireEvent.click(screen.getByRole('button', { name: button }));

    return wire.sent[0];
}

describe('what an item asks for, in its form', () => {
    it("f021 AS1-1 a new service offers Photo and Name on the bag, both on Don't ask", () => {
        form(['service']);

        for (const label of ['Photo', 'Name on the bag']) {
            expect(
                within(choices(label)!)
                    .getAllByRole('radio')
                    .map((r) => r.textContent),
            ).toEqual(["Don't ask", 'Optional', 'Required']);
            expect(on(label)).toBe("Don't ask");
        }

        expect(says(choices('Photo')!)).toBe(
            'The tablet asks for a photo when this is sold.',
        );
        expect(says(choices('Name on the bag')!)).toBe(
            'One name is asked for the whole sale.',
        );

        pick('Photo', 'Required');
        // Pressing the one that is on leaves it on.
        pick('Photo', 'Required');
        pick('Name on the bag', 'Optional');
        expect(send('Add the item')).toMatchObject({
            asks_photo: 'required',
            asks_name: 'optional',
            tracked: '0',
        });
    });

    it.each(['washer', 'dryer'] as const)(
        'f021 AS1-2 a new %s has an optional name and no photo',
        (kind) => {
            form([kind]);
            expect(on('Photo')).toBe("Don't ask");
            expect(on('Name on the bag')).toBe('Optional');
        },
    );

    it.each([
        ['product', 'Nothing is asked for a product.'],
        ['package', 'A package asks for what its items ask for.'],
    ] as const)('f021 AS1-3 a %s offers neither', (kind, line) => {
        for (const saved of [undefined, { asks_name: 'no' as const }]) {
            form([kind], saved);
            expect(choices('Photo')).toBeNull();
            expect(choices('Name on the bag')).toBeNull();
            expect(tracked()).toBeNull();
            expect(screen.getByText(line)).toBeTruthy();
            const sent = send(saved ? 'Save' : 'Add the item');
            expect(sent).not.toHaveProperty('asks_photo');
            expect(sent).not.toHaveProperty('asks_name');
            expect(sent).not.toHaveProperty('tracked');
            wire.sent.length = 0;
            cleanup();
        }
    });

    it('f021 AS1-6 changed to a product while adding, the settings go', () => {
        form(['service', 'product', 'washer']);
        pick('Photo', 'Required');
        fireEvent.click(tracked()!);
        const become = (kind: string) => {
            fireEvent.keyDown(
                screen.getByRole('combobox', { name: 'Sold for' }),
                { key: 'Enter' },
            );
            fireEvent.click(screen.getByRole('option', { name: kind }));
        };
        become('Product');
        expect(choices('Photo')).toBeNull();
        expect(
            screen.getByText('Nothing is asked for a product.'),
        ).toBeTruthy();
        become('Service');
        expect(on('Photo')).toBe("Don't ask");
        expect(tracked()!.getAttribute('aria-checked')).toBe('false');
        become('Product');
        expect(send('Add the item')).not.toHaveProperty('asks_photo');
    });

    it('f021 AS1-7 Track in Queue is for a service only, and off for a new one', () => {
        form(['service']);
        expect(tracked()!.getAttribute('aria-checked')).toBe('false');
        expect(says(tracked()!)).toBe(
            'Each sale of it is followed in the Queue until it is released.',
        );
        fireEvent.click(tracked()!);
        expect(send('Add the item')).toMatchObject({ tracked: '1' });
        cleanup();

        for (const kind of ['washer', 'dryer'] as const) {
            form([kind]);
            expect(tracked()).toBeNull();
            cleanup();
        }
    });

    it('f021 AS1-8 turning tracking off says what happens to the orders of now', () => {
        form(['service'], { asks_photo: 'required', tracked: true });
        expect(on('Photo')).toBe('Required');
        fireEvent.click(tracked()!);
        expect(says(tracked()!)).toBe(
            'Orders already in the Queue stay until they are released.',
        );
        expect(send('Save')).toMatchObject({
            asks_photo: 'required',
            tracked: '0',
        });
    });
});

describe('what an item asks for, in the price list', () => {
    const items = [
        item({ id: 'w', name: 'Wash' }),
        item({
            id: 's',
            name: 'Shoe cleaning',
            kind: 'service',
            asks_photo: 'required',
            asks_name: 'required',
            tracked: true,
        }),
        item({
            id: 'i',
            name: 'Ironing',
            kind: 'service',
            asks_photo: 'optional',
            asks_name: 'no',
        }),
        item({ id: 'f', name: 'Folding', kind: 'service', asks_name: 'no' }),
    ];

    const signsAreShown = (matchMedia: typeof wideWindow) => {
        vi.stubGlobal('matchMedia', matchMedia);
        render(
            <Catalogue
                families={[]}
                items={items}
                kinds={['washer']}
                pictures={pictures}
                suggested_colour={0}
            />,
        );
        const signs = (id: string) =>
            [
                ...document
                    .getElementById(`item-${id}`)!
                    .querySelectorAll('[data-slot=badge]'),
            ].map((s) => s.textContent);
        expect(signs('w')).toEqual(['Name (optional)']);
        expect(signs('s')).toEqual(['Photo', 'Name', 'Tracked']);
        expect(signs('i')).toEqual(['Photo (optional)']);
        expect(signs('f')).toEqual([]);
    };

    it('f021 AS1-5 a wide list has a sign for each', () => {
        signsAreShown(wideWindow);
    });

    it('f021 AS1-5 a narrow list has a sign for each', () => {
        signsAreShown(narrowWindow);
    });
});
