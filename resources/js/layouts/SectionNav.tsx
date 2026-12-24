import { Link } from '@inertiajs/react';
import {
    Activity,
    HistoryIcon,
    Server,
    ShirtIcon,
    SlidersHorizontal,
    Tag,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import {
    Tooltip,
    TooltipContent,
    TooltipTrigger,
} from '@/components/ui/tooltip';
import { SECTIONS, sectionHref } from '@/lib/nav';
import type { Section } from '@/lib/nav';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

const ICONS: Record<Section, LucideIcon> = {
    sales: Tag,
    queue: ShirtIcon,
    status: Activity,
    events: HistoryIcon,
    setup: SlidersHorizontal,
    system: Server,
};

/**
 * The sections: a list in the side panel, icons alone when that is narrow, and the row at
 * the bottom of a phone. One element for all three, so there is one to keep right.
 */
export default function SectionNav({
    shopId,
    section,
    alerts,
}: {
    shopId: string;
    section: Section;
    /** What waits on the sales pages. */
    alerts: { count: number; label: string } | null;
}) {
    const items = SECTIONS.flatMap(({ section: s, label }) => {
        const href = sectionHref(s, shopId);

        return href ? [{ section: s, label, href }] : [];
    });

    if (items.length === 0) {
        return null;
    }

    return (
        <nav
            aria-label="Main"
            className="flex flex-col px-2 pt-1 pb-2.5 phone:col-start-1 phone:row-start-3 phone:flex-row phone:bg-[#0a0a0a] phone:px-0 phone:pt-1.5 phone:pb-[max(0.625rem,env(safe-area-inset-bottom))]"
        >
            {items.map((item) => {
                const Icon = ICONS[item.section];
                const current = item.section === section;

                return (
                    <Tooltip key={item.section}>
                        <TooltipTrigger asChild>
                            <Link
                                href={item.href}
                                aria-current={current ? 'page' : undefined}
                                className={cn(
                                    'relative flex min-h-11 items-center gap-3.5 rounded-md px-2.5 font-semibold text-muted-foreground transition-colors hover:text-foreground',
                                    'tablet:justify-center tablet:px-0',
                                    'phone:min-h-12 phone:min-w-0 phone:flex-1 phone:flex-col phone:justify-center phone:gap-0.5 phone:rounded-none phone:px-0 phone:text-sm',
                                    current &&
                                        'bg-accent text-foreground phone:bg-transparent',
                                )}
                            >
                                <Icon
                                    aria-hidden
                                    strokeWidth={current ? 2.4 : 1.9}
                                    className="size-6 shrink-0"
                                />
                                <span className="tablet:sr-only">
                                    {item.label}
                                </span>
                                {item.section === 'sales' && alerts && (
                                    <>
                                        <span
                                            aria-hidden="true"
                                            className="ml-auto min-w-5.5 rounded-full bg-primary px-1.5 text-center text-sm font-bold text-primary-foreground phone:absolute phone:top-0 phone:left-[calc(50%+4px)] phone:ml-0 tablet:absolute tablet:top-0.5 tablet:right-0.5"
                                        >
                                            {alerts.count}
                                        </span>
                                        <span className="sr-only">
                                            {alerts.label}
                                        </span>
                                    </>
                                )}
                            </Link>
                        </TooltipTrigger>
                        <TooltipContent
                            side="right"
                            className="hidden tablet:block"
                        >
                            {item.label}
                        </TooltipContent>
                    </Tooltip>
                );
            })}
        </nav>
    );
}

/** The badge on Sales: what the owner has to look at there, or null when nothing waits. */
export function salesAlerts({
    pendingVoids,
    heldRecords,
    stockAlerts,
}: Pick<SharedProps, 'pendingVoids' | 'heldRecords' | 'stockAlerts'>) {
    const voids = pendingVoids ?? 0;
    const held = heldRecords?.waiting ?? 0;
    const stock = stockAlerts ?? 0;
    const count = voids + held + stock;

    if (count === 0) {
        return null;
    }

    const parts = [
        voids > 0 && `${voids} ${voids === 1 ? 'void' : 'voids'} waiting`,
        held > 0 && `${held} held ${held === 1 ? 'record' : 'records'}`,
        stock > 0 &&
            `${stock} ${stock === 1 ? 'product' : 'products'} low or below zero`,
    ].filter(Boolean);

    return { count, label: parts.join(', ') };
}
