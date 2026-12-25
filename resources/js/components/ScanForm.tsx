import { Form } from '@inertiajs/react';
import Field from '@/components/Field';
import Choice from '@/components/Choice';
import { Button } from '@/components/ui/button';
import { PANEL } from '@/lib/look';
import { plugScans } from '@/lib/routes';
import { cn } from '@/lib/utils';
import type { Account, FormErrors } from '@/types';

/**
 * Scan the shop network for plugs (005 AS1-6, AS1-7): the whole network by default, or one IP
 * address for a plug the broadcast does not reach. Its id `scan` is where "Scan its IP" links.
 */
export default function ScanForm({
    shopId,
    accounts,
    errors,
    old,
}: {
    shopId: string;
    accounts: Account[];
    errors?: FormErrors;
    old?: { account_id?: string; target?: string };
}) {
    if (accounts.length === 0) {
        return (
            <p id="scan" className={cn(PANEL, 'text-muted-foreground')}>
                Add the shop&rsquo;s TP-Link account first: the plugs answer a
                scan only when it signs in with that account.
            </p>
        );
    }

    return (
        <Form
            {...plugScans.store.form(shopId)}
            id="scan"
            disableWhileProcessing
            className={cn(
                PANEL,
                'grid grid-cols-1 gap-5 min-[821px]:grid-cols-2',
            )}
        >
            {({ processing }) => (
                <>
                    {accounts.length > 1 && (
                        <Field
                            id="scan-account"
                            label="Account"
                            error={errors?.account_id}
                        >
                            <Choice
                                id="scan-account"
                                name="account_id"
                                defaultValue={old?.account_id}
                                options={accounts.map((a) => ({
                                    value: a.id,
                                    label: a.username,
                                }))}
                            />
                        </Field>
                    )}
                    {accounts.length === 1 && (
                        <input
                            type="hidden"
                            name="account_id"
                            value={accounts[0].id}
                        />
                    )}
                    <Field
                        id="scan-target"
                        name="target"
                        label="IP address (optional)"
                        hint="Leave empty to scan the whole shop network. Enter one address to reach a plug on another subnet. Scanning reads the shop network only."
                        inputMode="decimal"
                        autoComplete="off"
                        placeholder="192.168.1.50"
                        defaultValue={old?.target}
                        error={errors?.target}
                    />
                    <Button
                        type="submit"
                        className="col-span-full justify-self-start"
                        disabled={processing}
                        aria-busy={processing || undefined}
                    >
                        {processing ? 'Scanning…' : 'Scan the network'}
                    </Button>
                </>
            )}
        </Form>
    );
}
