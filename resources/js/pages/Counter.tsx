import { usePage } from '@inertiajs/react';
import { AlertCircle } from 'lucide-react';
import PageHeader from '@/components/PageHeader';
import SaleForm from '@/components/SaleForm';
import SaleList from '@/components/SaleList';
import SalesTabs from '@/components/SalesTabs';
import SectionHeading from '@/components/SectionHeading';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { intoShift } from '@/lib/till';
import type { CounterItem, Sale, SharedProps, Till } from '@/types';

type Props = Till & {
    items: CounterItem[];
    sales: Sale[];
    /** The customers' names of the orders in the queue. */
    order_names: string[];
    submit_key: string;
    recording_stopped: boolean;
};

/**
 * The owner's counter (011 US1): ring up a sale, told first whether it goes into an attendant's
 * open shift, and see today's own sales.
 */
export default function Counter({
    open_shift,
    items,
    methods,
    sales,
    order_names,
    submit_key,
    recording_stopped,
}: Props) {
    const shop = usePage<SharedProps>().props.currentShop!;

    return (
        <>
            <PageHeader label="Sales" title="New sale">
                {intoShift(open_shift)}
            </PageHeader>
            <SalesTabs current="counter" />
            {recording_stopped && (
                <Alert variant="destructive">
                    <AlertCircle />
                    <AlertTitle>Sales cannot be recorded right now</AlertTitle>
                    <AlertDescription>
                        The change history failed its check. Write sales down on
                        paper until it is fixed.
                    </AlertDescription>
                </Alert>
            )}
            <SaleForm
                shopId={shop.id}
                shiftId={open_shift?.id ?? null}
                currency={shop.currency}
                items={items}
                methods={methods}
                names={order_names}
                submitKey={submit_key}
                stopped={recording_stopped}
            />
            <section
                aria-labelledby="own-sales"
                className="mt-4 flex min-w-0 flex-col gap-4"
            >
                <SectionHeading id="own-sales">Your sales today</SectionHeading>
                <SaleList
                    sales={sales}
                    tz={shop.time_zone}
                    empty="No sales yet today."
                    showPlace
                />
            </section>
        </>
    );
}

Counter.layout = { title: 'Counter', section: 'sales', tint: '#27479C' };
