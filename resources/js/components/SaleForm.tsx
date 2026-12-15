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
import { PAYMENTS } from '@/lib/labels';
import { sales } from '@/lib/routes';
import type { CounterItem, CounterMachine, Payment } from '@/types';

type Draft = {
    key: number;
    item_id: string;
    machine_id: string;
    quantity: string;
};

/**
 * A sale being rung up (003 AS1-2 to AS1-4): its lines, the payment and, for GCash, the
 * reference. The server prices every line; the form sends the price it showed so a change since
 * is refused rather than charged. The `submit_key` makes a retried or double-tapped send one sale.
 */
export default function SaleForm({
    shiftId,
    items,
    machines,
    submitKey,
}: {
    shiftId: string;
    items: CounterItem[];
    machines: CounterMachine[];
    submitKey: string;
}) {
    const [next, setNext] = useState(1);
    const blank = (key: number): Draft => ({
        key,
        item_id: items[0]?.id ?? '',
        machine_id: soleMachine(items[0], machines),
        quantity: '1',
    });
    const form = useForm({
        payment: 'cash' as Payment,
        gcash_ref: '',
        lines: [blank(0)],
    });
    const { data, errors, processing } = form;
    const lineError = (i: number, field: string) =>
        (errors as Record<string, string | undefined>)[`lines.${i}.${field}`];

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
        submit_key: submitKey,
        payment: d.payment,
        gcash_ref: d.payment === 'gcash' ? d.gcash_ref : null,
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
        form.post(sales.store.url(shiftId), {
            preserveScroll: true,
            onSuccess: () => {
                form.reset();
                form.setData('lines', [blank(next)]);
                setNext(next + 1);
            },
        });
    };

    if (items.length === 0) {
        return (
            <p className="text-sm text-muted-foreground">
                No items to sell yet. Ask the owner to add the price list.
            </p>
        );
    }

    return (
        <form
            onSubmit={submit}
            className="flex flex-col gap-6"
            aria-label="New sale"
        >
            <FormError errors={errors} />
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

            <div className="grid gap-1.5">
                <Label id="payment-label">Payment</Label>
                <ToggleGroup
                    type="single"
                    variant="outline"
                    aria-labelledby="payment-label"
                    value={data.payment}
                    onValueChange={(v) =>
                        v && form.setData('payment', v as Payment)
                    }
                    className="self-start"
                >
                    {(['cash', 'gcash'] as const).map((p) => (
                        <ToggleGroupItem key={p} value={p} className="px-5">
                            {PAYMENTS[p]}
                        </ToggleGroupItem>
                    ))}
                </ToggleGroup>
            </div>
            {data.payment === 'gcash' && (
                <Field
                    id="gcash-ref"
                    label="GCash reference number"
                    hint="From the customer's GCash receipt."
                    autoComplete="off"
                    value={data.gcash_ref}
                    onChange={(e) => form.setData('gcash_ref', e.target.value)}
                    error={errors.gcash_ref}
                />
            )}

            <Button
                type="submit"
                size="lg"
                className="self-start"
                disabled={processing}
                aria-busy={processing || undefined}
            >
                {processing ? 'Recording…' : 'Record sale'}
            </Button>
        </form>
    );
}
