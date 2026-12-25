import Tabs from '@/components/Tabs';
import { accounts } from '@/lib/routes';
import { SETUP } from '@/lib/setup';
import type { SetupPage } from '@/lib/setup';

const { machines, plugs, ...rest } = SETUP;
const TABS = {
    machines,
    plugs,
    accounts: { name: 'Accounts', href: accounts.index.url },
    ...rest,
};

export default function SetupTabs({
    shopId,
    current,
}: {
    shopId: string;
    current: SetupPage | 'accounts';
}) {
    return (
        <Tabs
            label="Setup"
            items={Object.entries(TABS).map(([page, { name, href }]) => ({
                label: name,
                href: href(shopId),
                current: page === current,
            }))}
        />
    );
}
