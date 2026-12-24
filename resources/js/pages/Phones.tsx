import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Heading from '@/components/Heading';
import SetupNav from '@/components/SetupNav';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/AppLayout';
import { phoneEnrolments, phones as routes } from '@/lib/routes';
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

    return (
        <AppLayout title="Phones" section="setup">
            <SetupNav shopId={shopId} current="phones" />

            <div className="max-w-2xl space-y-4">
                <Heading
                    title="Phones"
                    description="Attendants sell from the Wattlark app on these phones. Each phone is enrolled once with a code you show here."
                />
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
                    <Button onClick={() => setAdding(true)}>
                        Enrol a phone
                    </Button>
                )}
                <p className="text-sm text-muted-foreground">
                    {'Secure link fingerprint: '}
                    <span className="font-mono">
                        {fingerprintGroups(fingerprint)}
                    </span>
                </p>
            </div>

            <ul className="max-w-2xl divide-y overflow-hidden rounded-xl border bg-card shadow-xs empty:hidden">
                {phones.map((p) => (
                    <PhoneItem key={p.id} phone={p} />
                ))}
            </ul>
        </AppLayout>
    );
}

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
            className="flex max-w-md flex-col gap-6 rounded-xl border p-4"
        >
            {({ processing, errors }) => (
                <>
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
            className="flex flex-wrap gap-6 rounded-xl border bg-card p-4"
        >
            <div
                className="size-60 flex-none rounded-lg bg-white p-2 [&>svg]:size-full"
                role="img"
                aria-label={`QR code to enrol ${enrolment.phone_name}`}
                dangerouslySetInnerHTML={{ __html: enrolment.qr_svg }}
            />
            <div className="min-w-0 space-y-3">
                <h2 id="enrolment-title" className="font-medium">
                    Enrol {enrolment.phone_name}
                </h2>
                <p className="text-sm text-muted-foreground">
                    In the Wattlark app, scan this code. Without a camera, type
                    the code and check the fingerprint matches.
                </p>
                <p className="font-mono text-2xl tracking-widest">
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
        <li className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
            <div className="min-w-0 space-y-1">
                <div className="flex items-center gap-2">
                    <h2 className="truncate text-sm font-medium">
                        {phone.name}
                    </h2>
                    {phone.revoked_ms !== null && (
                        <Badge variant="secondary">Revoked</Badge>
                    )}
                    {phone.app_version !== null && (
                        <Badge variant="outline">App {phone.app_version}</Badge>
                    )}
                </div>
                <div className="text-sm text-muted-foreground">
                    {'Enrolled '}
                    <ShopTime ms={phone.enrolled_ms} tz={tz} seconds={false} />
                    {phone.last_seen_ms !== null && (
                        <>
                            {' · last seen '}
                            <ShopTime
                                ms={phone.last_seen_ms}
                                tz={tz}
                                seconds={false}
                            />
                        </>
                    )}
                </div>
                {phone.missing.map((gap) => (
                    <MissingLine key={gap.first} gap={gap} tz={tz} />
                ))}
            </div>
            {phone.revoked_ms === null && (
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
            )}
        </li>
    );
}

/** Records that a phone made and that never arrived (013 AS5-6); gone when they still arrive. */
function MissingLine({ gap, tz }: { gap: MissingRecords; tz: string }) {
    const [nowMs] = useState(() => Date.now());
    const time = (ms: number) => (
        <ShopTime
            ms={ms}
            tz={tz}
            seconds={false}
            showZone={false}
            nowMs={nowMs}
        />
    );

    return (
        <p className="text-sm text-destructive-foreground">
            {gap.first === gap.last
                ? `Record ${gap.first} is missing, made `
                : `Records ${gap.first} to ${gap.last} are missing, made `}
            {gap.after_ms !== null && <>between {time(gap.after_ms)} and </>}
            {gap.after_ms === null && 'before '}
            {time(gap.before_ms)}.
        </p>
    );
}
