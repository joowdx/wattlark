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

const QUEUES = [
    { id: 'q1', name: 'Shoes' },
    { id: 'q2', name: 'Ironing' },
];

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
            queues={QUEUES}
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
const queueField = () => screen.queryByRole('combobox', { name: 'Queue' });
const choose = (field: string, option: string) => {
    fireEvent.keyDown(screen.getByRole('combobox', { name: field }), {
        key: 'Enter',
    });
    fireEvent.click(screen.getByRole('option', { name: option }));
};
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
            queue_id: '',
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
            expect(queueField()).toBeNull();
            expect(screen.getByText(line)).toBeTruthy();
            const sent = send(saved ? 'Save' : 'Add the item');
            expect(sent).not.toHaveProperty('asks_photo');
            expect(sent).not.toHaveProperty('asks_name');
            expect(sent).not.toHaveProperty('queue_id');
            wire.sent.length = 0;
            cleanup();
        }
    });

    it('f021 AS1-6 changed to a product while adding, the settings go', () => {
        form(['service', 'product', 'washer']);
        pick('Photo', 'Required');
        choose('Queue', 'Shoes');
        const become = (kind: string) => choose('Sold for', kind);
        become('Product');
        expect(choices('Photo')).toBeNull();
        expect(
            screen.getByText('Nothing is asked for a product.'),
        ).toBeTruthy();
        become('Service');
        expect(on('Photo')).toBe("Don't ask");
        expect(queueField()!.textContent).toBe('None');
        become('Product');
        expect(send('Add the item')).not.toHaveProperty('asks_photo');
    });

    it('f021 AS1-7, f028 AS2-1 a service goes to a queue or to none, and a new one to none', () => {
        form(['service']);
        expect(screen.queryByText('Track in Queue')).toBeNull();
        expect(queueField()!.textContent).toBe('None');
        expect(says(queueField()!)).toBe(
            'It is sold and does not go to the Queue.',
        );
        fireEvent.keyDown(queueField()!, { key: 'Enter' });
        expect(screen.getAllByRole('option').map((o) => o.textContent)).toEqual(
            ['None', 'Shoes', 'Ironing'],
        );
        fireEvent.click(screen.getByRole('option', { name: 'Shoes' }));
        expect(says(queueField()!)).toBe(
            'Each sale of it is in this queue until it is released.',
        );
        expect(send('Add the item')).toMatchObject({ queue_id: 'q1' });
        cleanup();

        for (const kind of ['washer', 'dryer'] as const) {
            form([kind]);
            expect(queueField()).toBeNull();
            cleanup();
        }
    });

    it('f021 AS1-8, f028 AS2-1 a service in a queue can go to another or to none', () => {
        form(['service'], { asks_photo: 'required', queue_id: 'q2' });
        expect(on('Photo')).toBe('Required');
        expect(queueField()!.textContent).toBe('Ironing');
        choose('Queue', 'None');
        expect(send('Save')).toMatchObject({
            asks_photo: 'required',
            queue_id: '',
        });
    });

    it('f028 AS2-1 an add-on has a queue too, and all variants have one', () => {
        form(['service'], { sold: 'add_on', queue_id: 'q1' });
        expect(queueField()!.textContent).toBe('Shoes');
        fireEvent.click(screen.getByRole('switch', { name: /variants/i }));
        expect(says(queueField()!)).toBe(
            'Each sale of it is in this queue until it is released. One for all of its variants.',
        );
        expect(screen.getAllByRole('combobox', { name: 'Queue' })).toHaveLength(
            1,
        );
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
            queue_id: 'q1',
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
                queues={QUEUES}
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
        expect(signs('s')).toEqual(['Photo', 'Name']);
        expect(signs('i')).toEqual(['Photo (optional)']);
        expect(signs('f')).toEqual([]);
        // The name of its queue is in place of the sign that it is followed (028 AS2-3).
        expect(
            items.map(
                ({ id }) =>
                    within(document.getElementById(`item-${id}`)!).queryByText(
                        /^Queue: /,
                    )?.textContent,
            ),
        ).toEqual([undefined, 'Queue: Shoes', undefined, undefined]);
    };

    it('f021 AS1-5, f028 AS2-3 a wide list has a sign for each, and the queue', () => {
        signsAreShown(wideWindow);
    });

    it('f021 AS1-5, f028 AS2-3 a narrow list has a sign for each, and the queue', () => {
        signsAreShown(narrowWindow);
    });
});
