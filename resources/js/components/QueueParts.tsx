import { useEffect, useRef } from 'react';
import type { ReactNode } from 'react';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { partName, waitingIn } from '@/lib/queueParts';
import type { Part } from '@/lib/queueParts';
import type { OrderRow, Queue } from '@/types';

/** The laundry and the owner's queues, each with its orders not released (028 AS3-1). */
export default function QueueParts({
    part,
    parts,
    queues,
    orders,
    onPart,
    children,
}: {
    part: Part;
    parts: Part[];
    queues: Queue[];
    orders: OrderRow[];
    onPart: (part: Part) => void;
    /** The queue of the chosen part. */
    children: ReactNode;
}) {
    const strip = useRef<HTMLDivElement>(null);

    useEffect(() => {
        strip.current
            ?.querySelector('[data-state=active]')
            ?.scrollIntoView?.({ block: 'nearest', inline: 'center' });
    }, [part]);

    return (
        <Tabs value={part} onValueChange={onPart} className="min-w-0 gap-7">
            <div
                ref={strip}
                className="max-w-full [scrollbar-width:none] self-start overflow-x-auto rounded-full phone:self-stretch"
            >
                <TabsList
                    aria-label="Part of the queue"
                    className="w-max phone:min-w-full"
                >
                    {parts.map((id) => (
                        <TabsTrigger key={id} value={id} className="max-w-44">
                            <span className="truncate">
                                {partName(id, queues)}
                            </span>{' '}
                            <span className="tabular-nums">
                                {waitingIn(id, orders)}
                            </span>
                        </TabsTrigger>
                    ))}
                </TabsList>
            </div>
            <TabsContent value={part} className="flex flex-col gap-8">
                {children}
            </TabsContent>
        </Tabs>
    );
}
