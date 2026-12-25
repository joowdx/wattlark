import type { ReactNode } from 'react';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { PARTS } from '@/lib/queue';
import type { Part } from '@/lib/queue';
import type { OrderRow } from '@/types';

/** The choice between the laundry and the services, each with its orders not released (021 US4). */
export default function QueueParts({
    part,
    orders,
    onPart,
    children,
}: {
    part: Part;
    orders: OrderRow[];
    onPart: (part: Part) => void;
    /** The queue of the chosen part. */
    children: ReactNode;
}) {
    return (
        <Tabs
            value={part}
            onValueChange={(chosen) => onPart(chosen as Part)}
            className="gap-7"
        >
            <TabsList aria-label="Part of the queue" className="phone:w-full">
                {Object.entries(PARTS).map(([key, name]) => (
                    <TabsTrigger key={key} value={key}>
                        {name}{' '}
                        <span className="tabular-nums">
                            {
                                orders.filter((o) => o[key as Part] !== null)
                                    .length
                            }
                        </span>
                    </TabsTrigger>
                ))}
            </TabsList>
            <TabsContent value={part} className="flex flex-col gap-8">
                {children}
            </TabsContent>
        </Tabs>
    );
}
