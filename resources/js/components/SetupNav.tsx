import { Link } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import {
    accounts,
    attendants,
    catalogueItems,
    machines,
    paymentMethods,
    phones,
    plugs,
    shops,
} from '@/lib/routes';
import { cn } from '@/lib/utils';

export type SetupPage =
    | 'machines'
    | 'plugs'
    | 'accounts'
    | 'items'
    | 'payment-methods'
    | 'attendants'
    | 'phones'
    | 'shop';

/** The Setup section's pages, as the starter kit's settings nav. */
const PAGES: {
    page: SetupPage;
    label: string;
    href: (shop: string) => string;
}[] = [
    {
        page: 'machines',
        label: 'Machines',
        href: (shop) => machines.index.url(shop),
    },
    { page: 'plugs', label: 'Plugs', href: (shop) => plugs.index.url(shop) },
    {
        page: 'accounts',
        label: 'Accounts',
        href: (shop) => accounts.index.url(shop),
    },
    {
        page: 'items',
        label: 'Price list',
        href: (shop) => catalogueItems.index.url(shop),
    },
    {
        page: 'payment-methods',
        label: 'Payment methods',
        href: (shop) => paymentMethods.index.url(shop),
    },
    {
        page: 'attendants',
        label: 'Attendants',
        href: (shop) => attendants.index.url(shop),
    },
    {
        page: 'phones',
        label: 'Phones',
        href: (shop) => phones.index.url(shop),
    },
    { page: 'shop', label: 'Shop', href: (shop) => shops.edit.url(shop) },
];

export default function SetupNav({
    shopId,
    current,
}: {
    shopId: string;
    current: SetupPage;
}) {
    return (
        <nav aria-label="Setup" className="flex flex-wrap gap-1">
            {PAGES.map((p) => (
                <Button
                    key={p.page}
                    size="sm"
                    variant="ghost"
                    asChild
                    className={cn(p.page === current && 'bg-muted')}
                >
                    <Link
                        href={p.href(shopId)}
                        aria-current={p.page === current ? 'page' : undefined}
                    >
                        {p.label}
                    </Link>
                </Button>
            ))}
        </nav>
    );
}
