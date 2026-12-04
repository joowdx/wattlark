import { Link } from '@inertiajs/react';
import { index as accounts } from '@/actions/App/Http/Controllers/Web/AccountsController';
import { index as machines } from '@/actions/App/Http/Controllers/Web/MachinesController';
import { index as plugs } from '@/actions/App/Http/Controllers/Web/PlugsController';
import { settings } from '@/actions/App/Http/Controllers/Web/ShopsController';
import { cn } from '@/lib/utils';

export type SetupPage = 'machines' | 'plugs' | 'accounts' | 'shop';

/** The Setup section's tabs (the Machines and Plugs mock-ups). */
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
        <nav
            aria-label="Setup"
            className="flex gap-5 border-b border-rule px-4 text-[15px] md:px-0"
        >
            {PAGES.map((p) => (
                <Link
                    key={p.page}
                    href={p.href(shopId)}
                    aria-current={p.page === current ? 'page' : undefined}
                    className={cn(
                        'flex min-h-11 items-center no-underline',
                        p.page === current
                            ? 'font-semibold text-foreground shadow-[inset_0_-2px_0_var(--color-foreground)]'
                            : 'text-muted-foreground hover:text-foreground',
                    )}
                >
                    {p.label}
                </Link>
            ))}
        </nav>
    );
}
