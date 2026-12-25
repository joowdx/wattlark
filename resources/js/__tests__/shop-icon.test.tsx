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
import PaymentCard from '@/components/PaymentCard';
import { TooltipProvider } from '@/components/ui/tooltip';
import AuthLayout from '@/layouts/AuthLayout';
import SidePanel from '@/layouts/SidePanel';
import ErrorPage from '@/pages/Error';
import Login from '@/pages/Login';
import Setup from '@/pages/Setup';
import ShopsSettings from '@/pages/Shops/Settings';
import type {
    CounterMethod,
    CurrentShop,
    SharedProps,
    ShopIcon,
} from '@/types';
import { inShop, page, server, wideWindow } from './setupPages';

// The shop's own icon on the site (020 US1, US3, US4): chosen and seen before it is saved, and
// where it and Wattlark's mark stand.

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

const SAVED: ShopIcon = {
    url: '/shops/shop-1/icon/9f2c41d07ab3e865',
    background: 'white',
};
const LIMIT = { bytes: 40, message: 'This picture is over 40 bytes.' };

beforeEach(() => {
    inShop('Fresh Bubbles');
    vi.stubGlobal('matchMedia', wideWindow);
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const has = (icon: ShopIcon | null) => {
    page.props.currentShop = { ...page.props.currentShop!, icon };
};
const pictures = (within: ParentNode = document) => [
    ...within.querySelectorAll('img'),
];
const logo = (name = 'logo.png', bytes = 'a picture') =>
    new File([bytes], name, { type: 'image/png' });
const button = (name: RegExp) => screen.getByRole('button', { name });

/** The two shapes of Wattlark's mark are drawn, not loaded. */
const wattlarks = (within: Element) =>
    within.querySelectorAll('svg[viewBox="0 0 64 64"]').length;

describe('the icon in the shop’s settings', () => {
    const settings = () => (
        <ShopsSettings
            time_zones={['Asia/Manila']}
            old={{}}
            currency_locked={false}
            icon_limit={LIMIT}
        />
    );
    const open = (icon: ShopIcon | null = null) => {
        has(icon);

        return render(settings());
    };
    const form = () => document.querySelector('form')!;
    const input = () => form().querySelector<HTMLInputElement>('[type=file]')!;
    const preview = () => pictures(form());
    const sources = () => preview().map((img) => img.getAttribute('src'));
    const grounds = () =>
        preview().map(
            ({ parentElement }) =>
                parentElement!.className.match(/\bbg-\w+/)![0],
        );
    const background = (name: string) =>
        fireEvent.click(screen.getByRole('radio', { name }));
    const give = (file: File) =>
        fireEvent.change(input(), { target: { files: [file] } });
    const choose = async (file: File) => {
        give(file);
        const address = `data:image/png;base64,${btoa(await file.text())}`;
        await waitFor(() => expect(sources()[0]).toBe(address));

        return address;
    };
    const save = () => {
        fireEvent.submit(form());

        return server.sent;
    };

    it('f020 AS1-1 says that there is none, and what it takes', () => {
        open();

        expect(
            screen.getByText("No icon yet. Wattlark's is shown."),
        ).toBeTruthy();
        const hint = screen.getByText(
            'SVG up to 200 KB, or PNG, JPEG, WebP or AVIF up to 10 MB.',
        );
        expect(
            button(/^Choose a picture/).getAttribute('aria-describedby'),
        ).toBe(hint.id);
        expect(preview()).toHaveLength(0);
        expect(wattlarks(form())).toBe(2);
        expect(screen.queryByRole('button', { name: /^Remove/ })).toBeNull();
        expect(screen.queryByText('Icon background')).toBeNull();
        expect(Object.keys(save()).filter((k) => k.includes('icon'))).toEqual(
            [],
        );
    });

    it('f020 AS1-1 opens the files from its button', () => {
        open();
        const opened = vi.spyOn(input(), 'click');
        fireEvent.click(button(/^Choose a picture/));

        expect(opened).toHaveBeenCalledOnce();
    });

    it('f020 AS1-2 shows a chosen picture large and small before it is saved', async () => {
        open();
        const address = await choose(logo());

        expect(sources()).toEqual([address, address]);
        expect(preview().map((img) => img.alt)).toEqual(['', '']);
        expect(wattlarks(form())).toBe(0);
        expect(screen.getByText('Not saved yet.')).toBeTruthy();
        expect(button(/^Choose another/)).toBeTruthy();
        expect(screen.getByRole('radio', { name: 'White' }).ariaChecked).toBe(
            'true',
        );
    });

    it('f020 AS1-3 sends the chosen picture, and shows the saved one after it', async () => {
        const { rerender } = open();
        const file = logo();
        await choose(file);

        expect(save()).toMatchObject({
            name: 'Fresh Bubbles',
            icon: file,
            icon_background: 'white',
        });
        expect(server.sent).not.toHaveProperty('icon_removed');

        has(SAVED);
        act(() => server.save({}));
        rerender(settings());
        expect(sources()).toEqual([SAVED.url, SAVED.url]);
        expect(
            screen.getByText('As it is shown, large and small.'),
        ).toBeTruthy();
    });

    it('f020 AS1-4 is done with a choice once it is saved, the same picture too', async () => {
        open(SAVED);
        await choose(logo());
        save();
        act(() => server.save({}));

        expect(sources()).toEqual([SAVED.url, SAVED.url]);
        expect(screen.queryByText('Not saved yet.')).toBeNull();
        expect(save()).not.toHaveProperty('icon');
    });

    it('f020 AS1-5 takes a saved icon away with the settings', () => {
        open(SAVED);
        fireEvent.click(button(/^Remove/));

        expect(preview()).toHaveLength(0);
        expect(screen.getByText('Not saved yet.')).toBeTruthy();
        expect(screen.queryByText('Icon background')).toBeNull();
        expect(button(/^Choose a picture/)).toBeTruthy();
        const sent = save();
        expect(sent.icon_removed).toBe('1');
        expect(sent).not.toHaveProperty('icon');
        expect(sent).not.toHaveProperty('icon_background');
    });

    it.each([
        { was: 'none', icon: null, left: [] },
        { was: 'the saved one', icon: SAVED, left: [SAVED.url, SAVED.url] },
    ])(
        'f020 AS1-5 goes back to $was when a picture only chosen is removed',
        async ({ icon, left }) => {
            open(icon);
            await choose(logo());
            background('Black');
            fireEvent.click(button(/^Remove/));

            expect(sources()).toEqual(left);
            expect(grounds()).toEqual(left.map(() => 'bg-white'));
            expect(screen.queryByText('Not saved yet.')).toBeNull();
            expect(save()).not.toHaveProperty('icon_removed');
            expect(server.sent).not.toHaveProperty('icon');
        },
    );

    it('f020 AS1-7 refuses a file over the limit as soon as it is chosen', async () => {
        open();
        const good = logo();
        const address = await choose(good);
        give(logo('big.png', 'x'.repeat(LIMIT.bytes + 1)));

        const why = screen.getByRole('alert');
        expect(why.textContent).toBe(LIMIT.message);
        expect(
            button(/^Choose another/).getAttribute('aria-describedby'),
        ).toContain(why.id);
        expect(sources()).toEqual([address, address]);
        expect(save().icon).toBe(good);
    });

    it('f020 AS1-7 takes a file of exactly the limit', async () => {
        open();
        await choose(logo('full.png', 'x'.repeat(LIMIT.bytes)));

        expect(screen.queryByRole('alert')).toBeNull();
    });

    it('f020 AS1-7 sends a file that is still being read, in the place of the one before', async () => {
        open();
        await choose(logo());
        const last = logo('last.png', 'the last one');
        give(last);

        expect(save().icon).toBe(last);
    });

    it('f020 AS1-7 leaves the square empty when the browser cannot show the picture', async () => {
        open();
        await choose(logo('photo.heic'));
        fireEvent.error(preview()[0]);
        expect(preview()[0].className).toContain('invisible');
        expect(preview()[0].parentElement!.className).toContain('size-24');

        await choose(logo('photo.png', 'another'));
        expect(preview()[0].className).not.toContain('invisible');
    });

    it('f020 AS1-7 keeps the picture and the typed name when it is refused', async () => {
        open(SAVED);
        const file = logo();
        const address = await choose(file);
        const name = screen.getByLabelText<HTMLInputElement>('Shop name');
        fireEvent.change(name, { target: { value: 'Bula Laundry' } });
        save();
        act(() => server.refuse({ icon: 'This picture cannot be read.' }));

        expect(screen.getByRole('alert').textContent).toBe(
            'This picture cannot be read.',
        );
        expect(name.value).toBe('Bula Laundry');
        expect(sources()).toEqual([address, address]);
        expect(save()).toMatchObject({ name: 'Bula Laundry', icon: file });

        await choose(logo('other.png', 'another'));
        expect(screen.queryByRole('alert')).toBeNull();
    });

    it('f020 AS1-7 can send the chosen picture again after an upload that was cut off', async () => {
        open();
        const file = logo();
        const address = await choose(file);
        // No answer came to this one.
        save();

        expect(sources()).toEqual([address, address]);
        expect(screen.getByText('Not saved yet.')).toBeTruthy();
        expect(save().icon).toBe(file);
    });

    it('f020 AS1-10 shows and sends the background picked, one always on', () => {
        open({ ...SAVED, background: 'black' });
        expect(grounds()).toEqual(['bg-black', 'bg-black']);
        expect(
            screen.getByText(
                'Seen where the picture is see-through, and beside one that is not square.',
            ),
        ).toBeTruthy();

        background('White');
        expect(grounds()).toEqual(['bg-white', 'bg-white']);
        expect(screen.getByText('Not saved yet.')).toBeTruthy();
        background('White');
        expect(grounds()).toEqual(['bg-white', 'bg-white']);
        const sent = save();
        expect(sent.icon_background).toBe('white');
        expect(sent).not.toHaveProperty('icon');

        background('Black');
        expect(screen.queryByText('Not saved yet.')).toBeNull();
    });

    it('f020 AS1-10 keeps the background when the picture is replaced', async () => {
        open({ ...SAVED, background: 'black' });
        await choose(logo());

        expect(grounds()).toEqual(['bg-black', 'bg-black']);
        expect(save().icon_background).toBe('black');
    });

    it('f020 AS1-11 shows a transparent one on the site’s dark and on the payment card’s white', () => {
        open({ ...SAVED, background: 'transparent' });

        expect(
            screen.getByText(
                'As it is shown, large and small, and on the payment card.',
            ),
        ).toBeTruthy();
        expect(
            screen.getByText(
                'Nothing behind it: dark on the site, white on the payment card.',
            ),
        ).toBeTruthy();
        expect(grounds()).toEqual(Array(3).fill('bg-transparent'));
        const cards = preview().map((img) => img.closest('.bg-white') !== null);
        expect(cards).toEqual([false, false, true]);
    });
});

describe('the side panel', () => {
    const other: ShopIcon = { ...SAVED, url: '/shops/shop-2/icon/00' };

    function open(icons: (ShopIcon | null)[]) {
        const shops = icons.map((icon, i): CurrentShop => ({
            ...page.props.currentShop!,
            id: `shop-${i + 1}`,
            name: i === 0 ? 'Fresh Bubbles' : `Shop ${i + 1}`,
            icon,
        }));
        render(
            <TooltipProvider>
                <SidePanel
                    shared={
                        {
                            shops,
                            currentShop: shops[0],
                        } as unknown as SharedProps
                    }
                    section="setup"
                />
            </TooltipProvider>,
        );

        return screen.getByRole('complementary', { name: 'Shop' });
    }

    it('f020 AS1-3 has the icon beside the name, and not told to a screen reader', () => {
        const panel = open([SAVED]);
        const [icon, ...others] = pictures(panel);

        expect(others).toEqual([]);
        expect(icon.getAttribute('src')).toBe(SAVED.url);
        expect(icon.getAttribute('alt')).toBe('');
        expect(within(panel).getByText('Fresh Bubbles')).toBeTruthy();
    });

    it('f020 AS1-3 has each shop’s icon in the menu of shops, or Wattlark’s mark', () => {
        const panel = open([SAVED, other, null]);
        fireEvent.keyDown(
            within(panel).getByRole('button', { name: 'Shop: Fresh Bubbles' }),
            { key: 'Enter' },
        );
        const items = screen.getAllByRole('menuitem');

        expect(
            items.map((item) => [
                item.textContent,
                pictures(item)[0]?.getAttribute('src'),
                wattlarks(item),
            ]),
        ).toEqual([
            ['Fresh Bubbles', SAVED.url, 0],
            ['Shop 2', other.url, 0],
            ['Shop 3', undefined, 1],
        ]);
    });

    it('f020 AS1-9 has Wattlark at its foot once the shop has an icon', async () => {
        const panel = open([SAVED]);
        const name = within(panel).getByText('Wattlark');
        const foot = name.parentElement!;

        expect(wattlarks(foot)).toBe(1);
        // In the narrow panel only the mark is seen; the name is read out, and is the tooltip.
        expect(name.className).toContain('tablet:sr-only');
        fireEvent.pointerMove(foot, { pointerType: 'mouse' });
        expect((await screen.findByRole('tooltip')).textContent).toBe(
            'Wattlark',
        );
    });

    it('f020 AS1-9 has the shop’s name as a tooltip where only its icon is seen', async () => {
        const panel = open([SAVED]);
        fireEvent.pointerMove(within(panel).getByText('Fresh Bubbles'), {
            pointerType: 'mouse',
        });

        expect((await screen.findByRole('tooltip')).textContent).toBe(
            'Fresh Bubbles',
        );
    });

    it('f020 AS1-9 has Wattlark’s mark beside the name alone without an icon', () => {
        const panel = open([null]);

        expect(wattlarks(panel)).toBe(1);
        expect(within(panel).queryByText('Wattlark')).toBeNull();
    });
});

describe('the sign-in page', () => {
    const TODAY = 'On the shop network only.';
    const says = (whose: string) =>
        `The owner of ${whose}. Counter staff use the Wattlark app.`;
    const top = () =>
        document.querySelector('h1')!.previousElementSibling as HTMLElement;
    const foot = () => screen.getByRole('contentinfo');

    it('f020 AS3-1 greets with the shop’s icon and name, Wattlark at the foot', () => {
        render(<Login shop={{ name: 'Fresh Bubbles', icon: SAVED }} />);

        expect(top().textContent).toBe('Fresh Bubbles');
        const [icon] = pictures(top());
        expect(icon.getAttribute('src')).toBe(SAVED.url);
        expect(icon.getAttribute('alt')).toBe('');
        expect(wattlarks(top())).toBe(0);
        expect(screen.getByText(says('this shop'))).toBeTruthy();
        expect(within(foot()).getByText('Wattlark')).toBeTruthy();
        expect(wattlarks(foot())).toBe(1);
        expect(foot().textContent).toContain(TODAY);
    });

    it.each([
        {
            ac: 'AS3-2',
            server: 'one shop without an icon',
            shop: { name: 'Fresh Bubbles', icon: null },
            whose: 'Fresh Bubbles',
        },
        {
            ac: 'AS3-3',
            server: 'no shop or several',
            shop: null,
            whose: 'the shops on this server',
        },
    ])(
        'f020 $ac has Wattlark at the top, as today, with $server',
        ({ shop, whose }) => {
            render(<Login shop={shop} />);

            expect(top().textContent).toBe('Wattlark');
            expect(wattlarks(top())).toBe(1);
            expect(screen.getByText(says(whose))).toBeTruthy();
            expect(foot().textContent).toBe(TODAY);
        },
    );

    it.each([
        {
            name: 'first-time setup',
            shown: <Setup loopback />,
            label: 'Wattlark',
        },
        {
            name: 'the error page',
            shown: <ErrorPage error={{ status: 404, message: 'Not Found' }} />,
            label: '404',
        },
        {
            name: 'any other page of this frame',
            shown: <AuthLayout title="Add a shop">form</AuthLayout>,
            label: 'Wattlark',
        },
    ])('f020 AS3-3 leaves $name as it was', ({ shown, label }) => {
        has(SAVED);
        render(shown);

        expect(top().textContent).toBe(label);
        expect(wattlarks(top())).toBe(1);
        expect(foot().textContent).toBe(TODAY);
    });
});

describe('the payment card on the Counter', () => {
    const gcash: CounterMethod = {
        id: 'gcash',
        version_id: 'v1',
        name: 'GCash',
        asks_reference: false,
        number: null,
        code: {
            kind: 'personal',
            account_name: 'JUAN D.',
            full_name: null,
            takes_amount: true,
        },
    };
    const open = (icon: ShopIcon | null) => {
        has(icon);

        return render(<PaymentCard method={gcash} totalMinor={14000} />)
            .container.innerHTML;
    };
    const code = () => screen.getByRole('img', { name: /^Code for/ });

    it('f020 AS4-1 has the icon above the shop’s name, and the code as large as before', () => {
        open(null);
        const before = code().className;
        cleanup();
        open(SAVED);
        const icon = pictures().find((img) => img !== code())!;

        expect(icon.getAttribute('src')).toBe(SAVED.url);
        expect(icon.getAttribute('alt')).toBe('');
        expect(icon.parentElement!.nextElementSibling!.textContent).toBe(
            'Fresh Bubbles',
        );
        expect(code().className).toBe(before);
    });

    it('f020 AS4-6 is as today without an icon', () => {
        open(null);
        const name = screen.getByText('Fresh Bubbles');

        expect(pictures()).toEqual([code()]);
        expect(name.previousElementSibling).toBeNull();
        expect(wattlarks(document.body)).toBe(0);
    });
});
