import Tabs from '@/components/Tabs';
import {
    accounts,
    attendants,
    catalogueItems,
    machines,
    phones,
    plugs,
    shops,
} from '@/lib/routes';

/** The pages of Setup. */
const PAGES = {
    machines: { label: 'Machines', href: machines.index.url },
    plugs: { label: 'Plugs', href: plugs.index.url },
    accounts: { label: 'Accounts', href: accounts.index.url },
    items: { label: 'Price list', href: catalogueItems.index.url },
    attendants: { label: 'Attendants', href: attendants.index.url },
    phones: { label: 'Phones', href: phones.index.url },
    shop: { label: 'Shop', href: shops.edit.url },
};

export type SetupPage = keyof typeof PAGES;

export default function SetupTabs({
    shopId,
    current,
}: {
    shopId: string;
    current: SetupPage;
}) {
    return (
        <Tabs
            label="Setup"
            items={Object.entries(PAGES).map(([page, { label, href }]) => ({
                label,
                href: href(shopId),
                current: page === current,
            }))}
        />
    );
}
