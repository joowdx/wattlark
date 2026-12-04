import { Form, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import NativeSelect from '@/components/NativeSelect';
import SetupNav from '@/components/SetupNav';
import { ShopTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/AppLayout';
import { cn } from '@/lib/utils';
import {
    password,
    store,
} from '@/actions/App/Http/Controllers/Web/AccountsController';
import type { Account, FormErrors, SharedProps } from '@/types';

const VENDOR: Record<string, string> = { tplink: 'TP-Link (Tapo app)' };

type Old = Partial<Record<'vendor' | 'login', string>>;

/** The shop's plug accounts: add one, enter its password again (005 AS3-5). */
export default function Accounts({
    accounts,
    vendors,
    old,
}: {
    accounts: Account[];
    vendors: string[];
    old: Old;
}) {
    const { currentShop, errors } = usePage<
        SharedProps & { errors: FormErrors }
    >().props;
    const shopId = currentShop!.id;
    const [adding, setAdding] = useState(
        accounts.length === 0 || old.login !== undefined,
    );

    return (
        <AppLayout title="Accounts" section="setup">
            <SetupNav shopId={shopId} current="accounts" />

            <div className="border-b border-border px-4 pt-5 pb-4 md:px-0">
                <h1 className="text-2xl font-semibold tracking-[-0.01em]">
                    Accounts
                </h1>
                <p className="mt-1 mb-3.5 text-muted-foreground">
                    The plugs sign in with these. Passwords are kept sealed and
                    never shown.
                </p>
                {adding ? (
                    <AddAccount
                        shopId={shopId}
                        vendors={vendors}
                        old={old}
                        errors={old.login !== undefined ? errors : {}}
                        onCancel={
                            accounts.length > 0
                                ? () => setAdding(false)
                                : undefined
                        }
                    />
                ) : (
                    <Button
                        className="w-full md:w-auto"
                        onClick={() => setAdding(true)}
                    >
                        Add account
                    </Button>
                )}
            </div>

            <ul className="pb-8">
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
    old,
    errors,
    onCancel,
}: {
    shopId: number;
    vendors: string[];
    old: Old;
    errors: FormErrors;
    onCancel?: () => void;
}) {
    return (
        <Form
            {...store.form(shopId)}
            resetOnError={['password']}
            disableWhileProcessing
            className="flex max-w-md flex-col gap-[18px]"
        >
            {({ processing }) => (
                <>
                    <FormError errors={errors} />
                    <Field
                        id="account-vendor"
                        label="Plug maker"
                        error={errors.vendor}
                    >
                        <NativeSelect
                            id="account-vendor"
                            name="vendor"
                            defaultValue={old.vendor}
                        >
                            {vendors.map((v) => (
                                <option key={v} value={v}>
                                    {VENDOR[v] ?? v}
                                </option>
                            ))}
                        </NativeSelect>
                    </Field>
                    <Field
                        id="account-login"
                        name="login"
                        type="email"
                        label="Login"
                        hint="The email the Tapo app signs in with."
                        required
                        autoComplete="off"
                        maxLength={254}
                        defaultValue={old.login}
                        error={errors.login}
                    />
                    <Field
                        id="account-password"
                        name="password"
                        type="password"
                        label="Password"
                        required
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
            className="border-b border-border px-4 py-3 md:px-0"
        >
            <div className="flex items-center justify-between gap-3">
                <div className="min-w-0">
                    <h2 className="truncate text-[15px] font-semibold">
                        {account.login}
                    </h2>
                    <div className="text-[13px] text-muted-foreground">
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
                            'text-[13px]',
                            refused && 'font-semibold',
                        )}
                    >
                        {labels.account_status[account.status] ??
                            account.status}
                    </div>
                </div>
                <Button
                    variant={refused ? 'default' : 'outline'}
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
                    {...password.form(account.id)}
                    options={{ preserveScroll: true }}
                    resetOnError={['password']}
                    resetOnSuccess
                    disableWhileProcessing
                    className="mt-4 flex max-w-md flex-col gap-[18px] pb-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field
                                id={field}
                                name="password"
                                type="password"
                                autoComplete="off"
                                required
                                label={`Password for ${account.login}`}
                                hint="The one set in the Tapo app for this account."
                                error={errors.password}
                            />
                            <Button
                                type="submit"
                                variant="strong"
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
