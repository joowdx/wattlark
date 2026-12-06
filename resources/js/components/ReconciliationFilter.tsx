import { Link, router } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import DateField from '@/components/DateField';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';
import { reconciliations } from '@/lib/routes';

export type ReconciliationFilters = {
    attendant: string | null;
    from: string | null;
    to: string | null;
};

/** The filters that are set, for the address. */
function query(f: Record<string, string>): Record<string, string> {
    return Object.fromEntries(Object.entries(f).filter(([, v]) => v !== ''));
}

/** The days and the person the reconciliation covers (004 US3); refusals stay beside the field. */
export default function ReconciliationFilter({
    shopId,
    filters,
    fields,
    attendants,
}: {
    shopId: string;
    filters: ReconciliationFilters;
    fields: Partial<Record<'from' | 'to' | 'attendant', string>>;
    attendants: { id: string; username: string }[];
}) {
    const [data, setData] = useState({
        attendant: filters.attendant ?? '',
        from: filters.from ?? '',
        to: filters.to ?? '',
    });
    const [processing, setProcessing] = useState(false);
    const action = reconciliations.index.url(shopId);

    return (
        <form
            action={action}
            method="get"
            onSubmit={(e) => {
                e.preventDefault();
                router.get(action, query(data), {
                    onStart: () => setProcessing(true),
                    onFinish: () => setProcessing(false),
                });
            }}
            className="grid grid-cols-2 items-start gap-3 rounded-xl border bg-card p-4 shadow-xs md:flex md:flex-wrap md:items-end"
        >
            <Field
                id="filter-attendant"
                label="Shifts opened by"
                error={fields.attendant}
                className="col-span-2"
            >
                <Choice
                    id="filter-attendant"
                    name="attendant"
                    value={data.attendant}
                    onValueChange={(v) =>
                        setData({ ...data, attendant: String(v) })
                    }
                    options={[
                        { value: '', label: 'Anyone' },
                        ...attendants.map((a) => ({
                            value: a.id,
                            label: a.username,
                        })),
                    ]}
                />
            </Field>
            <DateField
                id="filter-from"
                name="from"
                label="From"
                value={data.from}
                onChange={(from) => setData({ ...data, from })}
                error={fields.from}
            />
            <DateField
                id="filter-to"
                name="to"
                label="To"
                value={data.to}
                onChange={(to) => setData({ ...data, to })}
                error={fields.to}
            />
            <div className="col-span-2 flex items-center gap-3">
                <Button
                    type="submit"
                    variant="outline"
                    disabled={processing}
                    aria-busy={processing || undefined}
                >
                    Show
                </Button>
                <Link
                    href={action}
                    className="inline-flex min-h-11 items-center px-2 text-sm underline underline-offset-4 md:min-h-9"
                >
                    Today
                </Link>
            </div>
        </form>
    );
}
