import { useState } from 'react';
import type { CSSProperties, ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import MachineCard, { needsLook } from '@/components/MachineCard';
import PageHeader from '@/components/PageHeader';
import SectionHeading from '@/components/SectionHeading';
import { Alert, AlertTitle } from '@/components/ui/alert';
import { cn } from '@/lib/utils';
import { Pick } from '../plugs/kit';
import { NOW, SHOPS, TZ, strip } from './data';
import type { Machine, Plug } from './data';
import FitPlug from './FitPlug';
import type { Fitting } from './FitPlug';
import Problems from './Problems';
import Spares from './Spares';
import './app.css';

// The page's own two grids (pages/Status.tsx).
const LARGE = 'grid grid-cols-[repeat(auto-fit,minmax(min(300px,100%),1fr))] gap-4 phone:gap-2.5';
const SMALL =
    'grid grid-cols-[repeat(auto-fill,minmax(168px,1fr))] gap-2 -mx-3 phone:-mx-2.5 phone:grid-cols-[repeat(auto-fill,minmax(140px,1fr))]';

const ELSEWHERE: Record<string, string> = {
    plug_unreachable: 'Opens Setup, Plugs with its scan already open.',
    auth_failed: 'Opens Setup, Plugs at this account.',
    no_plug: 'With no spare plug, opens Setup, Plugs with its scan already open.',
};

type Look = 'new' | 'today';

/** What went wrong with this cycle, as a line of text. */
const NOTES =
    '[&_[data-flag]]:rounded-none [&_[data-flag]]:border-0 [&_[data-flag]]:bg-transparent [&_[data-flag]]:p-0 [&_[data-flag]]:text-sm [&_[data-flag]]:font-normal [&_[data-flag]]:whitespace-normal';

function Page({ shop, look, onElsewhere }: { shop: string; look: Look; onElsewhere: (text: string) => void }) {
    const [machines, setMachines] = useState(SHOPS[shop].machines);
    const [plugs, setPlugs] = useState(SHOPS[shop].plugs);
    const [fitting, setFitting] = useState<Fitting>();
    const [said, setSaid] = useState<string>();
    const running = machines.filter((m) => m.status.code === 'running');
    const stopped = machines.filter((m) => needsLook(m.status));
    const ready = machines.filter((m) => !running.includes(m) && !stopped.includes(m));

    const fit = (plug: Plug, machine: Machine) => {
        const cameOff: Plug = { mac: 'AA:BB:CC:DD:EE:03', model: 'P110M', ip: '192.168.1.23', watts: machine.watts, sinceMs: machine.status.since_ms };
        setMachines(machines.map((m) => (m === machine ? { ...m, status: { code: 'connecting', since_ms: NOW }, watts: plug.watts } : m)));
        setPlugs([...plugs.filter((p) => p !== plug), ...(machine.status.code === 'no_plug' ? [] : [cameOff])]);
        setSaid(`Plug fitted to ${machine.name}.`);
        setFitting(undefined);
    };
    const fix = (reason: string, those: Machine[]) =>
        reason === 'no_plug' && plugs.length > 0 ? setFitting({ machine: those[0] }) : onElsewhere(ELSEWHERE[reason]);

    return (
        <section
            data-frame
            style={{ '--tint': '#27479C' } as CSSProperties}
            className="relative isolate flex flex-col gap-6 overflow-hidden rounded-[10px] bg-card p-6 phone:rounded-none phone:p-4"
        >
            <div className="pointer-events-none absolute inset-x-0 top-0 -z-10 h-105 bg-linear-to-b from-(--tint) to-card opacity-80" />
            {[SHOPS[shop].banner, said].map(
                (text) =>
                    text && (
                        <Alert key={text} role="status">
                            <AlertTitle className="line-clamp-none">{text}</AlertTitle>
                        </Alert>
                    ),
            )}
            <PageHeader label="Status" title={running.length === 0 ? 'Nothing is running' : `${running.length} running`}>
                {ready.length > 0 && `${ready.length} ready`}
                {ready.length > 0 && stopped.length > 0 && ' · '}
                {stopped.length > 0 && (
                    <a href="#look-heading" className="-my-2.5 inline-flex min-h-11 items-center underline underline-offset-4">
                        {stopped.length} {stopped.length === 1 ? 'needs' : 'need'} a look
                    </a>
                )}
            </PageHeader>

            {running.length > 0 && (
                <Group id="running" title="Running" className={LARGE}>
                    {running.map(look === 'new' ? newCard : card)}
                </Group>
            )}
            {ready.length > 0 && (
                <Group id="ready" title="Ready" className={SMALL}>
                    {ready.map(look === 'new' ? newCard : card)}
                </Group>
            )}
            {stopped.length > 0 &&
                (look === 'today' ? (
                    <Group id="look" title="Needs a look" className={LARGE}>
                        {stopped.map(card)}
                    </Group>
                ) : (
                    <Group id="look" title="Needs a look" note="Nothing is recorded for these until they are fixed.">
                        <Problems machines={stopped} onFix={fix} />
                    </Group>
                ))}
            {plugs.length > 0 &&
                (look === 'today' ? (
                    <Group id="unassigned" title="Unassigned plugs" note="Plugs on no machine." className={SMALL}>
                        {plugs.map(plugCard)}
                    </Group>
                ) : (
                    <Group id="unassigned" title="Unassigned plugs" note="No cycles are counted for a plug until it is on a machine.">
                        <Spares plugs={plugs} onFit={(plug) => setFitting({ plug })} />
                    </Group>
                ))}

            {fitting && <FitPlug from={fitting} plugs={plugs} machines={machines} onSave={fit} onClose={() => setFitting(undefined)} />}
        </section>
    );
}

const reading = (watts: number | null) => ({
    watts,
    volts: watts === null ? null : 229.4,
    amps: watts === null ? null : watts / 229.4,
    ageMs: watts === null ? null : 600,
    strip: strip(watts),
    nowMs: NOW,
    tz: TZ,
});

const card = (m: Machine) => (
    <MachineCard key={m.id} name={m.name} kind={m.kind} href="#machine" status={m.status} cyclesToday={m.cycles} load={m.load} {...reading(m.watts)} />
);

/** The machine's profile is said on Setup, Machines and beside its cycles, not here. */
const newCard = (m: Machine) => {
    const { cycle } = m.status;

    return (
        <div key={m.id} className={cn('contents', NOTES)}>
            {card({ ...m, status: { ...m.status, cycle: cycle && { ...cycle, profile_not_validated: false } } })}
        </div>
    );
};

const plugCard = (p: Plug) => (
    <MachineCard key={p.mac} name={`${p.mac} · ${p.ip}`} status={null} state={p.watts === null ? 'gap' : 'recording'} {...reading(p.watts)} />
);

function Group({ id, title, note, className, children }: { id: string; title: string; note?: string; className?: string; children: ReactNode }) {
    return (
        <section aria-labelledby={`${id}-heading`} className="mt-2 flex flex-col gap-3">
            <SectionHeading id={`${id}-heading`} note={note}>
                {title}
            </SectionHeading>
            <div className={cn(className)}>{children}</div>
        </section>
    );
}

function App() {
    const [shop, setShop] = useState('day');
    const [look, setLook] = useState<Look>('new');
    const [elsewhere, setElsewhere] = useState<string>();
    const labels = Object.fromEntries(Object.entries(SHOPS).map(([key, s]) => [key, s.label]));

    return (
        <main id="main" tabIndex={-1} className="mx-auto flex max-w-300 flex-col gap-3 p-2 pb-12 outline-none phone:p-0 phone:pb-8">
            <aside aria-label="Mock-up" className="flex flex-col gap-2 px-6 py-3 phone:px-4">
                <Pick label="The page" names={{ new: 'New', today: 'Today' }} value={look} onPick={setLook} />
                <Pick label="The shop" names={labels} value={shop} onPick={setShop} />
            </aside>
            <Page key={shop} shop={shop} look={look} onElsewhere={setElsewhere} />
            {elsewhere && (
                <p role="status" className="fixed inset-x-0 bottom-4 z-20 mx-auto w-fit max-w-[calc(100%-2rem)] rounded-full bg-white px-5 py-2.5 text-sm font-semibold text-black">
                    {elsewhere}
                </p>
            )}
        </main>
    );
}

createRoot(document.getElementById('app')!).render(<App />);
