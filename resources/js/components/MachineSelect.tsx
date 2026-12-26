import type { ComponentProps } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import { fittedText, fittingOf } from '@/lib/meters';
import { canTakeMeter } from '@/lib/setup';
import type { Machine, MeterRow } from '@/types';

/** The machine that a meter or one channel measures: those without a meter first. */
export default function MachineSelect({
    id,
    label = 'Machine',
    none,
    machines,
    meters,
    now,
    without = [],
    hint,
    error,
    ...choice
}: {
    id: string;
    label?: string;
    /** What no machine is called. */
    none: string;
    machines: Machine[];
    meters: MeterRow[];
    /** The machine that is on it. */
    now?: string | null;
    /** Machines chosen elsewhere in the form. */
    without?: string[];
} & Pick<ComponentProps<typeof Field>, 'hint' | 'error'> &
    Required<Pick<ComponentProps<typeof Choice>, 'value' | 'onValueChange'>>) {
    const offered = machines.filter(
        (m) => (m.active || m.id === now) && !without.includes(m.id),
    );
    const isFree = (m: Machine) => m.id === now || canTakeMeter(m);
    const held = (m: Machine) => {
        const on = fittingOf(meters, m.id);

        return on ? `${m.name} · ${fittedText(on)}` : m.name;
    };

    return (
        <Field id={id} label={label} hint={hint} error={error}>
            <Choice
                {...choice}
                id={id}
                name={id}
                aria-invalid={error ? true : undefined}
                aria-describedby={
                    [error && `${id}-error`, hint && `${id}-hint`]
                        .filter(Boolean)
                        .join(' ') || undefined
                }
                options={[
                    { value: '', label: none },
                    ...offered
                        .filter(isFree)
                        .map((m) => ({ value: m.id, label: m.name })),
                    ...offered
                        .filter((m) => !isFree(m))
                        .map((m) => ({ value: m.id, label: held(m) })),
                ]}
            />
        </Field>
    );
}
