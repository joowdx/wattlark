import { usePage } from '@inertiajs/react';
import { AlertCircle } from 'lucide-react';
import PageHeader from '@/components/PageHeader';
import SaleForm from '@/components/SaleForm';
import SaleList from '@/components/SaleList';
import SalesTabs from '@/components/SalesTabs';
import SectionHeading from '@/components/SectionHeading';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import type {
    CounterItem,
    CounterMethod,
    OpenShift,
    Sale,
    SharedProps,
} from '@/types';

type Props = {
    open_shift: OpenShift | null;
    items: CounterItem[];
    /** The shop's methods that are on; cash is always offered. */
    methods: CounterMethod[];
    sales: Sale[];
    /** The customers' names of the orders in the queue. */
    order_names: string[];
    submit_key: string;
    recording_stopped: boolean;
};

/** Which shift a sale goes into, and with two open that it is the first one (013 AS6-3). */
function intoShift({ attendant, others }: OpenShift): string {
    if (others.length === 0) {
        return `Goes into ${attendant}'s open shift.`;
    }

    const also = others.map((o) => `${o}'s`).join(', ');

    return `Goes into ${attendant}'s open shift, the first opened. Also open: ${also}.`;
}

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
                {open_shift
                    ? intoShift(open_shift)
                    : 'No shift open. It goes under your name.'}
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
