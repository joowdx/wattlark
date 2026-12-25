import './app.css';
import { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import AppLayout from '@/layouts/AppLayout';
import Login from '@/pages/Login';
import Settings from '@/pages/Shops/Settings';
import { Pick } from '../../../019-setup-pages/mockups/plugs/kit';
import { LOGOS } from './logos';
import type { Logo } from './logos';
import { LookContext } from './look';
import type { ShopIcon } from './look';
import { FIRST, SECOND } from './shop';

// The site's own pages, with the shop's icon in them. No server: the live stream stays closed.
Object.defineProperty(window, 'EventSource', { value: undefined });

const PAGES = { shop: 'Setup, Shop', login: 'Sign in' };
const ICONS: Record<Logo, string> = { none: 'None', colour: 'Colour', white: 'White logo', wide: 'Wide logo' };
const BRAND = { shown: 'At the bottom', hidden: 'Nowhere' };
const SHOPS = { one: 'One', several: 'Several' };

function App() {
    const [page, setPage] = useState<keyof typeof PAGES>('shop');
    const [icons, setIcons] = useState<Record<string, ShopIcon | null>>({
        [FIRST.id]: { picture: LOGOS.colour, background: 'white' },
    });
    const [brand, setBrand] = useState<keyof typeof BRAND>('shown');
    const [server, setServer] = useState<keyof typeof SHOPS>('one');
    const [currentId, setCurrentId] = useState(FIRST.id);
    const [draft, setDraft] = useState<ShopIcon | null>();
    const [said, setSaid] = useState<string>();
    const shops = server === 'one' ? [FIRST] : [FIRST, SECOND];
    const logo = (Object.keys(LOGOS) as Logo[]).find((key) => LOGOS[key] === (icons[currentId]?.picture ?? null));

    const show = (id: string, icon: ShopIcon | null) => {
        setIcons({ ...icons, [id]: icon });
        setDraft(undefined);
    };

    useEffect(() => {
        const visit = (e: Event) => {
            setCurrentId([FIRST, SECOND].find((s) => (e as CustomEvent<string>).detail.includes(s.id))!.id);
            setDraft(undefined);
            setSaid(undefined);
        };
        addEventListener('visit', visit);

        return () => removeEventListener('visit', visit);
    }, []);

    return (
        <LookContext
            value={{
                shops,
                currentId,
                icons,
                draft,
                setDraft: (icon) => {
                    setDraft(icon);
                    setSaid(undefined);
                },
                save: () => {
                    show(currentId, draft === undefined ? (icons[currentId] ?? null) : draft);
                    setSaid('Settings saved.');
                },
                said,
                brand: brand === 'shown',
            }}
        >
            <div className="grid h-dvh grid-rows-[auto_minmax(0,1fr)]">
                <aside
                    aria-label="Mock-up"
                    className="flex flex-wrap gap-x-7 gap-y-2 border-b px-4 py-2.5 phone:flex-nowrap phone:overflow-x-auto phone:[&>*]:shrink-0"
                >
                    <Pick label="Page" names={PAGES} value={page} onPick={setPage} />
                    <Pick
                        label="Shop’s icon"
                        names={ICONS}
                        value={logo ?? ('' as Logo)}
                        onPick={(key) => {
                            const picture = LOGOS[key];
                            show(currentId, picture ? { picture, background: icons[currentId]?.background ?? 'white' } : null);
                            setSaid(undefined);
                        }}
                    />
                    <Pick label="Wattlark" names={BRAND} value={brand} onPick={setBrand} />
                    <Pick
                        label="Shops on the server"
                        names={SHOPS}
                        value={server}
                        onPick={(key) => {
                            setServer(key);
                            setCurrentId(FIRST.id);
                            setDraft(undefined);
                        }}
                    />
                </aside>
                <div data-site className="min-h-0 overflow-auto">
                    {page === 'login' ? (
                        <Login />
                    ) : (
                        <AppLayout {...Settings.layout}>
                            <Settings
                                key={currentId}
                                time_zones={['Asia/Manila', 'Asia/Singapore', 'Asia/Tokyo']}
                                old={{}}
                                currency_locked={false}
                            />
                        </AppLayout>
                    )}
                </div>
            </div>
        </LookContext>
    );
}

createRoot(document.getElementById('app')!).render(<App />);
