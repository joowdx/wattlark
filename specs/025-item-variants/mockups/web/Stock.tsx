import { useState } from 'react';
import Choice from '@/components/Choice';
import DataTable from '@/components/DataTable';
import Field from '@/components/Field';
import Named from '@/components/Named';
import PageHeader from '@/components/PageHeader';
import SalesPicture from '@/components/SalesPicture';
import SectionHeading from '@/components/SectionHeading';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { PANEL } from '@/lib/look';
import { cn } from '@/lib/utils';
import { ThingPicture, fullName, isLow, pesos } from './data';
import type { Thing, Variant } from './data';

/** A product, the name above the variants of one, or one of its variants. */
type Row = { of: Thing; variant?: Variant; last?: boolean };
const LAST = ['Dec 26, 6:10 PM', 'Dec 24, 6:02 PM', 'Never'];
const missing = (r: Row) => (r.variant?.values[0] === '200 ml' ? 1 : 0);

/** The stock, with the variants of a product together under its name (AS3-1). */
export default function Stock({ things, onThings }: { things: Thing[]; onThings: (things: Thing[]) => void }) {
    const products = things.filter((t) => t.kind === 'product');
    const rows = products.flatMap((of): Row[] => {
        const kept = (of.variants ?? []).filter((v) => v.on || v.onHand > 0);

        return [{ of }, ...kept.map((variant, i) => ({ of, variant, last: i === kept.length - 1 }))];
    });
    const single = rows.filter((r) => r.variant || !r.of.variants);
    const units = (r: Row) => r.variant?.onHand ?? r.of.onHand ?? 0;
    const low = (r: Row) => isLow(units(r), r.variant ? r.variant.low : r.of.low);
    const only = <T,>(r: Row, value: T) => (r.of.variants && !r.variant ? '' : value);

    return (
        <>
            <PageHeader label="Sales" title="Stock" picture={<SalesPicture page="stock" />}>
                <p>
                    {products.length} products · {single.filter(low).length} low
                </p>
                <p className="text-sm text-muted-foreground">Units on hand, and any missing or extra.</p>
            </PageHeader>
            <div className="grid items-start gap-6 min-[1400px]:grid-cols-[minmax(0,1fr)_23rem]">
                <DataTable
                    label="Stock"
                    rows={rows}
                    rowKey={(r) => fullName(r.of, r.variant?.values)}
                    rowProps={(r) => (r.of.variants ? ({ 'data-group': r.variant ? (r.last ? 'last' : 'in') : 'head' } as object) : {})}
                    columns={[
                        {
                            key: 'product',
                            label: 'Product',
                            cell: (r) =>
                                r.variant ? (
                                    <div className="flex items-center gap-2 pl-13.5 font-semibold phone:pl-0">
                                        <Button asChild variant="link" className="h-11 px-0 text-base text-foreground phone:-my-2.5">
                                            <a href="#Stock" aria-label={fullName(r.of, r.variant.values)}>
                                                {r.variant.values.join(', ')}
                                            </a>
                                        </Button>
                                        {!r.variant.on && <Badge variant="secondary">Retired</Badge>}
                                    </div>
                                ) : (
                                    <Named picture={<ThingPicture of={r.of} size={42} />} notes={r.of.options && r.of.options.map((o) => o.name).join(', ')}>
                                        {r.of.options ? (
                                            r.of.name
                                        ) : (
                                            <Button asChild variant="link" className="h-11 px-0 text-base text-foreground">
                                                <a href="#Stock">{r.of.name}</a>
                                            </Button>
                                        )}
                                    </Named>
                                ),
                        },
                        {
                            key: 'on_hand',
                            label: 'On hand',
                            align: 'end',
                            cell: (r) =>
                                only(
                                    r,
                                    <>
                                        <span className="text-xl font-bold">{units(r)}</span>
                                        <span className="text-sm text-muted-foreground"> {r.of.unit}</span>
                                    </>,
                                ),
                        },
                        { key: 'last_count', label: 'Last count', cell: (r) => only(r, LAST[single.indexOf(r) % 3]) },
                        {
                            key: 'missing',
                            label: 'Missing',
                            align: 'end',
                            cell: (r) =>
                                only(
                                    r,
                                    <>
                                        {missing(r)}
                                        <span className="block text-sm whitespace-nowrap text-muted-foreground">{pesos(missing(r) * (r.variant?.price ?? 0))}</span>
                                    </>,
                                ),
                        },
                        {
                            key: 'surplus',
                            label: 'Surplus',
                            align: 'end',
                            cell: (r) =>
                                only(
                                    r,
                                    <>
                                        0<span className="block text-sm whitespace-nowrap text-muted-foreground">{pesos(0)}</span>
                                    </>,
                                ),
                        },
                        { key: 'level', label: 'Level', cell: (r) => (low(r) && (r.variant || !r.of.variants) ? <span className="font-semibold text-warning">Low</span> : null) },
                    ]}
                />
                <RecordStock rows={single} onReceive={(row, n) => onThings(things.map((t) => (t !== row.of ? t : row.variant ? { ...t, variants: t.variants!.map((v) => (v === row.variant ? { ...v, onHand: v.onHand + n } : v)) } : { ...t, onHand: (t.onHand ?? 0) + n })))} />
            </div>
        </>
    );
}

/** Units received, for one variant. */
function RecordStock({ rows, onReceive }: { rows: Row[]; onReceive: (row: Row, n: number) => void }) {
    const nameOf = (r: Row) => fullName(r.of, r.variant?.values);
    const [name, setName] = useState('Linen Spray, 200 ml');
    const [units, setUnits] = useState('');

    return (
        <section className={cn(PANEL, 'flex flex-col gap-5')}>
            <SectionHeading note="Units received, written off, or counted on the shelf.">Record stock</SectionHeading>
            <form
                className="flex flex-col gap-5"
                onSubmit={(e) => {
                    e.preventDefault();
                    onReceive(rows.find((r) => nameOf(r) === name)!, Number.parseInt(units, 10) || 0);
                    setUnits('');
                }}
            >
                <div className="grid gap-5 min-[821px]:grid-cols-2 min-[1400px]:grid-cols-1">
                    <Field id="stock-type" label="Record">
                        <Choice id="stock-type" options={['Stock in', 'Write-off', 'Count'].map((t) => ({ value: t, label: t }))} />
                    </Field>
                    <Field id="stock-item" label="Product">
                        <Choice id="stock-item" value={name} onValueChange={setName} searchable options={rows.map((r) => ({ value: nameOf(r), label: nameOf(r) }))} />
                    </Field>
                    <Field id="stock-units" label="Units received" inputMode="numeric" autoComplete="off" value={units} onChange={(e) => setUnits(e.target.value)} />
                </div>
                <Button type="submit" className="self-start">
                    Record
                </Button>
            </form>
        </section>
    );
}
