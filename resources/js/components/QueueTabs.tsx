import { usePage } from '@inertiajs/react';
import Tabs from '@/components/Tabs';
import { queues, releasedOrders } from '@/lib/routes';
import type { SharedProps } from '@/types';

/** The pages of Queue; none is current on an order's own page. */
export default function QueueTabs({
    current,
}: {
    current?: 'queue' | 'released';
}) {
    const { currentShop } = usePage<SharedProps>().props;

    if (!currentShop) {
        return null;
    }

    const shop = currentShop.id;

    return (
        <Tabs
            label="Queue"
            items={[
                {
                    label: 'Queue',
                    href: queues.show.url(shop),
                    current: current === 'queue',
                },
                {
                    label: 'Released',
                    href: releasedOrders.index.url(shop),
                    current: current === 'released',
                },
            ]}
        />
    );
}
