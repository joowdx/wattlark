import { useForm } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import {
    MachineField,
    QuantityField,
    soleMachine,
} from '@/components/SaleLineFields';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { paidBy } from '@/lib/labels';
import { sales } from '@/lib/routes';
import type { CounterItem, CounterMachine, CounterMethod } from '@/types';

const CASH = 'cash';

type Draft = {
    key: number;
    item_id: string;
    machine_id: string;
    quantity: string;
};

/**
 * A sale being rung up (003 AS1-2 to AS1-4): its lines, the payment and the
 * reference, for a method that asks for one (015). The server prices every line; the form sends the price it showed so a change since
 * is refused rather than charged, and the shift it showed so a sale never lands elsewhere (011
 * AS1-5). The `submit_key` makes a retried or double-tapped send one sale: every page brings a new
 * one, but a sale keeps its own until it is stored.
 */
export default function SaleForm({
    shopId,
    shiftId,
    items,
    machines,
    methods,
    submitKey,
    stopped = false,
}: {
    shopId: string;
    /** The open shift the sale goes into; null for none. */
    shiftId: string | null;
    items: CounterItem[];
    machines: CounterMachine[];
    methods: CounterMethod[];
    submitKey: string;
    stopped?: boolean;
}) {
    const [key, setKey] = useState(submitKey);
    const [next, setNext] = useState(1);
    const blank = (key: number): Draft => ({
        key,
        item_id: items[0]?.id ?? '',
        machine_id: soleMachine(items[0], machines),
        quantity: '1',
    });
    const form = useForm({
        // `cash` or the id of a method, so that a method keeps its place when it is changed.
        pay_by: CASH,
        reference: '',
        lines: [blank(0)],
    });
    const { data, processing } = form;
    const errors: Partial<Record<string, string>> = form.errors;
    const cash = data.pay_by === CASH;
    const method = methods.find((m) => m.id === data.pay_by);
    const lineError = (i: number, field: string) =>
        errors[`lines.${i}.${field}`];

    const setLine = (i: number, change: Partial<Draft>) =>
        form.setData(
            'lines',
            data.lines.map((l, j) => (j === i ? { ...l, ...change } : l)),
        );
    const pickItem = (i: number, itemId: string) => {
        const item = items.find((it) => it.id === itemId);
        setLine(i, {
            item_id: itemId,
            machine_id: soleMachine(item, machines),
        });
    };
    const addLine = () => {
        form.setData('lines', [...data.lines, blank(next)]);
        setNext(next + 1);
    };

    form.transform((d) => ({
        shift_id: shiftId,
        submit_key: key,
        payment: method ? 'method' : CASH,
        version_id: method?.version_id ?? null,
        reference: method?.asks_reference ? d.reference : null,
        lines: d.lines.map((l) => {
            const item = items.find((it) => it.id === l.item_id);

            return {
                item_id: l.item_id,
                machine_id:
                    item && (item.kind === 'washer' || item.kind === 'dryer')
                        ? l.machine_id || null
                        : null,
                quantity: Number.parseInt(l.quantity, 10) || 0,
                shown_minor: item?.price.minor ?? 0,
            };
        }),
    }));

    const submit = (e: React.FormEvent) => {
        e.preventDefault();
        form.post(sales.store.url(shopId), {
            preserveScroll: true,
            onSuccess: (page) => {
                setKey(page.props.submit_key as string);
                form.reset();
                form.setData('lines', [blank(next)]);
                setNext(next + 1);
            },
        });
    };

    if (items.length === 0) {
        return (
            <p className="text-sm text-muted-foreground">
                No items to sell yet. Add them to the price list first.
            </p>
        );
    }

    return (
        <form
            onSubmit={submit}
            className="flex flex-col gap-6"
            aria-label="New sale"
        >
            <ul className="flex flex-col gap-4">
                {data.lines.map((line, i) => {
                    const item = items.find((it) => it.id === line.item_id);
                    const id = `line-${line.key}`;

                    return (
                        <li
                            key={line.key}
                            className="flex flex-col gap-3 rounded-lg border p-3"
                        >
                            <div className="flex items-end gap-2">
                                <Field
                                    id={`${id}-item`}
                                    label="Item"
                                    className="min-w-0 flex-1"
                                    error={lineError(i, 'item_id')}
                                >
                                    <Choice
                                        id={`${id}-item`}
                                        value={line.item_id}
                                        onValueChange={(v) => pickItem(i, v)}
                                        aria-invalid={
                                            lineError(i, 'item_id')
                                                ? true
                                                : undefined
                                        }
                                        options={items.map((it) => ({
                                            value: it.id,
                                            label: `${it.name} (${it.price.text})`,
                                        }))}
                                    />
                                </Field>
                                {data.lines.length > 1 && (
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon"
                                        aria-label={`Remove ${item?.name ?? 'line'}`}
                                        onClick={() =>
                                            form.setData(
                                                'lines',
                                                data.lines.filter(
                                                    (_, j) => j !== i,
                                                ),
                                            )
                                        }
                                    >
                                        <Trash2 />
                                    </Button>
                                )}
                            </div>
                            {item &&
                                (item.kind === 'washer' ||
                                    item.kind === 'dryer') && (
                                    <MachineField
                                        id={`${id}-machine`}
                                        kind={item.kind}
                                        itemName={item.name}
                                        machines={machines}
                                        value={line.machine_id}
                                        onChange={(v) =>
                                            setLine(i, { machine_id: v })
                                        }
                                        error={lineError(i, 'machine_id')}
                                    />
                                )}
                            <QuantityField
                                id={`${id}-quantity`}
                                value={line.quantity}
                                onChange={(v) => setLine(i, { quantity: v })}
                                error={lineError(i, 'quantity')}
                            />
                        </li>
                    );
                })}
            </ul>
            {errors.lines && (
                <p className="text-sm text-destructive" role="alert">
                    {errors.lines}
                </p>
            )}
            <Button
                type="button"
                variant="outline"
                className="self-start"
                onClick={addLine}
            >
                <Plus data-icon="inline-start" />
                Add another item
            </Button>

            {(methods.length > 0 || !cash) && (
                <div className="grid gap-1.5">
                    <Label id="payment-label">Payment</Label>
                    <ToggleGroup
                        type="single"
                        variant="outline"
                        aria-labelledby="payment-label"
                        value={data.pay_by}
                        onValueChange={(v) => v && form.setData('pay_by', v)}
                        className="flex-wrap self-start"
                    >
                        {[{ id: CASH, name: paidBy(null) }, ...methods].map(
                            (p) => (
                                <ToggleGroupItem
                                    key={p.id}
                                    value={p.id}
                                    className="min-h-11 px-5"
                                >
                                    {p.name}
                                </ToggleGroupItem>
                            ),
                        )}
                    </ToggleGroup>
                </div>
            )}
            {errors.version_id && (
                <p className="text-sm text-destructive" role="alert">
                    {errors.version_id}
                </p>
            )}
            {method?.asks_reference && (
                <Field
                    id="payment-reference"
                    label={`${method.name} reference number`}
                    hint="From the customer's receipt."
                    autoComplete="off"
                    value={data.reference}
                    onChange={(e) => form.setData('reference', e.target.value)}
                    error={errors.reference}
                />
            )}

            <FormError errors={errors} />
            <Button
                type="submit"
                size="lg"
                className="self-start"
                disabled={processing || stopped || !(cash || method)}
                aria-busy={processing || undefined}
            >
                {processing ? 'Recording…' : 'Record sale'}
            </Button>
        </form>
    );
}
