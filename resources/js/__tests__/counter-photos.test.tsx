import {
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
    within,
} from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import SaleForm from '@/components/SaleForm';
import { startingAsks } from '@/lib/asks';
import type { CounterItem } from '@/types';

// Photos of what a customer leaves, at the owner's Counter (021 US2).

type Posted = { lines: Record<string, unknown>[] };

const state = vi.hoisted(() => ({
    errors: {} as Record<string, string>,
    posted: [] as Record<string, unknown>[],
}));

vi.mock('@inertiajs/react', async () => {
    const React = await import('react');

    return {
        Link: (props: ComponentProps<'a'>) => <a {...props} />,
        useForm: <T extends Record<string, unknown>>(initial: T) => {
            const [data, setAll] = React.useState(initial);
            const transform = React.useRef(
                (d: T) => d as Record<string, unknown>,
            );

            return {
                data,
                errors: state.errors,
                processing: false,
                setData: (key: keyof T, value: unknown) =>
                    setAll((d) => ({ ...d, [key]: value })),
                transform: (fn: (d: T) => Record<string, unknown>) => {
                    transform.current = fn;
                },
                post: (
                    _url: string,
                    { onError }: { onError: (errors: object) => void },
                ) => {
                    state.posted.push(transform.current(data));
                    onError(state.errors);
                },
                reset: () => setAll(initial),
            };
        },
    };
});

const item = (
    id: string,
    kind: CounterItem['kind'],
    name: string,
    more: Partial<CounterItem> = {},
): CounterItem => ({
    id,
    kind,
    name,
    price: { minor: 25_000, text: '₱250.00' },
    ...startingAsks(kind),
    tracked: false,
    icon: null,
    colour: null,
    unit: null,
    on_hand: null,
    low: null,
    ...more,
});
const SHOES = item('shoes', 'service', 'Shoe cleaning', {
    asks_photo: 'required',
});
const RUG = item('rug', 'service', 'Rug', { asks_photo: 'optional' });
const PRESS = item('press', 'service', 'Ironing');
const one = (id: string) => ({
    name: null,
    quantity: 1,
    items: [id],
    usual: id,
});
const PAIR = item('pair', 'package', 'Fresh pair', {
    parts: [one('press'), one('shoes')],
});
const HELMET = item('helmet', 'service', 'Helmet cleaning', {
    asks_photo: 'required',
});
const RIDER = item('rider', 'package', 'Rider set', {
    parts: [{ ...one('helmet'), quantity: 2 }, one('press')],
});
const LIMIT = { bytes: 1000, message: 'This picture is over 10 MB.' };

const form = (...items: CounterItem[]) => (
    <SaleForm
        shopId="shop-1"
        shiftId={null}
        items={items}
        currency="PHP"
        methods={[]}
        names={[]}
        photoLimit={LIMIT}
        submitKey="k1"
    />
);
const counter = () => render(form(PAIR, PRESS, RUG, SHOES, HELMET, RIDER));

/** What the server answers, one for each file. */
let answers: { status: number; body: string }[] = [];
let sent: { url: string; init: RequestInit }[] = [];

/** A fingerprint of `content` that the server could give. */
const sha = (content: string) =>
    [...content]
        .map((c) => c.charCodeAt(0).toString(16))
        .join('')
        .padEnd(64, '0');
/** The room for photos in a row, in pixels. */
let width = 1000;

const smaller = (body: string) => ({ status: 200, body });
const refused = (message: string) => ({
    status: 422,
    body: JSON.stringify({ errors: { photo: [message] } }),
});

beforeEach(() => {
    state.errors = {};
    state.posted = [];
    answers = [];
    sent = [];
    width = 1000;
    document.cookie = 'XSRF-TOKEN=a%3Db';
    vi.stubGlobal(
        'ResizeObserver',
        class {
            constructor(private seen: (entries: object[]) => void) {}
            observe() {
                this.seen([{ contentRect: { width } }]);
            }
            disconnect() {}
        },
    );
    vi.stubGlobal('fetch', (url: string, init: RequestInit) => {
        sent.push({ url, init });
        const { status, body } = answers.shift()!;

        return Promise.resolve({
            ok: status === 200,
            status,
            headers: new Headers({ ETag: `"${sha(body.slice(0, 32))}"` }),
            arrayBuffer: () =>
                Promise.resolve(new TextEncoder().encode(body).buffer),
            json: () => Promise.resolve(JSON.parse(body)),
        });
    });
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const add = (name: string) => {
    const items = within(screen.getByRole('region', { name: 'Items' }));
    const cards = items.getAllByRole('button');
    fireEvent.click(cards.find((c) => c.textContent?.startsWith(name))!);
};
const lines = () =>
    [
        ...screen.getByRole('list', { name: 'This sale' }).children,
    ] as HTMLElement[];
const line = (at = 0) => within(lines()[at]);
const file = (name: string, size = 3) =>
    new File(['x'.repeat(size)], name, { type: 'image/jpeg' });
const row = (name: string, at = 0) =>
    within(
        line(at)
            .getAllByRole('listitem')
            .find((li) =>
                li.querySelector(`[aria-label="Add photo of ${name}"]`),
            )!,
    );
const onTheWay = () => document.querySelector('[aria-busy=true]');
/** Chooses files, and waits until each has its answer. */
const choose = async (input: Element, ...chosen: File[]) => {
    fireEvent.change(input, { target: { files: chosen } });
    await waitFor(() => expect(onTheWay()).toBeNull());
};
const input = (name: string, at = 0) =>
    lines()[at].querySelector(`input[aria-label="Photo of ${name}"]`)!;
/** Chooses files in the row of `name`, which the server gives back as `contents`. */
const photo = async (name: string, at: number, ...contents: string[]) => {
    answers.push(...contents.map(smaller));
    await choose(input(name, at), ...contents.map((c) => file(`${c}.jpg`)));
};
const small = (at = 0) => line(at).queryAllByRole('button', { name: /^Look/ });
/** The small photos in the row of `name`, by what they show. */
const shown = (name: string, at = 0) =>
    small(at)
        .filter((b) =>
            b.ariaLabel!.replace(/, \d+ more$/, '').endsWith(` of ${name}`),
        )
        .map((b) => atob(b.querySelector('img')!.src.split(',')[1]));
const press = (name: string | RegExp, at = 0) =>
    fireEvent.click(line(at).getByRole('button', { name }));
const quantity = (at = 0) =>
    line(at).getByRole<HTMLInputElement>('textbox', { name: 'Quantity' });
const type = (value: string) =>
    fireEvent.change(quantity(), { target: { value } });
const undo = () =>
    fireEvent.click(screen.getByRole('button', { name: 'Undo' }));
const large = () => within(screen.getByRole('dialog'));
const closed = () =>
    waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
const button = () =>
    screen.getByRole<HTMLButtonElement>('button', { name: 'Record sale' });
const record = () => {
    fireEvent.click(button());

    return (state.posted.at(-1) as Posted).lines;
};
const sentPhotos = (...photos: [piece: number, content: string][]) =>
    photos.map(([piece, content]) => ({ piece, sha256: sha(content) }));

describe('photos at the Counter', () => {
    it('f021 AS2-3 are not asked for by an item that asks for none', () => {
        counter();
        add('Ironing');
        add('Ironing');
        press('One less');
        expect(line().queryByRole('button', { name: /photo/i })).toBeNull();
        expect(line().queryByRole('list')).toBeNull();
        expect(screen.queryByText(/removed/)).toBeNull();
        expect(record()).toEqual([
            { item_id: 'press', quantity: 1, shown_minor: 25_000 },
        ]);
    });

    it('f021 AS2-1 are needed for each item, and it says which one waits', async () => {
        counter();
        add('Helmet cleaning');
        expect(screen.getByText('Helmet cleaning needs a photo')).toBeTruthy();
        add('Helmet cleaning');
        press('One more');
        await photo('Helmet cleaning 1', 0, 'a');
        await photo('Helmet cleaning 2', 0, 'b');
        expect(
            screen.getByText('Helmet cleaning 3 needs a photo'),
        ).toBeTruthy();
        expect(button().disabled).toBe(true);

        await photo('Helmet cleaning 3', 0, 'c');
        expect(screen.queryByText(/needs a photo/)).toBeNull();
        expect(button().disabled).toBe(false);
        expect(record()).toEqual([
            {
                item_id: 'helmet',
                quantity: 3,
                shown_minor: 25_000,
                photos: sentPhotos([1, 'a'], [2, 'b'], [3, 'c']),
            },
        ]);
    });

    it('f021 AS2-13 can be skipped by the owner, item by item', async () => {
        counter();
        add('Shoe cleaning');
        add('Shoe cleaning');
        await photo('Shoe cleaning 1', 0, 'a');
        press('Skip photo of Shoe cleaning 2');
        expect(row('Shoe cleaning 2').getByText('Photo skipped')).toBeTruthy();
        expect(document.activeElement?.ariaLabel).toBe(
            'Add photo of Shoe cleaning 2',
        );
        expect(record()[0]).toMatchObject({
            photos: sentPhotos([1, 'a']),
            skip_photo: true,
        });

        await photo('Shoe cleaning 2', 0, 'b');
        expect(line().queryByText('Photo skipped')).toBeNull();
        expect(record()[0]).not.toHaveProperty('skip_photo');
    });

    it('f021 AS2-2 are offered where they are optional', () => {
        counter();
        add('Rug');
        expect(line().getByRole('button', { name: /^Add photo/ })).toBeTruthy();
        expect(line().queryByRole('button', { name: /^Skip/ })).toBeNull();
        expect(button().disabled).toBe(false);
        expect(record()[0]).toEqual({
            item_id: 'rug',
            quantity: 1,
            shown_minor: 25_000,
        });
    });

    it('f021 AS2-9 are made smaller by the server and shown from a data address', async () => {
        counter();
        add('Shoe cleaning');
        await photo('Shoe cleaning', 0, 'one');
        expect(sent[0].url).toBe('/shops/shop-1/photos');
        const headers = sent[0].init.headers as Record<string, string>;
        expect(headers['X-XSRF-TOKEN']).toBe('a=b');
        const chosen = (sent[0].init.body as FormData).get('photo') as File;
        expect(chosen.name).toBe('one.jpg');
        const img = small()[0].querySelector('img')!;
        expect(img.src).toBe(`data:image/jpeg;base64,${btoa('one')}`);
    });

    it('f021 AS2-13 have a numbered row for each item, also in a package', async () => {
        counter();
        add('Shoe cleaning');
        expect(line().queryByText('1')).toBeNull();
        add('Shoe cleaning');
        expect(lines()).toHaveLength(1);
        expect(line().getAllByRole('listitem')).toHaveLength(2);
        expect(row('Shoe cleaning 1').getByText('1')).toBeTruthy();
        expect(row('Shoe cleaning 2').getByText('2')).toBeTruthy();
        expect(
            row('Shoe cleaning 2').getByRole('button', { name: /^Skip photo/ }),
        ).toBeTruthy();

        add('Rider set');
        add('Rider set');
        expect(line(1).getAllByRole('listitem')).toHaveLength(4);
        expect(line(1).queryByRole('button', { name: /^Remove/ })).toBeNull();
        press('Skip photo of Shoe cleaning 1');
        press('Skip photo of Shoe cleaning 2');
        await photo('Helmet cleaning 1, Rider set', 1, 'a');
        await photo('Helmet cleaning 2, Rider set', 1, 'b');
        await photo('Helmet cleaning 3, Rider set', 1, 'c');
        expect(
            screen.getByText('Helmet cleaning 4, Rider set needs a photo'),
        ).toBeTruthy();
        press('Skip photo of Helmet cleaning 4, Rider set', 1);
        expect(record()[1]).toEqual({
            item_id: 'rider',
            quantity: 2,
            shown_minor: 25_000,
            parts: [
                {
                    item_id: 'helmet',
                    quantity: 2,
                    photos: sentPhotos([1, 'a'], [2, 'b'], [3, 'c']),
                    skip_photo: true,
                },
                { item_id: 'press', quantity: 1 },
            ],
        });
    });

    it('f021 AS2-10 go with their item, and Undo brings both back', async () => {
        counter();
        add('Helmet cleaning');
        add('Helmet cleaning');
        add('Helmet cleaning');
        await photo('Helmet cleaning 1', 0, 'a');
        await photo('Helmet cleaning 2', 0, 'b');
        await photo('Helmet cleaning 3', 0, 'c');
        press('Remove Helmet cleaning 2');
        expect(screen.getByText('Helmet cleaning 2 removed')).toBeTruthy();
        expect(quantity().value).toBe('2');
        expect(shown('Helmet cleaning 1')).toEqual(['a']);
        expect(shown('Helmet cleaning 2')).toEqual(['c']);
        expect(document.activeElement?.tagName).toBe('LI');
        expect(record()[0]).toMatchObject({
            quantity: 2,
            photos: sentPhotos([1, 'a'], [2, 'c']),
        });

        undo();
        expect(screen.queryByText(/removed/)).toBeNull();
        expect(document.activeElement).not.toBe(document.body);
        expect(record()[0]).toMatchObject({
            quantity: 3,
            photos: sentPhotos([1, 'a'], [2, 'b'], [3, 'c']),
        });
    });

    it('f021 AS2-10 go from the end with −, and the last item has no ×', async () => {
        counter();
        add('Helmet cleaning');
        await photo('Helmet cleaning', 0, 'a');
        press('One more');
        await photo('Helmet cleaning 2', 0, 'b');
        press('One less');
        expect(screen.getByText('Helmet cleaning 2 removed')).toBeTruthy();
        expect(shown('Helmet cleaning')).toEqual(['a']);
        expect(line().getAllByRole('button', { name: /^Remove/ })).toHaveLength(
            1,
        );

        press('One more');
        expect(shown('Helmet cleaning 2')).toEqual([]);
        undo();
        expect(shown('Helmet cleaning 2')).toEqual(['b']);
        expect(quantity().value).toBe('3');
    });

    it('f021 AS2-10 go with a whole package, and come back with it', async () => {
        counter();
        add('Rider set');
        add('Rider set');
        await photo('Helmet cleaning 2, Rider set', 0, 'b');
        await photo('Helmet cleaning 3, Rider set', 0, 'c');
        press('One less');
        expect(screen.getByText('Rider set removed')).toBeTruthy();
        expect(line().getAllByRole('listitem')).toHaveLength(2);
        undo();
        expect(shown('Helmet cleaning 2, Rider set')).toEqual(['b']);
        expect(shown('Helmet cleaning 3, Rider set')).toEqual(['c']);
    });

    it('f021 AS2-10 come back with an item that was removed while one was on its way', async () => {
        let arrive: (answer: unknown) => void = () => {};
        vi.stubGlobal(
            'fetch',
            () => new Promise((resolve) => (arrive = resolve)),
        );
        counter();
        add('Rug');
        add('Rug');
        fireEvent.change(input('Rug 1'), {
            target: { files: [file('late.jpg')] },
        });
        expect(onTheWay()).toBeTruthy();
        expect(button().disabled).toBe(true);
        press('Remove Rug 1');
        expect(button().disabled).toBe(false);
        arrive({
            ok: true,
            headers: new Headers({ ETag: `"${sha('late')}"` }),
            arrayBuffer: () =>
                Promise.resolve(new TextEncoder().encode('late').buffer),
        });
        expect(small()).toHaveLength(0);
        undo();
        await waitFor(() => expect(shown('Rug 1')).toEqual(['late']));
        expect(button().disabled).toBe(false);
    });

    it('f021 AS2-5 stay while a quantity is typed, and go when it is done', async () => {
        counter();
        add('Helmet cleaning');
        press('One more');
        await photo('Helmet cleaning 1', 0, 'a');
        await photo('Helmet cleaning 2', 0, 'b');
        type('');
        type('1');
        type('12');
        fireEvent.blur(quantity());
        expect(shown('Helmet cleaning 2')).toEqual(['b']);
        expect(line().getAllByRole('listitem')).toHaveLength(12);

        type('1');
        fireEvent.blur(quantity());
        expect(screen.getByText('11 × Helmet cleaning removed')).toBeTruthy();
        press('One more');
        expect(shown('Helmet cleaning 2')).toEqual([]);
        undo();
        expect(shown('Helmet cleaning 2')).toEqual(['b']);
        expect(quantity().value).toBe('13');
    });

    it('f021 AS2-5 show the rows of a large quantity a few at a time', () => {
        counter();
        add('Helmet cleaning');
        type('99999999');
        const rows = () => line().getAllByRole('listitem').length;
        expect(rows()).toBe(30);
        press('Show 30 more');
        expect(rows()).toBe(60);
        expect(document.activeElement?.tagName).toBe('LI');
        type('61');
        press('Show 1 more');
        expect(rows()).toBe(61);
        expect(line().queryByRole('button', { name: /^Show/ })).toBeNull();
    });

    it('f021 AS2-4 are chosen several at once, five of one item at most', async () => {
        counter();
        add('Shoe cleaning');
        await photo('Shoe cleaning', 0, 'a', 'b');
        expect(shown('Shoe cleaning')).toEqual(['a', 'b']);
        answers.push(...['c', 'd', 'e'].map(smaller));
        await choose(
            input('Shoe cleaning'),
            ...['c', 'd', 'e', 'f', 'g'].map((c) => file(`${c}.jpg`)),
        );
        expect(shown('Shoe cleaning')).toEqual(['a', 'b', 'c', 'd', 'e']);
        expect(sent).toHaveLength(5);
        expect(line().getByRole('alert').textContent).toBe(
            'An item holds up to 5 photos. 2 were not added.',
        );
        expect(line().queryByRole('button', { name: /^Add photo/ })).toBeNull();
    });

    it('f021 AS2-4 have no limit in a sale', async () => {
        counter();
        add('Rug');
        type('5');

        for (let i = 1; i <= 5; i += 1) {
            const five = [1, 2, 3, 4, 5].map((n) => `${i}-${n}`);
            await photo(`Rug ${i}`, 0, ...five);
        }

        expect(small()).toHaveLength(25);
        expect(record()[0].photos).toHaveLength(25);
    });

    it('f021 AS2-4 are not added twice to one item', async () => {
        counter();
        add('Rug');
        await photo('Rug', 0, 'a');
        answers.push(smaller('a'));
        await choose(input('Rug'), file('again.jpg'));
        expect(shown('Rug')).toEqual(['a']);
        expect(line().getByRole('alert').textContent).toBe(
            'again.jpg: This photo is already here.',
        );
    });

    it('f021 AS2-4 are looked at large and removed, and the keyboard stays', async () => {
        counter();
        add('Shoe cleaning');
        await photo('Shoe cleaning', 0, 'a', 'b', 'c', 'd', 'e');
        const second = small()[1];
        fireEvent.click(second);
        expect(large().getByText('Photo 2 of 5')).toBeTruthy();
        expect(large().getByRole<HTMLImageElement>('img').src).toContain(
            btoa('b'),
        );
        fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
        await waitFor(() => expect(document.activeElement).toBe(second));

        fireEvent.click(second);
        fireEvent.click(large().getByRole('button', { name: 'Remove photo' }));
        await closed();
        expect(shown('Shoe cleaning')).toEqual(['a', 'c', 'd', 'e']);
        await waitFor(() =>
            expect(document.activeElement).toBe(
                line().getByRole('button', { name: /^Add photo/ }),
            ),
        );
    });

    it('f021 AS2-4 are replaced in their place', async () => {
        counter();
        add('Shoe cleaning');
        await photo('Shoe cleaning', 0, 'a', 'b', 'c');
        fireEvent.click(small()[1]);
        answers.push(smaller('new'));
        const files = screen.getByRole('dialog').querySelector('input')!;
        expect(files.multiple).toBe(false);
        await choose(files, file('new.jpg'));
        await closed();
        expect(shown('Shoe cleaning')).toEqual(['a', 'new', 'c']);
        await waitFor(() => expect(document.activeElement).toBe(small()[1]));
    });

    it('f021 AS2-12 are on one line, and the last one counts the rest', async () => {
        width = 200;
        counter();
        add('Shoe cleaning');
        await photo('Shoe cleaning', 0, 'a', 'b', 'c', 'd');
        // Three fit: two photos and the button for one more.
        expect(small()).toHaveLength(2);
        expect(small()[1].textContent).toBe('+2');
        expect(small()[1].ariaLabel).toBe(
            'Look at photo 2 of Shoe cleaning, 2 more',
        );

        fireEvent.click(small()[1]);
        const all = large().getAllByRole('button', { name: /^Photo \d/ });
        expect(all).toHaveLength(4);
        fireEvent.click(all[3]);
        expect(large().getByText('Photo 4 of 4')).toBeTruthy();
        expect(all[3].getAttribute('aria-current')).toBe('true');
        expect(
            large().getByRole<HTMLImageElement>('img', {
                name: 'Photo 4 of Shoe cleaning',
            }).src,
        ).toContain(btoa('d'));
    });

    it('f021 AS2-5 are of their own line, also after a line was removed', async () => {
        counter();
        add('Shoe cleaning');
        add('Fresh pair');
        await photo('Shoe cleaning', 0, 'first');
        await photo('Shoe cleaning, Fresh pair', 1, 'part');
        press('Remove Shoe cleaning');
        expect(record()).toEqual([
            {
                item_id: 'pair',
                quantity: 1,
                shown_minor: 25_000,
                parts: [
                    { item_id: 'press', quantity: 1 },
                    {
                        item_id: 'shoes',
                        quantity: 1,
                        photos: sentPhotos([1, 'part']),
                    },
                ],
            },
        ]);
    });

    it('f021 FR-024 say on the row why a file cannot be used, and the sale stays', async () => {
        counter();
        add('Ironing');
        add('Shoe cleaning');
        await photo('Shoe cleaning', 1, 'one');
        answers.push(refused('Choose a photo. An SVG is a drawing.'));
        await choose(input('Shoe cleaning', 1), file('shoes.svg'));
        const said = () => line(1).getByRole('alert').textContent;
        expect(said()).toBe('shoes.svg: Choose a photo. An SVG is a drawing.');
        expect(lines()).toHaveLength(2);
        expect(small(1)).toHaveLength(1);

        await choose(input('Shoe cleaning', 1), file('large.jpg', 1001));
        expect(said()).toBe('large.jpg: This picture is over 10 MB.');
        expect(sent).toHaveLength(2);

        answers.push({ status: 500, body: '{}' });
        await choose(input('Shoe cleaning', 1), file('two.jpg'));
        expect(said()).toBe('two.jpg: It could not be sent. Try again.');

        await photo('Shoe cleaning', 1, 'two');
        expect(line(1).queryByRole('alert')).toBeNull();
        expect(small(1)).toHaveLength(2);
    });

    it('f021 FR-007 say what the server found wrong with them', () => {
        const none = 'Shoe cleaning does not ask for a photo. Remove it.';
        const needed = 'Shoe cleaning needs a photo.';
        state.errors = {
            'lines.0.photos': none,
            'lines.1.parts.1': needed,
        };
        counter();
        add('Shoe cleaning');
        add('Fresh pair');
        expect(line(0).getByRole('alert').textContent).toBe(none);
        expect(line(1).getByRole('alert').textContent).toBe(needed);
    });

    it('f021 AS2-13 are chosen again when the server no longer has them', async () => {
        counter();
        add('Rug');
        add('Rug');
        add('Rider set');
        await photo('Rug 1', 0, 'a');
        await photo('Rug 2', 0, 'b', 'c');
        await photo('Helmet cleaning 2, Rider set', 1, 'd');
        press('Skip photo of Helmet cleaning 1, Rider set', 1);
        const again = 'Choose this photo again.';
        state.errors = {
            'lines.0.photos.2': again,
            'lines.1.parts.0.photos.0': again,
        };
        record();
        expect(row('Rug 1').queryByRole('alert')).toBeNull();
        expect(row('Rug 2').getByRole('alert').textContent).toBe(again);
        expect(
            row('Helmet cleaning 2, Rider set', 1).getByRole('alert')
                .textContent,
        ).toBe(again);
        expect(shown('Rug 2')).toEqual(['b', 'c']);

        // It stays with its item, and goes when the same file is chosen again.
        press('Remove Rug 1');
        expect(row('Rug').getByRole('alert').textContent).toBe(again);
        fireEvent.click(small()[1]);
        expect(large().getByText(again)).toBeTruthy();
        answers.push(smaller('c'));
        await choose(
            screen.getByRole('dialog').querySelector('input')!,
            file('c.jpg'),
        );
        await closed();
        expect(shown('Rug')).toEqual(['b', 'c']);
        expect(row('Rug').queryByRole('alert')).toBeNull();
    });

    it('f021 FR-007 can still be removed when the item asks for none any more', async () => {
        const { rerender } = render(form(SHOES));
        add('Shoe cleaning');
        await photo('Shoe cleaning', 0, 'one');
        rerender(form({ ...SHOES, asks_photo: 'no' }));
        expect(small()).toHaveLength(1);
        expect(line().queryByRole('button', { name: /^Add photo/ })).toBeNull();
        expect(record()[0].photos).toHaveLength(1);
        fireEvent.click(small()[0]);
        expect(large().queryByRole('button', { name: 'Replace' })).toBeNull();
        fireEvent.click(large().getByRole('button', { name: 'Remove photo' }));
        await closed();
        expect(record()[0]).not.toHaveProperty('photos');
    });
});
