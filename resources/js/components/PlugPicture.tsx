import { Plug } from 'lucide-react';
import Picture from '@/components/Picture';
import type { ItemKind, Machine } from '@/types';

/** The machine a plug is on, or a plug when it is on none. */
export default function PlugPicture({ machine }: { machine?: Machine }) {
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
