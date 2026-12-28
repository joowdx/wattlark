import { router, usePage } from '@inertiajs/react';
import { useLayoutEffect, useState } from 'react';
import AddMeter from '@/components/AddMeter';
import Empty from '@/components/Empty';
import MeterDetails from '@/components/MeterDetails';
import MeterRowItem from '@/components/MeterRow';
import SetupHeader from '@/components/SetupHeader';
import { Button } from '@/components/ui/button';
import { usePowerNow } from '@/hooks/usePowerNow';
import { counted } from '@/lib/labels';
import { ADD, setupLayout } from '@/lib/setup';
import type {
    Account,
    Machine,
    MeterRow,
    SharedProps,
    SupportedMeter,
} from '@/types';

/** What is open over the page: Add meter, or the details of one meter. */
type Open = 'add' | { id: string; password: boolean } | null;

/** What the end of the address opens (022 contracts/http.md "Links"). */
function linked(): Open {
    if (location.hash === ADD) {
        return 'add';
    }

    const [, part, id] = /^#(meter|password)-(.+)$/.exec(location.hash) ?? [];

    return id ? { id, password: part === 'password' } : null;
}

/** The shop's meters: what each measures, how it is opened, and adding one (022 US1, US2). */
export default function Meters({
    meters,
    accounts,
    machines,
    supported,
    networks,
    server_now_ms,
    threshold_ms,
}: {
    meters: MeterRow[];
    accounts: Account[];
    machines: Machine[];
    supported: SupportedMeter[];
    networks: string[];
    server_now_ms: number;
    threshold_ms: number;
}) {
    const shopId = usePage<SharedProps>().props.currentShop!.id;
    const [open, setOpen] = useState<Open>(linked);
    const add = () => setOpen('add');
    const close = () => setOpen(null);
    const power = usePowerNow(shopId, meters, {
        serverNowMs: server_now_ms,
        thresholdMs: threshold_ms,
    });
    const shown =
        open !== null && open !== 'add'
            ? meters.find((m) => m.id === open.id)
            : undefined;

    // Loading the page again, or going back to it, is a plain visit. Before the scan of Add meter,
    // which is a visit too.
    useLayoutEffect(() => {
        if (linked()) {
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
                    meters.some((m) => m.password_needed) &&
                        'a password is needed',
                ]}
            />
            <Button data-add className="self-start" onClick={add}>
                Add meter
            </Button>
            {meters.length === 0 ? (
                <Empty>
                    {
                        "No meters yet. Add one, and it is found on the shop's network."
                    }
                </Empty>
            ) : (
                <ul className="flex flex-col gap-3">
                    {meters.map((m) => (
                        <MeterRowItem
                            key={m.id}
                            meter={m}
                            machines={machines}
                            power={power}
                            onOpen={() =>
                                setOpen({ id: m.id, password: false })
                            }
                        />
                    ))}
                </ul>
            )}
            {open === 'add' && (
                <AddMeter
                    shopId={shopId}
                    meters={meters}
                    accounts={accounts}
                    machines={machines}
                    supported={supported}
                    networks={networks}
                    power={power}
                    onClose={close}
                />
            )}
            {shown && open !== null && open !== 'add' && (
                <MeterDetails
                    meter={shown}
                    meters={meters}
                    accounts={accounts}
                    machines={machines}
                    power={power}
                    password={open.password}
                    onClose={close}
                />
            )}
        </>
    );
}

Meters.layout = setupLayout('meters');
