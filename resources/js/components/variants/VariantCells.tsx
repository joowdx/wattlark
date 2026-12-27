import {
    Field as FieldRow,
    FieldError,
    FieldLabel,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Switch } from '@/components/ui/switch';
import NoMore from '@/components/uses/NoMore';
import { nameOf } from '@/lib/variantDraft';
import type { Cell, Combination, Errors } from '@/lib/variantDraft';
import { cn } from '@/lib/utils';

/** The field of a cell, with what the server calls it. */
const FIELDS = {
    price: { sent: 'price_minor', words: 'Price' },
    opening: { sent: 'opening', words: 'On shelf' },
    low_stock: { sent: 'low_stock', words: 'Low at' },
} as const;

type FieldName = keyof typeof FIELDS;

/** A row of the table; for a product in a narrow window, a block with a name above each field. */
export default function VariantCells({
    id,
    of,
    isProduct,
    priced,
    columns,
    cell,
    errors,
    onChange,
}: {
    id: string;
    of: Combination;
    isProduct: boolean;
    /** Not of a product that is not sold. */
    priced: boolean;
    columns: string;
    cell: Cell;
    errors: Errors;
    onChange: (to: Partial<Cell>) => void;
}) {
    const name = nameOf(of);
    const stopping = cell.on ? [] : (cell.used_by ?? []);
    const stoppingId = `${id}-no-more-${of.key}`;
    const label = cn(
        'text-sm text-muted-foreground',
        isProduct ? 'min-[768px]:sr-only' : 'sr-only',
    );
    const idOf = (which: FieldName) => `${id}-${which}-${of.key}`;
    const errorOf = (which: FieldName) =>
        cell.on ? errors[`${FIELDS[which].sent}-${of.key}`] : undefined;
    const field = (which: FieldName) => (
        <FieldRow
            data-invalid={errorOf(which) ? true : undefined}
            className="relative min-w-0 gap-1"
        >
            <FieldLabel htmlFor={idOf(which)} className={label}>
                {FIELDS[which].words}
                <span className="sr-only"> of {name}</span>
            </FieldLabel>
            <Input
                id={idOf(which)}
                inputMode={which === 'price' ? 'decimal' : 'numeric'}
                autoComplete="off"
                value={cell[which]}
                aria-invalid={errorOf(which) ? true : undefined}
                aria-describedby={
                    errorOf(which) ? `${idOf(which)}-error` : undefined
                }
                onChange={(e) => onChange({ [which]: e.target.value })}
                className="px-3 tabular-nums"
            />
        </FieldRow>
    );

    return (
        <li
            className={cn(
                'grid items-center gap-x-3 gap-y-2 border-b py-2.5 last:border-b-0',
                isProduct && 'grid-cols-3 max-[767px]:py-3.5',
                columns,
            )}
        >
            <p
                className={cn(
                    'min-w-0 font-semibold wrap-anywhere',
                    isProduct && 'max-[767px]:col-span-2',
                    !cell.on && 'text-muted-foreground',
                )}
            >
                {name}
            </p>
            {cell.on ? (
                <>
                    {priced && field('price')}
                    {isProduct &&
                        (cell.before ? (
                            <div className="flex min-w-0 flex-col gap-1">
                                <span className={label}>On shelf</span>
                                <span className="flex min-h-12.5 items-center font-semibold tabular-nums">
                                    {cell.on_hand}
                                </span>
                            </div>
                        ) : (
                            field('opening')
                        ))}
                    {isProduct && field('low_stock')}
                </>
            ) : (
                <p
                    className={cn(
                        'flex min-h-12.5 items-center text-sm text-muted-foreground',
                        isProduct &&
                            (priced
                                ? 'max-[767px]:hidden min-[768px]:col-span-3'
                                : 'max-[767px]:hidden min-[768px]:col-span-2'),
                    )}
                >
                    {priced ? 'Not sold' : 'Off'}
                </p>
            )}
            {/* The place around the switch turns it too: it is small for a finger. */}
            <span
                className={cn(
                    'relative flex min-h-11 items-center justify-self-end pl-3',
                    isProduct &&
                        'max-[767px]:col-start-3 max-[767px]:row-start-1',
                )}
            >
                <Switch
                    checked={cell.on}
                    aria-label={priced ? `${name} on sale` : `${name} on`}
                    aria-describedby={
                        stopping.length > 0 ? stoppingId : undefined
                    }
                    onCheckedChange={(on) => onChange({ on })}
                    className="after:absolute after:inset-0"
                />
            </span>
            <NoMore
                id={stoppingId}
                of={stopping}
                className="col-span-full text-sm"
            />
            {(Object.keys(FIELDS) as FieldName[]).map((which) => (
                <FieldError
                    key={which}
                    id={`${idOf(which)}-error`}
                    className="col-span-full font-semibold"
                >
                    {errorOf(which)}
                </FieldError>
            ))}
        </li>
    );
}
