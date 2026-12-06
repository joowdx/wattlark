import { useForm } from '@inertiajs/react';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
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
        <Card>
            <CardHeader>
                <CardTitle>Close the shift</CardTitle>
                <CardDescription>{description}</CardDescription>
            </CardHeader>
            <CardContent className="flex flex-col gap-6">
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
                    variant="outline"
                    className="self-start"
                    onConfirm={() =>
                        form.post(shiftClosings.store.url(shiftId), {
                            preserveScroll: true,
                        })
                    }
                >
                    Close shift
                </ConfirmButton>
            </CardContent>
        </Card>
    );
}
