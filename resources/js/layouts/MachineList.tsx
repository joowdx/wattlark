import { Link, usePage } from '@inertiajs/react';
import { MachinePicture } from '@/components/Picture';
import {
    Tooltip,
    TooltipContent,
    TooltipTrigger,
} from '@/components/ui/tooltip';
import { useFrameMachines } from '@/hooks/useFrameMachines';
import type { LiveMachine } from '@/hooks/useFrameMachines';
import { statusText, useLabels } from '@/lib/labels';
import { machineReadings } from '@/lib/routes';
import { cn } from '@/lib/utils';
import type { CurrentShop, Frame } from '@/types';

/**
 * Every machine and what it is doing, beside every page. It stays in place and scrolls on its
 * own while pages change. The page's own cards announce a change, so this does not.
 */
export default function MachineList({
    shop,
    frame,
}: {
    shop: CurrentShop;
    frame: Frame;
}) {
    const { machines } = useFrameMachines(shop, frame);

    return (
        <nav
            aria-label="Your machines"
            className="min-h-0 flex-1 overflow-y-auto rounded-[10px] bg-card px-2 py-3.5"
        >
            <h2 className="px-2.5 pb-2 font-semibold text-muted-foreground tablet:sr-only">
                Your machines
            </h2>
            {machines.map((m) => (
                <Row key={m.id} machine={m} shopId={shop.id} />
            ))}
        </nav>
    );
}

function Row({ machine, shopId }: { machine: LiveMachine; shopId: string }) {
    const labels = useLabels();
    const { url } = usePage();
    const { name, status, watts } = machine;
    const href = machineReadings.index.url(shopId, machine.id);
    const current = (url ?? '').split(/[?#]/)[0] === href;
    const word = statusText(labels, status?.code ?? 'no_plug');

    return (
        <Tooltip>
            <TooltipTrigger asChild>
                <Link
                    href={href}
                    aria-current={current ? 'true' : undefined}
                    className={cn(
                        'flex items-center gap-3 rounded-md px-2.5 py-1.75 transition-colors hover:bg-accent tablet:justify-center tablet:px-0 tablet:py-1.5',
                        current && 'bg-accent',
                    )}
                >
                    <MachinePicture
                        kind={machine.kind}
                        status={status}
                        size={46}
                    />
                    <span className="min-w-0 tablet:sr-only">
                        <span
                            className={cn(
                                'block truncate font-semibold',
                                status?.code === 'running' && 'text-primary',
                            )}
                        >
                            {name}
                        </span>
                        <span className="block truncate text-sm text-muted-foreground">
                            <span data-status={status?.code ?? 'no_plug'}>
                                {word}
                            </span>
                            {watts !== null &&
                                ` · ${Math.round(watts).toLocaleString('en-US')} W`}
                        </span>
                    </span>
                </Link>
            </TooltipTrigger>
            <TooltipContent side="right" className="hidden tablet:block">
                {name} · {word}
            </TooltipContent>
        </Tooltip>
    );
}
