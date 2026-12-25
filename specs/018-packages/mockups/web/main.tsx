import { useState } from 'react';
import { createRoot } from 'react-dom/client';
import Named from '@/components/Named';
import PageHeader from '@/components/PageHeader';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { useWide } from '@/hooks/useWide';
import Counter from './Counter';
import { ITEMS, KIND_NAMES, PACKAGES, ThingPicture, contents, pesos, separately } from './data';
import type { Thing } from './data';
import PackageForm from './PackageForm';
import { Sales, Totals } from './Records';
import './app.css';

const PAGES = {
    prices: { label: 'Setup', title: 'Prices', name: 'Prices' },
    counter: { label: 'Sales', title: 'Counter', name: 'Counter' },
    sales: { label: 'Shift', title: 'Jun', name: 'A shift’s sales' },
    totals: { label: 'Sales', title: 'Item totals', name: 'Item totals' },
};
type Page = keyof typeof PAGES;

function Prices({ packages, onSave }: { packages: Thing[]; onSave: (t: Thing) => void }) {
    const wide = useWide();
    const [form, setForm] = useState<{ of?: Thing } | null>(null);
    const [retiring, setRetiring] = useState<Thing | null>(null);
    const [refused, setRefused] = useState<string>();
    const all = [...packages, ...ITEMS].sort((a, b) => a.name.localeCompare(b.name));
    const notes = (t: Thing) =>
        t.parts ? (
            <>
                <span>{contents(t.parts)}</span>
                <span>{pesos(separately(t.parts))} separately</span>
            </>
        ) : (
            t.onHand !== undefined && `${t.onHand} on hand`
        );
    const retire = (t: Thing) => {
        const inside = packages.filter((p) => p.parts?.some((part) => part.items.includes(t.id))).map((p) => p.name);
        if (inside.length) {
            setRefused(`${t.name} is in ${inside.join(' and ')}. Change ${inside.length > 1 ? 'those packages' : 'that package'} first.`);
        } else {
            setRetiring(null);
        }
    };
    const buttons = (t: Thing) => (
        <>
            <Button variant="outline" aria-label={`Edit ${t.name}`} onClick={() => t.parts && setForm({ of: t })}>
                Edit
            </Button>
            <Button variant="outline" aria-label={`Retire ${t.name}`} onClick={() => { setRefused(undefined); setRetiring(t); }}>
                Retire
            </Button>
        </>
    );

    return (
        <>
            <Button className="self-start" onClick={() => setForm({})}>
                Add item
            </Button>
            {retiring && (
                <AlertDialog open onOpenChange={(open) => !open && setRetiring(null)}>
                    <AlertDialogContent>
                        <AlertDialogHeader>
                            <AlertDialogTitle>{refused ? `${retiring.name} was not retired` : `Retire ${retiring.name}?`}</AlertDialogTitle>
                            <AlertDialogDescription role={refused && 'alert'}>
                                {refused ?? 'The counter stops offering it. Past sales keep it, and you can put it back on the list later.'}
                            </AlertDialogDescription>
                        </AlertDialogHeader>
                        <AlertDialogFooter>
                            <AlertDialogCancel>{refused ? 'Close' : 'Cancel'}</AlertDialogCancel>
                            {!refused && (
                                <AlertDialogAction
                                    variant="destructive"
                                    onClick={(e) => {
                                        e.preventDefault();
                                        retire(retiring);
                                    }}
                                >
                                    Retire
                                </AlertDialogAction>
                            )}
                        </AlertDialogFooter>
                    </AlertDialogContent>
                </AlertDialog>
            )}
            {wide ? (
                <Table>
                    <TableHeader>
                        <TableRow className="hover:bg-transparent">
                            <TableHead>Item</TableHead>
                            <TableHead>Sold for</TableHead>
                            <TableHead className="text-right">Price</TableHead>
                            <TableHead>
                                <span className="sr-only">Actions</span>
                            </TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {all.map((t) => (
                            <TableRow key={t.id}>
                                <TableCell className="rounded-l-md whitespace-normal">
                                    <Named picture={<ThingPicture of={t} size={42} />} notes={notes(t)}>
                                        {t.name}
                                    </Named>
                                </TableCell>
                                <TableCell>{KIND_NAMES[t.kind]}</TableCell>
                                <TableCell className="text-right">{pesos(t.price)}</TableCell>
                                <TableCell className="rounded-r-md">
                                    <div className="flex justify-end gap-2">{buttons(t)}</div>
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            ) : (
                <ul className="flex flex-col gap-2.5">
                    {all.map((t) => (
                        <li key={t.id} className="flex flex-col gap-3 rounded-lg bg-[#1c1c1c] p-3.5">
                            <div className="flex items-start justify-between gap-3">
                                <Named picture={<ThingPicture of={t} size={52} className="self-start" />} notes={notes(t) || KIND_NAMES[t.kind]}>
                                    {t.name}
                                </Named>
                                <span className="font-semibold">{pesos(t.price)}</span>
                            </div>
                            <div className="flex gap-2">{buttons(t)}</div>
                        </li>
                    ))}
                </ul>
            )}
            {form && (
                <PackageForm
                    of={form.of}
                    onClose={() => setForm(null)}
                    onSave={(t) => {
                        onSave(t);
                        setForm(null);
                    }}
                />
            )}
        </>
    );
}

function App() {
    const [page, setPage] = useState<Page>((location.hash.slice(1) || 'prices') as Page);
    const [packages, setPackages] = useState(PACKAGES);
    const save = (t: Thing) => setPackages([...packages.filter((p) => p.id !== t.id), t].sort((a, b) => a.name.localeCompare(b.name)));

    return (
        <main className="mx-auto flex max-w-300 flex-col gap-6 p-6 pb-24 phone:p-3.5">
            <ToggleGroup type="single" variant="outline" aria-label="Page of the mock-up" value={page} onValueChange={(v) => v && setPage(v as Page)} className="flex-wrap self-start">
                {Object.entries(PAGES).map(([key, { name }]) => (
                    <ToggleGroupItem key={key} value={key} className="h-11">
                        {name}
                    </ToggleGroupItem>
                ))}
            </ToggleGroup>
            <PageHeader label={PAGES[page].label} title={PAGES[page].title} />
            {page === 'prices' && <Prices packages={packages} onSave={save} />}
            {page === 'counter' && <Counter packages={packages} />}
            {page === 'sales' && <Sales />}
            {page === 'totals' && <Totals />}
        </main>
    );
}

createRoot(document.getElementById('app')!).render(<App />);
