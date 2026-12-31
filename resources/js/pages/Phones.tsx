import { router, usePage } from '@inertiajs/react';
import { DownloadIcon, TabletSmartphoneIcon } from 'lucide-react';
import { useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Empty from '@/components/Empty';
import EnrolPhone from '@/components/EnrolPhone';
import Row from '@/components/Row';
import SetupHeader from '@/components/SetupHeader';
import { ShopTime } from '@/components/ShopTime';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Collapsible,
    CollapsibleContent,
    CollapsibleTrigger,
} from '@/components/ui/collapsible';
import { counted } from '@/lib/labels';
import { fingerprintGroups } from '@/lib/fingerprint';
import { phones as routes } from '@/lib/routes';
import { setupLayout } from '@/lib/setup';
import type { MissingRecords, PhoneRow, SharedProps } from '@/types';

const ADD = 'Enrol a device';

/** The shop's phones running the attendant app: enrol one with a code, revoke one (010 US7). */
export default function Phones({
    phones,
    fingerprint,
    newest_release,
    server_version,
}: {
    phones: PhoneRow[];
    fingerprint: string;
    newest_release: string | null;
    server_version: string;
}) {
    const shopId = usePage<SharedProps>().props.currentShop!.id;
    const [enrolling, setEnrolling] = useState(false);
    const enrol = () => setEnrolling(true);
    const online = phones.filter((p) => p.online).length;

    return (
        <>
            <SetupHeader
                page="phones"
                shopId={shopId}
                now={[
                    counted(phones.length, 'device'),
                    online > 0 && `${online} online`,
                ]}
            />

            {newest_release !== null && (
                <Alert role="status">
                    <DownloadIcon />
                    <AlertTitle className="line-clamp-none">
                        Wattlark {newest_release} is out. Update the server
                        first, then the devices.
                    </AlertTitle>
                    <AlertDescription>
                        This server has {server_version}.
                    </AlertDescription>
                </Alert>
            )}

            {phones.length === 0 ? (
                <Empty action={{ label: ADD, onClick: enrol }}>
                    There are no devices yet. Enrol each device that sells with
                    the Wattlark app.
                </Empty>
            ) : (
                <>
                    <Button data-add className="self-start" onClick={enrol}>
                        {ADD}
                    </Button>
                    <ul className="flex flex-col gap-3">
                        {phones.map((p) => (
                            <PhoneItem key={p.id} phone={p} />
                        ))}
                    </ul>
                </>
            )}

            <p className="text-sm text-muted-foreground">
                {'Secure link fingerprint: '}
                <span className="font-mono">
                    {fingerprintGroups(fingerprint)}
                </span>
            </p>
            {enrolling && (
                <EnrolPhone
                    shopId={shopId}
                    fingerprint={fingerprint}
                    onClose={() => setEnrolling(false)}
                />
            )}
        </>
    );
}

Phones.layout = setupLayout('phones');

function PhoneItem({ phone }: { phone: PhoneRow }) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const [busy, setBusy] = useState(false);
    const revoke = () =>
        router.delete(routes.destroy.url(phone.id), {
            preserveScroll: true,
            onStart: () => setBusy(true),
            onFinish: () => setBusy(false),
        });

    return (
        <Row
            picture={
                <span
                    aria-hidden="true"
                    className="grid size-16 shrink-0 place-items-center rounded-md bg-[#333]"
                >
                    <TabletSmartphoneIcon className="size-8" />
                </span>
            }
            title={
                <span className="flex flex-wrap items-center gap-2">
                    {phone.name}
                    {phone.revoked_ms !== null && (
                        <Badge variant="secondary">Revoked</Badge>
                    )}
                    {phone.app_name !== null && (
                        <Badge variant="outline">App {phone.app_name}</Badge>
                    )}
                    {phone.update_ready && <Badge>Update ready</Badge>}
                </span>
            }
            actions={
                phone.revoked_ms === null && (
                    <ConfirmButton
                        title={`Revoke ${phone.name}?`}
                        description="Whoever is signed in on it is signed out at once, and it cannot sign in again. To use it again, enrol it with a new code."
                        confirmLabel="Revoke"
                        busyLabel="Revoking…"
                        processing={busy}
                        variant="outline"
                        onConfirm={revoke}
                    >
                        Revoke
                    </ConfirmButton>
                )
            }
        >
            <Contact phone={phone} tz={tz} />
            <p>
                {'Enrolled '}
                <ShopTime ms={phone.enrolled_ms} tz={tz} seconds={false} />
            </p>
            {phone.missing.map((gap) => (
                <MissingLine key={gap.first} gap={gap} tz={tz} />
            ))}
            {phone.uncertain > 0 && (
                <p>
                    {phone.uncertain === 1
                        ? '1 record has a time that is not certain'
                        : `${phone.uncertain} records have a time that is not certain`}
                </p>
            )}
            <TimesOffline stretches={phone.offline} tz={tz} />
        </Row>
    );
}

/** A time without the zone, with its day when that is not today. */
function When({ ms, tz }: { ms: number; tz: string }) {
    const [nowMs] = useState(() => Date.now());

    return (
        <ShopTime
            ms={ms}
            tz={tz}
            seconds={false}
            showZone={false}
            nowMs={nowMs}
        />
    );
}

/** Whether the server hears from it now, and else what still waited on it (013 AS6-1). */
function Contact({ phone, tz }: { phone: PhoneRow; tz: string }) {
    if (phone.online) {
        return <p className="font-semibold text-good">Online</p>;
    }

    if (phone.last_seen_ms === null) {
        return null;
    }

    return (
        <p>
            Last online <When ms={phone.last_seen_ms} tz={tz} />
            {phone.waiting > 0 && ` · ${phone.waiting} waiting`}
        </p>
    );
}

function TimesOffline({
    stretches,
    tz,
}: {
    stretches: PhoneRow['offline'];
    tz: string;
}) {
    if (stretches.length === 0) {
        return null;
    }

    return (
        <Collapsible>
            <CollapsibleTrigger asChild>
                <Button variant="ghost" size="sm" className="-ml-4">
                    Times offline ({stretches.length})
                </Button>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <ul aria-label="Times offline" className="space-y-1">
                    {stretches.map((s) => (
                        <li key={s.from_ms}>
                            <When ms={s.from_ms} tz={tz} /> to{' '}
                            <When ms={s.to_ms} tz={tz} />
                        </li>
                    ))}
                </ul>
            </CollapsibleContent>
        </Collapsible>
    );
}

/** Records that a phone made and that never arrived (013 AS5-6); gone when they still arrive. */
function MissingLine({ gap, tz }: { gap: MissingRecords; tz: string }) {
    const time = (ms: number) => <When ms={ms} tz={tz} />;

    return (
        <p className="text-destructive-foreground">
            {gap.first === gap.last
                ? `Record ${gap.first} is missing, made `
                : `Records ${gap.first} to ${gap.last} are missing, made `}
            {gap.after_ms !== null && <>between {time(gap.after_ms)} and </>}
            {gap.after_ms === null && 'before '}
            {time(gap.before_ms)}.
        </p>
    );
}
