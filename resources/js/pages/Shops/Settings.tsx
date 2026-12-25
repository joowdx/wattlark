import { Form, Link, usePage } from '@inertiajs/react';
import { LockIcon } from 'lucide-react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Choice from '@/components/Choice';
import IconField, { useIconDraft } from '@/components/IconField';
import type { PictureLimit } from '@/lib/linePhotos';
import SetupHeader from '@/components/SetupHeader';
import { Button } from '@/components/ui/button';
import { FieldDescription } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { PANEL } from '@/lib/look';
import { shops } from '@/lib/routes';
import { setupLayout } from '@/lib/setup';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

type Old = Partial<
    Record<'name' | 'time_zone' | 'gap_threshold_s' | 'currency', string>
>;

const currencyName = new Intl.DisplayNames(undefined, { type: 'currency' });

const currencyLabel = (code: string) =>
    `${code} — ${currencyName.of(code) ?? code}`;

/** Every ISO 4217 code the browser knows, the shop's own first if the browser lacks it. */
function currencyOptions(current: string) {
    const codes = Intl.supportedValuesOf('currency');

    return (codes.includes(current) ? codes : [current, ...codes]).map(
        (code) => ({ value: code, label: currencyLabel(code) }),
    );
}

/** The dropdown's box, as easy to read, with a lock where its arrow was: nothing to open here. */
function FixedCurrency({ code }: { code: string }) {
    return (
        <div className="relative">
            <Input
                id="settings-currency"
                readOnly
                value={currencyLabel(code)}
                aria-describedby="settings-currency-hint"
                className="cursor-default pr-10 hover:border-field-border"
            />
            <LockIcon
                aria-hidden="true"
                className="pointer-events-none absolute top-1/2 right-3.5 size-4 -translate-y-1/2 text-muted-foreground"
            />
            <input type="hidden" name="currency" value={code} />
        </div>
    );
}

/**
 * The shop's icon (020 US1), name, time zone, gap threshold and currency; a refused value shows
 * beside its field (005 AS3-6). The currency locks at the shop's first sale (003 research R3).
 */
export default function ShopsSettings({
    time_zones,
    old,
    currency_locked,
    icon_limit,
}: {
    time_zones: string[];
    old: Old;
    currency_locked: boolean;
    icon_limit: PictureLimit;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    const icon = useIconDraft(shop.icon);
    // A saved change gives new values: a fresh form shows them.
    const key = `${shop.name}|${shop.time_zone}|${shop.gap_threshold_s}|${shop.currency}|${shop.icon?.url}|${shop.icon?.background}`;

    return (
        <>
            <SetupHeader
                page="shop"
                shopId={shop.id}
                now={[shop.name, shop.currency]}
            />
            <Form
                key={key}
                {...shops.update.form(shop.id)}
                options={{ preserveScroll: true }}
                transform={(data) => ({ ...data, ...icon.fields })}
                onSuccess={icon.reset}
                disableWhileProcessing
                className={cn(
                    PANEL,
                    'grid grid-cols-1 gap-5 min-[821px]:grid-cols-2',
                )}
            >
                {({ errors, processing, setError, clearErrors }) => (
                    <>
                        <FormError errors={errors} className="col-span-full" />
                        <IconField
                            draft={icon}
                            limit={icon_limit}
                            error={errors.icon}
                            onError={(message) =>
                                message
                                    ? setError('icon', message)
                                    : clearErrors('icon')
                            }
                        />
                        <Field
                            id="settings-name"
                            name="name"
                            label="Shop name"
                            hint="Shown on every page of this shop and on the payment card."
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
                                defaultValue={old.time_zone ?? shop.time_zone}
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
                            hint="A meter silent this long is recorded as a gap. 5 to 300 seconds."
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
                                <FixedCurrency code={shop.currency} />
                            ) : (
                                <Choice
                                    id="settings-currency"
                                    searchable
                                    name="currency"
                                    defaultValue={old.currency ?? shop.currency}
                                    aria-invalid={
                                        errors.currency ? true : undefined
                                    }
                                    aria-describedby="settings-currency-hint"
                                    options={currencyOptions(shop.currency)}
                                />
                            )}
                        </Field>
                        <div className="col-span-full flex flex-wrap items-center gap-x-4 gap-y-2">
                            <Button
                                type="submit"
                                disabled={processing}
                                aria-busy={processing || undefined}
                            >
                                {processing ? 'Saving…' : 'Save the settings'}
                            </Button>
                            <FieldDescription>
                                Changes are kept in the change history.
                            </FieldDescription>
                        </div>
                    </>
                )}
            </Form>
            <p className="text-muted-foreground">
                Another shop?{' '}
                <Link
                    href={shops.create.url()}
                    className="inline-flex min-h-11 items-center font-semibold text-foreground underline underline-offset-4"
                >
                    Add a shop
                </Link>
            </p>
        </>
    );
}

ShopsSettings.layout = setupLayout('shop');
