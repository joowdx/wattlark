import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import OrderSheet from '@/components/OrderSheet';
import { onSaleNow } from '@/lib/offers';
import type { OrderRow, ServicePhoto, SoldItem } from '@/types';
import { bought, PHOTO_LIMIT, SERVICES, servicesAt } from './queueRows';

// The owner changes the photos of an order until its work starts (021 US4, contracts/owner-web.md).

type Answer = {
    onError: (errors: Record<string, string>) => void;
    onNetworkError: () => boolean;
    onFinish: () => void;
};
type Posted = { url: string; body: Record<string, unknown>; answer: Answer };

const sent = vi.hoisted(() => ({ posts: [] as unknown[] }));
const posts = sent.posts as Posted[];

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        url: '/shops/s1/queue',
        flash: {},
        props: {
            currentShop: { id: 's1', time_zone: 'Asia/Manila' },
            labels: {
                service_photo_states: {},
            },
        },
    }),
    router: {
        post: (
            url: string,
            body: object,
            answer: Answer & { onStart?: () => void },
        ) => {
            answer.onStart?.();
            sent.posts.push({ url, body, answer });
        },
    },
    Link: ({ children, ...rest }: React.ComponentProps<'a'>) => (
        <a {...rest}>{children}</a>
    ),
    Form: ({ children }: { children: (s: object) => React.ReactNode }) => (
        <form>{children({ errors: {}, processing: false })}</form>
    ),
}));

const NOW = Date.UTC(2026, 0, 15, 6, 5);
const NEW = 'f'.repeat(64);
const photo = (id: string, piece = 1): ServicePhoto => ({
    id,
    piece,
    sha256: id.repeat(64),
    taken_ms: NOW,
    time_certain: true,
    state: 'here',
    erased_ms: null,
});
const helmets = (more: Partial<SoldItem> = {}) =>
    bought('service', 'Helmet cleaning', {
        tracked: true,
        queue_id: SERVICES.id,
        quantity: 2,
        asks_photo: 'required',
        open_pieces: [1, 2],
        photos: [photo('a'), photo('b', 2), photo('c', 2)],
        ...more,
    });
const wash = (more: Partial<SoldItem> = {}) =>
    bought('washer', 'Wash', {
        line: 2,
        asks_photo: 'optional',
        open_pieces: [1],
        ...more,
    });
const sheet = (items: SoldItem[], more: Partial<OrderRow> = {}) => (
    <OrderSheet
        order={
            {
                id: 'o1',
                number: 253,
                name: 'Ana',
                stage: 'to_do',
                since_ms: NOW,
                sold_ms: NOW,
                last_entry: null,
                runs: [],
                void: null,
                owed: null,
                released: null,
                laundry: null,
                queues: [servicesAt('to_do', NOW)],
                releases: [],
                items,
                ...more,
            } as OrderRow
        }
        orders={[]}
        queues={[SERVICES]}
        machines={[]}
        till={{} as never}
        onSale={onSaleNow([], [])}
        photoLimit={PHOTO_LIMIT}
        now={NOW}
        tz="Asia/Manila"
        onClose={() => {}}
    />
);
const button = (name: string | RegExp) => screen.getByRole('button', { name });
const noButton = (name: string | RegExp) =>
    expect(screen.queryByRole('button', { name })).toBeNull();
const choose = (label: string, file = new File(['x'], 'shoe.jpg')) =>
    fireEvent.change(screen.getByLabelText(label, { selector: 'input' }), {
        target: { files: [file] },
    });
/** Opens a photo large. */
const look = (name: string) => fireEvent.click(button(name));
const posted = async (n = 1) => {
    await waitFor(() => expect(posts).toHaveLength(n));

    return posts[n - 1];
};
const refuse = async (errors: Record<string, string>) => {
    const { answer } = posts.at(-1)!;
    await act(async () => {
        answer.onError(errors);
        answer.onFinish();
    });
};

beforeEach(() => {
    posts.length = 0;
    vi.stubGlobal(
        'fetch',
        vi.fn(async (url: string) =>
            url.includes('service-photos')
                ? new Response('large', {
                      headers: { 'X-Photo-State': 'here' },
                  })
                : new Response('small', { headers: { ETag: `"${NEW}"` } }),
        ),
    );
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

describe('The photos of an opened order', () => {
    it('f021 AS4-13 each single item has a row with its own photos', () => {
        render(sheet([helmets()]));
        const rows = within(
            screen.getByRole('list', { name: 'Photos of Helmet cleaning' }),
        ).getAllByRole('listitem');

        expect(rows).toHaveLength(2);
        within(rows[0]).getByRole('button', {
            name: 'Open photo 1 of 1, Helmet cleaning 1',
        });
        within(rows[1]).getByRole('button', {
            name: 'Open photo 2 of 2, Helmet cleaning 2',
        });
    });

    it('f021 AS4-13 adds a photo to one of them', async () => {
        render(sheet([helmets()]));
        choose('Photo of Helmet cleaning 2');
        const { url, body, answer } = await posted();

        expect(url).toBe('/orders/o1/photos');
        expect(body).toMatchObject({
            line: 1,
            part: null,
            piece: 2,
            removes: null,
            adds: NEW,
        });
        expect(body.submit_key).toMatch(/^.{16,64}$/);
        expect(
            button('Add photo of Helmet cleaning 2').getAttribute('aria-busy'),
        ).toBe('true');
        await act(async () => answer.onFinish());
        expect(
            button('Add photo of Helmet cleaning 2').getAttribute('aria-busy'),
        ).toBeNull();
    });

    it('f021 AS4-13 replaces the one that is open', async () => {
        render(sheet([helmets()]));
        look('Open photo 1 of 1, Helmet cleaning 1');
        choose('Photo instead of this one of Helmet cleaning 1');

        expect((await posted()).body).toMatchObject({
            piece: 1,
            removes: 'a'.repeat(64),
            adds: NEW,
        });
        noButton('Replace');
    });

    it('f021 AS4-13 removes the one that is open', async () => {
        render(sheet([helmets()]));
        look('Open photo 2 of 2, Helmet cleaning 2');
        fireEvent.click(button('Remove photo'));

        expect((await posted()).body).toMatchObject({
            piece: 2,
            removes: 'c'.repeat(64),
            adds: null,
        });
        noButton('Remove photo');
    });

    it('f021 AS4-13 a double click sends one change', async () => {
        render(sheet([helmets()]));
        look('Open photo 2 of 2, Helmet cleaning 2');
        const remove = button('Remove photo');
        act(() => {
            remove.click();
            remove.click();
        });
        await posted();
        await new Promise((done) => setTimeout(done, 20));

        expect(posts).toHaveLength(1);
    });

    it('f021 AS4-13 the same change sent again goes by the same key', async () => {
        render(sheet([helmets()]));
        const remove = () => {
            look('Open photo 2 of 2, Helmet cleaning 2');
            fireEvent.click(button('Remove photo'));
        };
        remove();
        const first = await posted();
        await act(async () => {
            first.answer.onNetworkError();
            first.answer.onFinish();
        });
        screen.getByText('Not saved. The server could not be reached.');
        await waitFor(() => noButton('Remove photo'));
        remove();

        expect((await posted(2)).body.submit_key).toBe(first.body.submit_key);
    });

    it('f021 AS4-13 five photos are all that one item takes', () => {
        const five = ['a', 'b', 'c', 'd', 'e'].map((id) => photo(id));
        render(sheet([helmets({ quantity: 1, photos: five })]));

        noButton(/Add photo/);
        button('Open photo 5 of 5, Helmet cleaning');
    });

    it('f021 AS4-13 "No photo" goes from an item that got one', () => {
        const none = { no_photo: 'skipped' as const, quantity: 1 };
        const { rerender } = render(sheet([helmets({ ...none, photos: [] })]));
        screen.getByText('No photo: skipped');
        rerender(sheet([helmets({ ...none, photos: [photo('a')] })]));

        expect(screen.queryByText(/No photo/)).toBeNull();
    });

    it('f021 AS4-14 the only photo of a required one stays', () => {
        render(sheet([helmets()]));
        look('Open photo 1 of 1, Helmet cleaning 1');

        expect(button('Remove photo')).toHaveProperty('disabled', true);
        expect(button('Replace')).toHaveProperty('disabled', false);
        screen.getByText('This item needs a photo. Replace this one instead.');
    });

    it('f021 AS4-14 the only photo of an optional one can go', () => {
        render(sheet([helmets({ asks_photo: 'optional' })]));
        look('Open photo 1 of 1, Helmet cleaning 1');

        expect(button('Remove photo')).toHaveProperty('disabled', false);
    });

    it('f021 AS4-15 nothing changes after Start until it is taken back', () => {
        const open =
            'Up to 5 photos each. They can be changed until you press Start.';
        const shut = 'Started. The photos can no longer be changed.';
        const { rerender } = render(sheet([helmets()]));
        screen.getByText(open);

        rerender(sheet([helmets({ open_pieces: [] })]));
        screen.getByText(shut);
        expect(screen.queryByText(open)).toBeNull();
        noButton(/Add photo/);
        look('Open photo 1 of 1, Helmet cleaning 1');
        noButton('Replace');
        noButton('Remove photo');

        rerender(sheet([helmets()]));
        screen.getByText(open);
        button('Replace');
    });

    it('f021 AS4-15 laundry is open until the first load is in a machine', () => {
        const until =
            'Up to 5 photos each. They can be changed until the first load is in a machine.';
        const { rerender } = render(sheet([wash()]));
        screen.getByText(until);
        button('Add photo of Wash');

        // The services have started and the laundry has not.
        rerender(sheet([helmets({ open_pieces: [] }), wash()]));
        screen.getByText(until);
        expect(screen.queryByText(/^Started/)).toBeNull();
    });

    it('f021 AS4-15 says nothing of an order without photos', () => {
        render(sheet([helmets({ asks_photo: 'no', photos: [] })]));

        expect(screen.queryByText(/photo/i)).toBeNull();
    });

    it.each([
        [
            'photos_locked',
            '_form',
            'The photos can no longer be changed. The work has started.',
        ],
        ['photos_full', '_form', 'This item already has 5 photos.'],
        ['photo_changed', '_form', 'This photo was already changed.'],
        [
            'photo_needed',
            'removes',
            'This item needs a photo. Replace this one instead.',
        ],
        ['photo_gone', 'adds', 'Choose this photo again.'],
    ])(
        'f021 AS4-15 a change refused with %s says why on its row',
        async (code, field, why) => {
            const { rerender } = render(sheet([helmets()]));
            look('Open photo 2 of 2, Helmet cleaning 2');
            choose('Photo instead of this one of Helmet cleaning 2');
            await posted();
            // The page has the order as it is now.
            rerender(sheet([helmets({ photos: [photo('a'), photo('d', 2)] })]));
            await refuse({ _code: code, [field]: why });
            const [, second] = within(
                screen.getByRole('list', { name: 'Photos of Helmet cleaning' }),
            ).getAllByRole('listitem');

            expect(within(second).getByRole('alert').textContent).toBe(why);
            within(second).getByRole('button', {
                name: 'Open photo 1 of 1, Helmet cleaning 2',
            });
            noButton('Replace');
        },
    );

    it('f021 AS4-13 a file that is too large is not sent', async () => {
        render(sheet([helmets()]));
        choose(
            'Photo of Helmet cleaning 1',
            new File(['x'.repeat(1_001)], 'big.jpg'),
        );

        expect((await screen.findByRole('alert')).textContent).toBe(
            PHOTO_LIMIT.message,
        );
        expect(posts).toHaveLength(0);
    });
});
