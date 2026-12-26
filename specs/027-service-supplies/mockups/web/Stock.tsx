import { useState } from 'react';
import Choice from '@/components/Choice';
import DataTable from '@/components/DataTable';
import Field from '@/components/Field';
import Named from '@/components/Named';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { PANEL } from '@/lib/look';
import { cn } from '@/lib/utils';
import {
    ThingPicture,
    inPacks,
    isSold,
    number,
    pesos,
    products,
    save,
    thing,
} from './data';
import type { Thing } from './data';
import UnitsFields, { NOTHING, isTyped, together } from './Packs';

const RECORDS = {
    stock_in: 'Stock in',
    write_off: 'Write-off',
    count: 'Count',
};
const LABELS = {
    stock_in: 'Units received',
    write_off: 'Units written off',
    count: 'Units on the shelf',
};
/** What the counts of these days found. */
const FOUND: Record<string, [missing: number, surplus: number]> = {
    ariel: [6, 0],
    surf: [0, 2],
    cleaner: [300, 0],
};

/** The stock of the shop, with packs, Not sold and below zero (027 US3, US5, US6). */
export default function Stock({ id }: { id?: string }) {
    const [, saved] = useState(0);

    return (
        <div className="grid items-start gap-6 min-[1400px]:grid-cols-[minmax(0,1fr)_23rem]">
            <DataTable
                label="Stock"
                rows={products()}
                rowKey={(t) => t.id}
                columns={[
                    {
                        key: 'product',
                        label: 'Product',
                        cell: (t) => (
                            <Named picture={<ThingPicture of={t} size={42} />}>
                                <span className="flex flex-wrap items-center gap-x-2">
                                    <a
                                        href={`#Product/${t.id}`}
                                        className="inline-flex min-h-11 items-center underline-offset-4 hover:underline"
                                    >
                                        {t.name}
                                    </a>
                                    {!isSold(t) && (
                                        <Badge variant="secondary">
                                            Not sold
                                        </Badge>
                                    )}
                                </span>
                            </Named>
                        ),
                    },
                    {
                        key: 'on_hand',
                        label: 'On hand',
                        align: 'end',
                        cell: (t) => <OnHand of={t} />,
                    },
                    {
                        key: 'last_count',
                        label: 'Last count',
                        cell: (t) => t.counted ?? 'Never',
                    },
                    {
                        key: 'missing',
                        label: 'Missing',
                        align: 'end',
                        cell: (t) => <Found of={t} at={0} />,
                    },
                    {
                        key: 'surplus',
                        label: 'Surplus',
                        align: 'end',
                        cell: (t) => <Found of={t} at={1} />,
                    },
                    { key: 'level', label: 'Level', cell: level },
                ]}
            />
            <RecordStock start={id} onSaved={() => saved((n) => n + 1)} />
        </div>
    );
}

function OnHand({ of }: { of: Thing }) {
    const packs = inPacks(of.onHand!, of);

    return (
        <>
            <span
                className={cn(
                    'text-xl font-bold whitespace-nowrap',
                    of.onHand! < 0 && 'text-destructive',
                )}
            >
                {number(of.onHand!)}
            </span>
            <span className="text-sm text-muted-foreground"> {of.unit}</span>
            {packs && (
                <span className="block text-sm whitespace-nowrap text-muted-foreground">
                    {packs}
                </span>
            )}
        </>
    );
}

function Found({ of, at }: { of: Thing; at: 0 | 1 }) {
    const n = FOUND[of.id]?.[at] ?? 0;

    return (
        <>
            {number(n)}
            <span className="block text-sm whitespace-nowrap text-muted-foreground">
                {isSold(of) ? pesos(n * of.price) : '–'}
            </span>
        </>
    );
}

function level(of: Thing) {
    if (of.onHand! < 0) {
        return (
            <span className="font-semibold text-destructive">Below zero</span>
        );
    }

    return of.low !== undefined && of.onHand! <= of.low ? (
        <span className="font-semibold text-warning">Low</span>
    ) : null;
}

function RecordStock({
    start = 'cleaner',
    onSaved,
}: {
    start?: string;
    onSaved: () => void;
}) {
    const [type, setType] = useState<keyof typeof RECORDS>('stock_in');
    const [id, setId] = useState(start);
    const [typed, setTyped] = useState(
        start === 'cleaner' ? { packs: '2', units: '' } : NOTHING,
    );
    const [error, setError] = useState<string>();
    const of = thing(id);
    const n = together(of, typed);
    const record = () => {
        if (!isTyped(typed) || (n === 0 && type !== 'count')) {
            setError('Type how many.');

            return;
        }

        save(
            id,
            type === 'count'
                ? { onHand: n, counted: 'Today, 9:40 AM' }
                : { onHand: of.onHand! + (type === 'stock_in' ? n : -n) },
        );
        setError(undefined);
        setTyped(NOTHING);
        onSaved();
    };

    return (
        <section
            aria-labelledby="record-stock"
            className={cn(PANEL, 'flex flex-col gap-5')}
        >
            <div>
                <h2 id="record-stock" className="text-xl font-bold">
                    Record stock
                </h2>
                <p className="text-sm text-muted-foreground">
                    Units received, written off, or counted on the shelf.
                </p>
            </div>
            <div className="grid gap-5 min-[821px]:grid-cols-2 min-[1400px]:grid-cols-1">
                <Field id="type" label="Record">
                    <Choice
                        id="type"
                        value={type}
                        onValueChange={(t) =>
                            setType(t as keyof typeof RECORDS)
                        }
                        options={Object.entries(RECORDS).map(
                            ([value, label]) => ({ value, label }),
                        )}
                    />
                </Field>
                <Field id="product" label="Product">
                    <Choice
                        id="product"
                        value={id}
                        onValueChange={(to) => {
                            setId(to);
                            setTyped(NOTHING);
                        }}
                        options={products().map((t) => ({
                            value: t.id,
                            label: t.name,
                        }))}
                    />
                </Field>
                <UnitsFields
                    of={of}
                    label={LABELS[type]}
                    value={typed}
                    error={error}
                    onChange={setTyped}
                />
            </div>
            <Button type="button" className="self-start" onClick={record}>
                Record
            </Button>
        </section>
    );
}
