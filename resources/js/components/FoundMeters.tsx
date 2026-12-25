import { usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import Empty from '@/components/Empty';
import FormError from '@/components/FormError';
import type { FormErrors } from '@/components/FormError';
import MachineSelect from '@/components/MachineSelect';
import Marked from '@/components/Marked';
import {
    OverlayBody,
    OverlayDone,
    OverlayPart,
} from '@/components/OverlayForm';
import MeterPicture from '@/components/MeterPicture';
import Row from '@/components/Row';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useOverlay } from '@/hooks/useOverlay';
import { counted } from '@/lib/labels';
import { meters } from '@/lib/routes';
import { canTakeMeter } from '@/lib/setup';
import type {
    FoundMeter,
    Machine,
    MeterRow,
    ScanResult,
    SharedProps,
} from '@/types';

/**
 * The last stage of a scan: each meter found, and the new ones ready to add. What is registered
 * follows the page's own meters, so a meter just added says so (019 data-model.md "A meter found").
 */
export default function FoundMeters({
    shopId,
    scan,
    meters,
    machines,
    onAgain,
}: {
    shopId: string;
    scan: ScanResult;
    meters: MeterRow[];
    machines: Machine[];
    onAgain: () => void;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const { busy, leave } = useOverlay();
    /** The machine chosen for each meter, by its MAC address. */
    const [chosen, setChosen] = useState<Record<string, string>>({});
    /** Why a meter was not added, by its MAC address. */
    const [refused, setRefused] = useState<Record<string, FormErrors>>({});
    const summary = useRef<HTMLParagraphElement>(null);

    const meterOf = ({ mac }: FoundMeter) => meters.find((d) => d.mac === mac);
    const isRegistered = (f: FoundMeter) =>
        f.registered || meterOf(f) !== undefined;
    const fresh = scan.found.filter(
        (f) => f.driver !== null && !isRegistered(f),
    );
    const free = machines.filter(canTakeMeter);
    /** The machine chosen for a meter, unless it got another meter meanwhile. */
    const choiceOf = ({ mac }: FoundMeter) =>
        free.some((m) => m.id === chosen[mac]) ? chosen[mac] : '';
    const freeFor = (meter: FoundMeter) => {
        const taken = fresh.filter((f) => f !== meter).map(choiceOf);

        return free.filter((m) => !taken.includes(m.id));
    };

    // The button that had the focus is gone when the list opens, and when a meter was added.
    useEffect(
        () => summary.current?.focus({ preventScroll: true }),
        [fresh.length],
    );

    return (
        <>
            <OverlayBody>
                <p
                    ref={summary}
                    role="status"
                    tabIndex={-1}
                    className="text-sm text-muted-foreground outline-none"
                >
                    {scan.target ?? 'Whole network'} at{' '}
                    <ShopTime ms={scan.at_ms} tz={tz} />:{' '}
                    {counted(scan.found.length, 'meter')} found
                    {fresh.length > 0 && `, ${fresh.length} to add`}.
                </p>
                {scan.found.length === 0 ? (
                    <Empty>
                        <span className="font-semibold text-foreground">
                            No meters found.
                        </span>{' '}
                        A meter on another subnet does not hear a whole-network
                        scan. Scan it by its IP address, shown in the router or
                        the Tapo app.
                    </Empty>
                ) : (
                    <>
                        <ul className="flex flex-col gap-3">
                            {scan.found.map((f) =>
                                fresh.includes(f) ? (
                                    <NewMeter
                                        key={f.mac}
                                        meter={f}
                                        shopId={shopId}
                                        accountId={scan.account_id}
                                        machines={freeFor(f)}
                                        machine={choiceOf(f)}
                                        onChoose={(id) =>
                                            setChosen({
                                                ...chosen,
                                                [f.mac]: id,
                                            })
                                        }
                                        onRefused={(errors) =>
                                            setRefused({
                                                ...refused,
                                                [f.mac]: errors,
                                            })
                                        }
                                    />
                                ) : isRegistered(f) ? (
                                    <RegisteredMeter
                                        key={f.mac}
                                        meter={f}
                                        machine={machines.find(
                                            (m) =>
                                                m.id === meterOf(f)?.machine_id,
                                        )}
                                        refused={refused[f.mac]}
                                    />
                                ) : (
                                    <UnsupportedMeter key={f.mac} meter={f} />
                                ),
                            )}
                        </ul>
                        <p className="text-sm text-muted-foreground">
                            {scan.found.every(isRegistered) &&
                                'Every meter found is registered. '}
                            Missing a meter? Scan it by its IP address.
                        </p>
                    </>
                )}
            </OverlayBody>
            <OverlayDone>
                <Button
                    type="button"
                    variant={scan.found.length === 0 ? 'default' : 'outline'}
                    disabled={busy}
                    onClick={() => leave(onAgain)}
                >
                    Scan again
                </Button>
            </OverlayDone>
        </>
    );
}

function RegisteredMeter({
    meter,
    machine,
    refused,
}: {
    meter: FoundMeter;
    machine?: Machine;
    /** It was registered meanwhile, so adding it here was refused. */
    refused?: FormErrors;
}) {
    return (
        <Row
            data-mac={meter.mac}
            picture={<MeterPicture machine={machine} />}
            title={
                <Marked mark={<Badge variant="outline">Registered</Badge>}>
                    {machine?.name ?? 'Not assigned'}
                </Marked>
            }
            below={
                refused && (
                    <FormError errors={{ _form: refused.mac, ...refused }} />
                )
            }
        >
            <Details meter={meter} />
        </Row>
    );
}

function UnsupportedMeter({ meter }: { meter: FoundMeter }) {
    return (
        <Row
            data-mac={meter.mac}
            picture={<MeterPicture />}
            title="Not registered"
            below={<p className="text-sm">That meter type is not supported.</p>}
        >
            <Details meter={meter} />
        </Row>
    );
}

function NewMeter({
    meter,
    shopId,
    accountId,
    machines,
    machine,
    onChoose,
    onRefused,
}: {
    meter: FoundMeter;
    shopId: string;
    accountId: string;
    machines: Machine[];
    machine: string;
    onChoose: (machine: string) => void;
    onRefused: (errors: FormErrors) => void;
}) {
    const sent = {
        mac: meter.mac,
        ip: meter.ip,
        driver: meter.driver ?? '',
        account_id: accountId,
    };

    return (
        <Row
            data-mac={meter.mac}
            picture={<MeterPicture />}
            title={
                <Marked mark={<Badge variant="secondary">New</Badge>}>
                    Not registered
                </Marked>
            }
            below={
                <OverlayPart
                    form={meters.store.form(shopId)}
                    save="Add this meter"
                    saving="Adding…"
                    onRefused={onRefused}
                >
                    {({ errors }) => (
                        <>
                            {Object.entries(sent).map(([name, value]) => (
                                <input
                                    key={name}
                                    type="hidden"
                                    name={name}
                                    value={value}
                                />
                            ))}
                            <MachineSelect
                                id={`machine-${meter.mac.replaceAll(':', '')}`}
                                machines={machines}
                                value={machine}
                                onValueChange={onChoose}
                                error={errors.machine_id}
                            />
                        </>
                    )}
                </OverlayPart>
            }
        >
            <Details meter={meter} />
        </Row>
    );
}

function Details({ meter }: { meter: FoundMeter }) {
    return (
        <p className="wrap-anywhere tabular-nums">
            {[meter.model, meter.ip, meter.mac].join(' · ')}
        </p>
    );
}
