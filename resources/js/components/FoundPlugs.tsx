import { usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import Empty from '@/components/Empty';
import MachineSelect from '@/components/MachineSelect';
import {
    OverlayBody,
    OverlayDone,
    OverlayPart,
} from '@/components/OverlayForm';
import PlugPicture from '@/components/PlugPicture';
import Row from '@/components/Row';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useOverlay } from '@/hooks/useOverlay';
import { plugs } from '@/lib/routes';
import { counted } from '@/lib/setup';
import type {
    FoundPlug,
    Machine,
    PlugRow,
    ScanResult,
    SharedProps,
} from '@/types';

/**
 * The last stage of a scan: each plug found, and the new ones ready to add. What is registered
 * follows the page's own plugs, so a plug just added says so (019 data-model.md "A plug found").
 */
export default function FoundPlugs({
    shopId,
    scan,
    devices,
    machines,
    onAgain,
}: {
    shopId: string;
    scan: ScanResult;
    devices: PlugRow[];
    machines: Machine[];
    onAgain: () => void;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const { busy, leave } = useOverlay();
    /** The machine chosen for each plug, by its MAC address. */
    const [chosen, setChosen] = useState<Record<string, string>>({});
    const summary = useRef<HTMLParagraphElement>(null);

    const deviceOf = ({ mac }: FoundPlug) => devices.find((d) => d.mac === mac);
    const isRegistered = (f: FoundPlug) =>
        f.registered || deviceOf(f) !== undefined;
    const fresh = scan.found.filter(
        (f) => f.driver !== null && !isRegistered(f),
    );
    const free = machines.filter((m) => m.active && m.device_id === null);
    /** The machine chosen for a plug, unless it got another plug meanwhile. */
    const choiceOf = ({ mac }: FoundPlug) =>
        free.some((m) => m.id === chosen[mac]) ? chosen[mac] : '';
    const freeFor = (plug: FoundPlug) => {
        const taken = fresh.filter((f) => f !== plug).map(choiceOf);

        return free.filter((m) => !taken.includes(m.id));
    };

    // The button that had the focus is gone when the list opens, and when a plug was added.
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
                    {counted(scan.found.length, 'plug')} found
                    {fresh.length > 0 && `, ${fresh.length} to add`}.
                </p>
                {scan.found.length === 0 ? (
                    <Empty>
                        <span className="font-semibold text-foreground">
                            No plugs found.
                        </span>{' '}
                        A plug on another subnet does not hear a whole-network
                        scan. Scan it by its IP address, shown in the router or
                        the Tapo app.
                    </Empty>
                ) : (
                    <>
                        <ul className="flex flex-col gap-3">
                            {scan.found.map((f) =>
                                fresh.includes(f) ? (
                                    <NewPlug
                                        key={f.mac}
                                        plug={f}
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
                                    />
                                ) : isRegistered(f) ? (
                                    <RegisteredPlug
                                        key={f.mac}
                                        plug={f}
                                        machine={machines.find(
                                            (m) =>
                                                m.id ===
                                                deviceOf(f)?.machine_id,
                                        )}
                                    />
                                ) : (
                                    <UnsupportedPlug key={f.mac} plug={f} />
                                ),
                            )}
                        </ul>
                        <p className="text-sm text-muted-foreground">
                            {scan.found.every(isRegistered) &&
                                'Every plug found is registered. '}
                            Missing a plug? Scan it by its IP address.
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

function RegisteredPlug({
    plug,
    machine,
}: {
    plug: FoundPlug;
    machine?: Machine;
}) {
    return (
        <Row
            data-mac={plug.mac}
            picture={<PlugPicture machine={machine} />}
            title={
                <Named mark={<Badge variant="outline">Registered</Badge>}>
                    {machine?.name ?? 'Not assigned'}
                </Named>
            }
        >
            <Details plug={plug} />
        </Row>
    );
}

function UnsupportedPlug({ plug }: { plug: FoundPlug }) {
    return (
        <Row
            data-mac={plug.mac}
            picture={<PlugPicture />}
            title="Not registered"
            below={<p className="text-sm">That plug type is not supported.</p>}
        >
            <Details plug={plug} />
        </Row>
    );
}

function NewPlug({
    plug,
    shopId,
    accountId,
    machines,
    machine,
    onChoose,
}: {
    plug: FoundPlug;
    shopId: string;
    accountId: string;
    machines: Machine[];
    machine: string;
    onChoose: (machine: string) => void;
}) {
    const sent = {
        mac: plug.mac,
        ip: plug.ip,
        driver: plug.driver ?? '',
        account_id: accountId,
    };

    return (
        <Row
            data-mac={plug.mac}
            picture={<PlugPicture />}
            title={
                <Named mark={<Badge variant="secondary">New</Badge>}>
                    Not registered
                </Named>
            }
            below={
                <OverlayPart
                    form={plugs.store.form(shopId)}
                    save="Add this plug"
                    saving="Adding…"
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
                                id={`machine-${plug.mac.replaceAll(':', '')}`}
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
            <Details plug={plug} />
        </Row>
    );
}

function Named({ mark, children }: { mark: ReactNode; children: string }) {
    return (
        <span className="flex flex-wrap items-center gap-2">
            {children}
            {mark}
        </span>
    );
}

function Details({ plug }: { plug: FoundPlug }) {
    return (
        <p className="wrap-anywhere tabular-nums">
            {[plug.model, plug.ip, plug.mac].join(' · ')}
        </p>
    );
}
