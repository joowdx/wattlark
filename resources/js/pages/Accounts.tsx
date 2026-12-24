import { Form, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Choice from '@/components/Choice';
import Initial from '@/components/Initial';
import PageHeader from '@/components/PageHeader';
import Row from '@/components/Row';
import SectionHeading from '@/components/SectionHeading';
import SetupTabs from '@/components/SetupTabs';
import { ShopTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import { PANEL } from '@/lib/look';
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
    const refused = accounts.filter(isRefused).length;

    return (
        <>
            <PageHeader label="Setup" title="Accounts">
                <p>
                    {accounts.length === 1
                        ? '1 account'
                        : `${accounts.length} accounts`}
                    {refused > 0 &&
                        ` · ${refused} ${refused === 1 ? 'needs its' : 'need their'} password`}
                </p>
                <p className="mt-1 text-sm">
                    The plugs sign in with these. Passwords are kept sealed and
                    never shown.
                </p>
            </PageHeader>
            <SetupTabs shopId={shopId} current="accounts" />

            {adding ? (
                <AddAccount
                    shopId={shopId}
                    vendors={vendors}
                    onDone={() => setAdding(false)}
                    onCancel={
                        accounts.length > 0 ? () => setAdding(false) : undefined
                    }
                />
            ) : (
                <Button className="self-start" onClick={() => setAdding(true)}>
                    Add account
                </Button>
            )}

            <ul className="flex flex-col gap-3 empty:hidden">
                {accounts.map((a) => (
                    <AccountItem key={a.id} account={a} />
                ))}
            </ul>
        </>
    );
}

Accounts.layout = { title: 'Accounts', section: 'setup', tint: '#333333' };

/** The plug maker no longer takes the account's password. */
function isRefused(account: Account): boolean {
    return account.status === 'needs_password';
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
            className={cn(PANEL, 'flex max-w-xl flex-col gap-5')}
        >
            {({ processing, errors }) => (
                <>
                    <SectionHeading>New account</SectionHeading>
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
    const refused = isRefused(account);
    const [open, setOpen] = useState(refused);
    const field = `account-${account.id}-password`;

    return (
        <Row
            id={`account-${account.id}`}
            data-account={account.id}
            picture={
                <Initial name={account.username} className="size-16 text-2xl" />
            }
            title={account.username}
            actions={
                <Button
                    variant={refused ? 'default' : 'outline'}
                    aria-expanded={open}
                    aria-controls={`${field}-form`}
                    onClick={() => setOpen(!open)}
                >
                    {open ? 'Close' : 'New password'}
                </Button>
            }
            below={
                open && (
                    <Form
                        id={`${field}-form`}
                        {...accountPasswords.update.form(account.id)}
                        options={{ preserveScroll: true }}
                        resetOnError={['password']}
                        resetOnSuccess
                        disableWhileProcessing
                        className="flex max-w-md flex-col gap-5"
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
                                    {processing
                                        ? 'Saving…'
                                        : 'Save the password'}
                                </Button>
                            </>
                        )}
                    </Form>
                )
            }
        >
            <p>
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
            </p>
            <p
                className={
                    refused
                        ? 'font-semibold text-destructive'
                        : 'text-foreground'
                }
            >
                {labels.account_status[account.status] ?? account.status}
            </p>
        </Row>
    );
}
