import { useState } from 'react';
import type { CSSProperties, ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import ConfirmButton from '@/components/ConfirmButton';
import Empty from '@/components/Empty';
import Initial from '@/components/Initial';
import PageHeader from '@/components/PageHeader';
import Row from '@/components/Row';
import SectionHeading from '@/components/SectionHeading';
import { ShopTime } from '@/components/ShopTime';
import { Alert, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { ACCOUNT, MACHINES, NOW, PLUGS, TZ, count } from './data';
import type { Account, Outcome, Plug } from './data';
import { AddAccount, AddByHand, NewPassword } from './Forms';
import { PlugPicture, PlugsPicture } from './kit';
import ScanPlugs from './ScanPlugs';
import './app.css';

const SHOPS = {
    everyday: { label: 'Every day', accounts: [ACCOUNT], plugs: PLUGS },
    first: { label: 'First time', accounts: [], plugs: [] },
    refused: { label: 'Password refused', accounts: [{ ...ACCOUNT, refused: true }], plugs: PLUGS },
    several: {
        label: 'Two accounts',
        accounts: [ACCOUNT, { ...ACCOUNT, id: 'a2', username: 'jun@example.com', refused: true }],
        plugs: PLUGS,
    },
} satisfies Record<string, { label: string; accounts: Account[]; plugs: Plug[] }>;
type ShopKey = keyof typeof SHOPS;

const OUTCOMES: Record<Outcome, string> = {
    found: 'Finds plugs',
    none: 'Finds nothing',
    refused: 'Password refused',
    running: 'Already running',
};
const TABS = ['Machines', 'Plugs', 'Prices', 'Payments', 'Attendants', 'Devices', 'Shop'];

type Open = 'account' | 'scan' | 'hand' | Account | null;

function Page({ start, outcome }: { start: ShopKey; outcome: Outcome }) {
    const [accounts, setAccounts] = useState<Account[]>(SHOPS[start].accounts);
    const [plugs, setPlugs] = useState<Plug[]>(SHOPS[start].plugs);
    const [open, setOpen] = useState<Open>(null);
    const [said, setSaid] = useState<string>();
    const close = () => setOpen(null);
    const refused = accounts.filter((a) => a.refused);
    const free = MACHINES.filter((m) => !plugs.some((p) => p.machine === m.id));
    const renew = (id: string) => {
        setAccounts(accounts.map((a) => (a.id === id ? { ...a, refused: false, setMs: NOW } : a)));
        setSaid('Password saved.');
    };
    const add = (plug: Plug) => {
        const machine = MACHINES.find((m) => m.id === plug.machine);
        setPlugs([...plugs, plug]);
        setSaid(machine ? `Plug added to ${machine.name}.` : 'Plug added.');
    };
    const now =
        refused.length > 0
            ? `${count(plugs.length, 'plug')} · a password is needed`
            : `${count(plugs.length, 'plug')} · ${count(accounts.length, 'account')}`;

    return (
        <>
            {said && (
                <Alert role="status">
                    <AlertTitle>{said}</AlertTitle>
                </Alert>
            )}
            <section
                data-frame
                style={{ '--tint': '#6b4f14' } as CSSProperties}
                className="relative isolate flex flex-col gap-6 overflow-hidden rounded-[10px] bg-card p-6 phone:rounded-none phone:p-4"
            >
                <div className="pointer-events-none absolute inset-x-0 top-0 -z-10 h-105 bg-linear-to-b from-(--tint) to-card opacity-80" />
                <PageHeader label="Setup" title="Plugs" picture={<PlugsPicture />}>
                    <p className="truncate">{now}</p>
                    <p className="mt-1 truncate text-sm">Smart plugs that tell when a machine runs.</p>
                </PageHeader>
                <nav aria-label="Setup" className="flex flex-wrap gap-2 phone:gap-1.5">
                    {TABS.map((name) => (
                        <Button key={name} size="sm" variant={name === 'Plugs' ? 'default' : 'secondary'} aria-current={name === 'Plugs' ? 'page' : undefined}>
                            {name}
                        </Button>
                    ))}
                </nav>

                <Part
                    id="accounts"
                    title="Accounts"
                    n={accounts.length}
                    actions={
                        accounts.length > 0 && (
                            <Button variant="outline" onClick={() => setOpen('account')}>
                                Add account
                            </Button>
                        )
                    }
                >
                    {accounts.length === 0 ? (
                        <Empty action={{ label: 'Add account', onClick: () => setOpen('account') }}>
                            The plugs need the login of your Tapo app. Add it first, then the shop’s plugs can be found.
                        </Empty>
                    ) : (
                        <ul className="flex flex-col gap-3">
                            {accounts.map((a) => (
                                <Row
                                    key={a.id}
                                    picture={<Initial name={a.username} className="size-16 text-2xl" />}
                                    title={a.username}
                                    actions={
                                        <Button variant={a.refused ? 'default' : 'outline'} onClick={() => setOpen(a)}>
                                            New password
                                        </Button>
                                    }
                                >
                                    <p>
                                        TP-Link (Tapo app) · password set <ShopTime ms={a.setMs} tz={TZ} nowMs={NOW} seconds={false} showZone={false} />
                                    </p>
                                    <p className={a.refused ? 'font-semibold text-destructive' : 'text-foreground'}>
                                        {a.refused ? 'Password needs re-entry' : 'OK'}
                                    </p>
                                </Row>
                            ))}
                        </ul>
                    )}
                </Part>

                {(accounts.length > 0 || plugs.length > 0) && (
                    <Part
                        id="plugs"
                        title="Plugs"
                        n={plugs.length}
                        actions={
                            accounts.length > 0 && (
                                <>
                                    <Button data-add onClick={() => setOpen('scan')}>
                                        Scan the network
                                    </Button>
                                    <Button variant="outline" onClick={() => setOpen('hand')}>
                                        Add by hand
                                    </Button>
                                </>
                            )
                        }
                    >
                        {plugs.length === 0 ? (
                            <Empty>No plugs yet. Scan the network to find them, or add one by its MAC address.</Empty>
                        ) : (
                            <ul className="flex flex-col gap-3">
                                {plugs.map((p) => (
                                    <PlugRow key={p.mac} plug={p} onDisable={() => setPlugs(plugs.map((q) => (q === p ? { ...p, word: p.word === 'Switched off' ? 'Online' : 'Switched off' } : q)))} />
                                ))}
                            </ul>
                        )}
                    </Part>
                )}
            </section>

            {open === 'account' && (
                <AddAccount
                    onSave={(username) => {
                        setAccounts([...accounts, { id: `a${Date.now()}`, username, setMs: NOW, refused: false }]);
                        setSaid(`Account ${username} added.`);
                        close();
                    }}
                    onClose={close}
                />
            )}
            {open === 'scan' && (
                <ScanPlugs accounts={accounts} plugs={plugs} outcome={outcome} onPassword={renew} onAdd={add} onClose={close} />
            )}
            {open === 'hand' && (
                <AddByHand
                    accounts={accounts}
                    machines={free}
                    onSave={(plug) => {
                        add(plug);
                        close();
                    }}
                    onClose={close}
                />
            )}
            {open !== null && typeof open === 'object' && (
                <NewPassword
                    account={open}
                    onSave={() => {
                        renew(open.id);
                        close();
                    }}
                    onClose={close}
                />
            )}
        </>
    );
}

function Part({ id, title, n, actions, children }: { id: string; title: string; n: number; actions?: ReactNode; children: ReactNode }) {
    return (
        <section aria-labelledby={`${id}-heading`} className="flex flex-col gap-4">
            <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
                <SectionHeading id={`${id}-heading`}>
                    {title} {n > 0 && <span className="text-muted-foreground">{n}</span>}
                </SectionHeading>
                {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
            </div>
            {children}
        </section>
    );
}

function PlugRow({ plug, onDisable }: { plug: Plug; onDisable: () => void }) {
    const machine = MACHINES.find((m) => m.id === plug.machine);
    const off = plug.word === 'Switched off';

    return (
        <Row
            picture={<PlugPicture machine={machine} />}
            title={
                <span className="flex flex-wrap items-center gap-2">
                    {machine?.name ?? 'Not assigned'}
                    <Badge variant={plug.word === 'Offline' ? 'destructive' : off ? 'secondary' : 'outline'}>{plug.word}</Badge>
                </span>
            }
            actions={
                off ? (
                    <Button variant="outline" onClick={onDisable}>
                        Enable
                    </Button>
                ) : (
                    <ConfirmButton
                        title="Disable this plug?"
                        description="It stops being recorded until you enable it again. Readings already kept stay."
                        confirmLabel="Disable plug"
                        onConfirm={onDisable}
                        variant="outline"
                    >
                        Disable
                    </ConfirmButton>
                )
            }
        >
            <p className="wrap-anywhere tabular-nums">{[plug.model, plug.ip, plug.mac].filter(Boolean).join(' · ')}</p>
        </Row>
    );
}

function Pick<K extends string>({ label, names, value, onPick }: { label: string; names: Record<K, string>; value: K; onPick: (key: K) => void }) {
    return (
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
            <span className="w-24 text-sm text-muted-foreground">{label}</span>
            <ToggleGroup type="single" variant="outline" aria-label={label} className="flex-wrap" value={value} onValueChange={(key) => key && onPick(key as K)}>
                {(Object.keys(names) as K[]).map((key) => (
                    <ToggleGroupItem key={key} value={key} className="min-h-11 px-3">
                        {names[key]}
                    </ToggleGroupItem>
                ))}
            </ToggleGroup>
        </div>
    );
}

function App() {
    const [shop, setShop] = useState<ShopKey>('everyday');
    const [outcome, setOutcome] = useState<Outcome>('found');
    const labels = Object.fromEntries(Object.entries(SHOPS).map(([key, s]) => [key, s.label])) as Record<ShopKey, string>;

    return (
        <main id="main" tabIndex={-1} className="mx-auto flex max-w-300 flex-col gap-3 p-2 pb-12 outline-none phone:p-0 phone:pb-8">
            <aside aria-label="Mock-up" className="flex flex-col gap-2 px-6 py-3 phone:px-4">
                <Pick label="The shop" names={labels} value={shop} onPick={setShop} />
                <Pick label="The scan" names={OUTCOMES} value={outcome} onPick={setOutcome} />
            </aside>
            <Page key={shop} start={shop} outcome={outcome} />
        </main>
    );
}

createRoot(document.getElementById('app')!).render(<App />);
