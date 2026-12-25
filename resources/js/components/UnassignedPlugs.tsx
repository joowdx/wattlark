import { Link, usePage } from '@inertiajs/react';
import CauseText from '@/components/CauseText';
import GapBadge from '@/components/GapBadge';
import Marked from '@/components/Marked';
import PlugPicture from '@/components/PlugPicture';
import Row from '@/components/Row';
import { ShopTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import type { LiveReading } from '@/hooks/useLiveShop';
import { plugStateText, useLabels } from '@/lib/labels';
import { electricalText, wattsText } from '@/lib/power';
import { machines } from '@/lib/routes';
import type { SharedProps } from '@/types';
import type { StatusDevice } from '@/types/status';

/** A plug on no machine as it is now: the live state in place of the one the page came with. */
export type UnassignedPlug = Pick<
    StatusDevice,
    'id' | 'mac' | 'model' | 'ip' | 'state' | 'gap_cause' | 'since_ms'
> & {
    /** What it reads now; `null` when there is nothing to show. */
    reading: LiveReading | null;
};

/** The plugs on no machine, each with the power that tells which one it is (019 AS4-6). */
export default function UnassignedPlugs({
    plugs,
    nowMs,
    tz,
    onFit,
}: {
    plugs: UnassignedPlug[];
    nowMs: number;
    tz: string;
    /** Opens the form that fits a plug; left out when the shop has no machine to fit it to. */
    onFit?: (plug: UnassignedPlug) => void;
}) {
    const { currentShop } = usePage<SharedProps>().props;
    const labels = useLabels();

    return (
        <ul className="flex flex-col gap-3">
            {plugs.map((plug) => (
                <Row
                    key={plug.id}
                    id={`device-${plug.id}`}
                    className="scroll-mt-4"
                    picture={<PlugPicture />}
                    title={
                        <Marked
                            mark={
                                <span
                                    aria-live="polite"
                                    className="inline-flex"
                                >
                                    <GapBadge
                                        state={plug.state}
                                        word={plugStateText(labels, plug)}
                                    />
                                </span>
                            }
                        >
                            {plug.model ?? 'Plug'}
                        </Marked>
                    }
                    actions={
                        onFit ? (
                            <Button
                                variant="outline"
                                onClick={() => onFit(plug)}
                            >
                                Choose machine
                            </Button>
                        ) : (
                            <Button asChild variant="outline">
                                <Link
                                    href={machines.index.url(currentShop!.id)}
                                >
                                    Add a machine
                                </Link>
                            </Button>
                        )
                    }
                >
                    <p data-power className="text-foreground tabular-nums">
                        <Power plug={plug} nowMs={nowMs} tz={tz} />
                    </p>
                    <p className="flex flex-wrap gap-x-3 tabular-nums">
                        {plug.ip && <span>{plug.ip}</span>}
                        <span>{plug.mac}</span>
                    </p>
                </Row>
            ))}
        </ul>
    );
}

/** What the plug reads, or why it reads nothing and since when. */
function Power({
    plug: { reading, state, gap_cause, since_ms },
    nowMs,
    tz,
}: {
    plug: UnassignedPlug;
    nowMs: number;
    tz: string;
}) {
    const labels = useLabels();

    if (reading) {
        const rest = electricalText(reading.voltage_v, reading.current_a);

        return (
            <>
                <b>{wattsText(reading.power_w)}</b>
                {rest && ` · ${rest}`}
            </>
        );
    }

    if (state === 'recording') {
        return 'No reading';
    }

    return (
        <>
            {gap_cause ? (
                <CauseText code={gap_cause} />
            ) : (
                plugStateText(labels, { state, gap_cause })
            )}{' '}
            since{' '}
            <ShopTime
                ms={since_ms}
                tz={tz}
                nowMs={nowMs}
                seconds={false}
                showZone={false}
            />
        </>
    );
}
