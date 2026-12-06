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

type Old = Partial<
    Record<'name' | 'time_zone' | 'gap_threshold_s' | 'currency', string>
>;

const currencyName = new Intl.DisplayNames(undefined, { type: 'currency' });

/** Every ISO 4217 code the browser knows, the shop's own first if the browser lacks it. */
function currencyOptions(current: string) {
    const codes = Intl.supportedValuesOf('currency');

    return (codes.includes(current) ? codes : [current, ...codes]).map(
        (code) => ({
            value: code,
            label: `${code} — ${currencyName.of(code) ?? code}`,
        }),
    );
}

/**
 * The shop's name, time zone, gap threshold and currency; a refused value shows beside its field
 * (005 AS3-6). The currency locks at the shop's first sale (003 research R3).
 */
export default function ShopsSettings({
    time_zones,
    old,
    currency_locked,
}: {
    time_zones: string[];
    old: Old;
    currency_locked: boolean;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    // A saved change gives new values: a fresh form shows them.
    const key = `${shop.name}|${shop.time_zone}|${shop.gap_threshold_s}|${shop.currency}`;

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
                            <Field
                                id="settings-currency"
                                label="Currency"
                                hint={
                                    currency_locked
                                        ? 'Fixed: this shop has sales in it.'
                                        : 'Prices and sales are in this currency. It is fixed once the shop has a sale.'
                                }
                                error={errors.currency}
                            >
                                {currency_locked ? (
                                    <>
                                        <input
                                            type="hidden"
                                            name="currency"
                                            value={shop.currency}
                                        />
                                        <p
                                            id="settings-currency"
                                            className="text-sm font-medium"
                                        >
                                            {shop.currency} —{' '}
                                            {currencyName.of(shop.currency)}
                                        </p>
                                    </>
                                ) : (
                                    <Choice
                                        id="settings-currency"
                                        searchable
                                        name="currency"
                                        defaultValue={
                                            old.currency ?? shop.currency
                                        }
                                        aria-invalid={
                                            errors.currency ? true : undefined
                                        }
                                        aria-describedby="settings-currency-hint"
                                        options={currencyOptions(shop.currency)}
                                    />
                                )}
                            </Field>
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
