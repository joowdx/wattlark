import { useEffect, useRef } from 'react';
import MeterPicture from '@/components/MeterPicture';
import Row from '@/components/Row';
import ScanProgress from '@/components/ScanProgress';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { counted } from '@/lib/labels';
import { modelText, namesOn } from '@/lib/meters';
import type { FoundMeter, Machine, MeterRow } from '@/types';

type Registered = {
    /** The shop's own, which follow what is added meanwhile. */
    meters: MeterRow[];
    machines: Machine[];
};

/** What the scan found and what can be added of it; it has the focus while the network is looked at. */
export default function FoundMeters({
    shopId,
    found,
    looking,
    busy,
    focus,
    onAdd,
    onAgain,
    ...registered
}: Registered & {
    shopId: string;
    found?: FoundMeter[];
    /** The network is being looked at. */
    looking: boolean;
    /** So is an address, or the network: one at a time in a shop. */
    busy: boolean;
    /** The meter that gets the focus. */
    focus?: { mac: string };
    onAdd: (meter: FoundMeter) => void;
    onAgain: () => void;
}) {
    const summary = useRef<HTMLParagraphElement>(null);
    const list = useRef<HTMLUListElement>(null);

    useEffect(() => {
        if (looking) {
            summary.current?.focus({ preventScroll: true });
        }
    }, [looking]);
    useEffect(() => {
        if (focus) {
            list.current
                ?.querySelector<HTMLElement>(`[data-mac="${focus.mac}"]`)
                ?.focus();
        }
    }, [focus]);

    return (
        <>
            <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
                <p
                    ref={summary}
                    role="status"
                    tabIndex={-1}
                    className="outline-none"
                >
                    {looking
                        ? "Looking on the shop's network…"
                        : found && summaryOf(found, registered)}
                </p>
                {!looking && (
                    <Button variant="outline" disabled={busy} onClick={onAgain}>
                        Scan again
                    </Button>
                )}
            </div>
            {looking && <ScanProgress shopId={shopId} />}
            {found && found.length > 0 && (
                <ul ref={list} className="flex flex-col gap-3">
                    {found.map((f) => (
                        <Row
                            key={f.mac}
                            data-mac={f.mac}
                            tabIndex={-1}
                            picture={<MeterPicture kind={f.kind} />}
                            title={modelText(
                                // Its model may be known only since it is added.
                                registered.meters.find(
                                    (m) => m.mac === f.mac,
                                ) ?? f,
                            )}
                            actions={
                                <Standing
                                    meter={f}
                                    {...registered}
                                    onAdd={() => onAdd(f)}
                                />
                            }
                        >
                            {f.name && (
                                <p className="wrap-anywhere">{f.name}</p>
                            )}
                            <p className="flex flex-wrap gap-x-3 tabular-nums">
                                <span>{f.ip}</span>
                                <span>{f.mac}</span>
                            </p>
                        </Row>
                    ))}
                </ul>
            )}
        </>
    );
}

function summaryOf(found: FoundMeter[], { meters }: Registered): string {
    const toAdd = found.filter((f) => canAdd(f, meters)).length;

    return found.length === 0
        ? "No meters found. Check that the meter is on and on the shop's network."
        : `${counted(found.length, 'meter')} found${toAdd > 0 ? `, ${toAdd} to add` : ''}.`;
}

const canAdd = (found: FoundMeter, meters: MeterRow[]) =>
    found.registered === null &&
    found.support !== 'not_yet' &&
    !meters.some((m) => m.mac === found.mac);

/** Whether a meter found can be added, or where it is already. */
function Standing({
    meter,
    meters,
    machines,
    onAdd,
}: Registered & { meter: FoundMeter; onAdd: () => void }) {
    const { registered, support, tried, ip } = meter;
    const here = meters.find((m) => m.mac === meter.mac);

    if (here || (registered && 'meter_id' in registered)) {
        const names = here
            ? namesOn([here], machines)
            : (registered as { machines: string[] }).machines;

        return (
            <>
                <Badge variant="outline">Added</Badge>
                <span className="text-sm">
                    {names.join(', ') || 'No machine'}
                </span>
            </>
        );
    }

    if (registered) {
        return <Badge variant="secondary">In another shop</Badge>;
    }

    if (support === 'not_yet') {
        return <Badge variant="secondary">Not supported yet</Badge>;
    }

    return (
        <>
            {support === 'supported' && !tried && (
                <Badge variant="secondary">Not tried yet</Badge>
            )}
            <Button
                aria-label={`Add ${modelText(meter)}, ${ip}`}
                onClick={onAdd}
            >
                Add
            </Button>
        </>
    );
}
