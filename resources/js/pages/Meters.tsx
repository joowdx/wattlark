import { router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Empty from '@/components/Empty';
import FormError from '@/components/FormError';
import type { FormErrors } from '@/components/FormError';
import GapBadge from '@/components/GapBadge';
import Marked from '@/components/Marked';
import MeterAccounts from '@/components/MeterAccounts';
import MeterByHand from '@/components/MeterByHand';
import MeterPicture from '@/components/MeterPicture';
import Row from '@/components/Row';
import ScanMeters from '@/components/ScanMeters';
import SectionHeading from '@/components/SectionHeading';
import SetupHeader from '@/components/SetupHeader';
import { Button } from '@/components/ui/button';
import { counted } from '@/lib/labels';
import { meterEnablements } from '@/lib/routes';
import { SCAN, setupLayout } from '@/lib/setup';
import type { Account, Machine, MeterRow, SharedProps } from '@/types';

/** The shop's meters and the accounts they answer to (005 AS1-6 to AS1-9, 019 US2 and US3). */
export default function Meters({
    meters,
    accounts,
    vendors,
    machines,
    drivers,
}: {
    meters: MeterRow[];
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
                page="meters"
                shopId={shopId}
                now={[
                    counted(meters.length, 'meter'),
                    accounts.some((a) => a.status === 'needs_password')
                        ? 'a password is needed'
                        : counted(accounts.length, 'account'),
                ]}
            />
            <MeterAccounts
                shopId={shopId}
                accounts={accounts}
                vendors={vendors}
            />
            {(canAdd || meters.length > 0) && (
                <section
                    aria-labelledby="meters-heading"
                    className="flex flex-col gap-4"
                >
                    <SectionHeading
                        id="meters-heading"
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
                        Meters{' '}
                        <span className="text-muted-foreground">
                            {meters.length}
                        </span>
                    </SectionHeading>
                    {meters.length === 0 ? (
                        <Empty>
                            No meters yet. Scan the network to find them, or add
                            one by its MAC address.
                        </Empty>
                    ) : (
                        <ul className="flex flex-col gap-3">
                            {meters.map((d) => (
                                <MeterItem
                                    key={d.id}
                                    meter={d}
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
                <ScanMeters
                    shopId={shopId}
                    accounts={accounts}
                    meters={meters}
                    machines={machines}
                    onClose={close}
                />
            )}
            {open === 'by hand' && (
                <MeterByHand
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

Meters.layout = setupLayout('meters');

/** One registered meter, anchored `#meter-{id}` (the Rust page's row). */
function MeterItem({ meter, machine }: { meter: MeterRow; machine?: Machine }) {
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
            id={`meter-${meter.id}`}
            data-meter={meter.id}
            picture={<MeterPicture machine={machine} />}
            title={
                <Marked
                    mark={<GapBadge state={meter.state} word={meter.word} />}
                >
                    {machine?.name ?? 'Not assigned'}
                </Marked>
            }
            actions={
                meter.enabled ? (
                    <ConfirmButton
                        title="Disable this meter?"
                        description="It stops being recorded until you enable it again. Readings already kept stay."
                        confirmLabel="Disable meter"
                        busyLabel="Disabling…"
                        processing={busy}
                        onConfirm={() =>
                            send(meterEnablements.destroy.url(meter.id))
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
                        onClick={() =>
                            send(meterEnablements.store.url(meter.id))
                        }
                    >
                        {busy ? 'Enabling…' : 'Enable'}
                    </Button>
                )
            }
            below={<FormError errors={refused} />}
        >
            <p className="wrap-anywhere tabular-nums">
                {[meter.model, meter.ip, meter.mac].filter(Boolean).join(' · ')}
            </p>
        </Row>
    );
}
