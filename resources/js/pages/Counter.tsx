import { usePage } from '@inertiajs/react';
import { AlertCircle } from 'lucide-react';
import SaleForm from '@/components/SaleForm';
import SaleList from '@/components/SaleList';
import SalesHeader from '@/components/SalesHeader';
import SalesPicture from '@/components/SalesPicture';
import SectionHeading from '@/components/SectionHeading';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import type { PictureLimit } from '@/lib/linePhotos';
import { salesLayout } from '@/lib/sales';
import { intoShift, otherShifts } from '@/lib/till';
import type { Family } from '@/lib/variants';
import type { CounterItem, Sale, SharedProps, Till } from '@/types';

type Props = Till & {
    items: CounterItem[];
    families: Family[];
    sales: Sale[];
    /** The customers' names of the orders in the queue. */
    order_names: string[];
    photo_limit: PictureLimit;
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
    families,
    methods,
    sales,
    order_names,
    photo_limit,
    submit_key,
    recording_stopped,
}: Props) {
    const shop = usePage<SharedProps>().props.currentShop!;

    return (
        <>
            <SalesHeader
                current="counter"
                title="New sale"
                picture={<SalesPicture page="counter" />}
                now={intoShift(open_shift)}
                about={
                    otherShifts(open_shift) ??
                    'What you sell at the counter yourself.'
                }
            />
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
                families={families}
                methods={methods}
                names={order_names}
                photoLimit={photo_limit}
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

Counter.layout = salesLayout('counter');
