import { Head, Link, router, usePage } from '@inertiajs/react';
import {
    Activity,
    ChevronsUpDown,
    HistoryIcon,
    LogOut,
    Server,
    SlidersHorizontal,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import AppLogoIcon from '@/components/AppLogoIcon';
import { ShopClock } from '@/components/ShopTime';
import { Alert, AlertTitle } from '@/components/ui/alert';
import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarGroup,
    SidebarGroupLabel,
    SidebarHeader,
    SidebarInset,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarProvider,
    SidebarTrigger,
} from '@/components/ui/sidebar';
import { TooltipProvider } from '@/components/ui/tooltip';
import { useInitials } from '@/hooks/use-initials';
import { logoutHref, sectionHref, SECTIONS } from '@/lib/nav';
import type { Section } from '@/lib/nav';
import type { Banner, Flash, SharedProps } from '@/types';

const ICONS: Record<Section, LucideIcon> = {
    status: Activity,
    events: HistoryIcon,
    setup: SlidersHorizontal,
    system: Server,
};

/**
 * The frame of every signed-in page: the starter kit's sidebar layout. The sidebar holds the
 * shop, the sections and the account; the bar above the page holds the trail and the shop's
 * clock; banners and the flash sit above the page.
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
    const page = usePage<SharedProps>();
    const { owner, shops, currentShop, banners } = page.props;
    const { flash } = page;
    const items = currentShop
        ? SECTIONS.flatMap(({ section: s, label }) => {
              const href = sectionHref(s, currentShop.id);

              return href ? [{ section: s, label, href }] : [];
          })
        : [];

    return (
        <TooltipProvider delayDuration={0}>
            <SidebarProvider>
                <Head title={title} />
                <a
                    href="#main"
                    className="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-2 focus:z-50 focus:rounded-md focus:bg-background focus:px-3 focus:py-2"
                >
                    Skip to content
                </a>

                <Sidebar collapsible="icon" variant="inset">
                    <SidebarHeader>
                        <ShopSwitcher
                            shops={shops}
                            currentId={currentShop?.id ?? null}
                            section={section}
                        />
                    </SidebarHeader>

                    <SidebarContent>
                        {items.length > 0 && (
                            <SidebarGroup className="px-2 py-0">
                                <SidebarGroupLabel>Shop</SidebarGroupLabel>
                                <nav aria-label="Main">
                                    <SidebarMenu>
                                        {items.map((item) => {
                                            const Icon = ICONS[item.section];

                                            return (
                                                <SidebarMenuItem
                                                    key={item.section}
                                                >
                                                    <SidebarMenuButton
                                                        asChild
                                                        isActive={
                                                            item.section ===
                                                            section
                                                        }
                                                        tooltip={{
                                                            children:
                                                                item.label,
                                                        }}
                                                    >
                                                        <Link
                                                            href={item.href}
                                                            aria-current={
                                                                item.section ===
                                                                section
                                                                    ? 'page'
                                                                    : undefined
                                                            }
                                                        >
                                                            <Icon />
                                                            <span>
                                                                {item.label}
                                                            </span>
                                                        </Link>
                                                    </SidebarMenuButton>
                                                </SidebarMenuItem>
                                            );
                                        })}
                                    </SidebarMenu>
                                </nav>
                            </SidebarGroup>
                        )}
                    </SidebarContent>

                    <SidebarFooter>
                        {owner && <NavUser username={owner.username} />}
                    </SidebarFooter>
                </Sidebar>

                <SidebarInset
                    id="main"
                    tabIndex={-1}
                    className="min-w-0 overflow-x-clip outline-none"
                >
                    <header className="flex h-16 shrink-0 items-center gap-2 border-b border-sidebar-border/50 px-4 md:px-6">
                        <SidebarTrigger className="-ml-1" />
                        <Breadcrumb className="min-w-0">
                            <BreadcrumbList>
                                {currentShop && (
                                    <>
                                        <BreadcrumbItem className="hidden truncate md:block">
                                            {currentShop.name}
                                        </BreadcrumbItem>
                                        <BreadcrumbSeparator className="hidden md:block" />
                                    </>
                                )}
                                <BreadcrumbItem>
                                    <BreadcrumbPage>{title}</BreadcrumbPage>
                                </BreadcrumbItem>
                            </BreadcrumbList>
                        </Breadcrumb>
                        {currentShop && (
                            <ShopClock
                                tz={currentShop.time_zone}
                                className="ml-auto text-sm whitespace-nowrap text-muted-foreground tabular-nums"
                            />
                        )}
                    </header>

                    <div className="flex flex-1 flex-col gap-4 p-4 md:p-6">
                        <Notices banners={banners} flash={flash} />
                        {children}
                    </div>
                </SidebarInset>
            </SidebarProvider>
        </TooltipProvider>
    );
}

/** The shop, and a menu of the others when there is more than one to switch to. */
function ShopSwitcher({
    shops,
    currentId,
    section,
}: {
    shops: SharedProps['shops'];
    currentId: string | null;
    section: Section;
}) {
    const current = shops.find((s) => s.id === currentId);
    const canSwitch =
        shops.length > 1 &&
        shops.every((s) => sectionHref(section, s.id) !== null);
    const face = (
        <>
            <div className="flex aspect-square size-8 items-center justify-center rounded-md bg-sidebar-primary text-sidebar-primary-foreground">
                <AppLogoIcon className="size-4" />
            </div>
            <div className="grid flex-1 text-left text-sm leading-tight">
                <span className="truncate font-semibold">
                    {current?.name ?? 'Wattlark'}
                </span>
                <span className="truncate text-xs text-muted-foreground">
                    Wattlark
                </span>
            </div>
        </>
    );

    if (!canSwitch) {
        return (
            <SidebarMenu>
                <SidebarMenuItem>
                    <div className="flex items-center gap-2 p-2 group-data-[collapsible=icon]:p-0">
                        {face}
                    </div>
                </SidebarMenuItem>
            </SidebarMenu>
        );
    }

    return (
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                        <SidebarMenuButton
                            size="lg"
                            aria-label={`Shop: ${current?.name ?? ''}`}
                            className="data-[state=open]:bg-sidebar-accent"
                        >
                            {face}
                            <ChevronsUpDown className="ml-auto size-4" />
                        </SidebarMenuButton>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent
                        className="w-(--radix-dropdown-menu-trigger-width) min-w-56 rounded-lg"
                        align="start"
                    >
                        <DropdownMenuLabel className="text-xs text-muted-foreground">
                            Shops
                        </DropdownMenuLabel>
                        {shops.map((s) => (
                            <DropdownMenuItem
                                key={s.id}
                                aria-current={
                                    s.id === currentId ? 'true' : undefined
                                }
                                onSelect={() => {
                                    const href = sectionHref(section, s.id);

                                    if (href) {
                                        router.visit(href);
                                    }
                                }}
                            >
                                {s.name}
                            </DropdownMenuItem>
                        ))}
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        </SidebarMenu>
    );
}

function NavUser({ username }: { username: string }) {
    const logout = logoutHref();
    const initials = useInitials()(username);

    return (
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                        <SidebarMenuButton
                            size="lg"
                            className="data-[state=open]:bg-sidebar-accent"
                        >
                            <span className="flex size-8 shrink-0 items-center justify-center rounded-full bg-neutral-200 text-xs font-medium text-black dark:bg-neutral-700 dark:text-white">
                                {initials}
                            </span>
                            <span className="grid flex-1 text-left text-sm leading-tight">
                                <span className="truncate font-medium">
                                    {username}
                                </span>
                                <span className="truncate text-xs text-muted-foreground">
                                    Owner
                                </span>
                            </span>
                            <ChevronsUpDown className="ml-auto size-4" />
                        </SidebarMenuButton>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent
                        className="w-(--radix-dropdown-menu-trigger-width) min-w-56 rounded-lg"
                        align="end"
                        side="top"
                    >
                        <DropdownMenuLabel className="font-normal text-muted-foreground">
                            Signed in as {username}
                        </DropdownMenuLabel>
                        {logout && (
                            <>
                                <DropdownMenuSeparator />
                                <DropdownMenuItem
                                    onSelect={() => router.post(logout)}
                                >
                                    <LogOut />
                                    Log out
                                </DropdownMenuItem>
                            </>
                        )}
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        </SidebarMenu>
    );
}

/**
 * Banners (005 FR-015) and the one-time flash. A broken change history is the one destructive
 * notice; the others are default alerts.
 */
function Notices({ banners, flash }: { banners: Banner[]; flash: Flash }) {
    if (banners.length === 0 && !flash.success && !flash.error) {
        return null;
    }

    return (
        <div className="flex flex-col gap-2">
            {banners.map((b) => (
                <Alert
                    key={b.kind}
                    role={b.kind === 'audit_broken' ? 'alert' : 'note'}
                    data-banner={b.kind}
                    variant={
                        b.kind === 'audit_broken' ? 'destructive' : 'default'
                    }
                >
                    <AlertTitle className="line-clamp-none">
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
                    </AlertTitle>
                </Alert>
            ))}
            {flash.success && (
                <Alert role="status">
                    <AlertTitle className="line-clamp-none">
                        {flash.success}
                    </AlertTitle>
                </Alert>
            )}
            {flash.error && (
                <Alert role="alert" variant="destructive">
                    <AlertTitle className="line-clamp-none">
                        {flash.error}
                    </AlertTitle>
                </Alert>
            )}
        </div>
    );
}
