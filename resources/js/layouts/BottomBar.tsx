import { Link } from '@inertiajs/react';
import Beat from '@/components/Beat';
import Mosaic from '@/components/Mosaic';
import { useFrameMachines } from '@/hooks/useFrameMachines';
import { machineReadings, shifts, shopStatuses } from '@/lib/routes';
import { durationText, timeOfDay } from '@/lib/time';
import type { CurrentShop, Frame, FrameShift } from '@/types';

const SHOWN = 3;
const SHIFT_PICTURE = [
    { kind: 'washer' },
    { kind: 'dryer' },
    { kind: 'product' },
    { kind: 'service' },
] as const;

/** What is going on in the shop now: whose shift is open, what runs, and the cash expected. */
export default function BottomBar({
    shop,
    frame,
}: {
    shop: CurrentShop;
    frame: Frame;
}) {
    const { open_shift: shift } = frame;

    return (
        <aside
            aria-label="Now"
            className="col-span-2 grid min-h-16.5 grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-4 px-2.5 py-1 phone:col-span-1 phone:col-start-1 phone:row-start-2 phone:mx-2 phone:mb-1 phone:min-h-0 phone:grid-cols-[minmax(0,1fr)_auto] phone:rounded-[10px] phone:bg-[#0b2c70] phone:px-3 phone:py-2"
        >
            <Shift shift={shift} shop={shop} />
            <Running shop={shop} frame={frame} />
            {shift && (
                <p className="text-right text-sm text-muted-foreground phone:text-[#e2e2e2]">
                    Expected cash
                    <strong className="block text-lg leading-tight font-bold text-foreground">
                        {shift.expected.text}
                    </strong>
                </p>
            )}
        </aside>
    );
}

function Shift({
    shift,
    shop,
}: {
    shift: FrameShift | null;
    shop: CurrentShop;
}) {
    return (
        <Link
            href={shift ? shifts.show.url(shift.id) : shifts.index.url(shop.id)}
            className="flex min-h-11 min-w-0 items-center gap-3 rounded-md"
        >
            <span className="w-13 shrink-0 phone:w-10.5">
                <Mosaic of={[...SHIFT_PICTURE]} />
            </span>
            <span className="min-w-0">
                <span className="block truncate font-semibold">
                    {shift ? `${shift.attendant}'s shift` : 'No shift open'}
                </span>
                <span className="block truncate text-sm text-muted-foreground phone:text-[#e2e2e2]">
                    {shift
                        ? `Open since ${timeOfDay(shift.opened_ms, shop.time_zone, false)}`
                        : 'See past shifts'}
                </span>
            </span>
        </Link>
    );
}

function Running({ shop, frame }: { shop: CurrentShop; frame: Frame }) {
    const { machines, now } = useFrameMachines(shop, frame);
    const running = machines.filter((m) => m.status?.code === 'running');
    const more = running.length - SHOWN;

    return (
        <div className="flex min-w-0 items-center justify-center gap-5.5 phone:hidden">
            {running.slice(0, SHOWN).map((m) => (
                <Link
                    key={m.id}
                    href={machineReadings.index.url(shop.id, m.id)}
                    className="flex min-h-11 items-center gap-2.5 rounded-md font-semibold whitespace-nowrap"
                >
                    <Beat />
                    <span>{m.name}</span>
                    <span className="font-normal text-muted-foreground tablet:hidden">
                        {durationText(Math.max(0, now - m.status!.since_ms))}
                    </span>
                </Link>
            ))}
            {more > 0 && (
                <Link
                    href={shopStatuses.show.url(shop.id)}
                    className="inline-flex min-h-11 items-center rounded-md text-muted-foreground hover:text-foreground"
                >
                    +{more} more <span className="sr-only">running</span>
                </Link>
            )}
        </div>
    );
}
