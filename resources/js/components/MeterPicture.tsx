import { Plug } from 'lucide-react';
import Picture from '@/components/Picture';
import type { ItemKind, Machine } from '@/types';

/** The machine a meter is on, or a meter when it is on none. */
export default function MeterPicture({ machine }: { machine?: Machine }) {
    return machine ? (
        <Picture kind={machine.kind as ItemKind} size={64} />
    ) : (
        <span
            aria-hidden="true"
            className="grid size-16 shrink-0 place-items-center rounded-md bg-accent"
        >
            <Plug className="size-7" />
        </span>
    );
}
