import { Link } from '@inertiajs/react';
import MachineOrders from '@/components/MachineOrders';
import MachineStatusBadge from '@/components/MachineStatusBadge';
import { MachinePicture } from '@/components/Picture';
import { Button } from '@/components/ui/button';
import { causeText, useLabels } from '@/lib/labels';
import { PANEL } from '@/lib/look';
import { cn } from '@/lib/utils';
import { NOW, TZ } from './data';
import type { Machine } from './data';

type Fix = { advice: string; button?: string; urgent?: boolean };

const FIXES: Record<string, Fix> = {
    plug_unreachable: { advice: 'Check that it has power, then scan the network for it.', button: 'Scan the network', urgent: true },
    auth_failed: { advice: 'Enter the new password of liza@example.com.', button: 'New password', urgent: true },
    router_unreachable: { advice: 'Check that the router is on. Reading starts again by itself.' },
    no_plug: { advice: 'It is recorded once a plug is fitted.', button: 'Fit a plug' },
};

/** The machines that cannot be read, once for each thing that is wrong. */
export default function Problems({ machines, onFix }: { machines: Machine[]; onFix: (reason: string, machines: Machine[]) => void }) {
    const reasons = Map.groupBy(machines, ({ status }) => status.cause ?? status.code);

    return (
        <ul className="flex flex-col gap-3">
            {[...reasons].map(([reason, those]) => (
                <Problem key={reason} reason={reason} machines={those} onFix={() => onFix(reason, those)} />
            ))}
        </ul>
    );
}

/** One thing that is wrong: the machines it stopped, why, and what to do about it. */
function Problem({ reason, machines, onFix }: { reason: string; machines: Machine[]; onFix: () => void }) {
    const labels = useLabels();
    const { advice, button, urgent } = FIXES[reason];
    const several = machines.length > 1;

    return (
        <li className={cn(PANEL, 'flex gap-x-8 gap-y-4', several ? 'flex-col-reverse' : 'flex-wrap items-center')}>
            <ul className={cn('grid gap-x-6 gap-y-4', several ? 'grid-cols-[repeat(auto-fill,minmax(min(15rem,100%),1fr))]' : 'flex-[1_1_16rem]')}>
                {machines.map((m) => (
                    <Stopped key={m.id} machine={m} className={several ? 'items-start' : 'items-center'} />
                ))}
            </ul>
            <div className={cn('flex flex-wrap items-center gap-x-6 gap-y-3', !several && 'flex-[2_1_22rem]')}>
                <div className="min-w-50 flex-1">
                    {reason !== 'no_plug' && (
                        <p className={cn('font-semibold', several && 'text-[1.0625rem] font-bold')}>{causeText(labels, reason)}</p>
                    )}
                    <p className="text-sm text-muted-foreground">{advice}</p>
                </div>
                {button && (
                    <Button variant={urgent ? 'default' : 'outline'} onClick={onFix}>
                        {button}
                    </Button>
                )}
            </div>
        </li>
    );
}

function Stopped({ machine: { name, kind, status, cycles, load }, className }: { machine: Machine; className: string }) {
    return (
        <li className={cn('flex gap-4', className)}>
            <MachinePicture kind={kind} status={status} size={64} />
            <div className="min-w-0 flex-1 text-sm text-muted-foreground">
                <Link
                    href="#machine"
                    className="-my-2.5 inline-flex min-h-11 max-w-full items-center text-[1.0625rem] font-bold text-foreground underline-offset-4 hover:underline"
                >
                    <span className="truncate">{name}</span>
                </Link>
                <MachineStatusBadge status={status} nowMs={NOW} tz={TZ} />
                {status.cycle && <p>A cycle was running</p>}
                {!status.cycle && cycles > 0 && <p>{cycles === 1 ? '1 cycle today' : `${cycles} cycles today`}</p>}
                {load && <MachineOrders load={load} />}
            </div>
        </li>
    );
}
