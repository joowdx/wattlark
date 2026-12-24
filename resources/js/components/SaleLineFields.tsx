import { Minus, Plus, Trash2 } from 'lucide-react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import type { CounterItem, CounterMachine } from '@/types';

const MACHINE_WORD = { washer: 'washer', dryer: 'dryer' } as const;

export function needsMachine(
    item: CounterItem,
): item is CounterItem & { kind: 'washer' | 'dryer' } {
    return item.kind === 'washer' || item.kind === 'dryer';
}

/** The one active machine of the item's kind, picked for the seller; else none yet. */
export function soleMachine(
    item: CounterItem,
    machines: CounterMachine[],
): string {
    const fits = machines.filter((m) => m.kind === item.kind);

    return fits.length === 1 ? fits[0].id : '';
}

export function MachineField({
    id,
    kind,
    itemName,
    machines,
    value,
    onChange,
    error,
}: {
    id: string;
    kind: 'washer' | 'dryer';
    itemName: string;
    machines: CounterMachine[];
    value: string;
    onChange: (value: string) => void;
    error?: string;
}) {
    const fits = machines.filter((m) => m.kind === kind);

    if (fits.length === 0) {
        return (
            <p className="text-sm text-destructive" role="alert">
                No active {MACHINE_WORD[kind]} in this shop.
            </p>
        );
    }

    const options = fits.map((m) => ({ value: m.id, label: m.name }));

    return (
        <Field
            id={id}
            label={`Which ${MACHINE_WORD[kind]} for ${itemName}`}
            error={error}
        >
            <Choice
                id={id}
                value={value}
                onValueChange={onChange}
                aria-invalid={error ? true : undefined}
                options={
                    value === ''
                        ? [
                              {
                                  value: '',
                                  label: `Pick the ${MACHINE_WORD[kind]}`,
                              },
                              ...options,
                          ]
                        : options
                }
            />
        </Field>
    );
}

const ROUND = 'rounded-full bg-[#383838] hover:bg-[#4a4a4a]';

/** How many, by typing or one at a time; one less than one takes the item out of the sale. */
export function QuantityField({
    id,
    itemName,
    value,
    onChange,
    onRemove,
    invalid,
}: {
    id: string;
    itemName: string;
    value: string;
    onChange: (value: string) => void;
    onRemove: () => void;
    invalid: boolean;
}) {
    const n = Number.parseInt(value, 10) || 0;

    return (
        <div className="flex shrink-0 items-center gap-1">
            <Button
                type="button"
                variant="ghost"
                size="icon"
                className={ROUND}
                aria-label={n <= 1 ? `Remove ${itemName}` : 'One less'}
                onClick={() => (n <= 1 ? onRemove() : onChange(String(n - 1)))}
            >
                {n <= 1 ? <Trash2 /> : <Minus />}
            </Button>
            <Input
                id={id}
                inputMode="numeric"
                autoComplete="off"
                className="w-11 px-1 text-center font-bold tabular-nums"
                aria-label="Quantity"
                value={value}
                aria-invalid={invalid || undefined}
                aria-describedby={invalid ? `${id}-error` : undefined}
                onChange={(e) => onChange(e.target.value)}
            />
            <Button
                type="button"
                variant="ghost"
                size="icon"
                className={ROUND}
                aria-label="One more"
                onClick={() => onChange(String(n + 1))}
            >
                <Plus />
            </Button>
        </div>
    );
}
