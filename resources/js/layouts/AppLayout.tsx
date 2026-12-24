import { Head, usePage } from '@inertiajs/react';
import type { CSSProperties, ReactNode } from 'react';
import { useEffect } from 'react';
import ConnectionBanner from '@/components/ConnectionBanner';
import Notices from '@/components/Notices';
import { ShopClock } from '@/components/ShopTime';
import { TooltipProvider } from '@/components/ui/tooltip';
import { useFrameRefresh } from '@/hooks/useFrameRefresh';
import { LiveShopProvider, useLiveConnected } from '@/hooks/useLiveShop';
import AccountMenu from '@/layouts/AccountMenu';
import BottomBar from '@/layouts/BottomBar';
import SidePanel from '@/layouts/SidePanel';
import type { Section } from '@/lib/nav';
import { showsFlash } from '@/lib/refresh';
import type { SharedProps } from '@/types';

/** What a page says about itself with `Page.layout`. */
export type PageLayout = {
    /** The window's title. */
    title: string;
    section: Section;
    /** The colour at the top of the page; white text on it is readable. */
    tint?: string;
};

/**
 * The frame of every signed-in page (011 US3): the side panel, the page, and the bar that says
 * what is going on now. It stays while pages change inside it, with the one live connection
 * that the side list, the bar and the page share. The page scrolls in its own box.
 */
export default function AppLayout({
    title,
    section,
    tint = '#333333',
    children,
}: PageLayout & { children?: ReactNode }) {
    const page = usePage<SharedProps>();
    const { flash, props: shared } = page;
    const { owner, shops, currentShop, banners, frame } = shared;

    useFrameRefresh(currentShop !== null);
    useEffect(() => showsFlash(flash), [flash]);

    const body = (
        <div className="grid h-dvh grid-cols-[288px_minmax(0,1fr)] grid-rows-[minmax(0,1fr)_auto] gap-2 p-2 phone:grid-cols-[minmax(0,1fr)] phone:grid-rows-[minmax(0,1fr)_auto_auto] phone:gap-0 phone:p-0 tablet:grid-cols-[76px_minmax(0,1fr)]">
            <Head title={title} />
            <a
                href="#main"
                className="sr-only focus:not-sr-only focus:absolute focus:top-3 focus:left-3 focus:z-50 focus:rounded-full focus:bg-primary focus:px-4 focus:py-2 focus:font-semibold focus:text-primary-foreground"
            >
                Skip to content
            </a>
            <SidePanel shared={shared} section={section} />
            <main
                id="main"
                tabIndex={-1}
                scroll-region=""
                style={{ '--tint': tint } as CSSProperties}
                className="relative isolate overflow-x-hidden overflow-y-auto rounded-[10px] bg-card phone:col-start-1 phone:row-start-1 phone:rounded-none"
            >
                <div
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-x-0 top-0 -z-10 h-105 bg-linear-to-b from-(--tint) to-card opacity-80"
                />
                <div className="flex items-center gap-3.5 px-6 pt-4 phone:px-4 phone:pt-3.5">
                    {currentShop && (
                        <>
                            <span className="hidden min-w-0 truncate font-bold phone:block">
                                {currentShop.name}
                            </span>
                            <ShopClock
                                tz={currentShop.time_zone}
                                className="ml-auto text-sm whitespace-nowrap text-[#e2e2e2]"
                            />
                        </>
                    )}
                    {owner && (
                        <AccountMenu
                            username={owner.username}
                            shops={shops}
                            currentId={currentShop?.id ?? null}
                            section={section}
                        />
                    )}
                </div>
                <div className="flex flex-col gap-4 p-4 pb-8 min-[821px]:px-6">
                    <LiveConnection />
                    <Notices banners={banners} flash={flash} />
                    {children}
                </div>
            </main>
            {currentShop && frame && (
                <BottomBar shop={currentShop} frame={frame} />
            )}
        </div>
    );

    return (
        <TooltipProvider delayDuration={0}>
            {currentShop ? (
                <LiveShopProvider shopId={currentShop.id}>
                    {body}
                </LiveShopProvider>
            ) : (
                body
            )}
        </TooltipProvider>
    );
}

function LiveConnection() {
    return <ConnectionBanner connected={useLiveConnected()} />;
}
