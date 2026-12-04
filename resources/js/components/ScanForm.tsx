import { Form } from '@inertiajs/react';
import Field from '@/components/Field';
import NativeSelect from '@/components/NativeSelect';
import { Button } from '@/components/ui/button';
import { scan } from '@/actions/App/Http/Controllers/Web/PlugsController';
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
    shopId: number;
    accounts: Account[];
    errors?: FormErrors;
    old?: { account_id?: string; target?: string };
}) {
    if (accounts.length === 0) {
        return (
            <p id="scan" className="text-muted-foreground">
                Add the shop&rsquo;s TP-Link account first: the plugs answer a
                scan only when it signs in with that account.
            </p>
        );
    }

    return (
        <Form
            {...scan.form(shopId)}
            id="scan"
            disableWhileProcessing
            className="flex flex-col gap-[18px]"
        >
            {({ processing }) => (
                <>
                    {accounts.length > 1 && (
                        <Field
                            id="scan-account"
                            label="Account"
                            error={errors?.account_id}
                        >
                            <NativeSelect
                                id="scan-account"
                                name="account_id"
                                defaultValue={old?.account_id}
                            >
                                {accounts.map((a) => (
                                    <option key={a.id} value={a.id}>
                                        {a.login}
                                    </option>
                                ))}
                            </NativeSelect>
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
                        hint="Leave empty to scan the whole shop network. Enter one address to reach a plug on another subnet."
                        inputMode="decimal"
                        autoComplete="off"
                        placeholder="192.168.1.50"
                        defaultValue={old?.target}
                        error={errors?.target}
                    />
                    <Button
                        type="submit"
                        size="lg"
                        variant="default"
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
