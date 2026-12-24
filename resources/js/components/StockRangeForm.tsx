import { Link, router } from '@inertiajs/react';
import { useState } from 'react';
import DateField from '@/components/DateField';
import Filters from '@/components/Filters';
import { Button } from '@/components/ui/button';
import type { StockRangeFields, StockRangeFilters } from '@/types';

/** The shop days a stock page covers. */
export default function StockRangeForm({
    action,
    filters,
    fields,
}: {
    action: string;
    filters: StockRangeFilters;
    fields: StockRangeFields;
}) {
    const [data, setData] = useState({
        from: filters.from ?? '',
        to: filters.to ?? '',
    });
    const [processing, setProcessing] = useState(false);

    return (
        <Filters
            action={action}
            method="get"
            onSubmit={(e) => {
                e.preventDefault();
                router.get(
                    action,
                    Object.fromEntries(
                        Object.entries(data).filter(([, v]) => v !== ''),
                    ),
                    {
                        onStart: () => setProcessing(true),
                        onFinish: () => setProcessing(false),
                    },
                );
            }}
        >
            <DateField
                id="stock-from"
                name="from"
                label="From"
                value={data.from}
                onChange={(from) => setData({ ...data, from })}
                error={fields.from}
            />
            <DateField
                id="stock-to"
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
                    className="inline-flex min-h-11 items-center px-2 underline underline-offset-4"
                >
                    Clear
                </Link>
            </div>
        </Filters>
    );
}
