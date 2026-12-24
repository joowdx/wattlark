import { Form, router, usePage } from '@inertiajs/react';
import { SmartphoneIcon } from 'lucide-react';
import { useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import PageHeader from '@/components/PageHeader';
import Row from '@/components/Row';
import SectionHeading from '@/components/SectionHeading';
import SetupTabs from '@/components/SetupTabs';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Collapsible,
    CollapsibleContent,
    CollapsibleTrigger,
} from '@/components/ui/collapsible';
import { PANEL } from '@/lib/look';
import { phoneEnrolments, phones as routes } from '@/lib/routes';
import { cn } from '@/lib/utils';
import type {
    EnrolmentShown,
    Flash,
    MissingRecords,
    PhoneRow,
    SharedProps,
} from '@/types';

/** Groups of four, as the app shows them, so the two screens are easy to compare. */
export function fingerprintGroups(fingerprint: string): string {
    return fingerprint.match(/.{1,4}/g)?.join(' ') ?? '';
}

/** The shop's phones running the attendant app: enrol one with a code, revoke one (010 US7). */
export default function Phones({
    phones,
    fingerprint,
}: {
    phones: PhoneRow[];
    fingerprint: string;
}) {
    const page = usePage<SharedProps>();
    const shopId = page.props.currentShop!.id;
    const enrolment = (page.flash as Flash).enrolment;
    const [adding, setAdding] = useState(false);
    const online = phones.filter((p) => p.online).length;
    const revoked = phones.filter((p) => p.revoked_ms !== null).length;

    return (
        <>
            <PageHeader label="Setup" title="Phones">
                <p>
                    {[
                        phones.length === 1
                            ? '1 phone'
                            : `${phones.length} phones`,
                        online > 0 && `${online} online`,
                        revoked > 0 && `${revoked} revoked`,
                    ]
                        .filter(Boolean)
                        .join(' · ')}
                </p>
                <p className="mt-1 text-sm">
                    Attendants sell from the Wattlark app on these phones. Each
                    phone is enrolled once with a code you show here.
                </p>
            </PageHeader>
            <SetupTabs shopId={shopId} current="phones" />

            {enrolment && (
                <EnrolmentCode
                    enrolment={enrolment}
                    fingerprint={fingerprint}
                />
            )}
            {adding ? (
                <EnrolPhone
                    shopId={shopId}
                    onDone={() => setAdding(false)}
                    onCancel={() => setAdding(false)}
                />
            ) : (
                <Button className="self-start" onClick={() => setAdding(true)}>
                    Enrol a phone
                </Button>
            )}

            <ul className="flex flex-col gap-3 empty:hidden">
                {phones.map((p) => (
                    <PhoneItem key={p.id} phone={p} />
                ))}
            </ul>

            <p className="text-sm text-muted-foreground">
                {'Secure link fingerprint: '}
                <span className="font-mono">
                    {fingerprintGroups(fingerprint)}
                </span>
            </p>
        </>
    );
}

Phones.layout = { title: 'Phones', section: 'setup', tint: '#333333' };

function EnrolPhone({
    shopId,
    onDone,
    onCancel,
}: {
    shopId: string;
    onDone: () => void;
    onCancel: () => void;
}) {
    return (
        <Form
            {...phoneEnrolments.store.form(shopId)}
            onSuccess={onDone}
            disableWhileProcessing
            className={cn(PANEL, 'flex max-w-xl flex-col gap-5')}
        >
            {({ processing, errors }) => (
                <>
                    <SectionHeading>New phone</SectionHeading>
                    <FormError errors={errors} />
                    <Field
                        id="phone-name"
                        name="phone_name"
                        label="Phone name"
                        hint="Shown on every sale made from it, like “Counter phone”."
                        autoComplete="off"
                        error={errors.phone_name}
                    />
                    <div className="flex gap-3">
                        <Button
                            type="submit"
                            disabled={processing}
                            aria-busy={processing || undefined}
                        >
                            {processing ? 'Making a code…' : 'Show a code'}
                        </Button>
                        <Button
                            type="button"
                            variant="outline"
                            onClick={onCancel}
                        >
                            Cancel
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}

function EnrolmentCode({
    enrolment,
    fingerprint,
}: {
    enrolment: EnrolmentShown;
    fingerprint: string;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;

    return (
        <section
            aria-labelledby="enrolment-title"
            className={cn(PANEL, 'flex flex-wrap gap-6')}
        >
            <div
                className="size-60 flex-none rounded-lg bg-white p-2 [&>svg]:size-full"
                role="img"
                aria-label={`QR code to enrol ${enrolment.phone_name}`}
                dangerouslySetInnerHTML={{ __html: enrolment.qr_svg }}
            />
            <div className="min-w-60 flex-1 space-y-3">
                <SectionHeading
                    id="enrolment-title"
                    note="In the Wattlark app, scan this code. Without a camera, type the code and check the fingerprint matches."
                >
                    Enrol {enrolment.phone_name}
                </SectionHeading>
                <p className="font-mono text-3xl font-bold tracking-widest wrap-anywhere">
                    {enrolment.code}
                </p>
                <p className="font-mono text-sm">
                    {fingerprintGroups(fingerprint)}
                </p>
                <p className="text-sm text-muted-foreground">
                    {'Works once, until '}
                    <ShopTime
                        ms={enrolment.expires_ms}
                        tz={tz}
                        seconds={false}
                    />
                    . It is not shown again.
                </p>
            </div>
        </section>
    );
}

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
                    <SmartphoneIcon className="size-8" />
                </span>
            }
            title={
                <span className="flex flex-wrap items-center gap-2">
                    {phone.name}
                    {phone.revoked_ms !== null && (
                        <Badge variant="secondary">Revoked</Badge>
                    )}
                    {phone.app_version !== null && (
                        <Badge variant="outline">App {phone.app_version}</Badge>
                    )}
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
