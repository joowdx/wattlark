import { Form, Link, usePage } from '@inertiajs/react';
import FormError from '@/components/FormError';
import Heading from '@/components/Heading';
import ScanForm from '@/components/ScanForm';
import SetupNav from '@/components/SetupNav';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';
import { MachineSelect } from '@/pages/Plugs';
import {
    index,
    store,
} from '@/actions/App/Http/Controllers/Web/PlugsController';
import type { Account, FormErrors, Machine, SharedProps } from '@/types';

type Found = {
    mac: string;
    ip: string;
    model: string;
    driver: string | null;
    registered_device_id: number | null;
    machine_name: string | null;
};

type Result = {
    at_ms: number;
    account_id: number;
    target: string | null;
    found: Found[];
};

/** What the last scan found, each plug ready to add (005 AS1-6 to AS1-8). */
export default function Scan({
    result,
    accounts,
    machines,
}: {
    result: Result;
    accounts: Account[];
    machines: Machine[];
}) {
    const { currentShop, errors } = usePage<
        SharedProps & { errors: FormErrors }
    >().props;
    const shop = currentShop!;
    const fresh = result.found.filter((f) => f.registered_device_id === null);

    return (
        <AppLayout title="Scan results" section="setup">
            <SetupNav shopId={shop.id} current="plugs" />

            <div className="max-w-2xl space-y-6">
                <Heading
                    title="Scan results"
                    description={
                        <span role="status">
                            {result.target ?? 'Whole network'} at{' '}
                            <ShopTime ms={result.at_ms} tz={shop.time_zone} />:{' '}
                            {result.found.length === 1
                                ? '1 plug found'
                                : `${result.found.length} plugs found`}
                            .
                        </span>
                    }
                />
                <FormError errors={errors} />

                {result.found.length === 0 ? (
                    <div className="space-y-6">
                        <div className="rounded-xl border border-dashed p-6">
                            <p className="text-sm font-medium">
                                No plugs found.
                            </p>
                            <p className="mt-1 text-sm text-muted-foreground">
                                A plug on another subnet does not hear a
                                whole-network scan. Scan it by its IP address,
                                shown in the router or the Tapo app.
                            </p>
                        </div>
                        <ScanForm shopId={shop.id} accounts={accounts} />
                    </div>
                ) : (
                    <>
                        <Card className="py-0">
                            <CardContent className="px-0">
                                <ul className="divide-y">
                                    {result.found.map((f) => (
                                        <FoundItem
                                            key={f.mac}
                                            found={f}
                                            shopId={shop.id}
                                            accountId={result.account_id}
                                            machines={machines}
                                            errors={errors}
                                        />
                                    ))}
                                </ul>
                            </CardContent>
                        </Card>
                        <Separator />
                        <div className="space-y-4">
                            <p className="text-sm text-muted-foreground">
                                {fresh.length === 0
                                    ? 'Every plug found is registered. '
                                    : ''}
                                Missing a plug? Scan it by its IP address.
                            </p>
                            <ScanForm shopId={shop.id} accounts={accounts} />
                            <Link
                                href={index.url(shop.id)}
                                className="inline-flex min-h-11 items-center text-sm underline underline-offset-4"
                            >
                                Back to plugs
                            </Link>
                        </div>
                    </>
                )}
            </div>
        </AppLayout>
    );
}

function FoundItem({
    found,
    shopId,
    accountId,
    machines,
    errors,
}: {
    found: Found;
    shopId: number;
    accountId: number;
    machines: Machine[];
    errors: FormErrors;
}) {
    const meta = [found.model, found.ip, found.mac].join(' · ');

    if (found.registered_device_id !== null) {
        return (
            <li
                data-mac={found.mac}
                className="flex items-center justify-between gap-3 px-4 py-3"
            >
                <div className="min-w-0 space-y-1">
                    <div className="text-sm font-medium">
                        {found.machine_name ?? 'Not assigned'}
                    </div>
                    <div className="text-sm break-all text-muted-foreground tabular-nums">
                        {meta}
                    </div>
                </div>
                <Badge variant="secondary">Registered</Badge>
            </li>
        );
    }

    return (
        <li data-mac={found.mac} className="space-y-1 px-4 py-3">
            <div className="flex items-center gap-2">
                <span className="text-sm font-medium">Not registered</span>
                <Badge variant="outline">New</Badge>
            </div>
            <div className="text-sm break-all text-muted-foreground tabular-nums">
                {meta}
            </div>
            {found.driver === null ? (
                <p className="mt-2 text-sm">That plug type is not supported.</p>
            ) : (
                <Form
                    {...store.form(shopId)}
                    disableWhileProcessing
                    className="mt-3 flex max-w-md flex-col gap-3"
                >
                    {({ processing }) => (
                        <>
                            <input type="hidden" name="mac" value={found.mac} />
                            <input type="hidden" name="ip" value={found.ip} />
                            <input
                                type="hidden"
                                name="driver"
                                value={found.driver ?? ''}
                            />
                            <input
                                type="hidden"
                                name="account_id"
                                value={accountId}
                            />
                            <MachineSelect
                                id={`found-${found.mac.replaceAll(':', '')}-machine`}
                                machines={machines}
                                error={errors.machine_id}
                            />
                            <Button
                                type="submit"
                                className="self-start"
                                disabled={processing}
                                aria-busy={processing || undefined}
                            >
                                {processing ? 'Adding…' : 'Add this plug'}
                            </Button>
                        </>
                    )}
                </Form>
            )}
        </li>
    );
}
