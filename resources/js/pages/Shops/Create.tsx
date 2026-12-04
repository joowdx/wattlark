import { Form, usePage } from '@inertiajs/react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Heading from '@/components/Heading';
import NativeSelect from '@/components/NativeSelect';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/AppLayout';
import AuthLayout from '@/layouts/AuthLayout';
import { store } from '@/actions/App/Http/Controllers/Web/ShopsController';
import type { SharedProps } from '@/types';

/** Add a shop (005 AS1-3): its name and the time zone its times are shown in. */
export default function ShopsCreate({ time_zones }: { time_zones: string[] }) {
    const { shops } = usePage<SharedProps>().props;
    const guess = Intl.DateTimeFormat().resolvedOptions().timeZone;
    const initial = time_zones.includes(guess) ? guess : 'UTC';

    const form = (
        <Form
            {...store.form()}
            disableWhileProcessing
            className="flex max-w-md flex-col gap-6"
        >
            {({ errors, processing }) => (
                <>
                    <FormError errors={errors} />
                    <Field
                        id="shop-name"
                        name="name"
                        label="Shop name"
                        required
                        maxLength={64}
                        error={errors.name}
                    />
                    <Field
                        id="shop-zone"
                        label="Time zone"
                        hint="Times on every page of this shop are shown in this zone."
                        error={errors.time_zone}
                    >
                        <NativeSelect
                            id="shop-zone"
                            name="time_zone"
                            defaultValue={initial}
                            aria-invalid={errors.time_zone ? true : undefined}
                            aria-describedby="shop-zone-hint"
                        >
                            {time_zones.map((z) => (
                                <option key={z} value={z}>
                                    {z}
                                </option>
                            ))}
                        </NativeSelect>
                    </Field>
                    <Button
                        type="submit"
                        className="self-start"
                        disabled={processing}
                        aria-busy={processing || undefined}
                    >
                        {processing ? 'Adding…' : 'Add the shop'}
                    </Button>
                </>
            )}
        </Form>
    );

    // The first shop is part of getting started; later ones are added from inside the app.
    if (shops.length === 0) {
        return (
            <AuthLayout
                title="Add your first shop"
                description="Plugs, machines and accounts all belong to a shop."
            >
                {form}
            </AuthLayout>
        );
    }

    return (
        <AppLayout title="Add a shop" section="setup">
            <div className="max-w-2xl space-y-6">
                <Heading
                    title="Add a shop"
                    description="Plugs, machines and accounts all belong to a shop."
                />
                {form}
            </div>
        </AppLayout>
    );
}
