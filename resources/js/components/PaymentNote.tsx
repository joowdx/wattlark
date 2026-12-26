import {
    Clock,
    ImageOff,
    Info,
    Keyboard,
    TriangleAlert,
    Undo2,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { PAYMENT_OFF } from '@/lib/labels';
import { isLate, timeBeside } from '@/lib/time';
import { cn } from '@/lib/utils';
import type { TakenPayment } from '@/types';

type Note = { icon: LucideIcon; text: string; warns?: boolean };

/** All there is to say about a payment, the most important first. */
function notes(p: TakenPayment, tz: string): Note[] {
    const off = PAYMENT_OFF[p.state];
    const warns = !off && !p.received;

    return [
        off && { icon: Undo2, text: off },
        p.undos.some((undo) => !undo.decision) && {
            icon: Undo2,
            text: 'Asked to undo',
        },
        ...p.doubts.map(({ short }) => ({
            icon: TriangleAlert,
            text: short,
            warns,
        })),
        p.ref_source === 'typed' && {
            icon: Keyboard,
            text: p.photo === 'none' ? 'Typed, no photo' : 'Typed',
        },
        p.photo === 'waiting' && { icon: Clock, text: 'Photo not arrived yet' },
        p.photo === 'missing' && { icon: ImageOff, text: 'Photo missing' },
        !p.time_certain && { icon: Clock, text: 'Time not certain' },
        isLate(p.ts_ms, p.arrived_ms) && {
            icon: Clock,
            text: `Arrived ${timeBeside(p.arrived_ms, p.ts_ms, tz)}`,
        },
        p.old_details && { icon: Info, text: 'Made with old details' },
        p.deleted_method && { icon: Info, text: 'Made with a deleted method' },
    ].filter((note) => !!note);
}

export const hasNote = (payment: TakenPayment, tz: string) =>
    notes(payment, tz).length > 0;

/** The one way a payment's marks are drawn: the most important, and how many more there are. */
export default function PaymentNote({
    payment,
    tz,
}: {
    payment: TakenPayment;
    tz: string;
}) {
    const [first, ...more] = notes(payment, tz);

    if (!first) {
        return null;
    }

    const Icon = first.icon;

    return (
        <span
            data-note={first.warns ? 'warns' : 'says'}
            className={cn(
                'inline-flex min-w-0 shrink-0 items-center gap-1.5 text-sm font-normal phone:shrink phone:whitespace-normal',
                first.warns ? 'text-warning' : 'text-muted-foreground',
            )}
        >
            <Icon className="size-3.5 shrink-0" aria-hidden="true" />
            {first.text}
            {more.length > 0 && `, and ${more.length} more`}
        </span>
    );
}
