import Tabs from '@/components/Tabs';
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

/** The pages of Setup. */
const PAGES = {
    machines: { label: 'Machines', href: machines.index.url },
    plugs: { label: 'Plugs', href: plugs.index.url },
    accounts: { label: 'Accounts', href: accounts.index.url },
    items: { label: 'Prices', href: catalogueItems.index.url },
    'payment-methods': {
        label: 'Payments',
        href: paymentMethods.index.url,
    },
    attendants: { label: 'Attendants', href: attendants.index.url },
    phones: { label: 'Devices', href: phones.index.url },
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
