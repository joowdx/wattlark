import {
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import SaleList from '@/components/SaleList';
import type { Sale, ServicePhoto } from '@/types';

// What the owner sees of the photos of a sale (021 US5, contracts/owner-web.md "Order and sale pages").

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    usePage: () => ({
        props: {
            role: 'owner',
            currentShop: { time_zone: 'Asia/Manila' },
            labels: {
                photos: {
                    waiting: 'Still on the tablet',
                    never: 'Never arrived',
                    here: 'The photo taken for this sale',
                    changed: 'This file was changed after it arrived',
                    missing: 'The file is missing on the server',
                    erased: 'Erased',
                },
            },
        },
    }),
}));

/** What the server answers for a large photo: its state, or null when there is none. */
let answer: ServicePhoto['state'] | null;
const asked: string[] = [];

beforeEach(() => {
    answer = 'here';
    asked.length = 0;
    vi.stubGlobal('fetch', (url: string) => {
        asked.push(url);

        return Promise.resolve(
            answer === null
                ? new Response(null, { status: 404 })
                : new Response('picture', {
                      headers: {
                          'content-type': 'image/jpeg',
                          'x-photo-state': answer,
                      },
                  }),
        );
    });
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const TAKEN = Date.UTC(2026, 11, 25, 2);

const photo = (id: string, of: Partial<ServicePhoto> = {}): ServicePhoto => ({
    id,
    piece: 1,
    sha256: 'a'.repeat(64),
    taken_ms: TAKEN,
    state: 'here',
    erased_ms: null,
    ...of,
});

const line = (item_name: string, of: object) => ({
    item_name,
    item_kind: 'service',
    icon: null,
    colour: null,
    quantity: 1,
    unit_price: { minor: 25_000, text: '₱250.00' },
    line_total: { minor: 25_000, text: '₱250.00' },
    no_photo: null,
    photos: [],
    parts: [],
    ...of,
});

const show = (lines: object[], time_certain = true) => {
    const sale = {
        id: 'sale1',
        order: null,
        name: null,
        ts_ms: TAKEN,
        arrived_ms: TAKEN,
        time_certain,
        recorded_by: 'ana',
        by_owner: false,
        place: null,
        device: null,
        payment: 'cash',
        method: null,
        photo: 'none',
        total: { minor: 25_000, text: '₱250.00' },
        lines,
        state: 'recorded',
        voids: [],
        can_request_void: false,
        owed: false,
        payments: [],
    } as unknown as Sale;

    return render(<SaleList sales={[sale]} tz="Asia/Manila" />);
};

const shoes = (...photos: ServicePhoto[]) => line('Shoe cleaning', { photos });

describe('the photos of a sale', () => {
    it('f021 AS5-1 are small beside their line, and large with their time', async () => {
        show([shoes(photo('a'), photo('b')), line('Ironing', {})]);
        const [first, second] = screen.getAllByRole('listitem').slice(1);
        const small = within(first).getAllByRole('button');
        expect(small.map((b) => b.getAttribute('aria-label'))).toEqual([
            'Open photo 1 of 2, Shoe cleaning',
            'Open photo 2 of 2, Shoe cleaning',
        ]);
        expect(small[1].querySelector('img')?.getAttribute('src')).toBe(
            '/photos/b/small',
        );
        expect(within(second).queryByRole('button')).toBeNull();
        expect(asked).toEqual([]);

        fireEvent.click(small[1]);
        const sheet = within(screen.getByRole('dialog'));
        const large = await sheet.findByRole('img');
        expect(asked).toEqual(['/photos/b']);
        expect(large.getAttribute('src')).toMatch(/^data:image\/jpeg;base64,/);
        expect(large.getAttribute('alt')).toBe('Shoe cleaning, photo 2 of 2');
        expect(sheet.getByText(/10:00/).parentElement!.textContent).toBe(
            'Taken Dec 25, 10:00 AM',
        );
        sheet.getByText('The photo taken for this sale');
        expect(sheet.queryByText('Time not certain')).toBeNull();
    });

    it('f021 AS5-1 say when the time of the sale is not certain', async () => {
        show([shoes(photo('a'))], false);
        fireEvent.click(screen.getByRole('button', { name: /^Open photo/ }));
        const sheet = within(screen.getByRole('dialog'));
        await sheet.findByRole('img');
        sheet.getByText('Time not certain');
    });

    it('f021 AS5-1 are with the item of a package that they show', () => {
        const parts = [
            { item_name: 'Shoe cleaning', photos: [photo('a')] },
            { item_name: 'Detergent', photos: [] },
        ].map((p, i) => ({
            item_id: `i${i}`,
            item_kind: 'service',
            quantity: 1,
            choice: null,
            no_photo: null,
            ...p,
        }));
        show([line('Fresh pair', { item_kind: 'package', parts })]);
        screen.getByRole('button', {
            name: 'Open photo 1 of 1, Shoe cleaning',
        });
    });

    it('f021 AS5-2 cannot be replaced or removed', async () => {
        show([shoes(photo('a'))]);
        fireEvent.click(screen.getByRole('button', { name: /^Open photo/ }));
        const sheet = within(screen.getByRole('dialog'));
        await sheet.findByRole('img');
        const buttons = sheet.getAllByRole('button');
        expect(buttons.map((b) => b.textContent)).toEqual(['Close']);
    });

    it('f021 AS5-2 say when their file was changed', async () => {
        answer = 'changed';
        show([shoes(photo('a'))]);
        fireEvent.click(screen.getByRole('button', { name: /^Open photo/ }));
        const sheet = within(screen.getByRole('dialog'));
        await sheet.findByText('This file was changed after it arrived');
        expect(sheet.queryByText('The photo taken for this sale')).toBeNull();
    });

    it('f021 AS5-2 say it on the line too when the page knows', () => {
        show([shoes(photo('a', { state: 'changed' }))]);
        screen.getByText('1 photo, this file was changed after it arrived');
        screen.getByRole('button', { name: /^Open photo/ });
    });

    it('f021 AS5-3 say what became of those that are not here', () => {
        show([
            shoes(
                photo('a', { state: 'waiting' }),
                photo('b', { state: 'waiting' }),
                photo('c', { state: 'missing' }),
            ),
            line('Ironing', { photos: [photo('d', { state: 'never' })] }),
        ]);
        screen.getByText('2 photos, still on the tablet');
        screen.getByText('1 photo, the file is missing on the server');
        screen.getByText('1 photo, never arrived');
        expect(screen.queryByRole('button')).toBeNull();
    });

    it('f021 AS5-3 say it when the file is gone since the page was opened', async () => {
        answer = null;
        show([shoes(photo('a'))]);
        fireEvent.click(screen.getByRole('button', { name: /^Open photo/ }));
        const sheet = within(screen.getByRole('dialog'));
        await sheet.findByText('The file is missing on the server');
        expect(sheet.queryByRole('img')).toBeNull();
    });

    it('f021 AS5-3 can be opened again when the server did not answer', async () => {
        vi.stubGlobal('fetch', () => Promise.reject(new Error('offline')));
        show([shoes(photo('a'))]);
        fireEvent.click(screen.getByRole('button', { name: /^Open photo/ }));
        await screen.findByText('It could not be loaded. Open it again.');
        fireEvent.click(screen.getByRole('button', { name: 'Close' }));
        await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    });

    it('f021 AS5-4 say how many there were once they are erased', () => {
        // 17:00 on the 23rd in UTC is the 24th in the shop.
        const erased = {
            state: 'erased',
            erased_ms: Date.UTC(2027, 0, 23, 17),
        } as const;
        show([shoes(photo('a', erased), photo('b', erased))]);
        screen.getByText('2 photos, erased on 24 January');
        expect(screen.queryByRole('button')).toBeNull();
    });
});
