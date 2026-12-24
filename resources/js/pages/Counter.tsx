import { usePage } from '@inertiajs/react';
import Heading from '@/components/Heading';
import SaleForm from '@/components/SaleForm';
import SaleList from '@/components/SaleList';
import CounterLayout from '@/layouts/CounterLayout';
import type {
    CounterItem,
    CounterMachine,
    CounterMethod,
    OpenShift,
    Sale,
    SharedProps,
} from '@/types';

type Props = {
    open_shift: OpenShift | null;
    items: CounterItem[];
    machines: CounterMachine[];
    /** The shop's methods that are on; cash is always offered. */
    methods: CounterMethod[];
    sales: Sale[];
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
    machines,
    methods,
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
                                ? intoShift(open_shift)
                                : 'No shift open. It goes under your name.'
                        }
                    />
                    <SaleForm
                        shopId={shop.id}
                        shiftId={open_shift?.id ?? null}
                        items={items}
                        machines={machines}
                        methods={methods}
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

Counter.layout = { title: 'Counter', section: 'sales' };
