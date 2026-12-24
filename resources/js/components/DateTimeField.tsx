import { format } from 'date-fns';
import { CalendarClockIcon } from 'lucide-react';
import { useLayoutEffect, useRef } from 'react';
import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import {
    Field,
    FieldContent,
    FieldError,
    FieldLabel,
} from '@/components/ui/field';
import { fieldClass } from '@/components/ui/input';
import {
    Popover,
    PopoverContent,
    PopoverTrigger,
} from '@/components/ui/popover';
import { ScrollArea, ScrollBar } from '@/components/ui/scroll-area';
import { Separator } from '@/components/ui/separator';
import { cn } from '@/lib/utils';

const HOURS = [12, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const MINUTES = Array.from({ length: 60 }, (_, i) => i);

/**
 * A date and a time in the shop's zone, held as `YYYY-MM-DDTHH:MM:SS` (the form the server
 * reads). One button opens a calendar beside hour, minute and AM/PM columns. Only the
 * wall-clock parts are used, so the browser's own zone never enters.
 */
export default function DateTimeField({
    id,
    label,
    value,
    onChange,
    error,
    className,
}: {
    id: string;
    label: string;
    value: string;
    onChange: (value: string) => void;
    error?: string;
    className?: string;
}) {
    const [date = '', time = '00:00:00'] = value.split('T');
    const day = parseDay(date);
    const [h, m, s] = time.split(':').map(Number);
    const pm = h >= 12;
    const errorId = `${id}-error`;
    const setTime = (hour: number, minute: number) =>
        onChange(`${date}T${pad(hour)}:${pad(minute)}:00`);
    const shown = day
        ? format(
              new Date(
                  day.getFullYear(),
                  day.getMonth(),
                  day.getDate(),
                  h,
                  m,
                  s,
              ),
              s ? 'EEE, MMM d, yyyy, h:mm:ss a' : 'EEE, MMM d, yyyy, h:mm a',
          )
        : 'Pick a day and time';

    return (
        <Field
            data-invalid={error ? true : undefined}
            className={cn('w-auto gap-1.5', className)}
        >
            <FieldLabel id={`${id}-label`}>{label}</FieldLabel>
            <FieldContent>
                <Popover>
                    <PopoverTrigger asChild>
                        <Button
                            id={id}
                            variant="outline"
                            aria-labelledby={`${id}-label ${id}`}
                            aria-invalid={error ? true : undefined}
                            aria-describedby={error ? errorId : undefined}
                            className={cn(
                                fieldClass,
                                'justify-start gap-2 font-normal hover:bg-input sm:w-auto sm:min-w-64',
                            )}
                        >
                            <CalendarClockIcon data-icon="inline-start" />
                            {shown}
                        </Button>
                    </PopoverTrigger>
                    <PopoverContent className="w-auto p-0" align="start">
                        <div className="flex flex-col sm:h-[19rem] sm:flex-row">
                            <Calendar
                                mode="single"
                                selected={day}
                                defaultMonth={day}
                                onSelect={(d) =>
                                    d &&
                                    onChange(
                                        `${format(d, 'yyyy-MM-dd')}T${time}`,
                                    )
                                }
                            />
                            <Separator className="sm:hidden" />
                            <Separator
                                orientation="vertical"
                                className="hidden sm:block"
                            />
                            <div className="flex w-0 min-w-full flex-col sm:w-auto sm:min-w-0 sm:flex-row">
                                <TimeColumn
                                    label="Hour"
                                    options={HOURS}
                                    selected={h % 12 || 12}
                                    text={String}
                                    onPick={(v) =>
                                        setTime((v % 12) + (pm ? 12 : 0), m)
                                    }
                                />
                                <TimeColumn
                                    label="Minute"
                                    options={MINUTES}
                                    selected={m}
                                    text={pad}
                                    onPick={(v) => setTime(h, v)}
                                />
                                <TimeColumn
                                    label="AM or PM"
                                    options={[0, 12]}
                                    selected={pm ? 12 : 0}
                                    text={(v) => (v ? 'PM' : 'AM')}
                                    onPick={(v) => setTime((h % 12) + v, m)}
                                />
                            </div>
                        </div>
                    </PopoverContent>
                </Popover>
                <FieldError id={errorId} className="font-semibold">
                    {error}
                </FieldError>
            </FieldContent>
        </Field>
    );
}

/** One scrolling column of a time part: a row on a phone, a column beside the calendar. */
function TimeColumn({
    label,
    options,
    selected,
    text,
    onPick,
}: {
    label: string;
    options: number[];
    selected: number;
    text: (v: number) => string;
    onPick: (v: number) => void;
}) {
    const list = useRef<HTMLDivElement>(null);

    useLayoutEffect(() => {
        const item = list.current?.querySelector<HTMLElement>(
            '[aria-pressed="true"]',
        );
        const viewport = item?.closest<HTMLElement>(
            '[data-slot="scroll-area-viewport"]',
        );

        if (item && viewport) {
            viewport.scrollTop = item.offsetTop - viewport.clientHeight / 2;
            viewport.scrollLeft = item.offsetLeft - viewport.clientWidth / 2;
        }
    }, []);

    return (
        <ScrollArea className="w-full sm:h-[19rem] sm:w-auto">
            <div
                ref={list}
                role="group"
                aria-label={label}
                className="flex gap-1 p-2 sm:flex-col"
            >
                {options.map((v) => (
                    <Button
                        key={v}
                        type="button"
                        size="icon"
                        variant={v === selected ? 'default' : 'ghost'}
                        aria-pressed={v === selected}
                        className="size-11 shrink-0"
                        onClick={() => onPick(v)}
                    >
                        {text(v)}
                    </Button>
                ))}
            </div>
            <ScrollBar orientation="horizontal" className="sm:hidden" />
        </ScrollArea>
    );
}

function parseDay(date: string): Date | undefined {
    const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date);

    return m
        ? new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]))
        : undefined;
}

function pad(n: number): string {
    return String(n).padStart(2, '0');
}
