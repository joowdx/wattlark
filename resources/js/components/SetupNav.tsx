import { Link } from '@inertiajs/react';
import { index as accounts } from '@/actions/App/Http/Controllers/Web/AccountsController';
import { index as machines } from '@/actions/App/Http/Controllers/Web/MachinesController';
import { index as plugs } from '@/actions/App/Http/Controllers/Web/PlugsController';
import { settings } from '@/actions/App/Http/Controllers/Web/ShopsController';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';

export type SetupPage = 'machines' | 'plugs' | 'accounts' | 'shop';

/** The Setup section's pages, as the starter kit's settings nav. */
const PAGES: {
    page: SetupPage;
    label: string;
    href: (shop: number) => string;
}[] = [
    { page: 'machines', label: 'Machines', href: (shop) => machines.url(shop) },
    { page: 'plugs', label: 'Plugs', href: (shop) => plugs.url(shop) },
    { page: 'accounts', label: 'Accounts', href: (shop) => accounts.url(shop) },
    { page: 'shop', label: 'Shop', href: (shop) => settings.url(shop) },
];

export default function SetupNav({
    shopId,
    current,
}: {
    shopId: number;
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
