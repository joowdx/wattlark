import { Clock, Keyboard, TriangleAlert, Undo2 } from 'lucide-react';
import type { Payment } from './data';

/** What there is to say about a payment, the most important first. */
function notes(p: Payment) {
    return [
        p.off && { icon: Undo2, text: p.off === 'Undone' ? 'Undone' : 'Sale voided' },
        ...(p.wrong ?? []).map(([text]) => ({ icon: TriangleAlert, text, warns: !p.received && !p.off })),
        p.source === 'typed' && { icon: Keyboard, text: 'Typed, no photo' },
        p.photo === 'waiting' && { icon: Clock, text: 'Photo not arrived yet' },
    ].filter((n) => !!n);
}

export const hasNote = (p: Payment) => notes(p).length > 0;

/** The one way a payment's mark is drawn, in the list, on a sale's card and in the open payment. */
export default function Note({ payment }: { payment: Payment }) {
    const [first, ...more] = notes(payment);

    if (!first) {
        return null;
    }

    const Icon = first.icon;

    return (
        <span className={`inline-flex min-w-0 shrink-0 items-center phone:shrink phone:whitespace-normal gap-1.5 text-sm font-normal ${'warns' in first && first.warns ? 'text-warning' : 'text-muted-foreground'}`}>
            <Icon className="size-3.5 shrink-0" aria-hidden="true" />
            {first.text}{more.length > 0 && `, and ${more.length} more`}
        </span>
    );
}
