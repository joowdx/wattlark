import { ArrowDown, ArrowUp } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import StageSign from '@/components/StageSign';
import { Button } from '@/components/ui/button';
import type { Stage } from '@/types';
import { LAUNDRY } from './shop';

/** Words about the mock-up itself, which the page will not have. */
export function Note({ children }: { children: ReactNode }) {
    return (
        <p className="rounded-md border border-dashed border-field-border px-3 py-2 text-sm text-muted-foreground">
            Mock-up: {children}
        </p>
    );
}

/** The sign of a step: a stair, lit up to it. The first step, Ready and Laundry keep today's signs. */
export function StepSign({ queue, id, at }: { queue: string; id: string; at: number }) {
    if (queue === LAUNDRY || id === 'ready' || at === 0) {
        return <StageSign stage={(queue === LAUNDRY || id === 'ready' ? id : 'to_do') as Stage} />;
    }

    return (
        <svg aria-hidden="true" viewBox="0 0 32 32" className="size-9 shrink-0 rounded-lg" style={{ backgroundColor: '#6b3a7a' }} fill="#fff">
            {[0, 1, 2, 3, 4].map((i) => (
                <rect key={i} x={5 + i * 4.6} y={20 - i * 3.2} width="3.4" height={6 + i * 3.2} rx="1" opacity={i < at ? 1 : 0.3} />
            ))}
        </svg>
    );
}

/** Moves a row up and down. The focus goes with the row, and a screen reader hears its new place. */
export function useMove<T>(rows: T[], id: (row: T) => string, name: (row: T) => string, onMove: (rows: T[]) => void) {
    const [said, setSaid] = useState('');
    const moved = useRef<{ id: string; by: number }>(undefined);
    useEffect(() => {
        if (!moved.current) {
            return;
        }

        const { id, by } = moved.current;
        const button = (d: number) => document.getElementById(`move${d}-${id}`) as HTMLButtonElement;
        moved.current = undefined;
        (button(by).disabled ? button(-by) : button(by)).focus();
    }, [rows]);
    const move = (at: number, by: number) => {
        const next = [...rows];
        next.splice(at + by, 0, ...next.splice(at, 1));
        moved.current = { id: id(rows[at]), by };
        setSaid(`${name(rows[at])}, now ${at + by + 1} of ${rows.length}`);
        onMove(next);
    };
    const buttons = (at: number) =>
        [-1, 1].map((by) => (
            <Button
                key={by}
                id={`move${by}-${id(rows[at])}`}
                type="button"
                variant="outline"
                size="icon"
                aria-label={`Move ${name(rows[at])} ${by < 0 ? 'up' : 'down'}`}
                disabled={by < 0 ? at === 0 : at === rows.length - 1}
                onClick={() => move(at, by)}
            >
                {by < 0 ? <ArrowUp /> : <ArrowDown />}
            </Button>
        ));
    const heard = <p aria-live="polite" className="sr-only">{said}</p>;

    return { buttons, heard };
}
