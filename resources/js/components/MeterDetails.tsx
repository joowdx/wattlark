import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import FormError from '@/components/FormError';
import type { FormErrors } from '@/components/FormError';
import FormOverlay from '@/components/FormOverlay';
import GapBadge from '@/components/GapBadge';
import { ChannelPart } from '@/components/MeterChannels';
import MeterPassword, { passwordTitle } from '@/components/MeterPassword';
import { OverlayBody, OverlayDone } from '@/components/OverlayForm';
import { Button } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import type { PowerNow } from '@/hooks/usePowerNow';
import { counted } from '@/lib/labels';
import { modelText, namesOn, namesText } from '@/lib/meters';
import { meterEnablements } from '@/lib/routes';
import { shortDateText } from '@/lib/time';
import type { Account, Machine, MeterRow, SharedProps } from '@/types';

/** Everything about one meter, over the page; a new password takes its place until it is saved. */
export default function MeterDetails({
    meter,
    meters,
    accounts,
    machines,
    power,
    password,
    onClose,
}: {
    meter: MeterRow;
    meters: MeterRow[];
    accounts: Account[];
    machines: Machine[];
    power: PowerNow;
    /** Opens with New password, where the meter can have one. */
    password: boolean;
    onClose: () => void;
}) {
    const [renewing, setRenewing] = useState(
        password && meter.sign_in !== 'none',
    );
    /** Back from New password, whose button gets the focus again. */
    const [back, setBack] = useState(false);
    const account = accounts.find((a) => a.id === meter.account_id);

    return (
        <FormOverlay
            title={renewing ? passwordTitle(meter, account) : modelText(meter)}
            onClose={onClose}
        >
            {renewing ? (
                <MeterPassword
                    meter={meter}
                    account={account}
                    meters={meters}
                    machines={machines}
                    onDone={() => {
                        setRenewing(false);
                        setBack(true);
                    }}
                />
            ) : (
                <>
                    <OverlayBody>
                        <div>
                            <GapBadge state={meter.state} word={meter.word} />
                        </div>
                        {meter.channels.map((channel) => (
                            <ChannelPart
                                key={channel.id}
                                channel={channel}
                                meter={meter}
                                meters={meters}
                                machines={machines}
                                power={power}
                            />
                        ))}
                        <Separator />
                        <dl className="grid gap-3 text-sm">
                            <Detail name="IP address">
                                {meter.ip ?? 'Not known'}
                            </Detail>
                            <Detail name="MAC address">{meter.mac}</Detail>
                            <Detail name="Sign-in">
                                <SignIn
                                    meter={meter}
                                    account={account}
                                    meters={meters}
                                />
                            </Detail>
                        </dl>
                        {meter.sign_in !== 'none' && (
                            <Button
                                autoFocus={back}
                                variant={
                                    meter.password_needed
                                        ? 'default'
                                        : 'outline'
                                }
                                className="self-start"
                                onClick={() => setRenewing(true)}
                            >
                                New password
                            </Button>
                        )}
                        <Separator />
                        <Enablement meter={meter} machines={machines} />
                    </OverlayBody>
                    <OverlayDone />
                </>
            )}
        </FormOverlay>
    );
}

function Detail({
    name,
    children,
}: {
    name: string;
    children: React.ReactNode;
}) {
    return (
        <div>
            <dt className="text-muted-foreground">{name}</dt>
            <dd className="font-medium wrap-anywhere tabular-nums">
                {children}
            </dd>
        </div>
    );
}

/** What the meter is opened with (022 data-model.md "Of a sign-in"). */
function SignIn({
    meter,
    account,
    meters,
}: {
    meter: MeterRow;
    account?: Account;
    meters: MeterRow[];
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;

    if (meter.sign_in === 'none') {
        return 'No sign-in needed';
    }

    if (meter.open) {
        return `No password set. Anyone on this network can ${meter.has_switch ? 'switch this meter' : 'change its settings'}.`;
    }

    const password =
        meter.password_needed || meter.password_set_ms === null
            ? 'A password is needed'
            : `Password set on ${shortDateText(meter.password_set_ms, tz)}`;

    if (!account) {
        return password;
    }

    const others = meters.filter(
        (m) => m.id !== meter.id && m.account_id === account.id,
    );

    return (
        <>
            <span className="block">
                {account.username} · {account.maker}
            </span>
            <span className="block">{password}</span>
            <span className="block">
                {others.length === 0
                    ? 'No other meter uses it'
                    : `${counted(others.length, 'other meter')} ${others.length === 1 ? 'uses' : 'use'} it`}
            </span>
        </>
    );
}

function Enablement({
    meter,
    machines,
}: {
    meter: MeterRow;
    machines: Machine[];
}) {
    // Which of the two: the other one takes its place before the request is over.
    const [busy, setBusy] = useState<'enable' | 'disable' | null>(null);
    const [refused, setRefused] = useState<FormErrors>({});
    const names = namesOn([meter], machines);
    const send = (what: 'enable' | 'disable') =>
        router.post(
            (what === 'enable'
                ? meterEnablements.store
                : meterEnablements.destroy
            ).url(meter.id),
            {},
            {
                preserveScroll: true,
                onStart: () => {
                    setBusy(what);
                    setRefused({});
                },
                onError: setRefused,
                onFinish: () => setBusy(null),
            },
        );

    return (
        <div className="flex flex-col items-start gap-4">
            {meter.enabled ? (
                <ConfirmButton
                    title="Stop reading this meter?"
                    description={
                        names.length > 0
                            ? `${namesText(names)} will not be counted until you enable it again.`
                            : 'It will not be read until you enable it again.'
                    }
                    confirmLabel="Disable"
                    busyLabel="Disabling…"
                    processing={busy === 'disable'}
                    onConfirm={() => send('disable')}
                    variant="outline"
                >
                    Disable
                </ConfirmButton>
            ) : (
                <Button
                    variant="outline"
                    disabled={busy === 'enable'}
                    aria-busy={busy === 'enable' || undefined}
                    onClick={() => send('enable')}
                >
                    {busy === 'enable' ? 'Enabling…' : 'Enable'}
                </Button>
            )}
            <FormError errors={refused} />
        </div>
    );
}
