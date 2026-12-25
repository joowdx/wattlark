import { router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Empty from '@/components/Empty';
import FormError from '@/components/FormError';
import type { FormErrors } from '@/components/FormError';
import GapBadge from '@/components/GapBadge';
import PlugAccounts from '@/components/PlugAccounts';
import PlugByHand from '@/components/PlugByHand';
import PlugPicture from '@/components/PlugPicture';
import Row from '@/components/Row';
import ScanPlugs from '@/components/ScanPlugs';
import SectionHeading from '@/components/SectionHeading';
import SetupHeader from '@/components/SetupHeader';
import { Button } from '@/components/ui/button';
import { plugEnablements } from '@/lib/routes';
import { counted, setupLayout } from '@/lib/setup';
import type { Account, Machine, PlugRow, SharedProps } from '@/types';

/** Where "Scan the network" of other pages leads: Plugs with the scan open. */
const SCAN = '#scan';

/** The shop's plugs and the accounts they answer to (005 AS1-6 to AS1-9, 019 US2 and US3). */
export default function Plugs({
    devices,
    accounts,
    vendors,
    machines,
    drivers,
}: {
    devices: PlugRow[];
    accounts: Account[];
    vendors: string[];
    machines: Machine[];
    drivers: string[];
}) {
    const shopId = usePage<SharedProps>().props.currentShop!.id;
    const canAdd = accounts.length > 0;
    /** The form over the page. */
    const [open, setOpen] = useState<'scan' | 'by hand' | null>(() =>
        canAdd && location.hash === SCAN ? 'scan' : null,
    );
    const close = () => setOpen(null);
    const byId = new Map(machines.map((m) => [m.id, m]));

    // Loading the page again, or going back to it, is a plain visit.
    useEffect(() => {
        if (location.hash === SCAN) {
            router.replace({
                url: location.pathname + location.search,
                preserveScroll: true,
                preserveState: true,
            });
        }
    }, []);

    return (
        <>
            <SetupHeader
                page="plugs"
                shopId={shopId}
                now={[
                    counted(devices.length, 'plug'),
                    accounts.some((a) => a.status === 'needs_password')
                        ? 'a password is needed'
                        : counted(accounts.length, 'account'),
                ]}
            />
            <PlugAccounts
                shopId={shopId}
                accounts={accounts}
                vendors={vendors}
            />
            {(canAdd || devices.length > 0) && (
                <section
                    aria-labelledby="plugs-heading"
                    className="flex flex-col gap-4"
                >
                    <SectionHeading
                        id="plugs-heading"
                        actions={
                            canAdd && (
                                <>
                                    <Button
                                        data-add
                                        onClick={() => setOpen('scan')}
                                    >
                                        Scan the network
                                    </Button>
                                    <Button
                                        variant="outline"
                                        onClick={() => setOpen('by hand')}
                                    >
                                        Add by hand
                                    </Button>
                                </>
                            )
                        }
                    >
                        Plugs{' '}
                        <span className="text-muted-foreground">
                            {devices.length}
                        </span>
                    </SectionHeading>
                    {devices.length === 0 ? (
                        <Empty>
                            No plugs yet. Scan the network to find them, or add
                            one by its MAC address.
                        </Empty>
                    ) : (
                        <ul className="flex flex-col gap-3">
                            {devices.map((d) => (
                                <PlugItem
                                    key={d.id}
                                    plug={d}
                                    machine={
                                        d.machine_id === null
                                            ? undefined
                                            : byId.get(d.machine_id)
                                    }
                                />
                            ))}
                        </ul>
                    )}
                </section>
            )}
            {open === 'scan' && (
                <ScanPlugs
                    shopId={shopId}
                    accounts={accounts}
                    devices={devices}
                    machines={machines}
                    onClose={close}
                />
            )}
            {open === 'by hand' && (
                <PlugByHand
                    shopId={shopId}
                    accounts={accounts}
                    machines={machines}
                    drivers={drivers}
                    onClose={close}
                />
            )}
        </>
    );
}

Plugs.layout = setupLayout('plugs');

/** One registered plug, anchored `#plug-{id}` (the Rust page's row). */
function PlugItem({ plug, machine }: { plug: PlugRow; machine?: Machine }) {
    const [busy, setBusy] = useState(false);
    const [refused, setRefused] = useState<FormErrors>({});
    const send = (to: string) =>
        router.post(
            to,
            {},
            {
                preserveScroll: true,
                onStart: () => {
                    setBusy(true);
                    setRefused({});
                },
                onError: setRefused,
                onFinish: () => setBusy(false),
            },
        );

    return (
        <Row
            id={`plug-${plug.id}`}
            data-device={plug.id}
            picture={<PlugPicture machine={machine} />}
            title={
                <span className="flex flex-wrap items-center gap-2">
                    {machine ? machine.name : 'Not assigned'}
                    <GapBadge state={plug.state} word={plug.word} />
                </span>
            }
            actions={
                plug.enabled ? (
                    <ConfirmButton
                        title="Disable this plug?"
                        description="It stops being recorded until you enable it again. Readings already kept stay."
                        confirmLabel="Disable plug"
                        busyLabel="Disabling…"
                        processing={busy}
                        onConfirm={() =>
                            send(plugEnablements.destroy.url(plug.id))
                        }
                        variant="outline"
                    >
                        Disable
                    </ConfirmButton>
                ) : (
                    <Button
                        variant="outline"
                        disabled={busy}
                        aria-busy={busy || undefined}
                        onClick={() => send(plugEnablements.store.url(plug.id))}
                    >
                        {busy ? 'Enabling…' : 'Enable'}
                    </Button>
                )
            }
            below={<FormError errors={refused} />}
        >
            <p className="wrap-anywhere tabular-nums">
                {[plug.model, plug.ip, plug.mac].filter(Boolean).join(' · ')}
            </p>
        </Row>
    );
}
