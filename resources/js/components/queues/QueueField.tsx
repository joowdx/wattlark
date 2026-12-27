import Choice from '@/components/Choice';
import Field from '@/components/Field';
import type { QueueName } from '@/types';

/** The queue that a service goes to when it is sold, or none (028 US2). */
export default function QueueField({
    id,
    queues,
    value,
    forVariants,
    onPick,
    error,
}: {
    id: string;
    queues: QueueName[];
    value: string | null;
    /** The item has variants, which all go to it. */
    forVariants: boolean;
    onPick: (queue: string | null) => void;
    error?: string;
}) {
    const hint = value
        ? 'Each sale of it is in this queue until it is released.'
        : 'It is sold and does not go to the Queue.';

    return (
        <Field
            id={id}
            label="Queue"
            hint={forVariants ? `${hint} One for all of its variants.` : hint}
            error={error}
        >
            <Choice
                id={id}
                name="queue_id"
                value={value ?? ''}
                onValueChange={(queue) => onPick(queue || null)}
                options={[
                    { value: '', label: 'None' },
                    ...queues.map(({ id, name }) => ({
                        value: id,
                        label: name,
                    })),
                ]}
                aria-invalid={error ? true : undefined}
                aria-describedby={
                    error ? `${id}-error ${id}-hint` : `${id}-hint`
                }
            />
        </Field>
    );
}
