import { useEffect, useState } from 'react';
import FormError from '@/components/FormError';
import FormOverlay from '@/components/FormOverlay';
import FoundMeters from '@/components/FoundMeters';
import MeterAddress from '@/components/MeterAddress';
import MeterChannels from '@/components/MeterChannels';
import MeterSignIn from '@/components/MeterSignIn';
import { OverlayBody, OverlayDone } from '@/components/OverlayForm';
import OtherNetworks from '@/components/OtherNetworks';
import SupportedMeters from '@/components/SupportedMeters';
import { Alert, AlertTitle } from '@/components/ui/alert';
import { useMeterScan } from '@/hooks/useMeterScan';
import type { MeterScan } from '@/hooks/useMeterScan';
import type { PowerNow } from '@/hooks/usePowerNow';
import { useStay } from '@/hooks/useStay';
import { modelText } from '@/lib/meters';
import type {
    Account,
    FoundMeter,
    Machine,
    MeterRow,
    SupportedMeter,
} from '@/types';

/**
 * Adds meters, over the page: it looks for them at once, asks what the chosen one needs, and which
 * machine is on which channel when it has several (022 US2, AS4-1).
 */
export default function AddMeter({
    shopId,
    meters,
    accounts,
    machines,
    supported,
    networks,
    power,
    onClose,
}: {
    shopId: string;
    meters: MeterRow[];
    accounts: Account[];
    machines: Machine[];
    supported: SupportedMeter[];
    networks: string[];
    power: PowerNow;
    onClose: () => void;
}) {
    const scan = useMeterScan(shopId);
    const [address, setAddress] = useState('');
    const [chosen, setChosen] = useState<FoundMeter>();
    const [added, setAdded] = useState<string>();
    /** The meter that has the focus when the list comes back. */
    const [last, setLast] = useState<{ mac: string }>();
    // It is among the shop's meters as soon as the page has it.
    const several = meters.find(
        (m) => m.mac === added && m.channels.length > 1,
    );
    const step = chosen ? 'sign-in' : several ? 'channels' : 'list';
    const toList = () => {
        setChosen(undefined);
        setAdded(undefined);
    };

    useEffect(() => {
        if (step !== 'list') {
            focusFirst();
        }
    }, [step]);

    const title = chosen
        ? modelText(chosen)
        : several
          ? 'Which machine is on which channel?'
          : 'Add meter';

    return (
        <FormOverlay title={title} onClose={onClose}>
            {chosen ? (
                <MeterSignIn
                    shopId={shopId}
                    found={chosen}
                    accounts={accounts.filter((a) => a.maker === chosen.maker)}
                    meters={meters}
                    machines={machines}
                    onAdded={() => {
                        setAdded(chosen.mac);
                        setChosen(undefined);
                    }}
                    onBack={toList}
                />
            ) : several ? (
                <MeterChannels
                    meter={several}
                    meters={meters}
                    machines={machines}
                    power={power}
                    onDone={toList}
                />
            ) : (
                <Looking
                    shopId={shopId}
                    scan={scan}
                    address={address}
                    onAddress={setAddress}
                    focus={last}
                    meters={meters}
                    machines={machines}
                    supported={supported}
                    networks={networks}
                    onAdd={(meter) => {
                        scan.forget();
                        setChosen(meter);
                        setLast({ mac: meter.mac });
                    }}
                    onLook={() => setLast(undefined)}
                />
            )}
        </FormOverlay>
    );
}

/** A step takes the place of the one that had the focus. */
function focusFirst() {
    const control =
        document.querySelector<HTMLElement>(
            '[data-overlay-body] :is(input:not([type=hidden]), button)',
        ) ??
        document
            .querySelector('[data-overlay-body]')
            ?.closest('form')
            ?.querySelector<HTMLElement>('button');
    control?.focus();
}

/** The first part: what is on the network, and the ways to a meter that is not in the list. */
function Looking({
    shopId,
    scan: { found, looking, errors, trouble, unreadable, at, look },
    address,
    onAddress,
    focus,
    meters,
    machines,
    supported,
    networks,
    onAdd,
    onLook,
}: {
    shopId: string;
    scan: MeterScan;
    /** The address typed, which stays when the owner comes back. */
    address: string;
    onAddress: (ip: string) => void;
    focus?: { mac: string };
    meters: MeterRow[];
    machines: Machine[];
    supported: SupportedMeter[];
    networks: string[];
    onAdd: (meter: FoundMeter) => void;
    onLook: () => void;
}) {
    const [listed, setListed] = useState(false);
    const [opened, setOpened] = useState(unreadable);
    useStay(looking !== null);
    const lookFor = (ip?: string) => {
        onLook();
        look(ip);
    };

    // What does not work opens the list of what does; the owner may close it again.
    if (unreadable !== opened) {
        setOpened(unreadable);
        setListed(listed || unreadable);
    }

    return (
        <>
            <OverlayBody>
                <FoundMeters
                    shopId={shopId}
                    found={found}
                    looking={looking === 'network'}
                    busy={looking !== null}
                    focus={focus ?? at}
                    meters={meters}
                    machines={machines}
                    onAdd={onAdd}
                    onAgain={() => lookFor()}
                />
                {trouble && (
                    <Alert variant="destructive">
                        <AlertTitle>{trouble}</AlertTitle>
                    </Alert>
                )}
                <FormError errors={errors} />
                <MeterAddress
                    ip={address}
                    onType={onAddress}
                    error={errors.ip}
                    looking={looking === 'address'}
                    disabled={looking !== null}
                    onFind={lookFor}
                />
                <OtherNetworks
                    shopId={shopId}
                    networks={networks}
                    disabled={looking !== null}
                    onAdded={() => lookFor()}
                />
                <SupportedMeters
                    meters={supported}
                    open={listed}
                    onOpenChange={setListed}
                />
            </OverlayBody>
            <OverlayDone />
        </>
    );
}
