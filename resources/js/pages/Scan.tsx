import { Form, Link, usePage } from '@inertiajs/react';
import FormError from '@/components/FormError';
import ScanForm from '@/components/ScanForm';
import SetupNav from '@/components/SetupNav';
import { ShopTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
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

            <div className="px-4 pt-5 pb-4 md:px-0">
                <h1 className="text-2xl font-semibold tracking-[-0.01em]">
                    Scan results
                </h1>
                <p role="status" className="mt-1 text-muted-foreground">
                    {result.target ?? 'Whole network'} at{' '}
                    <ShopTime ms={result.at_ms} tz={shop.time_zone} />:{' '}
                    {result.found.length === 1
                        ? '1 plug found'
                        : `${result.found.length} plugs found`}
                    .
                </p>
                <div className="mt-4 empty:hidden">
                    <FormError errors={errors} />
                </div>
            </div>

            {result.found.length === 0 ? (
                <div className="border-t border-rule px-4 pt-4 pb-8 md:px-0">
                    <p className="font-semibold">No plugs found.</p>
                    <p className="mt-1 mb-5 text-muted-foreground">
                        A plug on another subnet does not hear a whole-network
                        scan. Scan it by its IP address, shown in the router or
                        the Tapo app.
                    </p>
                    <ScanForm shopId={shop.id} accounts={accounts} />
                </div>
            ) : (
                <>
                    <ul className="border-b border-rule">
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
                    <div className="px-4 pt-5 pb-8 md:px-0">
                        <p className="mb-4 text-[13px] text-muted-foreground">
                            {fresh.length === 0
                                ? 'Every plug found is registered. '
                                : ''}
                            Missing a plug? Scan it by its IP address.
                        </p>
                        <ScanForm shopId={shop.id} accounts={accounts} />
                        <Link
                            href={index.url(shop.id)}
                            className="mt-4 inline-flex min-h-11 items-center underline underline-offset-4"
                        >
                            Back to plugs
                        </Link>
                    </div>
                </>
            )}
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
                className="flex items-baseline justify-between gap-3 border-t border-border px-4 py-2.5 md:px-0"
            >
                <div className="min-w-0">
                    <div className="font-semibold">
                        {found.machine_name ?? 'Not assigned'}
                    </div>
                    <div className="text-[13px] break-all text-muted-foreground tabular-nums">
                        {meta}
                    </div>
                </div>
                <span className="text-[13px] whitespace-nowrap">
                    Registered
                </span>
            </li>
        );
    }

    return (
        <li
            data-mac={found.mac}
            className="border-t border-border px-4 pt-2.5 pb-4 md:px-0"
        >
            <div className="font-semibold">Not registered</div>
            <div className="text-[13px] break-all text-muted-foreground tabular-nums">
                {meta}
            </div>
            {found.driver === null ? (
                <p className="mt-2 text-[13px]">
                    That plug type is not supported.
                </p>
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
                                variant="strong"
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
