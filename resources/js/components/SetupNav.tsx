import { Link } from '@inertiajs/react';
import { index as plugs } from '@/actions/App/Http/Controllers/Web/PlugsController';
import { cn } from '@/lib/utils';

export type SetupPage = 'machines' | 'plugs' | 'accounts' | 'shop';

/** The Setup section's tabs (the Plugs mock-up). A tab shows once its page exists. */
const PAGES: {
    page: SetupPage;
    label: string;
    href?: (shop: number) => string;
}[] = [
    { page: 'machines', label: 'Machines' },
    { page: 'plugs', label: 'Plugs', href: (shop) => plugs.url(shop) },
    { page: 'accounts', label: 'Accounts' },
    { page: 'shop', label: 'Shop' },
];

export default function SetupNav({
    shopId,
    current,
}: {
    shopId: number;
    current: SetupPage;
}) {
    const tabs = PAGES.filter((p) => p.href);

    return (
        <nav
            aria-label="Setup"
            className="flex gap-5 border-b border-rule px-4 text-[15px] md:px-0"
        >
            {tabs.map((p) => (
                <Link
                    key={p.page}
                    href={p.href!(shopId)}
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
