import { format } from 'date-fns';
import { CalendarIcon } from 'lucide-react';
import { useState } from 'react';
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
import { cn } from '@/lib/utils';

/**
 * A day of the shop's calendar, held as `YYYY-MM-DD` ('' for none), picked on a calendar in a
 * popover. A hidden input sends it with its form as `name`. Only the wall-calendar parts are
 * used, so the browser's own zone never enters.
 */
export default function DateField({
    id,
    name,
    label,
    value,
    onChange,
    placeholder = 'Any day',
    error,
    className,
}: {
    id: string;
    name: string;
    label: string;
    value: string;
    onChange: (value: string) => void;
    placeholder?: string;
    error?: string;
    className?: string;
}) {
    const [open, setOpen] = useState(false);
    const day = parseDay(value);
    const errorId = `${id}-error`;

    return (
        <Field
            data-invalid={error ? true : undefined}
            className={cn('w-auto gap-1.5', className)}
        >
            <FieldLabel id={`${id}-label`}>{label}</FieldLabel>
            <input type="hidden" name={name} value={value} />
            <FieldContent>
                <Popover open={open} onOpenChange={setOpen}>
                    <PopoverTrigger asChild>
                        <Button
                            id={id}
                            type="button"
                            variant="outline"
                            aria-labelledby={`${id}-label ${id}`}
                            aria-invalid={error ? true : undefined}
                            aria-describedby={error ? errorId : undefined}
                            className={cn(
                                fieldClass,
                                'justify-start gap-2 font-normal hover:bg-input min-[821px]:w-48',
                            )}
                        >
                            <CalendarIcon data-icon="inline-start" />
                            {day
                                ? format(day, 'EEE, MMM d, yyyy')
                                : value || placeholder}
                        </Button>
                    </PopoverTrigger>
                    <PopoverContent className="w-auto p-0" align="start">
                        <Calendar
                            mode="single"
                            selected={day}
                            defaultMonth={day}
                            onSelect={(d) => {
                                onChange(d ? format(d, 'yyyy-MM-dd') : '');
                                setOpen(false);
                            }}
                        />
                        {value && (
                            <div className="border-t p-2">
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="sm"
                                    className="w-full"
                                    onClick={() => {
                                        onChange('');
                                        setOpen(false);
                                    }}
                                >
                                    {placeholder}
                                </Button>
                            </div>
                        )}
                    </PopoverContent>
                </Popover>
                <FieldError id={errorId} className="font-semibold">
                    {error}
                </FieldError>
            </FieldContent>
        </Field>
    );
}

function parseDay(date: string): Date | undefined {
    const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date);
    const day = m
        ? new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]))
        : undefined;

    return day &&
        !Number.isNaN(day.getTime()) &&
        day.getDate() === Number(m![3])
        ? day
        : undefined;
}
