import { useForm } from '@inertiajs/react';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import SectionHeading from '@/components/SectionHeading';
import { PANEL } from '@/lib/look';
import { cn } from '@/lib/utils';
import { shiftClosings } from '@/lib/routes';

/** Count the drawer and close a shift (003 AS1-5, AS4-4). */
export default function CloseShift({
    shiftId,
    description,
}: {
    shiftId: string;
    description: string;
}) {
    const form = useForm({ counted: '' });

    return (
        <section
            aria-labelledby="close-shift"
            className={cn(PANEL, 'flex flex-col gap-5')}
        >
            <SectionHeading id="close-shift" note={description}>
                Close the shift
            </SectionHeading>
            <FormError errors={form.errors} />
            <Field
                id="shift-counted"
                label="Cash counted"
                hint="Like 1700 or 1700.00."
                inputMode="decimal"
                autoComplete="off"
                value={form.data.counted}
                onChange={(e) => form.setData('counted', e.target.value)}
                error={form.errors.counted}
            />
            <ConfirmButton
                title="Close the shift?"
                description={`No more sales go into this shift. You counted ${form.data.counted || 'nothing yet'}.`}
                confirmLabel="Close shift"
                busyLabel="Closing…"
                processing={form.processing}
                onConfirm={() =>
                    form.post(shiftClosings.store.url(shiftId), {
                        preserveScroll: true,
                    })
                }
            >
                Close shift
            </ConfirmButton>
        </section>
    );
}
