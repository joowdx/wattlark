import { useForm } from '@inertiajs/react';
import { useRef, useState } from 'react';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import ItemCards from '@/components/ItemCards';
import Picture from '@/components/Picture';
import {
    MachineField,
    QuantityField,
    needsMachine,
    soleMachine,
} from '@/components/SaleLineFields';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { PAYMENTS } from '@/lib/labels';
import { moneyText } from '@/lib/money';
import { catalogueItems, sales } from '@/lib/routes';
import type { CounterItem, CounterMachine, Payment } from '@/types';

type Draft = {
    key: number;
    item_id: string;
    machine_id: string;
    quantity: string;
};

const units = (line: Draft) => Number.parseInt(line.quantity, 10) || 0;

/**
 * A sale being rung up (003 AS1-2 to AS1-4, 011 AS4-1): the shop's items as cards to tap, and
 * beside them the sale with its total, the payment and, for GCash, the reference. The server
 * prices every line; the form sends the price it showed so a change since is refused rather than
 * charged, and the shift it showed so a sale never lands elsewhere (011 AS1-5). The `submit_key`
 * makes a retried or double-tapped send one sale: every page brings a new one, but a sale keeps
 * its own until it is stored.
 */
export default function SaleForm({
    shopId,
    shiftId,
    currency,
    items,
    machines,
    submitKey,
    stopped = false,
}: {
    shopId: string;
    /** The open shift the sale goes into; null for none. */
    shiftId: string | null;
    currency: string;
    items: CounterItem[];
    machines: CounterMachine[];
    submitKey: string;
    stopped?: boolean;
}) {
    const [key, setKey] = useState(submitKey);
    const [next, setNext] = useState(0);
    const total = useRef<HTMLParagraphElement>(null);
    const form = useForm({
        payment: 'cash' as Payment,
        gcash_ref: '',
        lines: [] as Draft[],
    });
    const { data, errors, processing } = form;
    const byId = new Map(items.map((item) => [item.id, item]));
    const lineError = (i: number, field: string) =>
        (errors as Record<string, string | undefined>)[`lines.${i}.${field}`];
    const picked = (item: CounterItem) =>
        data.lines
            .filter((l) => l.item_id === item.id)
            .reduce((sum, l) => sum + units(l), 0);
    const price = (l: Draft) => byId.get(l.item_id)?.price.minor ?? 0;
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
    /** One more of the item; a wash that could go into another machine is a line of its own. */
    const pick = (item: CounterItem) => {
        const machine_id = soleMachine(item, machines);
        const line = data.lines.findLast((l) => l.item_id === item.id);

        if (line && (machine_id !== '' || !needsMachine(item))) {
            setLine(line.key, { quantity: String(units(line) + 1) });

            return;
        }

        form.setData('lines', [
            ...data.lines,
            { key: next, item_id: item.id, machine_id, quantity: '1' },
        ]);
        setNext(next + 1);
    };

    form.transform((d) => ({
        shift_id: shiftId,
        submit_key: key,
        payment: d.payment,
        gcash_ref: d.payment === 'gcash' ? d.gcash_ref : null,
        lines: d.lines.map((l) => ({
            item_id: l.item_id,
            machine_id: l.machine_id || null,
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
                                    machines={machines}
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
                    <PaymentChoice
                        value={data.payment}
                        onChange={(p) => form.setData('payment', p)}
                    />
                    {data.payment === 'gcash' && (
                        <Field
                            id="gcash-ref"
                            label="GCash reference number"
                            hint="From the customer's GCash receipt."
                            autoComplete="off"
                            value={data.gcash_ref}
                            onChange={(e) =>
                                form.setData('gcash_ref', e.target.value)
                            }
                            error={errors.gcash_ref}
                        />
                    )}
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
                            processing || stopped || data.lines.length === 0
                        }
                        aria-busy={processing || undefined}
                    >
                        {processing ? 'Recording…' : 'Record sale'}
                    </Button>
                </div>
            </div>
        </form>
    );
}

function SaleLine({
    line,
    item,
    amount,
    machines,
    error,
    onChange,
    onRemove,
}: {
    line: Draft;
    /** Missing once it left the price list. */
    item: CounterItem | undefined;
    amount: string;
    machines: CounterMachine[];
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
            {item && needsMachine(item) && (
                <MachineField
                    id={`${id}-machine`}
                    kind={item.kind}
                    itemName={item.name}
                    machines={machines}
                    value={line.machine_id}
                    onChange={(machine_id) => onChange({ machine_id })}
                    error={error('machine_id')}
                />
            )}
        </li>
    );
}

function PaymentChoice({
    value,
    onChange,
}: {
    value: Payment;
    onChange: (payment: Payment) => void;
}) {
    return (
        <ToggleGroup
            type="single"
            aria-label="Payment"
            spacing={2}
            value={value}
            onValueChange={(v) => v && onChange(v as Payment)}
            className="mt-1 grid w-full grid-cols-2 gap-2"
        >
            {(['cash', 'gcash'] as const).map((p) => (
                <ToggleGroupItem
                    key={p}
                    value={p}
                    className="min-h-11.5 rounded-lg bg-[#2e2e2e] text-base font-bold hover:bg-[#383838] hover:text-foreground data-[state=on]:bg-[#2e2e2e] data-[state=on]:text-primary data-[state=on]:inset-ring-2 data-[state=on]:inset-ring-primary"
                >
                    {PAYMENTS[p]}
                </ToggleGroupItem>
            ))}
        </ToggleGroup>
    );
}
