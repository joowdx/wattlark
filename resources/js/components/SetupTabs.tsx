import Tabs from '@/components/Tabs';
import { SETUP } from '@/lib/setup';
import type { SetupPage } from '@/lib/setup';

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
            items={Object.entries(SETUP).map(([page, { name, href }]) => ({
                label: name,
                href: href(shopId),
                current: page === current,
            }))}
        />
    );
}
