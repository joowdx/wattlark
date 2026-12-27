import { ArrowDown, ArrowUp } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { useFocusOnceDrawn } from '@/hooks/useFocusOnceDrawn';

/** Moves a row up and down. The focus goes with it, and a screen reader hears its new place (028). */
export function useMove<T>(
    rows: T[],
    id: (row: T) => string,
    name: (row: T) => string,
    onMove: (rows: T[]) => void,
) {
    const [said, setSaid] = useState('');
    const focusOn = useFocusOnceDrawn();
    const buttonId = (row: T, by: number) => `move${by}-${id(row)}`;
    const isEnd = (at: number, by: number) =>
        at === (by < 0 ? 0 : rows.length - 1);
    const move = (at: number, by: number) => {
        const row = rows[at];
        // At either end the button that was pressed is off.
        focusOn(buttonId(row, isEnd(at + by, by) ? -by : by));
        setSaid(`${name(row)}, now ${at + by + 1} of ${rows.length}`);
        onMove(rows.toSpliced(at, 1).toSpliced(at + by, 0, row));
    };

    return {
        /** The two buttons of the row at `at`. */
        buttons: (at: number) =>
            [-1, 1].map((by) => (
                <Button
                    key={by}
                    id={buttonId(rows[at], by)}
                    type="button"
                    variant="outline"
                    size="icon"
                    aria-label={`Move ${name(rows[at])} ${by < 0 ? 'up' : 'down'}`}
                    disabled={isEnd(at, by)}
                    onClick={() => move(at, by)}
                >
                    {by < 0 ? <ArrowUp /> : <ArrowDown />}
                </Button>
            )),
        heard: (
            <p aria-live="polite" className="sr-only">
                {said}
            </p>
        ),
    };
}
