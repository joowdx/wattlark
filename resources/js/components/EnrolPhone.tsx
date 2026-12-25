import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import {
    OverlayBody,
    OverlayDone,
    OverlayForm,
} from '@/components/OverlayForm';
import { ShopTime } from '@/components/ShopTime';
import { FieldDescription } from '@/components/ui/field';
import { fingerprintGroups } from '@/lib/fingerprint';
import { phoneEnrolments } from '@/lib/routes';
import type { EnrolmentShown, Flash, SharedProps } from '@/types';

/**
 * Enrols a phone, over the page: its name, then the code. The code is shown once, so only its
 * buttons close it (016 AS4-4).
 */
export default function EnrolPhone({
    shopId,
    fingerprint,
    onClose,
}: {
    shopId: string;
    fingerprint: string;
    onClose: () => void;
}) {
    const [enrolment, setEnrolment] = useState<EnrolmentShown>();

    return (
        <FormOverlay
            title={
                enrolment ? `Enrol ${enrolment.phone_name}` : 'Enrol a device'
            }
            dismissable={!enrolment}
            onClose={onClose}
        >
            {enrolment ? (
                <>
                    <OverlayBody>
                        <Code enrolment={enrolment} fingerprint={fingerprint} />
                    </OverlayBody>
                    <OverlayDone />
                </>
            ) : (
                <OverlayForm
                    form={phoneEnrolments.store.form(shopId)}
                    save="Show a code"
                    saving="Making a code…"
                    onSaved={({ flash }) =>
                        setEnrolment((flash as Flash).enrolment)
                    }
                >
                    {({ errors }) => (
                        <Field
                            id="phone-name"
                            name="phone_name"
                            label="Device name"
                            hint="Shown on every sale made from it, like “Counter tablet”. Each device is enrolled once with a code you show here."
                            autoComplete="off"
                            error={errors.phone_name}
                        />
                    )}
                </OverlayForm>
            )}
        </FormOverlay>
    );
}

function Code({
    enrolment,
    fingerprint,
}: {
    enrolment: EnrolmentShown;
    fingerprint: string;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;

    return (
        <>
            <FieldDescription>
                In the Wattlark app, scan this code. Without a camera, type the
                code and check the fingerprint matches.
            </FieldDescription>
            <div className="flex flex-wrap items-center gap-6">
                <div
                    className="size-72 flex-none overflow-hidden rounded-lg bg-white [&>svg]:size-full"
                    role="img"
                    aria-label={`QR code to enrol ${enrolment.phone_name}`}
                    dangerouslySetInnerHTML={{ __html: enrolment.qr_svg }}
                />
                <div className="flex min-w-60 flex-1 flex-col gap-3">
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
            </div>
        </>
    );
}
