import { Form, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Field from '@/components/Field';
import Heading from '@/components/Heading';
import FormError from '@/components/FormError';
import Choice from '@/components/Choice';
import SetupNav from '@/components/SetupNav';
import { ShopTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/AppLayout';
import { cn } from '@/lib/utils';
import { accountPasswords, accounts as accountRoutes } from '@/lib/routes';
import type { Account, SharedProps } from '@/types';

const VENDOR: Record<string, string> = { tplink: 'TP-Link (Tapo app)' };

/** The shop's plug accounts: add one, enter its password again (005 AS3-5). */
export default function Accounts({
    accounts,
    vendors,
}: {
    accounts: Account[];
    vendors: string[];
}) {
    const { currentShop } = usePage<SharedProps>().props;
    const shopId = currentShop!.id;
    const [adding, setAdding] = useState(accounts.length === 0);

    return (
        <AppLayout title="Accounts" section="setup">
            <SetupNav shopId={shopId} current="accounts" />

            <div className="max-w-2xl space-y-4">
                <Heading
                    title="Accounts"
                    description="The plugs sign in with these. Passwords are kept sealed and never shown."
                />
                {adding ? (
                    <AddAccount
                        shopId={shopId}
                        vendors={vendors}
                        onDone={() => setAdding(false)}
                        onCancel={
                            accounts.length > 0
                                ? () => setAdding(false)
                                : undefined
                        }
                    />
                ) : (
                    <Button onClick={() => setAdding(true)}>Add account</Button>
                )}
            </div>

            <ul className="max-w-2xl divide-y overflow-hidden rounded-xl border bg-card shadow-xs empty:hidden">
                {accounts.map((a) => (
                    <AccountItem key={a.id} account={a} />
                ))}
            </ul>
        </AppLayout>
    );
}

function AddAccount({
    shopId,
    vendors,
    onDone,
    onCancel,
}: {
    shopId: string;
    vendors: string[];
    onDone: () => void;
    onCancel?: () => void;
}) {
    return (
        <Form
            {...accountRoutes.store.form(shopId)}
            onSuccess={onDone}
            resetOnError={['password']}
            disableWhileProcessing
            className="flex max-w-md flex-col gap-6 rounded-xl border p-4"
        >
            {({ processing, errors }) => (
                <>
                    <FormError errors={errors} />
                    <Field
                        id="account-vendor"
                        label="Plug maker"
                        error={errors.vendor}
                    >
                        <Choice
                            id="account-vendor"
                            name="vendor"
                            options={vendors.map((v) => ({
                                value: v,
                                label: VENDOR[v] ?? v,
                            }))}
                        />
                    </Field>
                    <Field
                        id="account-username"
                        name="username"
                        inputMode="email"
                        label="Username"
                        hint="The email the Tapo app signs in with."
                        autoComplete="off"
                        error={errors.username}
                    />
                    <Field
                        id="account-password"
                        name="password"
                        type="password"
                        label="Password"
                        autoComplete="off"
                        error={errors.password}
                    />
                    <div className="flex gap-3">
                        <Button
                            type="submit"
                            disabled={processing}
                            aria-busy={processing || undefined}
                        >
                            {processing ? 'Adding…' : 'Add the account'}
                        </Button>
                        {onCancel && (
                            <Button
                                type="button"
                                variant="outline"
                                onClick={onCancel}
                            >
                                Cancel
                            </Button>
                        )}
                    </div>
                </>
            )}
        </Form>
    );
}

/** One account, anchored `#account-{id}` (the needs-password banner links here). */
function AccountItem({ account }: { account: Account }) {
    const { labels, currentShop } = usePage<SharedProps>().props;
    const refused = account.status === 'needs_password';
    const [open, setOpen] = useState(refused);
    const field = `account-${account.id}-password`;

    return (
        <li
            id={`account-${account.id}`}
            data-account={account.id}
            className="px-4 py-3"
        >
            <div className="flex items-center justify-between gap-3">
                <div className="min-w-0 space-y-1">
                    <h2 className="truncate text-sm font-medium">
                        {account.username}
                    </h2>
                    <div className="text-sm text-muted-foreground">
                        {VENDOR[account.vendor] ?? account.vendor}
                        {account.password_set_ms !== null && (
                            <>
                                {' · password set '}
                                <ShopTime
                                    ms={account.password_set_ms}
                                    tz={currentShop!.time_zone}
                                    seconds={false}
                                />
                            </>
                        )}
                    </div>
                    <div
                        className={cn(
                            'text-sm',
                            refused && 'font-medium text-destructive',
                        )}
                    >
                        {labels.account_status[account.status] ??
                            account.status}
                    </div>
                </div>
                <Button
                    variant={refused ? 'default' : 'outline'}
                    size="sm"
                    className="flex-none"
                    aria-expanded={open}
                    aria-controls={`${field}-form`}
                    onClick={() => setOpen(!open)}
                >
                    {open ? 'Close' : 'New password'}
                </Button>
            </div>
            {open && (
                <Form
                    id={`${field}-form`}
                    {...accountPasswords.update.form(account.id)}
                    options={{ preserveScroll: true }}
                    resetOnError={['password']}
                    resetOnSuccess
                    disableWhileProcessing
                    className="mt-4 flex max-w-md flex-col gap-6 pb-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <FormError errors={errors} />
                            <Field
                                id={field}
                                name="password"
                                type="password"
                                autoComplete="off"
                                label={`Password for ${account.username}`}
                                hint="The one set in the Tapo app for this account."
                                error={errors.password}
                            />
                            <Button
                                type="submit"
                                className="self-start"
                                disabled={processing}
                                aria-busy={processing || undefined}
                            >
                                {processing ? 'Saving…' : 'Save the password'}
                            </Button>
                        </>
                    )}
                </Form>
            )}
        </li>
    );
}
