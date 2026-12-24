import { Form, Link, usePage } from '@inertiajs/react';
import Empty from '@/components/Empty';
import FormError from '@/components/FormError';
import PageHeader from '@/components/PageHeader';
import Row from '@/components/Row';
import ScanForm from '@/components/ScanForm';
import SetupTabs from '@/components/SetupTabs';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { MachineSelect, PlugPicture } from '@/pages/Plugs';
import { plugs } from '@/lib/routes';
import type { Account, FormErrors, Machine, SharedProps } from '@/types';

type Found = {
    mac: string;
    ip: string;
    model: string;
    driver: string | null;
    registered_device_id: string | null;
    machine_name: string | null;
};

type Result = {
    at_ms: number;
    account_id: string;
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
        <>
            <PageHeader label="Setup" title="Scan results">
                <span role="status">
                    {result.target ?? 'Whole network'} at{' '}
                    <ShopTime ms={result.at_ms} tz={shop.time_zone} />:{' '}
                    {result.found.length === 1
                        ? '1 plug found'
                        : `${result.found.length} plugs found`}
                    .
                </span>
            </PageHeader>
            <SetupTabs shopId={shop.id} current="plugs" />
            <FormError errors={errors} />
            {result.found.length === 0 ? (
                <>
                    <Empty>
                        <span className="block font-semibold text-foreground">
                            No plugs found.
                        </span>
                        A plug on another subnet does not hear a whole-network
                        scan. Scan it by its IP address, shown in the router or
                        the Tapo app.
                    </Empty>
                    <ScanForm shopId={shop.id} accounts={accounts} />
                </>
            ) : (
                <>
                    <ul className="flex flex-col gap-3">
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
                    <div className="flex flex-col gap-4">
                        <p className="text-muted-foreground">
                            {fresh.length === 0
                                ? 'Every plug found is registered. '
                                : ''}
                            Missing a plug? Scan it by its IP address.
                        </p>
                        <ScanForm shopId={shop.id} accounts={accounts} />
                        <Link
                            href={plugs.index.url(shop.id)}
                            className="inline-flex min-h-11 items-center self-start underline underline-offset-4"
                        >
                            Back to plugs
                        </Link>
                    </div>
                </>
            )}
        </>
    );
}

Scan.layout = { title: 'Scan results', section: 'setup', tint: '#333333' };

function FoundItem({
    found,
    shopId,
    accountId,
    machines,
    errors,
}: {
    found: Found;
    shopId: string;
    accountId: string;
    machines: Machine[];
    errors: FormErrors;
}) {
    const meta = (
        <p className="wrap-anywhere tabular-nums">
            {[found.model, found.ip, found.mac].join(' · ')}
        </p>
    );

    if (found.registered_device_id !== null) {
        return (
            <Row
                data-mac={found.mac}
                picture={
                    <PlugPicture
                        machine={machines.find(
                            (m) => m.device_id === found.registered_device_id,
                        )}
                    />
                }
                title={found.machine_name ?? 'Not assigned'}
                actions={<Badge variant="secondary">Registered</Badge>}
            >
                {meta}
            </Row>
        );
    }

    return (
        <Row
            data-mac={found.mac}
            picture={<PlugPicture />}
            title={
                <span className="flex flex-wrap items-center gap-2">
                    Not registered
                    <Badge variant="outline">New</Badge>
                </span>
            }
            below={
                found.driver !== null && (
                    <Form
                        {...plugs.store.form(shopId)}
                        disableWhileProcessing
                        className="flex flex-wrap items-end gap-3"
                    >
                        {({ processing }) => (
                            <>
                                <input
                                    type="hidden"
                                    name="mac"
                                    value={found.mac}
                                />
                                <input
                                    type="hidden"
                                    name="ip"
                                    value={found.ip}
                                />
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
                                <div className="max-w-md min-w-0 flex-[1_1_16rem]">
                                    <MachineSelect
                                        id={`found-${found.mac.replaceAll(':', '')}-machine`}
                                        machines={machines}
                                        error={errors.machine_id}
                                    />
                                </div>
                                <Button
                                    type="submit"
                                    disabled={processing}
                                    aria-busy={processing || undefined}
                                >
                                    {processing ? 'Adding…' : 'Add this plug'}
                                </Button>
                            </>
                        )}
                    </Form>
                )
            }
        >
            {meta}
            {found.driver === null && (
                <p className="text-foreground">
                    That plug type is not supported.
                </p>
            )}
        </Row>
    );
}
