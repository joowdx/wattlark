import { ChevronDownIcon } from 'lucide-react';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuCheckboxItem,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuLabel,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { namesText } from '@/lib/meters';
import type { DraftOption } from '@/lib/variantDraft';
import { cn } from '@/lib/utils';

/** The values that an add-on is not offered for, such as Water Repellent for Premium (024 AS1-9). */
export default function NotForValues({
    addOn,
    options,
    notFor,
    onChange,
    describedBy,
}: {
    /** Its name. */
    addOn: string;
    options: DraftOption[];
    /** The keys of the values. */
    notFor: string[];
    onChange: (notFor: string[]) => void;
    /** The id of what is wrong with it. */
    describedBy?: string;
}) {
    const names = options
        .flatMap(({ values }) => values)
        .filter(({ key }) => notFor.includes(key))
        .map(({ name }) => name);
    const says = names.length > 0 ? `Not for ${namesText(names)}` : 'For all';

    return (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>
                <Button
                    type="button"
                    variant="outline"
                    aria-label={`${addOn}: ${says}, change`}
                    aria-invalid={describedBy ? true : undefined}
                    aria-describedby={describedBy}
                    className="min-h-11 w-48 justify-between rounded-md px-3.5 font-normal aria-invalid:border-destructive phone:order-last phone:ml-14 phone:w-[calc(100%-3.5rem)]"
                >
                    <span
                        className={cn(
                            'truncate',
                            names.length > 0 && 'font-semibold text-warning',
                        )}
                    >
                        {says}
                    </span>
                    <ChevronDownIcon data-icon="inline-end" />
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-64">
                {options.map(({ key: option, name, values }) => (
                    <DropdownMenuGroup key={option} aria-label={name}>
                        <DropdownMenuLabel className="text-muted-foreground">
                            Not for this {name.trim().toLowerCase() || 'value'}
                        </DropdownMenuLabel>
                        {values.map(({ key, name }) => (
                            <DropdownMenuCheckboxItem
                                key={key}
                                className="min-h-11 text-base"
                                checked={notFor.includes(key)}
                                // It stays open for the next one.
                                onSelect={(e) => e.preventDefault()}
                                onCheckedChange={(on) =>
                                    onChange(
                                        on
                                            ? [...notFor, key]
                                            : notFor.filter((k) => k !== key),
                                    )
                                }
                            >
                                {name}
                            </DropdownMenuCheckboxItem>
                        ))}
                    </DropdownMenuGroup>
                ))}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
