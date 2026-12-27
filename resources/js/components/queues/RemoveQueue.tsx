import { Link, router } from '@inertiajs/react';
import ConfirmItem from '@/components/ConfirmItem';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { useOpener } from '@/hooks/useOpener';
import { namesText } from '@/lib/meters';
import { catalogueItems, queues, shopQueues } from '@/lib/routes';
import type { QueueInUse } from '@/types';

type Props = { shopId: string; queue: QueueInUse; onClose: () => void };

/** Asks before a queue is taken out of use, or says what still needs it (028 AS5-3). */
export default function RemoveQueue(props: Props) {
    const { id, name, services, orders } = props.queue;

    if (services.length > 0 || orders > 0) {
        return <StillUsed {...props} />;
    }

    return (
        <ConfirmItem
            title={`Remove ${name}?`}
            action="Remove"
            doing="Removing…"
            refusedTitle={`${name} was not removed`}
            field="queue"
            onConfirm={(answers) =>
                router.delete(shopQueues.destroy.url(id), {
                    preserveScroll: true,
                    ...answers,
                })
            }
            onClose={props.onClose}
        >
            Its old orders stay as they are.
        </ConfirmItem>
    );
}

function StillUsed({ shopId, queue, onClose }: Props) {
    const { id, name, services, orders } = queue;
    const focusOpener = useOpener();

    return (
        <AlertDialog open onOpenChange={(open) => !open && onClose()}>
            <AlertDialogContent
                onCloseAutoFocus={(e) => {
                    e.preventDefault();
                    focusOpener();
                }}
            >
                <AlertDialogHeader>
                    <AlertDialogTitle>{name} is still used</AlertDialogTitle>
                    <AlertDialogDescription>
                        {services.length > 0 &&
                            `${namesText(services.map((s) => s.name))} ${services.length === 1 ? 'goes' : 'go'} to this queue. Choose another one under Prices first. `}
                        {orders > 0 &&
                            (orders === 1
                                ? '1 order is in it. Release it first.'
                                : `${orders} orders are in it. Release them first.`)}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Close</AlertDialogCancel>
                    {services.length > 0 && (
                        <AlertDialogAction asChild>
                            <Link href={catalogueItems.index.url(shopId)}>
                                Open Prices
                            </Link>
                        </AlertDialogAction>
                    )}
                    {orders > 0 && (
                        <AlertDialogAction asChild>
                            <Link href={`${queues.show.url(shopId)}?in=${id}`}>
                                Open Queue
                            </Link>
                        </AlertDialogAction>
                    )}
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
