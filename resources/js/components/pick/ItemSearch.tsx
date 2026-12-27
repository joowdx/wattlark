import { SearchIcon, X } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

/** Where `/` is a letter, or belongs to what is open. */
const TYPING =
    'input, textarea, [contenteditable], [role=dialog], [role=alertdialog]';

/** Finds an item by the words of its name; `/` puts the focus in it (025 AS2-7). */
export default function ItemSearch({
    value,
    onChange,
}: {
    value: string;
    onChange: (value: string) => void;
}) {
    const field = useRef<HTMLInputElement>(null);
    const clear = () => {
        onChange('');
        field.current?.focus();
    };

    useEffect(() => {
        const reach = (e: KeyboardEvent) => {
            const free =
                !(e.ctrlKey || e.metaKey || e.altKey) &&
                !document.querySelector('[role=dialog], [role=alertdialog]') &&
                !(e.target as Element).closest?.(TYPING);

            if (e.key === '/' && free) {
                e.preventDefault();
                field.current?.focus();
            }
        };
        document.addEventListener('keydown', reach);

        return () => document.removeEventListener('keydown', reach);
    }, []);

    return (
        <div role="search" className="relative">
            <SearchIcon
                aria-hidden="true"
                className="pointer-events-none absolute top-1/2 left-3.5 size-5 -translate-y-1/2 text-muted-foreground"
            />
            <Input
                ref={field}
                className="px-11"
                placeholder="Search items"
                aria-label="Search items"
                aria-keyshortcuts="/"
                autoComplete="off"
                enterKeyHint="search"
                value={value}
                onChange={(e) => onChange(e.target.value)}
                onKeyDown={(e) => {
                    // It is in the form of the sale, which must not be recorded by it.
                    if (e.key === 'Enter') {
                        e.preventDefault();
                    } else if (e.key === 'Escape') {
                        onChange('');
                    }
                }}
            />
            {value !== '' && (
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    className="absolute top-1/2 right-0.5 -translate-y-1/2"
                    aria-label="Clear the search"
                    onClick={clear}
                >
                    <X />
                </Button>
            )}
        </div>
    );
}
