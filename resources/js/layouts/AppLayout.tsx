import { Head, Link, router, usePage } from '@inertiajs/react';
import { UserRound } from 'lucide-react';
import type { ReactNode } from 'react';
import NavIcon from '@/components/NavIcons';
import { ShopClock } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { logoutHref, sectionHref, SECTIONS } from '@/lib/nav';
import type { Section } from '@/lib/nav';
import { cn } from '@/lib/utils';
import type { Banner, SharedProps } from '@/types';

/**
 * The frame of every signed-in page (DESIGN.md "Navigation"): a header on an ink rule with the
 * shop, its clock and the account menu; the notices; the page; and the bottom bar of four on a
 * phone, or the same four as a top bar on a desktop.
 */
export default function AppLayout({
    title,
    section,
    children,
}: {
    title: string;
    section: Section;
    children: ReactNode;
}) {
    const { owner, shops, currentShop, banners, flash } =
        usePage<SharedProps>().props;
    const items = currentShop
        ? SECTIONS.flatMap(({ section: s, label }) => {
              const href = sectionHref(s, currentShop.id);

              return href ? [{ section: s, label, href }] : [];
          })
        : [];

    return (
        <div
            className={cn(
                'min-h-svh bg-background',
                items.length > 0 && 'pb-[72px] md:pb-0',
            )}
        >
            <Head title={title} />
            <a
                href="#main"
                className="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-2 focus:z-50 focus:bg-background focus:px-3 focus:py-2"
            >
                Skip to content
            </a>

            <header className="border-b border-rule">
                <div className="mx-auto flex max-w-[1240px] items-center gap-x-8 px-4 md:px-8">
                    <span className="hidden py-3.5 font-semibold md:inline">
                        Wattlark
                    </span>

                    {items.length > 0 && (
                        <nav aria-label="Main" className="hidden gap-6 md:flex">
                            {items.map((item) => (
                                <Link
                                    key={item.section}
                                    href={item.href}
                                    aria-current={
                                        item.section === section
                                            ? 'page'
                                            : undefined
                                    }
                                    className={cn(
                                        'flex min-h-11 items-center hover:text-primary',
                                        item.section === section
                                            ? 'font-semibold text-foreground shadow-[inset_0_-2px_0_var(--rule)]'
                                            : 'text-muted-foreground',
                                    )}
                                >
                                    {item.label}
                                </Link>
                            ))}
                        </nav>
                    )}

                    <div className="flex min-w-0 flex-1 items-center justify-between gap-3 md:ml-auto md:flex-none md:justify-end">
                        <ShopSwitcher
                            shops={shops}
                            currentId={currentShop?.id ?? null}
                            section={section}
                        />
                        <div className="flex items-center gap-1">
                            {currentShop && (
                                <ShopClock
                                    tz={currentShop.time_zone}
                                    className="text-[13px] whitespace-nowrap text-muted-foreground"
                                />
                            )}
                            {owner && <AccountMenu login={owner.login} />}
                        </div>
                    </div>
                </div>
            </header>

            <Notices banners={banners} flash={flash} />

            <main
                id="main"
                tabIndex={-1}
                className="mx-auto max-w-[1240px] outline-none md:px-8 md:pt-8 md:pb-12"
            >
                {children}
            </main>

            {items.length > 0 && (
                <nav
                    aria-label="Main"
                    className="fixed inset-x-0 bottom-0 z-40 grid grid-cols-4 border-t border-rule bg-background md:hidden"
                >
                    {items.map((item) => (
                        <Link
                            key={item.section}
                            href={item.href}
                            aria-current={
                                item.section === section ? 'page' : undefined
                            }
                            className={cn(
                                'flex min-h-11 flex-col items-center gap-[3px] pt-2.5 pb-3 text-xs',
                                item.section === section
                                    ? 'font-semibold text-foreground shadow-[inset_0_2px_0_var(--rule)]'
                                    : 'text-muted-foreground',
                            )}
                        >
                            <NavIcon section={item.section} />
                            {item.label}
                        </Link>
                    ))}
                </nav>
            )}
        </div>
    );
}

/** The shop name, or a select of the shops when there is more than one to switch to. */
function ShopSwitcher({
    shops,
    currentId,
    section,
}: {
    shops: SharedProps['shops'];
    currentId: number | null;
    section: Section;
}) {
    const current = shops.find((s) => s.id === currentId);
    const canSwitch =
        shops.length > 1 &&
        shops.every((s) => sectionHref(section, s.id) !== null);

    if (!canSwitch) {
        return (
            <span className="truncate py-3.5 text-[15px] font-semibold md:text-[13px] md:font-normal md:text-muted-foreground">
                {current?.name ?? 'Wattlark'}
            </span>
        );
    }

    return (
        <label className="flex min-w-0 items-center gap-2">
            <span className="sr-only">Shop</span>
            <select
                value={currentId ?? ''}
                onChange={(e) => {
                    const href = sectionHref(section, Number(e.target.value));

                    if (href) {
                        router.visit(href);
                    }
                }}
                className="min-h-11 max-w-[60vw] truncate rounded-md border border-transparent bg-transparent pr-1 text-[15px] font-semibold text-foreground hover:border-input focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring md:max-w-xs"
            >
                {shops.map((s) => (
                    <option key={s.id} value={s.id}>
                        {s.name}
                    </option>
                ))}
            </select>
        </label>
    );
}

function AccountMenu({ login }: { login: string }) {
    const logout = logoutHref();

    return (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>
                <Button
                    variant="link"
                    size="icon"
                    aria-label="Account"
                    className="text-muted-foreground no-underline hover:text-foreground"
                >
                    <UserRound />
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
                <DropdownMenuLabel className="text-[13px] font-normal text-muted-foreground">
                    Signed in as {login}
                </DropdownMenuLabel>
                {logout && (
                    <>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem onSelect={() => router.post(logout)}>
                            Log out
                        </DropdownMenuItem>
                    </>
                )}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

/**
 * Banners (005 FR-015) and the one-time flash. A broken change history is the one notice in red
 * (DESIGN.md); the others are ink on the wash surface.
 */
function Notices({
    banners,
    flash,
}: {
    banners: Banner[];
    flash: SharedProps['flash'];
}) {
    if (banners.length === 0 && !flash.success && !flash.error) {
        return null;
    }

    return (
        <div className="mx-auto max-w-[1240px] md:px-8">
            {banners.map((b) => (
                <p
                    key={b.kind}
                    role={b.kind === 'audit_broken' ? 'alert' : undefined}
                    data-banner={b.kind}
                    className={cn(
                        'border-b px-4 py-3 text-[15px] font-semibold md:px-4',
                        b.kind === 'audit_broken'
                            ? 'border-destructive bg-destructive text-destructive-foreground'
                            : 'border-border bg-muted text-foreground',
                    )}
                >
                    {b.href ? (
                        <Link
                            href={b.href}
                            className="underline underline-offset-4"
                        >
                            {b.text}
                        </Link>
                    ) : (
                        b.text
                    )}
                </p>
            ))}
            {flash.success && (
                <p
                    role="status"
                    className="border-b border-border px-4 py-3 text-[15px]"
                >
                    {flash.success}
                </p>
            )}
            {flash.error && (
                <p
                    role="alert"
                    className="border-b border-rule px-4 py-3 text-[15px] font-semibold"
                >
                    {flash.error}
                </p>
            )}
        </div>
    );
}
