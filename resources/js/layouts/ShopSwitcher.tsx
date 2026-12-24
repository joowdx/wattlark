import { router } from '@inertiajs/react';
import { ChevronsUpDown } from 'lucide-react';
import AppLogoIcon from '@/components/AppLogoIcon';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { sectionHref } from '@/lib/nav';
import type { Section } from '@/lib/nav';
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
    const name = shops.find((s) => s.id === currentId)?.name ?? 'Wattlark';
    const face = (
        <>
            <span className="flex size-9 shrink-0 items-center justify-center rounded-lg bg-primary text-primary-foreground">
                <AppLogoIcon className="size-5" />
            </span>
            <span className="min-w-0 truncate tablet:sr-only">{name}</span>
        </>
    );
    const row =
        'flex min-h-11 w-full items-center gap-3 rounded-md p-2 text-left text-[1.0625rem] font-bold tracking-[-.02em] tablet:justify-center tablet:px-0';

    return (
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
                    <DropdownMenuContent className="min-w-56" align="start">
                        <ShopItems {...choice} />
                    </DropdownMenuContent>
                </DropdownMenu>
            ) : (
                <div className={row}>{face}</div>
            )}
        </div>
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
                    className={className}
                    onSelect={() => {
                        const href = sectionHref(section, s.id);

                        if (href) {
                            router.visit(href);
                        }
                    }}
                >
                    {s.name}
                </DropdownMenuItem>
            ))}
        </>
    );
}
