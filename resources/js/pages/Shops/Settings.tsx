import { Form, Link, usePage } from '@inertiajs/react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Heading from '@/components/Heading';
import Choice from '@/components/Choice';
import SetupNav from '@/components/SetupNav';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/AppLayout';
import { shops } from '@/lib/routes';
import type { SharedProps } from '@/types';

type Old = Partial<Record<'name' | 'time_zone' | 'gap_threshold_s', string>>;

/** The shop's name, time zone and gap threshold; a refused value shows beside its field (AS3-6). */
export default function ShopsSettings({
    time_zones,
    old,
}: {
    time_zones: string[];
    old: Old;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    // A saved change gives new values: a fresh form shows them.
    const key = `${shop.name}|${shop.time_zone}|${shop.gap_threshold_s}`;

    return (
        <AppLayout title="Shop settings" section="setup">
            <SetupNav shopId={shop.id} current="shop" />

            <div className="max-w-2xl space-y-6">
                <Heading
                    title={shop.name}
                    description="Shop settings. Changes are kept in the change history."
                />
                <Form
                    key={key}
                    {...shops.update.form(shop.id)}
                    options={{ preserveScroll: true }}
                    disableWhileProcessing
                    className="flex max-w-md flex-col gap-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <FormError errors={errors} />
                            <Field
                                id="settings-name"
                                name="name"
                                label="Shop name"
                                defaultValue={old.name ?? shop.name}
                                error={errors.name}
                            />
                            <Field
                                id="settings-zone"
                                label="Time zone"
                                hint="Times on every page of this shop are shown in this zone."
                                error={errors.time_zone}
                            >
                                <Choice
                                    id="settings-zone"
                                    searchable
                                    name="time_zone"
                                    defaultValue={
                                        old.time_zone ?? shop.time_zone
                                    }
                                    aria-invalid={
                                        errors.time_zone ? true : undefined
                                    }
                                    aria-describedby="settings-zone-hint"
                                    options={time_zones.map((z) => ({
                                        value: z,
                                        label: z,
                                    }))}
                                />
                            </Field>
                            <Field
                                id="settings-gap"
                                name="gap_threshold_s"
                                label="Gap after (seconds)"
                                hint="A plug silent this long is recorded as a gap. 5 to 300 seconds."
                                inputMode="numeric"
                                defaultValue={
                                    old.gap_threshold_s ??
                                    String(shop.gap_threshold_s)
                                }
                                error={errors.gap_threshold_s}
                            />
                            <Button
                                type="submit"
                                className="self-start"
                                disabled={processing}
                                aria-busy={processing || undefined}
                            >
                                {processing ? 'Saving…' : 'Save the settings'}
                            </Button>
                        </>
                    )}
                </Form>
                <p className="text-sm text-muted-foreground">
                    Another shop?{' '}
                    <Link
                        href={shops.create.url()}
                        className="font-medium text-foreground underline underline-offset-4"
                    >
                        Add a shop
                    </Link>
                </p>
            </div>
        </AppLayout>
    );
}
