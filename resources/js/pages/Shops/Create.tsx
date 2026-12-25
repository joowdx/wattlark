import { Form, usePage } from '@inertiajs/react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import PageHeader from '@/components/PageHeader';
import Choice from '@/components/Choice';
import { Button } from '@/components/ui/button';
import AuthLayout from '@/layouts/AuthLayout';
import { PANEL } from '@/lib/look';
import { shops as shopRoutes } from '@/lib/routes';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

/** Add a shop (005 AS1-3): its name and the time zone its times are shown in. */
export default function ShopsCreate({ time_zones }: { time_zones: string[] }) {
    const { shops } = usePage<SharedProps>().props;
    const guess = Intl.DateTimeFormat().resolvedOptions().timeZone;
    const initial = time_zones.includes(guess) ? guess : 'UTC';

    // The first shop is part of getting started; later ones are added from inside the app.
    const first = shops.length === 0;

    const form = (
        <Form
            {...shopRoutes.store.form()}
            disableWhileProcessing
            className={cn(
                'grid grid-cols-1 gap-5',
                !first && [PANEL, 'min-[821px]:grid-cols-2'],
            )}
        >
            {({ errors, processing }) => (
                <>
                    <FormError errors={errors} className="col-span-full" />
                    <Field
                        id="shop-name"
                        name="name"
                        label="Shop name"
                        error={errors.name}
                    />
                    <Field
                        id="shop-zone"
                        label="Time zone"
                        hint="Times on every page of this shop are shown in this zone."
                        error={errors.time_zone}
                    >
                        <Choice
                            id="shop-zone"
                            searchable
                            name="time_zone"
                            defaultValue={initial}
                            aria-invalid={errors.time_zone ? true : undefined}
                            aria-describedby="shop-zone-hint"
                            options={time_zones.map((z) => ({
                                value: z,
                                label: z,
                            }))}
                        />
                    </Field>
                    <Button
                        type="submit"
                        className="col-span-full justify-self-start"
                        disabled={processing}
                        aria-busy={processing || undefined}
                    >
                        {processing ? 'Adding…' : 'Add the shop'}
                    </Button>
                </>
            )}
        </Form>
    );

    if (first) {
        return (
            <AuthLayout
                title="Add your first shop"
                description="Meters, machines and accounts all belong to a shop."
            >
                {form}
            </AuthLayout>
        );
    }

    return (
        <>
            <PageHeader label="Setup" title="Add a shop">
                Meters, machines and accounts all belong to a shop.
            </PageHeader>
            {form}
        </>
    );
}

ShopsCreate.layout = { title: 'Add a shop', section: 'setup', tint: '#333333' };
