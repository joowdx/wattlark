import { router } from '@inertiajs/react';
import { ChevronsUpDown } from 'lucide-react';
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { sectionHref } from '@/lib/nav';
import type { Section } from '@/lib/nav';
import type { ShopSummary } from '@/types';
import { ShopMark, useLook } from './look';

export type ShopChoice = { shops: ShopSummary[]; currentId: string | null; section: Section };

/** The site's own, with each shop's icon in the place of Wattlark's mark. */
export default function ShopSwitcher(choice: ShopChoice) {
    const { shops, currentId } = choice;
    const { icons } = useLook();
    const { name } = shops.find((s) => s.id === currentId)!;
    const face = (
        <>
            <ShopMark icon={icons[currentId!]} className="size-9 rounded-lg" />
            <span className="min-w-0 truncate tablet:sr-only">{name}</span>
        </>
    );
    const row =
        'flex min-h-11 w-full items-center gap-3 rounded-md p-2 text-left text-[1.0625rem] font-bold tracking-[-.02em] tablet:justify-center tablet:px-0';

    return (
        <div className="px-2 pt-2 phone:hidden">
            {shops.length > 1 ? (
                <DropdownMenu>
                    <DropdownMenuTrigger aria-label={`Shop: ${name}`} className={`${row} hover:bg-accent data-[state=open]:bg-accent`}>
                        {face}
                        <ChevronsUpDown aria-hidden className="ml-auto size-4 shrink-0 tablet:hidden" />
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

export function ShopItems({ className, shops, currentId, section }: ShopChoice & { className?: string }) {
    const { icons } = useLook();

    return (
        shops.length > 1 && (
            <>
                <DropdownMenuLabel className={className}>Shops</DropdownMenuLabel>
                {shops.map((s) => (
                    <DropdownMenuItem
                        key={s.id}
                        aria-current={s.id === currentId ? 'true' : undefined}
                        className={className}
                        onSelect={() => router.visit(sectionHref(section, s.id)!)}
                    >
                        <ShopMark icon={icons[s.id]} className="size-7 rounded-md" />
                        {s.name}
                    </DropdownMenuItem>
                ))}
            </>
        )
    );
}
