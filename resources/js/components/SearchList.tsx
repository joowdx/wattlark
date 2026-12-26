import { CheckIcon, ChevronDownIcon } from 'lucide-react';
import { useState } from 'react';
import type { ChoiceOption } from '@/components/Choice';
import {
    Command,
    CommandEmpty,
    CommandGroup,
    CommandInput,
    CommandItem,
    CommandList,
} from '@/components/ui/command';
import { fieldClass } from '@/components/ui/input';
import {
    Popover,
    PopoverContent,
    PopoverTrigger,
} from '@/components/ui/popover';
import { cn } from '@/lib/utils';

/** Case, `_` and `/` don't count, so "new york" finds America/New_York. */
const plain = (text: string) => text.toLowerCase().replace(/[_/]/g, ' ');
const textOf = (o: ChoiceOption) =>
    typeof o.label === 'string' ? o.label : String(o.value);

/** Keeps the options that contain what is typed, in the order given. */
const matches = (_: string, search: string, [text]: string[] = []) =>
    plain(text).includes(plain(search.trim())) ? 1 : 0;

/**
 * A select whose list is searched by typing: arrows move the highlight, Enter or a tap picks it.
 * For lists too long to scroll through (the time zones).
 */
export default function SearchList({
    id,
    value,
    options,
    onChange,
    className,
    disabled,
    'aria-invalid': invalid,
    'aria-describedby': describedBy,
}: {
    id: string;
    value: string;
    options: ChoiceOption[];
    onChange: (value: string) => void;
    className?: string;
    disabled?: boolean;
    'aria-invalid'?: boolean;
    'aria-describedby'?: string;
}) {
    const [open, setOpen] = useState(false);
    const current = options.find((o) => String(o.value) === value);

    return (
        <Popover open={open} onOpenChange={setOpen}>
            <PopoverTrigger
                id={id}
                type="button"
                role="combobox"
                aria-invalid={invalid}
                aria-describedby={describedBy}
                disabled={disabled}
                className={cn(
                    fieldClass,
                    'flex items-center justify-between gap-2 py-2 whitespace-nowrap',
                    className,
                )}
            >
                <span className="truncate">{current?.label}</span>
                <ChevronDownIcon className="size-4 shrink-0 text-muted-foreground" />
            </PopoverTrigger>
            <PopoverContent
                align="start"
                className="w-(--radix-popover-trigger-width) min-w-[12rem] p-0"
            >
                <Command label="Search" defaultValue={value} filter={matches}>
                    <CommandInput placeholder="Search…" />
                    <CommandList>
                        <CommandEmpty>Nothing matches.</CommandEmpty>
                        <CommandGroup>
                            {options.map((o) => (
                                <CommandItem
                                    key={String(o.value)}
                                    value={String(o.value)}
                                    keywords={[textOf(o)]}
                                    disabled={o.disabled}
                                    onSelect={(picked) => {
                                        onChange(picked);
                                        setOpen(false);
                                    }}
                                >
                                    {o.label}
                                    {String(o.value) === value && (
                                        <CheckIcon className="ml-auto" />
                                    )}
                                </CommandItem>
                            ))}
                        </CommandGroup>
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    );
}
