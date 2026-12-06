import { format } from 'date-fns';
import { CalendarIcon } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import {
    Popover,
    PopoverContent,
    PopoverTrigger,
} from '@/components/ui/popover';
import { cn } from '@/lib/utils';

/**
 * A date and a time in the shop's zone, held as `YYYY-MM-DDTHH:MM:SS` (the form the server
 * reads). The calendar picks the date; the time is typed. Only the wall-clock parts are used, so
 * the browser's own zone never enters.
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
    const [open, setOpen] = useState(false);
    const [date = '', time = '00:00:00'] = value.split('T');
    const day = parseDay(date);
    const errorId = `${id}-error`;

    return (
        <div className={cn('grid gap-1.5', className)}>
            <Label id={`${id}-label`}>{label}</Label>
            <div className="flex gap-2">
                <Popover open={open} onOpenChange={setOpen}>
                    <PopoverTrigger asChild>
                        <Button
                            id={`${id}-date`}
                            variant="outline"
                            aria-labelledby={`${id}-label ${id}-date`}
                            aria-invalid={error ? true : undefined}
                            aria-describedby={error ? errorId : undefined}
                            className="min-h-11 flex-1 justify-start font-normal sm:w-40 sm:flex-none"
                        >
                            <CalendarIcon data-icon="inline-start" />
                            {day
                                ? format(day, 'EEE, MMM d, yyyy')
                                : 'Pick a day'}
                        </Button>
                    </PopoverTrigger>
                    <PopoverContent className="w-auto p-0" align="start">
                        <Calendar
                            mode="single"
                            selected={day}
                            defaultMonth={day}
                            onSelect={(d) => {
                                if (d) {
                                    onChange(
                                        `${format(d, 'yyyy-MM-dd')}T${time}`,
                                    );
                                    setOpen(false);
                                }
                            }}
                        />
                    </PopoverContent>
                </Popover>
                <Input
                    id={id}
                    type="time"
                    step={1}
                    aria-label={`${label} time`}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={error ? errorId : undefined}
                    value={time}
                    onChange={(e) =>
                        onChange(`${date}T${withSeconds(e.target.value)}`)
                    }
                    className="min-h-11 w-36 appearance-none bg-background [&::-webkit-calendar-picker-indicator]:hidden [&::-webkit-calendar-picker-indicator]:appearance-none"
                />
            </div>
            {error && (
                <p
                    id={errorId}
                    className="text-sm text-red-600 dark:text-red-400"
                >
                    {error}
                </p>
            )}
        </div>
    );
}

function parseDay(date: string): Date | undefined {
    const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date);

    return m
        ? new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]))
        : undefined;
}

function withSeconds(time: string): string {
    return time.length === 5 ? `${time}:00` : time;
}
