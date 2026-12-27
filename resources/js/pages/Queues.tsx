import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import QueueForm from '@/components/queues/QueueForm';
import QueueList from '@/components/queues/QueueList';
import RemoveQueue from '@/components/queues/RemoveQueue';
import SetupHeader from '@/components/SetupHeader';
import { Button } from '@/components/ui/button';
import { counted } from '@/lib/labels';
import { setupLayout } from '@/lib/setup';
import type { QueueInUse, SharedProps } from '@/types';

/** What is open over the list, for the queue with this id. */
type Open = { form: 'add' } | { form: 'edit' | 'remove'; id: string };

/** The queues that orders go through beside Laundry, and their steps (028 US1). */
export default function Queues({
    queues,
    revision,
}: {
    queues: QueueInUse[];
    revision: number;
}) {
    const shopId = usePage<SharedProps>().props.currentShop!.id;
    const [open, setOpen] = useState<Open | null>(null);
    const close = () => setOpen(null);
    // As the server last sent it: how many orders it has may change while the form is open.
    const queue =
        open && 'id' in open ? queues.find((q) => q.id === open.id) : undefined;

    return (
        <>
            <SetupHeader
                page="queues"
                shopId={shopId}
                now={[counted(queues.length + 1, 'queue')]}
            />
            <Button
                data-add
                className="self-start"
                onClick={() => setOpen({ form: 'add' })}
            >
                Add queue
            </Button>
            <QueueList
                shopId={shopId}
                queues={queues}
                onEdit={({ id }) => setOpen({ form: 'edit', id })}
                onRemove={({ id }) => setOpen({ form: 'remove', id })}
            />
            {(open?.form === 'add' || (open?.form === 'edit' && queue)) && (
                <QueueForm
                    shopId={shopId}
                    queue={queue}
                    revision={revision}
                    onClose={close}
                />
            )}
            {open?.form === 'remove' && queue && (
                <RemoveQueue shopId={shopId} queue={queue} onClose={close} />
            )}
        </>
    );
}

Queues.layout = setupLayout('queues');
