import { useState } from 'react';
import AccountPassword from '@/components/AccountPassword';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import FoundPlugs from '@/components/FoundPlugs';
import { OverlayForm } from '@/components/OverlayForm';
import { PASSWORDS } from '@/components/PasswordForm';
import { Alert, AlertTitle } from '@/components/ui/alert';
import { accountPasswords, plugScans } from '@/lib/routes';
import type { Account, Flash, Machine, PlugRow, ScanResult } from '@/types';

type Stage =
    | { at: 'form'; after?: 'password' | 'results' | 'lost' }
    | { at: 'password' }
    | { at: 'results'; scan: ScanResult };

/**
 * Scans the shop network for plugs, over the page: what to scan, the account's password again when
 * the plugs refuse it, then what was found (019 US3). What was typed is kept from stage to stage.
 */
export default function ScanPlugs({
    shopId,
    accounts,
    devices,
    machines,
    onClose,
}: {
    shopId: string;
    accounts: Account[];
    devices: PlugRow[];
    machines: Machine[];
    onClose: () => void;
}) {
    const [stage, setStage] = useState<Stage>({ at: 'form' });
    const [accountId, setAccountId] = useState(accounts[0].id);
    const [target, setTarget] = useState('');
    const account = accounts.find((a) => a.id === accountId) ?? accounts[0];
    const title = {
        form: 'Scan the network',
        password: `New password for ${account.username}`,
        results: 'Plugs found',
    }[stage.at];

    return (
        <FormOverlay title={title} onClose={onClose}>
            {stage.at === 'form' && (
                <OverlayForm
                    form={plugScans.store.form(shopId)}
                    save="Scan the network"
                    saving="Scanning…"
                    ready={stage.after === 'password'}
                    onSaved={({ flash }) => {
                        // It is shown once, and another request may have been the one to get it.
                        const { scan } = flash as Flash;
                        setStage(
                            scan
                                ? { at: 'results', scan }
                                : { at: 'form', after: 'lost' },
                        );
                    }}
                    onRefused={({ _code }) => {
                        if (_code === 'password_refused') {
                            setStage({ at: 'password' });
                        }
                    }}
                >
                    {({ errors }) => (
                        <>
                            {stage.after === 'password' && (
                                <Alert role="status">
                                    <AlertTitle>Password saved.</AlertTitle>
                                </Alert>
                            )}
                            {stage.after === 'lost' && (
                                <Alert variant="destructive">
                                    <AlertTitle>
                                        The result was lost. Scan again.
                                    </AlertTitle>
                                </Alert>
                            )}
                            {accounts.length > 1 ? (
                                <Field
                                    id="scan-account"
                                    label="Account"
                                    error={errors.account_id}
                                >
                                    <Choice
                                        id="scan-account"
                                        name="account_id"
                                        value={account.id}
                                        onValueChange={setAccountId}
                                        aria-invalid={
                                            errors.account_id ? true : undefined
                                        }
                                        options={accounts.map((a) => ({
                                            value: a.id,
                                            label: a.username,
                                        }))}
                                    />
                                </Field>
                            ) : (
                                <input
                                    type="hidden"
                                    name="account_id"
                                    value={account.id}
                                />
                            )}
                            <Field
                                id="scan-target"
                                name="target"
                                label="IP address (optional)"
                                hint="Leave empty to scan the whole shop network. Enter one address to reach a plug on another subnet. Scanning reads the shop network only."
                                inputMode="decimal"
                                autoComplete="off"
                                autoFocus={stage.after === 'results'}
                                placeholder="192.168.1.50"
                                value={target}
                                onChange={(e) => setTarget(e.target.value)}
                                error={errors.target}
                            />
                        </>
                    )}
                </OverlayForm>
            )}
            {stage.at === 'password' && (
                <OverlayForm
                    form={accountPasswords.update.form(account.id)}
                    save="Save the password"
                    saving="Saving…"
                    passwords={PASSWORDS}
                    onSaved={() => setStage({ at: 'form', after: 'password' })}
                >
                    {({ errors }) => (
                        <>
                            <p role="alert" className="font-semibold">
                                The plugs refused this account&apos;s password.
                                Save the new one, then scan again.
                            </p>
                            <AccountPassword
                                id="scan-password"
                                autoFocus
                                error={errors.password}
                            />
                        </>
                    )}
                </OverlayForm>
            )}
            {stage.at === 'results' && (
                <FoundPlugs
                    shopId={shopId}
                    scan={stage.scan}
                    devices={devices}
                    machines={machines}
                    onAgain={() => setStage({ at: 'form', after: 'results' })}
                />
            )}
        </FormOverlay>
    );
}
