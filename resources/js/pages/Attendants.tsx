import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Initial from '@/components/Initial';
import PageHeader from '@/components/PageHeader';
import Row from '@/components/Row';
import SectionHeading from '@/components/SectionHeading';
import SetupTabs from '@/components/SetupTabs';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { PANEL } from '@/lib/look';
import { attendantPasswords, attendants as routes } from '@/lib/routes';
import { cn } from '@/lib/utils';
import type { Attendant, SharedProps } from '@/types';

/** The shop's attendant accounts: add one, disable or enable it, set a new password (003 US2). */
export default function Attendants({
    attendants,
}: {
    attendants: Attendant[];
}) {
    const shopId = usePage<SharedProps>().props.currentShop!.id;
    const [adding, setAdding] = useState(attendants.length === 0);
    const onShift = attendants.filter((a) => a.open_shift).length;
    const disabled = attendants.filter((a) => !a.enabled).length;

    return (
        <>
            <PageHeader label="Setup" title="Attendants">
                <p>
                    {[
                        attendants.length === 1
                            ? '1 attendant'
                            : `${attendants.length} attendants`,
                        onShift > 0 && `${onShift} with a shift open`,
                        disabled > 0 && `${disabled} disabled`,
                    ]
                        .filter(Boolean)
                        .join(' · ')}
                </p>
                <p className="mt-1 text-sm">
                    Counter staff sign in with these. They see only this shop's
                    counter and their own shifts.
                </p>
            </PageHeader>
            <SetupTabs shopId={shopId} current="attendants" />

            {adding ? (
                <AddAttendant
                    shopId={shopId}
                    onDone={() => setAdding(false)}
                    onCancel={
                        attendants.length > 0
                            ? () => setAdding(false)
                            : undefined
                    }
                />
            ) : (
                <Button className="self-start" onClick={() => setAdding(true)}>
                    Add attendant
                </Button>
            )}

            <ul className="flex flex-col gap-3 empty:hidden">
                {attendants.map((a) => (
                    <AttendantItem key={a.id} attendant={a} />
                ))}
            </ul>
        </>
    );
}

Attendants.layout = { title: 'Attendants', section: 'setup', tint: '#333333' };

function PasswordFields({
    id,
    errors,
}: {
    id: string;
    errors: Record<string, string>;
}) {
    return (
        <>
            <Field
                id={`${id}-password`}
                name="password"
                type="password"
                label="Password"
                hint="At least 10 characters."
                autoComplete="new-password"
                error={errors.password}
            />
            <Field
                id={`${id}-confirm`}
                name="password_confirmation"
                type="password"
                label="Password again"
                autoComplete="new-password"
                error={errors.password_confirmation}
            />
        </>
    );
}

function AddAttendant({
    shopId,
    onDone,
    onCancel,
}: {
    shopId: string;
    onDone: () => void;
    onCancel?: () => void;
}) {
    return (
        <Form
            {...routes.store.form(shopId)}
            onSuccess={onDone}
            resetOnError={['password', 'password_confirmation']}
            disableWhileProcessing
            className={cn(PANEL, 'flex max-w-xl flex-col gap-5')}
        >
            {({ processing, errors }) => (
                <>
                    <SectionHeading>New attendant</SectionHeading>
                    <FormError errors={errors} />
                    <Field
                        id="attendant-username"
                        name="username"
                        label="Username"
                        hint="What they type to sign in."
                        autoComplete="off"
                        autoCapitalize="none"
                        error={errors.username}
                    />
                    <PasswordFields id="attendant" errors={errors} />
                    <div className="flex gap-3">
                        <Button
                            type="submit"
                            disabled={processing}
                            aria-busy={processing || undefined}
                        >
                            {processing ? 'Adding…' : 'Add the attendant'}
                        </Button>
                        {onCancel && (
                            <Button
                                type="button"
                                variant="outline"
                                onClick={onCancel}
                            >
                                Cancel
                            </Button>
                        )}
                    </div>
                </>
            )}
        </Form>
    );
}

function AttendantItem({ attendant }: { attendant: Attendant }) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const [open, setOpen] = useState(false);
    const [busy, setBusy] = useState(false);
    const id = `attendant-${attendant.id}`;
    const setEnabled = (enabled: boolean) =>
        router.patch(
            routes.update.url(attendant.id),
            { enabled: enabled ? '1' : '0' },
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
            },
        );

    return (
        <Row
            id={id}
            picture={
                <Initial
                    name={attendant.username}
                    className="size-16 text-2xl"
                />
            }
            title={
                <span className="flex flex-wrap items-center gap-2">
                    {attendant.username}
                    {!attendant.enabled && (
                        <Badge variant="secondary">Disabled</Badge>
                    )}
                    {attendant.open_shift && (
                        <Badge variant="outline">Shift open</Badge>
                    )}
                </span>
            }
            actions={
                <>
                    <Button
                        variant="outline"
                        aria-expanded={open}
                        aria-controls={`${id}-form`}
                        onClick={() => setOpen(!open)}
                    >
                        {open ? 'Close' : 'New password'}
                    </Button>
                    {attendant.enabled ? (
                        <ConfirmButton
                            title={`Disable ${attendant.username}?`}
                            description={
                                attendant.open_shift
                                    ? 'They are signed out at once and cannot sign in again. Their open shift stays open until you close it.'
                                    : 'They are signed out at once and cannot sign in again until you enable them.'
                            }
                            confirmLabel="Disable"
                            busyLabel="Disabling…"
                            processing={busy}
                            variant="outline"
                            onConfirm={() => setEnabled(false)}
                        >
                            Disable
                        </ConfirmButton>
                    ) : (
                        <Button
                            disabled={busy}
                            aria-busy={busy || undefined}
                            onClick={() => setEnabled(true)}
                        >
                            {busy ? 'Enabling…' : 'Enable'}
                        </Button>
                    )}
                </>
            }
            below={
                open && (
                    <Form
                        id={`${id}-form`}
                        {...attendantPasswords.update.form(attendant.id)}
                        options={{ preserveScroll: true }}
                        resetOnError
                        resetOnSuccess
                        onSuccess={() => setOpen(false)}
                        disableWhileProcessing
                        className="flex max-w-md flex-col gap-5"
                    >
                        {({ errors, processing }) => (
                            <>
                                <FormError errors={errors} />
                                <PasswordFields id={id} errors={errors} />
                                <p className="text-sm text-muted-foreground">
                                    Saving signs {attendant.username} out
                                    everywhere.
                                </p>
                                <Button
                                    type="submit"
                                    className="self-start"
                                    disabled={processing}
                                    aria-busy={processing || undefined}
                                >
                                    {processing
                                        ? 'Saving…'
                                        : 'Save the password'}
                                </Button>
                            </>
                        )}
                    </Form>
                )
            }
        >
            {'Added '}
            <ShopTime ms={attendant.created_ms} tz={tz} seconds={false} />
        </Row>
    );
}
