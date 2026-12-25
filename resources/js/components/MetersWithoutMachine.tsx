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
import { modelText } from '@/lib/meters';
import { electricalText, wattsText } from '@/lib/power';
import { machines } from '@/lib/routes';
import type { SharedProps } from '@/types';
import type { StatusMeter } from '@/types/status';

/** A channel on no machine as it is now: the live state in place of the one the page came with. */
export type FreeChannel = Omit<
    StatusMeter,
    'account' | 'enabled' | 'last_reading' | 'strip'
> & {
    /** What it reads now; `null` when there is nothing to show. */
    reading: LiveReading | null;
};

/** The meters without any machine, each with the power that tells which one it is (019 AS4-6). */
export default function MetersWithoutMachine({
    channels,
    nowMs,
    tz,
    onFit,
}: {
    /** All channels of these meters. */
    channels: FreeChannel[];
    nowMs: number;
    tz: string;
    /** Opens the form that fits a meter; left out when the shop has no machine to fit it to. */
    onFit?: (channel: FreeChannel) => void;
}) {
    const { currentShop } = usePage<SharedProps>().props;
    const labels = useLabels();

    return (
        <ul className="flex flex-col gap-3">
            {byMeter(channels).map(([meter, ...others]) => (
                <Row
                    key={meter.id}
                    id={`meter-${meter.id}`}
                    className="scroll-mt-4"
                    picture={<MeterPicture kind={meter.kind} />}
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
                            {modelText(meter)}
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
                    {meter.name && (
                        <p className="wrap-anywhere">{meter.name}</p>
                    )}
                    {[meter, ...others].map((channel) => (
                        <p
                            key={channel.channel_id}
                            data-power
                            className="text-foreground tabular-nums"
                        >
                            {channel.channels > 1 &&
                                `Channel ${channel.channel} · `}
                            <Power meter={channel} nowMs={nowMs} tz={tz} />
                        </p>
                    ))}
                    <p className="flex flex-wrap gap-x-3 tabular-nums">
                        {meter.ip && <span>{meter.ip}</span>}
                        <span>{meter.mac}</span>
                    </p>
                </Row>
            ))}
        </ul>
    );
}

function byMeter(channels: FreeChannel[]): FreeChannel[][] {
    return [...new Set(channels.map((c) => c.id))].map((id) =>
        channels.filter((c) => c.id === id),
    );
}

/** What a channel reads, or why it reads nothing and since when. */
function Power({
    meter: { reading, state, gap_cause, since_ms },
    nowMs,
    tz,
}: {
    meter: FreeChannel;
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
