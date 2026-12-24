import { Link } from '@inertiajs/react';
import { Fragment } from 'react';
import { orderText } from '@/lib/queue';
import { orders as orderPages } from '@/lib/routes';
import { cn } from '@/lib/utils';
import type { MachineLoad } from '@/types';

/** Which orders are in a machine, or were when it started again (014 AS5-5). */
export default function MachineOrders({
    load: { orders, again },
    className,
}: {
    load: MachineLoad;
    className?: string;
}) {
    const several = orders.length > 1;
    const last = several ? 'last orders in it were' : 'last order in it was';
    const intro = again
        ? `It started again. The ${last}`
        : `Order${several ? 's' : ''}`;

    return (
        <p className={cn('leading-6 wrap-anywhere', className)}>
            {intro}{' '}
            {orders.map((order, i) => (
                <Fragment key={order.id}>
                    {i > 0 && (i === orders.length - 1 ? ' and ' : ', ')}
                    <Link
                        href={orderPages.show.url(order.id)}
                        className="-my-2.5 inline-flex min-h-11 items-center font-semibold underline underline-offset-4"
                    >
                        {again ? order.number : orderText(order)}
                    </Link>
                </Fragment>
            ))}
            {again && '.'}
        </p>
    );
}
