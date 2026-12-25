import { Link, usePage } from '@inertiajs/react';
import CauseText from '@/components/CauseText';
import GapBadge from '@/components/GapBadge';
import Marked from '@/components/Marked';
import MeterPicture from '@/components/MeterPicture';
import Row from '@/components/Row';
import { ShopTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import type { LiveReading } from '@/hooks/useLiveShop';
import { meterStateText, useLabels } from '@/lib/labels';
import { electricalText, wattsText } from '@/lib/power';
import { machines } from '@/lib/routes';
import type { SharedProps } from '@/types';
import type { StatusMeter } from '@/types/status';

/** A meter on no machine as it is now: the live state in place of the one the page came with. */
export type UnassignedMeter = Pick<
    StatusMeter,
    | 'id'
    | 'channel_id'
    | 'mac'
    | 'model'
    | 'ip'
    | 'state'
    | 'gap_cause'
    | 'since_ms'
> & {
    /** What it reads now; `null` when there is nothing to show. */
    reading: LiveReading | null;
};

/** The meters on no machine, each with the power that tells which one it is (019 AS4-6). */
export default function UnassignedMeters({
    meters,
    nowMs,
    tz,
    onFit,
}: {
    meters: UnassignedMeter[];
    nowMs: number;
    tz: string;
    /** Opens the form that fits a meter; left out when the shop has no machine to fit it to. */
    onFit?: (meter: UnassignedMeter) => void;
}) {
    const { currentShop } = usePage<SharedProps>().props;
    const labels = useLabels();

    return (
        <ul className="flex flex-col gap-3">
            {meters.map((meter) => (
                <Row
                    key={meter.id}
                    id={`meter-${meter.id}`}
                    className="scroll-mt-4"
                    picture={<MeterPicture />}
                    title={
                        <Marked
                            mark={
                                <span
                                    aria-live="polite"
                                    className="inline-flex"
                                >
                                    <GapBadge
                                        state={meter.state}
                                        word={meterStateText(labels, meter)}
                                    />
                                </span>
                            }
                        >
                            {meter.model ?? 'Meter'}
                        </Marked>
                    }
                    actions={
                        onFit ? (
                            <Button
                                variant="outline"
                                onClick={() => onFit(meter)}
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
                        <Power meter={meter} nowMs={nowMs} tz={tz} />
                    </p>
                    <p className="flex flex-wrap gap-x-3 tabular-nums">
                        {meter.ip && <span>{meter.ip}</span>}
                        <span>{meter.mac}</span>
                    </p>
                </Row>
            ))}
        </ul>
    );
}

/** What the meter reads, or why it reads nothing and since when. */
function Power({
    meter: { reading, state, gap_cause, since_ms },
    nowMs,
    tz,
}: {
    meter: UnassignedMeter;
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
                meterStateText(labels, { state, gap_cause })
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
