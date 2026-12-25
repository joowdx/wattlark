import { router } from '@inertiajs/react';
import { ChevronsUpDown } from 'lucide-react';
import ShopMark from '@/components/ShopMark';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
    Tooltip,
    TooltipContent,
    TooltipTrigger,
} from '@/components/ui/tooltip';
import { sectionHref } from '@/lib/nav';
import type { Section } from '@/lib/nav';
import { cn } from '@/lib/utils';
import type { ShopSummary } from '@/types';

export type ShopChoice = {
    shops: ShopSummary[];
    currentId: string | null;
    section: Section;
};

function canSwitch({ shops, section }: ShopChoice): boolean {
    return (
        shops.length > 1 &&
        shops.every((s) => sectionHref(section, s.id) !== null)
    );
}

/** The shop, and a menu of the others when there is more than one to switch to. */
export default function ShopSwitcher(choice: ShopChoice) {
    const { shops, currentId } = choice;
    const shop = shops.find((s) => s.id === currentId);
    const name = shop?.name ?? 'Wattlark';
    const face = (
        <>
            <ShopMark icon={shop?.icon ?? null} size={36} />
            <span className="min-w-0 truncate tablet:sr-only">{name}</span>
        </>
    );
    const row =
        'flex min-h-11 w-full items-center gap-3 rounded-md p-2 text-left text-[1.0625rem] font-bold tracking-[-.02em] tablet:justify-center tablet:px-0';

    return (
        <Tooltip>
            <TooltipTrigger asChild>
                <div className="px-2 pt-2 phone:hidden">
                    {canSwitch(choice) ? (
                        <DropdownMenu>
                            <DropdownMenuTrigger
                                aria-label={`Shop: ${name}`}
                                className={`${row} hover:bg-accent data-[state=open]:bg-accent`}
                            >
                                {face}
                                <ChevronsUpDown
                                    aria-hidden
                                    className="ml-auto size-4 shrink-0 tablet:hidden"
                                />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent
                                className="min-w-56"
                                align="start"
                            >
                                <ShopItems {...choice} />
                            </DropdownMenuContent>
                        </DropdownMenu>
                    ) : (
                        <div className={row}>{face}</div>
                    )}
                </div>
            </TooltipTrigger>
            <TooltipContent side="right" className="hidden tablet:block">
                {name}
            </TooltipContent>
        </Tooltip>
    );
}

/** The shops as menu items; on a phone they are in the account menu. */
export function ShopItems({
    className,
    ...choice
}: ShopChoice & { className?: string }) {
    const { shops, currentId, section } = choice;

    if (!canSwitch(choice)) {
        return null;
    }

    return (
        <>
            <DropdownMenuLabel className={className}>Shops</DropdownMenuLabel>
            {shops.map((s) => (
                <DropdownMenuItem
                    key={s.id}
                    aria-current={s.id === currentId ? 'true' : undefined}
                    // A menu greys the drawings in it; Wattlark's mark stays black (020 FR-025).
                    className={cn(
                        "[&_svg:not([class*='text-'])]:text-[#111111]",
                        className,
                    )}
                    onSelect={() => {
                        const href = sectionHref(section, s.id);

                        if (href) {
                            router.visit(href);
                        }
                    }}
                >
                    <ShopMark icon={s.icon} size={36} />
                    {s.name}
                </DropdownMenuItem>
            ))}
        </>
    );
}
