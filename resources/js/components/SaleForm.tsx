import { useForm } from '@inertiajs/react';
import { useRef, useState } from 'react';
import Empty from '@/components/Empty';
import FormError from '@/components/FormError';
import ItemCards from '@/components/ItemCards';
import NameField from '@/components/NameField';
import NewOrder from '@/components/NewOrder';
import PaymentChoice, { CASH, LATER } from '@/components/PaymentChoice';
import Picture from '@/components/Picture';
import { QuantityField } from '@/components/SaleLineFields';
import { Button } from '@/components/ui/button';
import { moneyText } from '@/lib/money';
import { catalogueItems, sales } from '@/lib/routes';
import type { CounterItem, CounterMethod, Flash, OrderMade } from '@/types';

type Draft = {
    key: number;
    item_id: string;
    quantity: string;
};

const units = (line: Draft) => Number.parseInt(line.quantity, 10) || 0;

/**
 * A sale being rung up (003 AS1-2 to AS1-4, 011 AS4-1): the shop's items as cards to tap, and
 * beside them the sale with its total, the payment and, for a method that asks for one, the
 * reference (015). The server prices every line; the form sends the price it showed so a change
 * since is refused rather than charged, and the shift it showed so a sale never lands elsewhere
 * (011 AS1-5). The `submit_key` makes a retried or double-tapped send one sale: every page brings
 * a new one, but a sale keeps its own until it is stored.
 */
export default function SaleForm({
    shopId,
    shiftId,
    currency,
    items,
    methods,
    names,
    submitKey,
    stopped = false,
}: {
    shopId: string;
    /** The open shift the sale goes into; null for none. */
    shiftId: string | null;
    currency: string;
    items: CounterItem[];
    methods: CounterMethod[];
    /** The customers' names of the orders in the queue. */
    names: string[];
    submitKey: string;
    stopped?: boolean;
}) {
    const [key, setKey] = useState(submitKey);
    const [next, setNext] = useState(0);
    const [made, setMade] = useState<OrderMade & { owed: string | null }>();
    const total = useRef<HTMLParagraphElement>(null);
    const form = useForm({
        // `cash`, `later` or the id of a method, so that a method keeps its place when it is changed.
        pay_by: CASH,
        reference: '',
        name: '',
        lines: [] as Draft[],
    });
    const { data, processing } = form;
    const errors: Partial<Record<string, string>> = form.errors;
    const byId = new Map(items.map((item) => [item.id, item]));
    const lineError = (i: number, field: string) =>
        errors[`lines.${i}.${field}`];
    const picked = (item: CounterItem) =>
        data.lines
            .filter((l) => l.item_id === item.id)
            .reduce((sum, l) => sum + units(l), 0);
    // Only a wash or a dry makes an order, and only an order has a customer's name.
    const laundry = data.lines.some((l) =>
        ['washer', 'dryer'].includes(byId.get(l.item_id)?.kind ?? ''),
    );
    // Without an order there is nothing to find the money by later (014 AS8-2).
    const payBy = data.pay_by === LATER && !laundry ? CASH : data.pay_by;
    const method = methods.find((m) => m.id === payBy);
    const price = (l: Draft) => byId.get(l.item_id)?.price.minor ?? 0;
    // As shown; the server adds it up again from its own prices.
    const totalMinor = data.lines.reduce(
        (sum, l) => sum + price(l) * units(l),
        0,
    );

    const setLine = (key: number, change: Partial<Draft>) =>
        form.setData(
            'lines',
            data.lines.map((l) => (l.key === key ? { ...l, ...change } : l)),
        );
    const removeLine = (key: number) => {
        form.setData(
            'lines',
            data.lines.filter((l) => l.key !== key),
        );
        // The button that was pressed is gone, so the keyboard goes on from the total.
        total.current?.focus();
    };
    const pick = (item: CounterItem) => {
        const line = data.lines.find((l) => l.item_id === item.id);

        if (line) {
            setLine(line.key, { quantity: String(units(line) + 1) });

            return;
        }

        form.setData('lines', [
            ...data.lines,
            { key: next, item_id: item.id, quantity: '1' },
        ]);
        setNext(next + 1);
    };

    form.transform((d) => ({
        shift_id: shiftId,
        submit_key: key,
        payment: method ? 'method' : payBy,
        version_id: method?.version_id ?? null,
        reference: method?.asks_reference ? d.reference : null,
        name: (laundry && d.name.trim()) || null,
        lines: d.lines.map((l) => ({
            item_id: l.item_id,
            quantity: units(l),
            shown_minor: price(l),
        })),
    }));

    const submit = (e: React.FormEvent) => {
        e.preventDefault();
        form.post(sales.store.url(shopId), {
            preserveScroll: true,
            onSuccess: (page) => {
                setKey(page.props.submit_key as string);
                form.reset();
                // The button is off now, so the keyboard goes on from here once the order is closed.
                total.current?.focus();
                const { order } = page.flash as Flash;
                const owed =
                    payBy === LATER ? moneyText(totalMinor, currency) : null;
                setMade(order && { ...order, owed });
            },
        });
    };

    if (items.length === 0) {
        return (
            <Empty
                action={{
                    href: catalogueItems.index.url(shopId),
                    label: 'Open the price list',
                }}
            >
                No items to sell yet. Add them to the price list first.
            </Empty>
        );
    }

    return (
        <>
            <form
                onSubmit={submit}
                className="grid items-start gap-4 min-[821px]:grid-cols-[minmax(0,1fr)_20.625rem] wide:grid-cols-[minmax(0,1fr)_23.25rem]"
                aria-label="New sale"
            >
                <ItemCards items={items} picked={picked} onPick={pick} />
                {/* On a phone this box is only its parts, so that the total can stay in view. */}
                <div className="min-[821px]:sticky min-[821px]:top-4 min-[821px]:flex min-[821px]:flex-col min-[821px]:rounded-[10px] min-[821px]:bg-[#1c1c1c] min-[821px]:p-4.5 phone:contents">
                    <div className="flex flex-col gap-3 phone:rounded-[10px] phone:bg-[#1c1c1c] phone:p-4">
                        {data.lines.length === 0 ? (
                            <p className="py-2 text-muted-foreground">
                                Pick an item to start.
                            </p>
                        ) : (
                            <ul
                                aria-label="This sale"
                                className="flex flex-col gap-3"
                            >
                                {data.lines.map((line, i) => (
                                    <SaleLine
                                        key={line.key}
                                        line={line}
                                        item={byId.get(line.item_id)}
                                        amount={moneyText(
                                            price(line) * units(line),
                                            currency,
                                        )}
                                        error={(field) => lineError(i, field)}
                                        onChange={(change) =>
                                            setLine(line.key, change)
                                        }
                                        onRemove={() => removeLine(line.key)}
                                    />
                                ))}
                            </ul>
                        )}
                        {errors.lines && (
                            <p
                                className="text-sm font-semibold text-destructive"
                                role="alert"
                            >
                                {errors.lines}
                            </p>
                        )}
                        {laundry && (
                            <NameField
                                value={data.name}
                                names={names}
                                onChange={(name) => form.setData('name', name)}
                                error={errors.name}
                            />
                        )}
                        <PaymentChoice
                            methods={methods}
                            later={laundry}
                            payBy={payBy}
                            onPayBy={(v) => form.setData('pay_by', v)}
                            reference={data.reference}
                            onReference={(v) => form.setData('reference', v)}
                            totalMinor={totalMinor}
                            errors={errors}
                        />
                        <FormError errors={errors} />
                    </div>
                    <div className="min-[821px]:contents phone:sticky phone:bottom-2 phone:z-10 phone:flex phone:items-center phone:justify-between phone:gap-4 phone:rounded-[10px] phone:bg-accent phone:py-2.5 phone:pr-2.5 phone:pl-4 phone:shadow-[0_8px_28px_rgba(0,0,0,.6)]">
                        <p
                            ref={total}
                            tabIndex={-1}
                            role="status"
                            className="outline-none min-[821px]:order-first min-[821px]:mb-3"
                        >
                            <span className="block text-sm text-muted-foreground">
                                Total
                            </span>
                            <strong className="block text-[2.625rem] leading-[1.1] font-bold tracking-[-.05em] tabular-nums phone:text-2xl">
                                {moneyText(totalMinor, currency)}
                            </strong>
                        </p>
                        <Button
                            type="submit"
                            className="min-[821px]:mt-3 min-[821px]:w-full"
                            disabled={
                                processing ||
                                stopped ||
                                data.lines.length === 0 ||
                                !(method || payBy === CASH || payBy === LATER)
                            }
                            aria-busy={processing || undefined}
                        >
                            {processing ? 'Recording…' : recordText(payBy)}
                        </Button>
                    </div>
                </div>
            </form>
            {made && (
                <NewOrder
                    shopId={shopId}
                    order={made}
                    owed={made.owed}
                    onClose={() => setMade(undefined)}
                />
            )}
        </>
    );
}

const recordText = (payBy: string) =>
    payBy === LATER ? 'Record, not paid' : 'Record sale';

function SaleLine({
    line,
    item,
    amount,
    error,
    onChange,
    onRemove,
}: {
    line: Draft;
    /** Missing once it left the price list. */
    item: CounterItem | undefined;
    amount: string;
    error: (field: string) => string | undefined;
    onChange: (change: Partial<Draft>) => void;
    onRemove: () => void;
}) {
    const id = `line-${line.key}`;
    const name = item?.name ?? 'Item no longer sold';
    const itemError = error('item_id');
    const quantityError = error('quantity');

    return (
        <li className="flex flex-col gap-2">
            <div className="flex items-center gap-2.5">
                {item && (
                    <Picture
                        kind={item.kind}
                        icon={item.icon}
                        colour={item.colour}
                        size={44}
                        className="tablet:hidden"
                    />
                )}
                <div className="min-w-0 flex-1">
                    <p className="font-bold wrap-anywhere">{name}</p>
                    <p className="text-sm text-muted-foreground tabular-nums">
                        {amount}
                    </p>
                </div>
                <QuantityField
                    id={`${id}-quantity`}
                    itemName={name}
                    value={line.quantity}
                    onChange={(quantity) => onChange({ quantity })}
                    onRemove={onRemove}
                    invalid={quantityError !== undefined}
                />
            </div>
            {[itemError, quantityError].map(
                (message, i) =>
                    message && (
                        <p
                            key={i}
                            id={i === 1 ? `${id}-quantity-error` : undefined}
                            className="text-sm font-semibold text-destructive"
                            role="alert"
                        >
                            {message}
                        </p>
                    ),
            )}
        </li>
    );
}
