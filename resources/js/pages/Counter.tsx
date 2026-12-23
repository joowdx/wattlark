import { usePage } from '@inertiajs/react';
import Heading from '@/components/Heading';
import SaleForm from '@/components/SaleForm';
import SaleList from '@/components/SaleList';
import CounterLayout from '@/layouts/CounterLayout';
import type {
    CounterItem,
    CounterMachine,
    OpenShift,
    Sale,
    SharedProps,
} from '@/types';

type Props = {
    open_shift: OpenShift | null;
    items: CounterItem[];
    machines: CounterMachine[];
    sales: Sale[];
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
    machines,
    sales,
    submit_key,
    recording_stopped,
}: Props) {
    const shop = usePage<SharedProps>().props.currentShop!;

    return (
        <CounterLayout recordingStopped={recording_stopped}>
            <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_22rem]">
                <section
                    aria-labelledby="new-sale"
                    className="flex min-w-0 flex-col gap-6"
                >
                    <Heading
                        id="new-sale"
                        title="New sale"
                        description={
                            open_shift
                                ? `Goes into ${open_shift.attendant}'s open shift.`
                                : 'No shift open. It goes under your name.'
                        }
                    />
                    <SaleForm
                        shopId={shop.id}
                        shiftId={open_shift?.id ?? null}
                        items={items}
                        machines={machines}
                        submitKey={submit_key}
                        stopped={recording_stopped}
                    />
                </section>
                <section
                    aria-labelledby="own-sales"
                    className="flex min-w-0 flex-col gap-4"
                >
                    <Heading
                        id="own-sales"
                        variant="small"
                        title="Your sales today"
                    />
                    <SaleList
                        sales={sales}
                        tz={shop.time_zone}
                        empty="No sales yet today."
                        showPlace
                    />
                </section>
            </div>
        </CounterLayout>
    );
}
