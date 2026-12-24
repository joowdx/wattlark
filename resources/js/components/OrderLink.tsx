import { Link } from '@inertiajs/react';
import { orderText } from '@/lib/queue';
import { orders } from '@/lib/routes';
import type { OrderRow } from '@/types';

/** An order's number and name in a list, to its own page. */
export default function OrderLink({
    order,
}: {
    order: Pick<OrderRow, 'id' | 'number' | 'name'>;
}) {
    return (
        <Link
            href={orders.show.url(order.id)}
            className="inline-flex min-h-11 items-center font-semibold wrap-anywhere underline underline-offset-4"
        >
            {orderText(order)}
        </Link>
    );
}
