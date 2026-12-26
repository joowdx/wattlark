import { Search } from 'lucide-react';
import Choice from '@/components/Choice';
import DateField from '@/components/DateField';
import Filters from '@/components/Filters';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { PaymentFilters as Picked } from '@/types';

/** What narrows the list of payments. Each is used at once. */
export default function PaymentFilters({
    filters,
    fields,
    methods,
    typed,
    onType,
    onPick,
}: {
    filters: Picked;
    /** Why a date was refused. */
    fields: Partial<Record<'from' | 'to', string>>;
    methods: { id: string; name: string }[];
    typed: string;
    onType: (number: string) => void;
    onPick: (picked: Partial<Picked>) => void;
}) {
    // Other days than those of the shift that the list was opened for.
    const pickDays = (days: Partial<Picked>) =>
        onPick({
            shift: null,
            day: null,
            owner: null,
            of: null,
            attendant: null,
            ...days,
        });
    const lastSeven =
        !filters.from && !filters.to && !filters.shift && !filters.day;

    return (
        <Filters onSubmit={(e) => e.preventDefault()}>
            <Field className="w-auto gap-1.5 max-[820px]:col-span-2 min-[821px]:w-72">
                <FieldLabel htmlFor="number">Find a number</FieldLabel>
                <div className="relative">
                    <Search
                        className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground"
                        aria-hidden="true"
                    />
                    <Input
                        id="number"
                        type="search"
                        autoComplete="off"
                        className="pl-9"
                        placeholder="Reference or InstaPay"
                        value={typed}
                        onChange={(e) => onType(e.target.value)}
                    />
                </div>
            </Field>
            <DateField
                id="from"
                name="from"
                label="From"
                value={filters.from ?? ''}
                onChange={(from) => pickDays({ from })}
                placeholder={lastSeven ? 'Last 7 days' : undefined}
                error={fields.from}
            />
            <DateField
                id="to"
                name="to"
                label="To"
                value={filters.to ?? ''}
                onChange={(to) => pickDays({ to })}
                placeholder={lastSeven ? 'Today' : undefined}
                error={fields.to}
            />
            <Field className="w-auto gap-1.5 min-[821px]:w-40">
                <FieldLabel htmlFor="method">Paid by</FieldLabel>
                <Choice
                    id="method"
                    value={filters.method ?? ''}
                    onValueChange={(method) => onPick({ method })}
                    options={[
                        { value: '', label: 'Anything' },
                        { value: 'cash', label: 'Cash' },
                        ...methods.map(({ id, name }) => ({
                            value: id,
                            label: name,
                        })),
                    ]}
                />
            </Field>
        </Filters>
    );
}
