import { CheckIcon, ChevronDownIcon, SearchIcon } from 'lucide-react';
import { useEffect, useId, useMemo, useState } from 'react';
import type { KeyboardEvent } from 'react';
import type { ChoiceOption } from '@/components/Choice';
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
    const [query, setQuery] = useState('');
    const [active, setActive] = useState(0);
    const listId = useId();
    const optionId = (i: number) => `${listId}-${i}`;

    const shown = useMemo(() => {
        const q = plain(query.trim());

        return q
            ? options.filter((o) => plain(textOf(o)).includes(q))
            : options;
    }, [options, query]);
    const current = options.find((o) => String(o.value) === value);

    useEffect(() => {
        if (open) {
            document
                .getElementById(optionId(active))
                ?.scrollIntoView?.({ block: 'nearest' });
        }
    });

    const openWith = (next: boolean) => {
        if (next) {
            setQuery('');
            setActive(
                Math.max(
                    0,
                    options.findIndex((o) => String(o.value) === value),
                ),
            );
        }

        setOpen(next);
    };

    const pick = (o: ChoiceOption | undefined) => {
        if (o) {
            onChange(String(o.value));
            setOpen(false);
        }
    };

    const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
        const last = shown.length - 1;
        const moves: Record<string, number> = {
            ArrowDown: Math.min(active + 1, last),
            ArrowUp: Math.max(active - 1, 0),
            PageDown: Math.min(active + 8, last),
            PageUp: Math.max(active - 8, 0),
        };

        if (e.key in moves) {
            e.preventDefault();
            setActive(moves[e.key]);
        } else if (e.key === 'Enter') {
            e.preventDefault();
            pick(shown[active]);
        }
    };

    return (
        <Popover open={open} onOpenChange={openWith}>
            <PopoverTrigger
                id={id}
                type="button"
                role="combobox"
                aria-expanded={open}
                aria-controls={listId}
                aria-invalid={invalid}
                aria-describedby={describedBy}
                disabled={disabled}
                className={cn(
                    'flex h-9 w-full items-center justify-between gap-2 rounded-md border border-input bg-transparent px-3 py-2 text-sm whitespace-nowrap shadow-xs transition-[color,box-shadow] outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40',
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
                <div className="flex items-center gap-2 border-b px-3">
                    <SearchIcon className="size-4 shrink-0 text-muted-foreground" />
                    <input
                        type="search"
                        aria-label="Search"
                        aria-controls={listId}
                        aria-activedescendant={
                            shown.length ? optionId(active) : undefined
                        }
                        autoComplete="off"
                        placeholder="Search…"
                        value={query}
                        onChange={(e) => {
                            setQuery(e.target.value);
                            setActive(0);
                        }}
                        onKeyDown={onKeyDown}
                        className="h-11 w-full min-w-0 bg-transparent text-base outline-none placeholder:text-muted-foreground md:text-sm"
                    />
                </div>
                {shown.length ? (
                    <ul
                        id={listId}
                        role="listbox"
                        className="max-h-72 overflow-y-auto p-1"
                    >
                        {shown.map((o, i) => {
                            const selected = String(o.value) === value;

                            return (
                                <li
                                    key={String(o.value)}
                                    id={optionId(i)}
                                    role="option"
                                    aria-selected={selected}
                                    data-active={i === active || undefined}
                                    onMouseMove={() => setActive(i)}
                                    onClick={() => pick(o)}
                                    className="relative flex min-h-11 cursor-default items-center rounded-sm py-1.5 pr-8 pl-2 text-sm select-none data-active:bg-accent data-active:text-accent-foreground sm:min-h-8"
                                >
                                    {o.label}
                                    {selected && (
                                        <CheckIcon className="absolute right-2 size-4" />
                                    )}
                                </li>
                            );
                        })}
                    </ul>
                ) : (
                    <p className="px-3 py-6 text-center text-sm text-muted-foreground">
                        Nothing matches.
                    </p>
                )}
            </PopoverContent>
        </Popover>
    );
}
