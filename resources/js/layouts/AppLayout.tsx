import { Head, Link, router, usePage } from '@inertiajs/react';
import {
    Activity,
    ChevronsUpDown,
    HistoryIcon,
    Receipt,
    Server,
    SlidersHorizontal,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import AppLogoIcon from '@/components/AppLogoIcon';
import NavUser from '@/components/NavUser';
import Notices from '@/components/Notices';
import { ShopClock } from '@/components/ShopTime';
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
    SidebarMenuBadge,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarProvider,
    SidebarTrigger,
} from '@/components/ui/sidebar';
import { TooltipProvider } from '@/components/ui/tooltip';
import { SECTIONS, sectionHref } from '@/lib/nav';
import type { Section } from '@/lib/nav';
import type { SharedProps } from '@/types';

const ICONS: Record<Section, LucideIcon> = {
    sales: Receipt,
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
    const { owner, shops, currentShop, banners, pendingVoids, stockAlerts } =
        page.props;
    const salesBadge = salesAlerts(pendingVoids ?? 0, stockAlerts ?? 0);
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
                                                    {item.section === 'sales' &&
                                                        salesBadge && (
                                                            <SidebarMenuBadge
                                                                aria-label={
                                                                    salesBadge.label
                                                                }
                                                            >
                                                                {
                                                                    salesBadge.count
                                                                }
                                                            </SidebarMenuBadge>
                                                        )}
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

/** The sales badge: voids waiting plus products low or below zero, or none when both are zero. */
function salesAlerts(voids: number, stock: number) {
    if (voids + stock === 0) {
        return null;
    }

    const parts = [
        voids > 0 && `${voids} ${voids === 1 ? 'void' : 'voids'} waiting`,
        stock > 0 &&
            `${stock} ${stock === 1 ? 'product' : 'products'} low or below zero`,
    ].filter(Boolean);

    return { count: voids + stock, label: parts.join(', ') };
}
