import { Minus, Plus } from 'lucide-react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import type { CounterItem, CounterMachine } from '@/types';

const MACHINE_WORD = { washer: 'washer', dryer: 'dryer' } as const;

/** The one active machine of the item's kind, picked for the attendant; else none yet. */
export function soleMachine(
    item: CounterItem | undefined,
    machines: CounterMachine[],
): string {
    if (!item || item.kind === 'product' || item.kind === 'service') {
        return '';
    }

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

export function QuantityField({
    id,
    value,
    onChange,
    error,
}: {
    id: string;
    value: string;
    onChange: (value: string) => void;
    error?: string;
}) {
    const n = Number.parseInt(value, 10) || 0;

    return (
        <Field id={id} label="Quantity" error={error}>
            <div className="flex items-center gap-2">
                <Button
                    type="button"
                    variant="outline"
                    size="icon"
                    aria-label="One less"
                    disabled={n <= 1}
                    onClick={() => onChange(String(n - 1))}
                >
                    <Minus />
                </Button>
                <Input
                    id={id}
                    inputMode="numeric"
                    autoComplete="off"
                    className="w-20 text-center tabular-nums"
                    value={value}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={error ? `${id}-error` : undefined}
                    onChange={(e) => onChange(e.target.value)}
                />
                <Button
                    type="button"
                    variant="outline"
                    size="icon"
                    aria-label="One more"
                    onClick={() => onChange(String(n + 1))}
                >
                    <Plus />
                </Button>
            </div>
        </Field>
    );
}
