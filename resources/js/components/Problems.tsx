import { Link, usePage } from '@inertiajs/react';
import CauseText from '@/components/CauseText';
import MachineOrders from '@/components/MachineOrders';
import MachineStatusBadge from '@/components/MachineStatusBadge';
import { MachinePicture } from '@/components/Picture';
import { Button } from '@/components/ui/button';
import { fixFor } from '@/lib/fixes';
import { cyclesTodayText } from '@/lib/labels';
import { PANEL } from '@/lib/look';
import { machineReadings } from '@/lib/routes';
import { addMeterUrl } from '@/lib/setup';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';
import type { StatusMachine } from '@/types/status';

type Clock = {
    /** The server clock, for the days of the times. */
    nowMs: number;
    /** The shop's time zone. */
    tz: string;
};

/**
 * The machines nothing is recorded for, once for each thing that is wrong, with the one button
 * that solves it (019 R13).
 */
export default function Problems({
    machines,
    anchorOf,
    onFit,
    ...clock
}: Clock & {
    machines: StatusMachine[];
    /** What a link to the machine, or to its meter, ends in. */
    anchorOf: (machine: StatusMachine) => string;
    /** Opens the form that fits a meter to a machine; left out when there is no free one. */
    onFit?: (machine: StatusMachine) => void;
}) {
    return (
        <ul className="flex flex-col gap-3">
            {byProblem(machines).map(([key, stopped]) => (
                <Problem
                    key={key}
                    machines={stopped}
                    anchorOf={anchorOf}
                    onFit={onFit && (() => onFit(stopped[0]))}
                    {...clock}
                />
            ))}
        </ul>
    );
}

/** A refused password first, then what else is Offline, No reading and No meter. */
const ORDER = ['auth_failed', 'offline', 'no_reading', 'no_meter'];

const rank = ({ status: { code, cause } }: StatusMachine) =>
    ORDER.indexOf(cause === 'auth_failed' ? cause : code);

function byProblem(machines: StatusMachine[]): [string, StatusMachine[]][] {
    const groups = new Map<string, StatusMachine[]>();

    for (const machine of machines) {
        const { code, cause } = machine.status;
        const key = [code, cause, partOf(machine)].filter(Boolean).join(' ');
        groups.set(key, [...(groups.get(key) ?? []), machine]);
    }

    return [...groups].toSorted(([, [a]], [, [b]]) => rank(a) - rank(b));
}

/** What is wrong alone: the account or the meter of a refused password, or a meter that tells nothing. */
function partOf({ meter, status: { cause } }: StatusMachine) {
    switch (cause) {
        case 'auth_failed':
            return meter?.account?.id ?? meter?.id;
        case 'meter_error':
            return meter?.id;
    }
}

/** One thing that is wrong: why, what to do, and the machines it stopped. */
function Problem({
    machines,
    anchorOf,
    onFit,
    ...clock
}: Clock & {
    machines: StatusMachine[];
    anchorOf: (machine: StatusMachine) => string;
    onFit?: () => void;
}) {
    const { currentShop } = usePage<SharedProps>().props;
    const [{ status, meter }] = machines;
    const { advice, button } = fixFor(
        status,
        machines.map((m) => m.name),
        meter,
    );
    const bare = status.code === 'no_meter';
    const href = bare ? addMeterUrl(currentShop!.id) : status.next?.href;
    const several = machines.length > 1;

    // The two change places with the first machine that joins or leaves: their keys keep the focus.
    const why = (
        <div
            key="why"
            className={cn(
                'flex flex-wrap items-center gap-x-6 gap-y-3',
                !several && 'flex-[2_1_22rem]',
            )}
        >
            <div className="min-w-50 flex-1">
                {status.cause && (
                    <p
                        className={cn(
                            'font-semibold',
                            several && 'text-[1.0625rem] font-bold',
                        )}
                    >
                        <CauseText code={status.cause} />
                    </p>
                )}
                <p className="text-sm wrap-anywhere text-muted-foreground">
                    {advice}
                </p>
            </div>
            {button && bare && onFit ? (
                <Button variant="outline" onClick={onFit}>
                    {button}
                </Button>
            ) : (
                button &&
                href && (
                    <Button asChild variant={bare ? 'outline' : 'default'}>
                        <Link href={href}>{button}</Link>
                    </Button>
                )
            )}
        </div>
    );
    const stopped = (
        <ul
            key="stopped"
            className={cn(
                'grid gap-x-6 gap-y-4',
                several
                    ? 'grid-cols-[repeat(auto-fill,minmax(min(15rem,100%),1fr))]'
                    : 'flex-[1_1_16rem]',
            )}
        >
            {machines.map((m) => (
                <Stopped
                    key={m.id}
                    machine={m}
                    anchor={anchorOf(m)}
                    className={several ? 'items-start' : 'items-center'}
                    {...clock}
                />
            ))}
        </ul>
    );

    return (
        <li
            className={cn(
                PANEL,
                'flex gap-x-8 gap-y-4',
                several ? 'flex-col' : 'flex-wrap items-center',
            )}
        >
            {several ? [why, stopped] : [stopped, why]}
        </li>
    );
}

function Stopped({
    machine: { id, name, kind, status, cycles_today, load },
    anchor,
    className,
    nowMs,
    tz,
}: Clock & { machine: StatusMachine; anchor: string; className: string }) {
    const { currentShop } = usePage<SharedProps>().props;

    return (
        <li
            id={anchor}
            className={cn('flex min-w-0 scroll-mt-4 gap-4', className)}
        >
            <div className="w-16 shrink-0">
                <MachinePicture
                    kind={kind === 'dryer' ? 'dryer' : 'washer'}
                    status={status}
                    size={64}
                />
            </div>
            <div className="min-w-0 flex-1 text-sm text-muted-foreground">
                <Link
                    href={machineReadings.index.url(currentShop!.id, id)}
                    className="-my-2.5 inline-flex min-h-11 max-w-full items-center text-[1.0625rem] font-bold text-foreground underline-offset-4 hover:underline"
                >
                    <span className="truncate">{name}</span>
                </Link>
                <MachineStatusBadge status={status} nowMs={nowMs} tz={tz} />
                {status.cycle ? (
                    <p>A cycle was running</p>
                ) : (
                    cycles_today > 0 && <p>{cyclesTodayText(cycles_today)}</p>
                )}
                {load && <MachineOrders load={load} />}
            </div>
        </li>
    );
}
