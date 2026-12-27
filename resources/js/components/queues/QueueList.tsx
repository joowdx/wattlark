import { router } from '@inertiajs/react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import FormError from '@/components/FormError';
import type { FormErrors } from '@/components/FormError';
import { Button } from '@/components/ui/button';
import {
    Item,
    ItemActions,
    ItemContent,
    ItemDescription,
    ItemTitle,
} from '@/components/ui/item';
import { useMove } from '@/hooks/useMove';
import { GROUPS } from '@/lib/queue';
import { stepsInUse } from '@/lib/queueParts';
import { queueOrders } from '@/lib/routes';
import type { QueueInUse, Stage } from '@/types';

const NOT_LAUNDRY: Stage[] = ['to_do', 'in_progress'];
const LAUNDRY_STEPS = GROUPS.filter(
    ([stage]) => !NOT_LAUNDRY.includes(stage),
).map(([, name]) => name);

/** The queues in the order of their tabs, each with its steps and what goes to it (028 US1). */
export default function QueueList({
    shopId,
    queues,
    onEdit,
    onRemove,
}: {
    shopId: string;
    queues: QueueInUse[];
    onEdit: (queue: QueueInUse) => void;
    onRemove: (queue: QueueInUse) => void;
}) {
    /** As moved, until the server has answered. */
    const [moved, setMoved] = useState<QueueInUse[]>();
    const [refused, setRefused] = useState<FormErrors>({});
    const rows = moved ?? queues;
    const { buttons, heard } = useMove(
        rows,
        ({ id }) => id,
        ({ name }) => name,
        (next) => {
            setMoved(next);
            setRefused({});
            router.put(
                queueOrders.update.url(shopId),
                { queues: next.map(({ id }) => id) },
                {
                    preserveScroll: true,
                    onError: setRefused,
                    // A later move may be on its way by then.
                    onFinish: () =>
                        setMoved((now) => (now === next ? undefined : now)),
                },
            );
        },
    );

    return (
        <>
            {heard}
            <FormError errors={refused} />
            <ul aria-label="Queues" className="flex flex-col gap-2">
                <QueueItem
                    name="Laundry"
                    steps={LAUNDRY_STEPS}
                    about="Always there. Its steps follow the machines."
                />
                {rows.map((queue, i) => (
                    <QueueItem
                        key={queue.id}
                        name={queue.name}
                        steps={[
                            ...stepsInUse(queue).map(({ name }) => name),
                            'Ready',
                            'Released',
                        ]}
                        about={
                            queue.services.map(({ name }) => name).join(', ') ||
                            'No services yet. Choose it for a service under Prices.'
                        }
                    >
                        {buttons(i)}
                        <Button
                            variant="outline"
                            aria-label={`Edit ${queue.name}`}
                            onClick={() => onEdit(queue)}
                        >
                            Edit
                        </Button>
                        <Button
                            variant="outline"
                            aria-label={`Remove ${queue.name}`}
                            onClick={() => onRemove(queue)}
                        >
                            Remove
                        </Button>
                    </QueueItem>
                ))}
            </ul>
        </>
    );
}

function QueueItem({
    name,
    steps,
    about,
    children,
}: {
    name: string;
    steps: string[];
    about: string;
    /** Its buttons. */
    children?: ReactNode;
}) {
    return (
        <li>
            <Item className="gap-x-6 gap-y-3 bg-[#1c1c1c] phone:p-3.5">
                <ItemContent className="min-w-60 gap-1.5">
                    <ItemTitle className="text-lg leading-tight font-bold">
                        {name}
                    </ItemTitle>
                    <ol
                        aria-label={`Steps of ${name}`}
                        className="flex flex-wrap gap-x-1.5 gap-y-0.5 text-base"
                    >
                        {steps.map((step) => (
                            <li
                                key={step}
                                className='not-first:before:mr-1.5 not-first:before:text-muted-foreground not-first:before:content-["→"]'
                            >
                                {step}
                            </li>
                        ))}
                    </ol>
                    <ItemDescription className="line-clamp-none">
                        {about}
                    </ItemDescription>
                </ItemContent>
                {children && (
                    <ItemActions className="phone:w-full">
                        {children}
                    </ItemActions>
                )}
            </Item>
        </li>
    );
}
