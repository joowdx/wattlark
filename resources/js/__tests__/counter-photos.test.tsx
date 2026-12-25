import {
    act,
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

type Posted = { photos?: File[]; lines: Record<string, unknown>[] };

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
                post: () => state.posted.push(transform.current(data)),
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
const counter = () => render(form(PAIR, PRESS, RUG, SHOES));

/** What the server answers, one for each file. */
let answers: { status: number; body: string }[] = [];
let sent: { url: string; init: RequestInit }[] = [];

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
    document.cookie = 'XSRF-TOKEN=a%3Db';
    vi.stubGlobal('fetch', (url: string, init: RequestInit) => {
        sent.push({ url, init });
        const { status, body } = answers.shift()!;

        return Promise.resolve({
            ok: status === 200,
            status,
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
const choose = async (at: number, chosen: File) => {
    const input = lines()[at].querySelector('input[type=file]')!;
    await act(async () => {
        fireEvent.change(input, { target: { files: [chosen] } });
        await new Promise((done) => setTimeout(done, 20));
    });
};
/** Chooses a file, which the server gives back as `content`. */
const photo = async (at: number, content: string) => {
    const before = small(at).length;
    answers.push(smaller(content));
    await choose(at, file(`${content}.jpg`));
    await waitFor(() => expect(small(at)).toHaveLength(before + 1));
};
const small = (at = 0) => line(at).queryAllByRole('button', { name: /^Look/ });
const button = () =>
    screen.getByRole<HTMLButtonElement>('button', { name: 'Record sale' });
const record = () => {
    fireEvent.click(button());

    return state.posted.at(-1) as Posted;
};
const contents = (photos: File[] = []) =>
    Promise.all(photos.map((p) => p.text()));

describe('photos at the Counter', () => {
    it('f021 AS2-3 are not asked for by an item that asks for none', () => {
        counter();
        add('Ironing');
        expect(line().queryByRole('button', { name: /photo/i })).toBeNull();
        expect(line().queryByRole('button', { name: /another/ })).toBeNull();
        expect(record()).not.toHaveProperty('photos');
        expect(state.posted[0].lines).toEqual([
            { item_id: 'press', quantity: 1, shown_minor: 25_000 },
        ]);
    });

    it('f021 AS2-1 are needed before a sale, and the line says so', async () => {
        counter();
        add('Shoe cleaning');
        expect(line().getByText('This asks for a photo')).toBeTruthy();
        expect(button().disabled).toBe(true);

        await photo(0, 'one');
        expect(line().queryByText('This asks for a photo')).toBeNull();
        expect(button().disabled).toBe(false);
        const { photos, lines: posted } = record();
        expect(await contents(photos)).toEqual(['one']);
        expect(posted).toEqual([
            {
                item_id: 'shoes',
                quantity: 1,
                shown_minor: 25_000,
                photos: [0],
            },
        ]);
    });

    it('f021 AS2-1 can be skipped by the owner', () => {
        counter();
        add('Shoe cleaning');
        fireEvent.click(line().getByRole('button', { name: /^Skip photo/ }));
        expect(line().getByText('Photo skipped')).toBeTruthy();
        const { lines: posted } = record();
        expect(posted[0]).toMatchObject({ skip_photo: true });
        expect(posted[0]).not.toHaveProperty('photos');
    });

    it('f021 AS2-2 are offered where they are optional', () => {
        counter();
        add('Rug');
        expect(line().getByRole('button', { name: /^Add photo/ })).toBeTruthy();
        expect(line().queryByRole('button', { name: /^Skip/ })).toBeNull();
        expect(button().disabled).toBe(false);
        expect(record().lines[0]).not.toHaveProperty('skip_photo');
    });

    it('f021 AS2-9 are made smaller by the server and shown from a data address', async () => {
        counter();
        add('Shoe cleaning');
        await photo(0, 'one');
        expect(sent[0].url).toBe('/shops/shop-1/photos');
        const headers = sent[0].init.headers as Record<string, string>;
        expect(headers['X-XSRF-TOKEN']).toBe('a=b');
        const chosen = (sent[0].init.body as FormData).get('photo') as File;
        expect(chosen.name).toBe('one.jpg');
        const shown = small()[0].querySelector('img')!;
        expect(shown.src).toBe(`data:image/jpeg;base64,${btoa('one')}`);
    });

    it('f021 AS2-4 are looked at large and removed, five at most', async () => {
        counter();
        add('Shoe cleaning');

        for (const content of ['a', 'b', 'c', 'd', 'e']) {
            await photo(0, content);
        }

        expect(small()).toHaveLength(5);
        expect(line().queryByRole('button', { name: /^Add photo/ })).toBeNull();
        fireEvent.click(small()[1]);
        const large = within(screen.getByRole('dialog'));
        expect(large.getByRole<HTMLImageElement>('img').src).toContain(
            btoa('b'),
        );
        fireEvent.click(large.getByRole('button', { name: 'Remove photo' }));
        await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
        expect(await contents(record().photos)).toEqual(['a', 'c', 'd', 'e']);
        expect(line().getByRole('button', { name: /^Add photo/ })).toBeTruthy();
    });

    it('f021 AS2-4 leave the keyboard where it was', async () => {
        counter();
        add('Shoe cleaning');

        for (const content of ['a', 'b', 'c', 'd', 'e']) {
            await photo(0, content);
        }

        fireEvent.click(small()[1]);
        fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
        await waitFor(() => expect(document.activeElement).toBe(small()[1]));

        fireEvent.click(small()[1]);
        fireEvent.click(screen.getByRole('button', { name: 'Remove photo' }));
        await waitFor(() =>
            expect(document.activeElement).toBe(
                line().getByRole('button', { name: /^Add photo/ }),
            ),
        );
    });

    it('f021 AS2-4 are twenty in a sale, with the one on its way', async () => {
        counter();

        for (let at = 0; at < 5; at += 1) {
            if (at === 0) {
                add('Shoe cleaning');
            } else {
                fireEvent.click(
                    line().getByRole('button', { name: /^Add another/ }),
                );
            }
        }

        for (let i = 0; i < 19; i += 1) {
            await photo(i % 4, `p${i}`);
        }

        let arrive: (answer: unknown) => void = () => {};
        vi.stubGlobal(
            'fetch',
            () => new Promise((resolve) => (arrive = resolve)),
        );
        const adders = () =>
            lines().map((_, at) =>
                line(at).queryByRole('button', { name: /^Add photo/ }),
            );
        expect(adders().filter(Boolean)).toHaveLength(2);
        await choose(3, file('last.jpg'));
        expect(adders()[4]).toBeNull();
        expect(adders()[3]?.textContent).toBe('Adding…');
        await act(async () => arrive({ ok: false, status: 500 }));
    });

    it('f021 AS2-5 are of their own line, also after a line was removed', async () => {
        counter();
        add('Shoe cleaning');
        fireEvent.click(line().getByRole('button', { name: /^Add another/ }));
        add('Fresh pair');
        expect(lines()).toHaveLength(3);
        await photo(0, 'first');
        await photo(1, 'second');
        await photo(2, 'part');
        await photo(1, 'third');
        fireEvent.click(
            line(0).getByRole('button', { name: 'Remove Shoe cleaning' }),
        );

        const { photos, lines: posted } = record();
        expect(await contents(photos)).toEqual(['second', 'third', 'part']);
        expect(posted).toEqual([
            {
                item_id: 'shoes',
                quantity: 1,
                shown_minor: 25_000,
                photos: [0, 1],
            },
            {
                item_id: 'pair',
                quantity: 1,
                shown_minor: 25_000,
                parts: [
                    { item_id: 'press', quantity: 1 },
                    { item_id: 'shoes', quantity: 1, photos: [2] },
                ],
            },
        ]);
    });

    it('f021 FR-024 say on the line why a file cannot be used, and the sale stays', async () => {
        counter();
        add('Ironing');
        add('Shoe cleaning');
        await photo(1, 'one');
        answers.push(refused('Choose a photo. An SVG is a drawing.'));
        await choose(1, file('shoes.svg'));
        const said = () => line(1).getByRole('alert').textContent;
        expect(said()).toBe('shoes.svg: Choose a photo. An SVG is a drawing.');
        expect(lines()).toHaveLength(2);
        expect(small(1)).toHaveLength(1);

        await choose(1, file('large.jpg', 1001));
        expect(said()).toBe('large.jpg: This picture is over 10 MB.');
        expect(sent).toHaveLength(2);

        answers.push({ status: 500, body: '{}' });
        await choose(1, file('two.jpg'));
        expect(said()).toBe('two.jpg: It could not be sent. Try again.');

        await photo(1, 'two');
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

    it('f021 FR-007 can still be removed when the item asks for none any more', async () => {
        const { rerender } = render(form(SHOES));
        add('Shoe cleaning');
        await photo(0, 'one');
        rerender(form({ ...SHOES, asks_photo: 'no' }));
        expect(small()).toHaveLength(1);
        expect(line().queryByRole('button', { name: /^Add photo/ })).toBeNull();
        expect(record().photos).toHaveLength(1);
    });
});
