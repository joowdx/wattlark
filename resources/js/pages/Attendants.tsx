import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import type { FormErrors } from '@/components/FormError';
import FormOverlay from '@/components/FormOverlay';
import Initial from '@/components/Initial';
import { OverlayForm } from '@/components/OverlayForm';
import PageHeader from '@/components/PageHeader';
import PasswordForm, { PASSWORDS } from '@/components/PasswordForm';
import Row from '@/components/Row';
import SetupTabs from '@/components/SetupTabs';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { FieldDescription } from '@/components/ui/field';
import { attendantPasswords, attendants as routes } from '@/lib/routes';
import type { Attendant, SharedProps } from '@/types';

const ADD = 'Add attendant';

/** The shop's attendant accounts: add one, disable or enable it, set a new password (003 US2). */
export default function Attendants({
    attendants,
}: {
    attendants: Attendant[];
}) {
    const shopId = usePage<SharedProps>().props.currentShop!.id;
    /** The form over the page: for a new attendant, or for this one's password. */
    const [open, setOpen] = useState<'add' | Attendant | null>(null);
    const add = () => setOpen('add');
    const close = () => setOpen(null);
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

            {attendants.length === 0 ? (
                <Empty action={{ label: ADD, onClick: add }}>
                    There are no attendants yet. Add one for each person who
                    sells at the counter.
                </Empty>
            ) : (
                <>
                    <Button data-add className="self-start" onClick={add}>
                        {ADD}
                    </Button>
                    <ul className="flex flex-col gap-3">
                        {attendants.map((a) => (
                            <AttendantItem
                                key={a.id}
                                attendant={a}
                                onNewPassword={() => setOpen(a)}
                            />
                        ))}
                    </ul>
                </>
            )}
            {open === 'add' && <AddAttendant shopId={shopId} onClose={close} />}
            {open !== null && open !== 'add' && (
                <NewPassword attendant={open} onClose={close} />
            )}
        </>
    );
}

Attendants.layout = { title: 'Attendants', section: 'setup', tint: '#333333' };

function PasswordFields({ id, errors }: { id: string; errors: FormErrors }) {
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
    onClose,
}: {
    shopId: string;
    onClose: () => void;
}) {
    return (
        <FormOverlay title={ADD} onClose={onClose}>
            <OverlayForm
                form={routes.store.form(shopId)}
                save="Add the attendant"
                saving="Adding…"
                passwords={PASSWORDS}
            >
                {({ errors }) => (
                    <>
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
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}

function NewPassword({
    attendant,
    onClose,
}: {
    attendant: Attendant;
    onClose: () => void;
}) {
    return (
        <PasswordForm
            username={attendant.username}
            form={attendantPasswords.update.form(attendant.id)}
            onClose={onClose}
        >
            {({ errors }) => (
                <>
                    <PasswordFields
                        id={`attendant-${attendant.id}`}
                        errors={errors}
                    />
                    <FieldDescription>
                        Saving signs {attendant.username} out everywhere.
                    </FieldDescription>
                </>
            )}
        </PasswordForm>
    );
}

function AttendantItem({
    attendant,
    onNewPassword,
}: {
    attendant: Attendant;
    onNewPassword: () => void;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const [busy, setBusy] = useState(false);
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
            id={`attendant-${attendant.id}`}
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
                    <Button variant="outline" onClick={onNewPassword}>
                        New password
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
        >
            {'Added '}
            <ShopTime ms={attendant.created_ms} tz={tz} seconds={false} />
        </Row>
    );
}
