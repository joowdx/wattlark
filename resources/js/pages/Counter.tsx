import { Form, useForm, usePage } from '@inertiajs/react';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Heading from '@/components/Heading';
import SaleForm from '@/components/SaleForm';
import SaleList from '@/components/SaleList';
import ShiftSummary from '@/components/ShiftSummary';
import { ShopTime } from '@/components/ShopTime';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import CounterLayout from '@/layouts/CounterLayout';
import { shiftClosings, shifts } from '@/lib/routes';
import type {
    CounterItem,
    CounterMachine,
    OtherShift,
    Sale,
    SharedProps,
    ShiftSummary as Summary,
} from '@/types';

type Props = {
    state: 'closed' | 'other_open' | 'own_open';
    open_shift: Summary | OtherShift | null;
    items: CounterItem[];
    machines: CounterMachine[];
    sales: Sale[];
    submit_key: string;
    recording_stopped: boolean;
};

/** The counter (003 US1): open a shift, ring up sales, count the drawer and close. */
export default function Counter(props: Props) {
    const shop = usePage<SharedProps>().props.currentShop!;

    return (
        <CounterLayout recordingStopped={props.recording_stopped}>
            {props.state === 'closed' && <OpenShift shopId={shop.id} />}
            {props.state === 'other_open' && props.open_shift && (
                <Alert>
                    <AlertDescription>
                        <span>
                            {props.open_shift.attendant} has the open shift
                            since{' '}
                            <ShopTime
                                ms={props.open_shift.opened_ms}
                                tz={shop.time_zone}
                                seconds={false}
                            />
                            . It must be closed before another one opens.
                        </span>
                    </AlertDescription>
                </Alert>
            )}
            {props.state === 'own_open' && props.open_shift && (
                <OwnShift
                    {...props}
                    shift={props.open_shift as Summary}
                    tz={shop.time_zone}
                />
            )}
        </CounterLayout>
    );
}

function OpenShift({ shopId }: { shopId: string }) {
    return (
        <Card className="max-w-md">
            <CardHeader>
                <CardTitle>Open the shift</CardTitle>
                <CardDescription>
                    Count the cash in the drawer before the first sale.
                </CardDescription>
            </CardHeader>
            <CardContent>
                <Form
                    {...shifts.store.form(shopId)}
                    disableWhileProcessing
                    className="flex flex-col gap-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <FormError errors={errors} />
                            <Field
                                id="shift-float"
                                name="float"
                                label="Cash in the drawer"
                                hint="Like 500 or 500.00."
                                inputMode="decimal"
                                autoComplete="off"
                                error={errors.float}
                            />
                            <Button
                                type="submit"
                                className="self-start"
                                disabled={processing}
                                aria-busy={processing || undefined}
                            >
                                {processing ? 'Opening…' : 'Open shift'}
                            </Button>
                        </>
                    )}
                </Form>
            </CardContent>
        </Card>
    );
}

function OwnShift({
    shift,
    tz,
    items,
    machines,
    sales,
    submit_key,
}: Props & { shift: Summary; tz: string }) {
    return (
        <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_22rem]">
            <div className="flex min-w-0 flex-col gap-6">
                <Heading
                    title="New sale"
                    description="Prices come from the price list."
                />
                <SaleForm
                    shiftId={shift.id}
                    items={items}
                    machines={machines}
                    submitKey={submit_key}
                />
                <Heading title="Sales" />
                <SaleList sales={sales} tz={tz} />
            </div>
            <div className="flex flex-col gap-6">
                <ShiftSummary shift={shift} tz={tz} />
                <CloseShift shiftId={shift.id} />
            </div>
        </div>
    );
}

function CloseShift({ shiftId }: { shiftId: string }) {
    const form = useForm({ counted: '' });

    return (
        <Card>
            <CardHeader>
                <CardTitle>Close the shift</CardTitle>
                <CardDescription>
                    Count the cash in the drawer, then close. You are signed out
                    after.
                </CardDescription>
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
