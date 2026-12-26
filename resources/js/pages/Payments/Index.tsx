import { Link, router, usePage } from '@inertiajs/react';
import { useCallback } from 'react';
import Empty from '@/components/Empty';
import OfflineNotice from '@/components/OfflineNotice';
import PaymentFilters from '@/components/PaymentFilters';
import PaymentList from '@/components/PaymentList';
import SalesHeader from '@/components/SalesHeader';
import SalesPicture from '@/components/SalesPicture';
import StatTile from '@/components/StatTile';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { usePaymentSearch } from '@/hooks/usePaymentSearch';
import { counted } from '@/lib/labels';
import { paymentsTaken, withFilters } from '@/lib/routes';
import { salesLayout } from '@/lib/sales';
import { weekdayText } from '@/lib/time';
import type {
    MethodTotal,
    Money,
    PaymentFilters as Picked,
    SharedProps,
    TakenPayment,
} from '@/types';

type Totals = {
    cash: Money;
    methods: MethodTotal[];
    /** All payments of the list. */
    count: number;
    open: { count: number; total: Money };
    look: number;
};
/** The shift or shifts that the list was opened for, and what their total was at closing. */
type Within = { attendant: string | null; at_closing: Money | null };

/** What came in and how, day by day, for the owner to compare with the accounts (026). */
export default function PaymentsIndex({
    payments,
    totals,
    filters,
    fields = {},
    methods,
    within,
}: {
    payments: { data: TakenPayment[] };
    totals: Totals;
    filters: Picked;
    fields?: Partial<Record<'from' | 'to', string>>;
    methods: { id: string; name: string }[];
    within: Within | null;
}) {
    const { currentShop, paymentsToCheck } = usePage<SharedProps>().props;
    const shop = currentShop!;
    const visit = useCallback(
        (picked: Partial<Picked>, replace = false) =>
            router.get(
                withFilters(paymentsTaken.index.url(shop.id), {
                    ...filters,
                    ...picked,
                }),
                {},
                { preserveState: true, preserveScroll: true, replace },
            ),
        [shop.id, filters],
    );
    const search = usePaymentSearch(
        filters.number ?? '',
        useCallback((number: string) => visit({ number }, true), [visit]),
    );
    const key = JSON.stringify(filters);

    return (
        <>
            <SalesHeader
                current="payments"
                title="Payments"
                picture={<SalesPicture page="payments" />}
                now={`${paymentsToCheck ?? 0} ${paymentsToCheck === 1 ? 'needs' : 'need'} a look`}
                about="What came in, and what you have received."
            />
            <Tiles totals={totals} />
            <PaymentFilters
                filters={filters}
                fields={fields}
                methods={methods}
                typed={search.typed}
                onType={search.setTyped}
                onPick={visit}
            />
            <OfflineNotice lastDay={filters.to} />
            {within && !filters.number && (
                <WithinLine
                    within={within}
                    filters={filters}
                    totals={totals}
                    all={paymentsTaken.index.url(shop.id)}
                />
            )}
            {search.tooShort || search.searching || filters.number ? (
                <p role="status" className="text-muted-foreground">
                    {search.tooShort
                        ? 'Type at least 4 characters.'
                        : search.searching
                          ? 'Searching…'
                          : 'Searched in all days and methods.'}
                </p>
            ) : (
                <Show
                    totals={totals}
                    value={filters.show}
                    onPick={(show) => visit({ show })}
                />
            )}
            {!search.tooShort &&
                !search.searching &&
                (payments.data.length > 0 ? (
                    <PaymentList
                        key={key}
                        name={`payments-${key}`}
                        payments={payments.data}
                        count={totals.count}
                        tz={shop.time_zone}
                        end={
                            filters.number
                                ? 'No other payment has this number.'
                                : 'No older payments in these days.'
                        }
                    />
                ) : (
                    <Empty>
                        {filters.number
                            ? 'No payment has this number. One without a reference, or still on a device, cannot be found.'
                            : 'No payments here.'}
                    </Empty>
                ))}
        </>
    );
}

PaymentsIndex.layout = salesLayout('payments');

/** Two of them stand side by side on a small screen, with millions in them. */
const SUM = 'tabular-nums max-sm:text-lg';

function Tiles({ totals: { cash, methods, open } }: { totals: Totals }) {
    return (
        <dl className="grid grid-cols-[repeat(auto-fit,minmax(10rem,1fr))] gap-3">
            {[{ id: 'cash', name: 'Cash', total: cash }, ...methods].map(
                ({ id, name, total }) => (
                    <StatTile
                        key={id}
                        label={name}
                        value={<span className={SUM}>{total.text}</span>}
                    />
                ),
            )}
            <StatTile
                label="Not received yet"
                value={<span className={SUM}>{open.total.text}</span>}
            >
                <dd className="text-sm text-muted-foreground">
                    {counted(open.count, 'payment')}
                </dd>
            </StatTile>
        </dl>
    );
}

function Show({
    totals: { look, open },
    value,
    onPick,
}: {
    totals: Totals;
    value: string | null;
    onPick: (show: string | null) => void;
}) {
    return (
        <ToggleGroup
            type="single"
            variant="outline"
            aria-label="Show"
            value={value ?? 'all'}
            onValueChange={(v) => v && onPick(v === 'all' ? null : v)}
            className="flex-wrap"
        >
            <ToggleGroupItem value="all" className="h-11 px-4">
                All
            </ToggleGroupItem>
            <ToggleGroupItem value="look" className="h-11 px-4">
                Needs a look ({look})
            </ToggleGroupItem>
            <ToggleGroupItem value="open" className="h-11 px-4">
                Not received ({open.count})
            </ToggleGroupItem>
        </ToggleGroup>
    );
}

/** Which shift's payments these are, when a figure on Shifts was followed (026 AS1-6). */
function WithinLine({
    within: { attendant, at_closing },
    filters,
    totals,
    all,
}: {
    within: Within;
    filters: Picked;
    totals: Totals;
    all: string;
}) {
    const now =
        filters.method === 'cash'
            ? totals.cash
            : totals.methods.find(({ id }) => id === filters.method)?.total;
    const whose = attendant ? `${attendant}'s` : 'all';

    return (
        <p className="flex flex-wrap items-center gap-x-3">
            <span>
                {filters.day
                    ? `${weekdayText(Date.parse(filters.day), 'UTC')}, with no shift.`
                    : `In ${whose} ${filters.shift ? 'shift' : 'shifts'}.`}
                {at_closing &&
                    at_closing.minor !== now?.minor &&
                    ` The total was ${at_closing.text} at closing.`}
            </span>
            <Link
                href={all}
                className="inline-flex min-h-11 items-center underline underline-offset-4"
            >
                All payments
            </Link>
        </p>
    );
}
