import type { ComponentProps } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import { canTakeMeter } from '@/lib/setup';
import type { Machine } from '@/types';

/** The machine a new meter goes on, of those that can take one. */
export default function MachineSelect({
    id,
    machines,
    error,
    ...choice
}: {
    id: string;
    machines: Machine[];
    error?: string;
} & Pick<ComponentProps<typeof Choice>, 'value' | 'onValueChange'>) {
    return (
        <Field id={id} label="Machine" error={error}>
            <Choice
                {...choice}
                id={id}
                name="machine_id"
                aria-invalid={error ? true : undefined}
                options={[
                    { value: '', label: 'No machine yet' },
                    ...machines
                        .filter(canTakeMeter)
                        .map((m) => ({ value: m.id, label: m.name })),
                ]}
            />
        </Field>
    );
}
