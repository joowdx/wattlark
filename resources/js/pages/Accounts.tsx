import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import Initial from '@/components/Initial';
import { OverlayForm } from '@/components/OverlayForm';
import PageHeader from '@/components/PageHeader';
import PasswordForm, { PASSWORDS } from '@/components/PasswordForm';
import Row from '@/components/Row';
import SetupTabs from '@/components/SetupTabs';
import { ShopTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import { accountPasswords, accounts as accountRoutes } from '@/lib/routes';
import type { Account, SharedProps } from '@/types';

const ADD = 'Add account';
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
    /** The form over the page: for a new account, or for this one's password. */
    const [open, setOpen] = useState<'add' | Account | null>(null);
    const add = () => setOpen('add');
    const close = () => setOpen(null);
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

            {accounts.length === 0 ? (
                <Empty action={{ label: ADD, onClick: add }}>
                    There are no accounts yet. Add the one the Tapo app signs in
                    with, then the shop’s plugs can be found.
                </Empty>
            ) : (
                <>
                    <Button data-add className="self-start" onClick={add}>
                        {ADD}
                    </Button>
                    <ul className="flex flex-col gap-3">
                        {accounts.map((a) => (
                            <AccountItem
                                key={a.id}
                                account={a}
                                onNewPassword={() => setOpen(a)}
                            />
                        ))}
                    </ul>
                </>
            )}
            {open === 'add' && (
                <AddAccount shopId={shopId} vendors={vendors} onClose={close} />
            )}
            {open !== null && open !== 'add' && (
                <NewPassword account={open} onClose={close} />
            )}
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
    onClose,
}: {
    shopId: string;
    vendors: string[];
    onClose: () => void;
}) {
    return (
        <FormOverlay title={ADD} onClose={onClose}>
            <OverlayForm
                form={accountRoutes.store.form(shopId)}
                save="Add the account"
                saving="Adding…"
                passwords={PASSWORDS}
            >
                {({ errors }) => (
                    <>
                        <Field
                            id="account-vendor"
                            label="Plug maker"
                            error={errors.vendor}
                        >
                            <Choice
                                id="account-vendor"
                                name="vendor"
                                aria-invalid={errors.vendor ? true : undefined}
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
                            hint="It is kept sealed and never shown."
                            autoComplete="off"
                            error={errors.password}
                        />
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}

function NewPassword({
    account,
    onClose,
}: {
    account: Account;
    onClose: () => void;
}) {
    return (
        <PasswordForm
            username={account.username}
            form={accountPasswords.update.form(account.id)}
            onClose={onClose}
        >
            {({ errors }) => (
                <Field
                    id={`account-${account.id}-password`}
                    name="password"
                    type="password"
                    autoComplete="off"
                    label="Password"
                    hint="The one set in the Tapo app for this account. It is kept sealed and never shown."
                    error={errors.password}
                />
            )}
        </PasswordForm>
    );
}

/** One account, anchored `#account-{id}` (the needs-password banner links here). */
function AccountItem({
    account,
    onNewPassword,
}: {
    account: Account;
    onNewPassword: () => void;
}) {
    const { labels, currentShop } = usePage<SharedProps>().props;
    const refused = isRefused(account);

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
                    onClick={onNewPassword}
                >
                    New password
                </Button>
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
