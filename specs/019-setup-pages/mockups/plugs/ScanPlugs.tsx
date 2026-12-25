import { useEffect, useRef, useState } from 'react';
import Choice from '@/components/Choice';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import { OverlayBody, OverlayFooter } from '@/components/OverlayForm';
import Row from '@/components/Row';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useOverlay } from '@/hooks/useOverlay';
import { FOUND, MACHINES, NOW, TZ, count } from './data';
import type { Account, Found, Machine, Outcome, Plug } from './data';
import { MachineField, OnlyForm, PartForm, PlugPicture } from './kit';

type Typed = { account: string; target: string };
type Stage = { at: 'form' } | { at: 'refused' } | { at: 'results'; found: Found[] };

/** The scan, over the page: what to scan, the password again when it is refused, then what was found. */
export default function ScanPlugs({
    accounts,
    plugs,
    outcome,
    onPassword,
    onAdd,
    onClose,
}: {
    accounts: Account[];
    plugs: Plug[];
    outcome: Outcome;
    onPassword: (account: string) => void;
    onAdd: (plug: Plug) => void;
    onClose: () => void;
}) {
    const [typed, setTyped] = useState<Typed>({ account: accounts[0].id, target: '' });
    const [stage, setStage] = useState<Stage>({ at: 'form' });
    const [entered, setEntered] = useState(false);
    const account = accounts.find((a) => a.id === typed.account)!;
    const title = {
        form: 'Scan the network',
        refused: `New password for ${account.username}`,
        results: 'Plugs found',
    }[stage.at];

    return (
        <FormOverlay title={title} onClose={onClose}>
            {stage.at === 'form' && (
                <OnlyForm
                    key="form"
                    save="Scan the network"
                    saving="Scanning…"
                    takes={1800}
                    send={() => {
                        if (typed.target && !/^(\d{1,3}\.){3}\d{1,3}$/.test(typed.target)) {
                            return { target: 'Enter an IPv4 address, like 192.168.1.50.' };
                        }

                        if (outcome === 'running') {
                            return { _form: 'A scan is already running for this shop. Wait for it to finish.' };
                        }

                        if (outcome === 'refused' && !entered) {
                            return setStage({ at: 'refused' });
                        }

                        setStage({ at: 'results', found: outcome === 'none' ? [] : FOUND });
                    }}
                >
                    {(errors) => (
                        <>
                            {accounts.length > 1 && (
                                <Field id="scan-account" label="Account">
                                    <Choice
                                        id="scan-account"
                                        name="account"
                                        value={typed.account}
                                        onValueChange={(id) => setTyped({ ...typed, account: id })}
                                        options={accounts.map((a) => ({ value: a.id, label: a.username }))}
                                    />
                                </Field>
                            )}
                            <Field
                                id="scan-target"
                                name="target"
                                label="IP address (optional)"
                                hint="Leave empty to scan the whole shop network. Enter one address to reach a plug on another subnet. Scanning reads the shop network only."
                                inputMode="decimal"
                                autoComplete="off"
                                placeholder="192.168.1.50"
                                value={typed.target}
                                onChange={(e) => setTyped({ ...typed, target: e.target.value })}
                                error={errors.target}
                            />
                        </>
                    )}
                </OnlyForm>
            )}
            {stage.at === 'refused' && (
                <OnlyForm
                    key="refused"
                    save="Save the password"
                    saving="Saving…"
                    send={(form) => {
                        if (!form.get('password')) {
                            return { password: 'Enter the password.' };
                        }

                        setEntered(true);
                        onPassword(account.id);
                        setStage({ at: 'form' });
                    }}
                >
                    {(errors) => (
                        <>
                            <p role="alert" className="font-semibold">
                                The plugs refused this account’s password. Save the new one, then scan again.
                            </p>
                            <Field
                                id="scan-password"
                                name="password"
                                type="password"
                                autoComplete="off"
                                label="Password"
                                hint="The one set in the Tapo app for this account. It is kept sealed and never shown."
                                error={errors.password}
                            />
                        </>
                    )}
                </OnlyForm>
            )}
            {stage.at === 'results' && (
                <Results found={stage.found} target={typed.target} plugs={plugs} onAdd={onAdd} onAgain={() => setStage({ at: 'form' })} />
            )}
        </FormOverlay>
    );
}

function Results({
    found,
    target,
    plugs,
    onAdd,
    onAgain,
}: {
    found: Found[];
    target: string;
    plugs: Plug[];
    onAdd: (plug: Plug) => void;
    onAgain: () => void;
}) {
    const { busy, leave } = useOverlay();
    const [chosen, setChosen] = useState<Record<string, string>>({});
    const status = useRef<HTMLParagraphElement>(null);
    const registered = (f: Found) => plugs.find((p) => p.mac === f.mac);
    const news = found.filter((f) => f.supported && !registered(f)).length;
    const free = (mac: string) =>
        MACHINES.filter(
            (m) => !plugs.some((p) => p.machine === m.id) && !Object.entries(chosen).some(([other, id]) => other !== mac && id === m.id),
        );

    // The form that had the focus is gone: when the results open, and when a plug was added.
    useEffect(() => status.current?.focus({ preventScroll: true }), [news]);

    return (
        <>
            <OverlayBody>
                <p ref={status} tabIndex={-1} role="status" className="text-sm text-muted-foreground outline-none">
                    {target || 'Whole network'} at <ShopTime ms={NOW} tz={TZ} />: {count(found.length, 'plug')} found
                    {news > 0 && `, ${news} to add`}.
                </p>
                {found.length === 0 ? (
                    <Empty>
                        <span className="block font-semibold text-foreground">No plugs found.</span>A plug on another subnet does not hear a
                        whole-network scan. Scan it by its IP address, shown in the router or the Tapo app.
                    </Empty>
                ) : (
                    <>
                        <ul className="flex flex-col gap-3">
                            {found.map((f) => (
                                <FoundRow
                                    key={f.mac}
                                    found={f}
                                    plug={registered(f)}
                                    machines={free(f.mac)}
                                    machine={chosen[f.mac] ?? ''}
                                    onChoose={(id) => setChosen({ ...chosen, [f.mac]: id })}
                                    onAdd={onAdd}
                                />
                            ))}
                        </ul>
                        <p className="text-sm text-muted-foreground">
                            {found.every(registered) && 'Every plug found is registered. '}Missing a plug? Scan it by its IP address.
                        </p>
                    </>
                )}
            </OverlayBody>
            <OverlayFooter>
                <Button type="button" variant={found.length === 0 ? 'default' : 'outline'} disabled={busy} onClick={onAgain}>
                    Scan again
                </Button>
                <Button type="button" variant="outline" disabled={busy} onClick={leave}>
                    Done
                </Button>
            </OverlayFooter>
        </>
    );
}

function FoundRow({
    found,
    plug,
    machines,
    machine,
    onChoose,
    onAdd,
}: {
    found: Found;
    plug?: Plug;
    machines: Machine[];
    machine: string;
    onChoose: (machine: string) => void;
    onAdd: (plug: Plug) => void;
}) {
    const on = MACHINES.find((m) => m.id === plug?.machine);
    const { mac, model, ip } = found;

    return (
        <Row
            data-mac={mac}
            className="bg-[#1c1c1c]"
            picture={<PlugPicture machine={on} />}
            title={
                <span className="flex flex-wrap items-center gap-2">
                    {plug ? (on?.name ?? 'Not assigned') : 'Not registered'}
                    {(plug || found.supported) && <Badge variant={plug ? 'outline' : 'secondary'}>{plug ? 'Registered' : 'New'}</Badge>}
                </span>
            }
            below={
                !plug &&
                (found.supported ? (
                    <PartForm
                        save="Add this plug"
                        saving="Adding…"
                        send={() => onAdd({ mac, model, ip, machine: machine || null, word: 'Online' })}
                    >
                        {() => <MachineField id={`machine-${mac}`} machines={machines} value={machine} onChange={onChoose} />}
                    </PartForm>
                ) : (
                    <p className="text-sm">That plug type is not supported.</p>
                ))
            }
        >
            <p className="wrap-anywhere tabular-nums">{[model, ip, mac].join(' · ')}</p>
        </Row>
    );
}
