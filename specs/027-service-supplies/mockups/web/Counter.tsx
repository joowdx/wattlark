import { ChevronDown, Plus, TriangleAlertIcon } from 'lucide-react';
import { useState } from 'react';
import { QuantityField } from '@/components/SaleLineFields';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import {
    AddOnPicking,
    ChoicePicking,
    VariantPicking,
} from '../../../024-add-ons/mockups/web/Picking';
import type { Extras } from '../../../024-add-ons/mockups/web/Picking';
import {
    ITEMS,
    ThingPicture,
    isLeftOut,
    isSold,
    pesos,
    priceRange,
    products,
    thing,
    units,
    usedBy,
} from './data';
import type { Thing } from './data';

type Line = {
    key: number;
    of: string;
    variant?: string;
    picks: string[];
    ones: Extras[];
};
type Open =
    | { what: 'variant'; of: string; line?: number }
    | { what: 'choice'; line: number; at: number }
    | { what: 'addons'; line: number; at: number };

const priceOf = (l: Line) =>
    thing(l.of).variants?.[l.variant!]?.price ?? thing(l.of).price;
const taken = (l: Line) =>
    l.ones.flatMap((o) => Object.entries(o).filter(([, n]) => n > 0));
const inside = (l: Line) => {
    let pick = 0;

    return (thing(l.of).parts ?? []).map((p) =>
        p.name ? l.picks[pick++] : p.items[0],
    );
};
const amountOf = (l: Line) =>
    l.ones.length * priceOf(l) +
    taken(l).reduce((sum, [id, n]) => sum + n * thing(id).price, 0);

/** Product to units: what the lines sell, and what they use on top of that (research R5, R6). */
const soldIn = (lines: Line[]) =>
    tally(
        lines.flatMap((l) => [
            ...[l.of, ...inside(l)].map((id): [string, number] => [
                id,
                l.ones.length,
            ]),
            ...taken(l),
        ]),
    );
const usedIn = (lines: Line[]) =>
    tally(
        lines.flatMap((l) => {
            const kept = inside(l).flatMap((id) =>
                usedBy(id).filter(
                    (u) => !isLeftOut(thing(l.of), id, u.product),
                ),
            );

            return [
                ...[...usedBy(l.of, l.variant), ...kept].map(
                    (u): [string, number] => [
                        u.product,
                        u.units * l.ones.length,
                    ],
                ),
                ...taken(l).flatMap(([id, n]) =>
                    usedBy(id).map((u): [string, number] => [
                        u.product,
                        u.units * n,
                    ]),
                ),
            ];
        }),
    );
const tally = (rows: [string, number][]) =>
    rows.reduce<Record<string, number>>(
        (sums, [id, n]) => ({ ...sums, [id]: (sums[id] ?? 0) + n }),
        {},
    );

const START: Line[] = [
    { key: 1, of: 'wash', picks: [], ones: [{}, {}] },
    { key: 2, of: 'shoes', variant: 'Deep', picks: [], ones: [{ repel: 1 }] },
];

/** The Counter: what is used is not listed, and warns above the total when there is too little (AS2-6, AS2-7, AS2-9). */
export default function Counter() {
    const [lines, setLines] = useState(START);
    const [open, setOpen] = useState<Open>();
    const [payBy, setPayBy] = useState('Cash');
    const [next, setNext] = useState(3);
    const sold = soldIn(lines);
    const used = usedIn(lines);
    const toSell = (t: Thing) => t.onHand! - (sold[t.id] ?? 0);
    const short = products().filter(
        (t) => used[t.id] && toSell(t) < used[t.id],
    );
    const line =
        open && 'line' in open
            ? lines.find((l) => l.key === open.line)
            : undefined;
    const set = (l: Line, change: Partial<Line>) =>
        setLines(lines.map((o) => (o === l ? { ...l, ...change } : o)));
    const close = () => setOpen(undefined);
    const add = (t: Thing, variant?: string) => {
        const same = lines.find((l) => l.of === t.id && l.variant === variant);

        if (same) {
            set(same, { ones: [...same.ones, {}] });
        } else {
            setLines([
                ...lines,
                {
                    key: next,
                    of: t.id,
                    variant,
                    picks: (t.parts ?? [])
                        .filter((p) => p.name)
                        .map((p) => p.items[0]),
                    ones: [{}],
                },
            ]);
            setNext(next + 1);
        }

        close();
    };
    const resize = (l: Line, n: number) =>
        n < 1
            ? setLines(lines.filter((o) => o !== l))
            : set(l, {
                  ones: Array.from({ length: n }, (_, i) => l.ones[i] ?? {}),
              });
    const mostOf = (l: Line) =>
        thing(l.of).onHand === undefined
            ? Infinity
            : l.ones.length + toSell(thing(l.of));

    return (
        <div className="grid items-start gap-4 min-[821px]:grid-cols-[minmax(0,1fr)_20.625rem] wide:grid-cols-[minmax(0,1fr)_23.25rem]">
            <section
                aria-label="Items"
                className="grid min-w-0 grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-1 min-[821px]:-mx-3 phone:order-last phone:grid-cols-2"
            >
                {ITEMS.filter(
                    (t) => isSold(t) && !t.addOnOnly && !t.retired,
                ).map((t) => {
                    const left =
                        t.onHand === undefined
                            ? undefined
                            : Math.max(0, toSell(t) - (used[t.id] ?? 0));
                    const n = lines
                        .filter((l) => l.of === t.id)
                        .reduce((sum, l) => sum + l.ones.length, 0);

                    return (
                        <Button
                            key={t.id}
                            type="button"
                            variant="ghost"
                            disabled={t.onHand !== undefined && toSell(t) < 1}
                            onClick={() =>
                                t.variants
                                    ? setOpen({ what: 'variant', of: t.id })
                                    : add(t)
                            }
                            className="relative flex-col items-start justify-start gap-0 rounded-lg p-3 text-left font-normal whitespace-normal hover:bg-muted active:bg-accent phone:p-2"
                        >
                            <ThingPicture
                                of={t}
                                className="mb-2.5 w-full shadow-[0_8px_24px_rgba(0,0,0,.4)]"
                            />
                            <span className="font-bold wrap-anywhere">
                                {t.name}
                            </span>
                            <span className="text-sm text-muted-foreground">
                                {priceRange(t)}
                            </span>
                            {left !== undefined && (
                                <span
                                    className={
                                        left
                                            ? 'text-sm text-muted-foreground'
                                            : 'text-sm font-semibold text-warning'
                                    }
                                >
                                    {left ? `${left} on hand` : 'None on hand'}
                                </span>
                            )}
                            {n > 0 && (
                                <span className="absolute top-5 right-5 grid h-7.5 min-w-7.5 place-items-center rounded-full bg-primary px-1.5 font-bold text-primary-foreground shadow-lg">
                                    {n}
                                </span>
                            )}
                        </Button>
                    );
                })}
            </section>
            <div className="flex flex-col gap-3 rounded-[10px] bg-[#1c1c1c] p-4.5 min-[821px]:sticky min-[821px]:top-4">
                <div role="status" className="empty:hidden">
                    {short.length > 0 && (
                        <Alert className="border-warning/50 bg-warning/10 px-3 py-2.5 text-warning">
                            <TriangleAlertIcon aria-hidden="true" />
                            <AlertDescription className="gap-1 font-semibold text-warning">
                                {short.map((t) => (
                                    <p key={t.id}>
                                        {t.name}:{' '}
                                        {toSell(t) > 0
                                            ? `only ${t.unit === 'ml' ? units(toSell(t), t) : toSell(t)}`
                                            : 'none'}{' '}
                                        left in stock
                                    </p>
                                ))}
                            </AlertDescription>
                        </Alert>
                    )}
                </div>
                <p>
                    <span className="block text-sm text-muted-foreground">
                        Total
                    </span>
                    <strong className="block text-[2.625rem] leading-[1.1] font-bold tracking-[-.05em] tabular-nums">
                        {pesos(lines.reduce((sum, l) => sum + amountOf(l), 0))}
                    </strong>
                </p>
                {lines.length === 0 && (
                    <p className="py-2 text-muted-foreground">
                        Pick an item to start.
                    </p>
                )}
                <ul
                    aria-label="This sale"
                    className="flex flex-col gap-5 empty:hidden"
                >
                    {lines.map((l) => {
                        const t = thing(l.of);
                        const most = mostOf(l);

                        return (
                            <li key={l.key} className="flex flex-col gap-2">
                                <div className="flex items-start gap-2.5">
                                    <ThingPicture
                                        of={t}
                                        size={44}
                                        className="tablet:hidden"
                                    />
                                    <div className="min-w-0 flex-1">
                                        <p className="font-bold wrap-anywhere">
                                            {t.name}
                                        </p>
                                        {l.variant && (
                                            <Button
                                                type="button"
                                                variant="ghost"
                                                size="sm"
                                                aria-label={`${t.name}, ${l.variant}, change`}
                                                className="-ml-2 h-7 gap-1 px-2 font-normal"
                                                onClick={() =>
                                                    setOpen({
                                                        what: 'variant',
                                                        of: t.id,
                                                        line: l.key,
                                                    })
                                                }
                                            >
                                                {l.variant}
                                                <ChevronDown />
                                            </Button>
                                        )}
                                        <p className="text-sm text-muted-foreground tabular-nums">
                                            {pesos(priceOf(l) * l.ones.length)}
                                        </p>
                                    </div>
                                    <QuantityField
                                        id={`line-${l.key}`}
                                        itemName={t.name}
                                        value={String(l.ones.length)}
                                        onChange={(v) =>
                                            resize(
                                                l,
                                                Math.min(
                                                    most,
                                                    Number.parseInt(v, 10) || 1,
                                                ),
                                            )
                                        }
                                        onDone={() => {}}
                                        onLess={() =>
                                            resize(l, l.ones.length - 1)
                                        }
                                        onRemove={() => resize(l, 0)}
                                        hasMore={l.ones.length < most}
                                        invalid={false}
                                    />
                                </div>
                                {l.ones.length >= most && (
                                    <p className="pl-5 text-sm text-muted-foreground">
                                        Only {t.onHand} {t.name} left.
                                    </p>
                                )}
                                {t.parts && (
                                    <div className="flex flex-col gap-2 pl-5">
                                        <p className="text-sm text-muted-foreground">
                                            {t.parts
                                                .filter((p) => !p.name)
                                                .map(
                                                    (p) =>
                                                        thing(p.items[0]).name,
                                                )
                                                .join(', ')}
                                        </p>
                                        {t.parts
                                            .filter((p) => p.name)
                                            .map((p, at) => (
                                                <Button
                                                    key={p.name}
                                                    type="button"
                                                    variant="secondary"
                                                    aria-label={`${p.name}: ${thing(l.picks[at]).name}, change`}
                                                    className="h-13 w-full justify-start gap-2.5 rounded-lg bg-white/10 pr-3 pl-1.5 hover:bg-white/15"
                                                    onClick={() =>
                                                        setOpen({
                                                            what: 'choice',
                                                            line: l.key,
                                                            at,
                                                        })
                                                    }
                                                >
                                                    <ThingPicture
                                                        of={thing(l.picks[at])}
                                                        size={36}
                                                    />
                                                    <span className="flex flex-col items-start leading-tight">
                                                        <span className="text-sm font-normal text-muted-foreground">
                                                            {p.name}
                                                        </span>
                                                        {
                                                            thing(l.picks[at])
                                                                .name
                                                        }
                                                    </span>
                                                    <ChevronDown className="ml-auto" />
                                                </Button>
                                            ))}
                                    </div>
                                )}
                                {t.addOns && (
                                    <ul className="flex flex-col gap-3 pl-5">
                                        {l.ones.map((o, at) => (
                                            <li
                                                key={at}
                                                className="flex flex-col gap-1.5"
                                            >
                                                {Object.entries(o)
                                                    .filter(([, n]) => n > 0)
                                                    .map(([id, n]) => (
                                                        <p
                                                            key={id}
                                                            className="flex min-h-9 items-center gap-2.5 text-sm"
                                                        >
                                                            <ThingPicture
                                                                of={thing(id)}
                                                                size={32}
                                                            />
                                                            <span className="flex-1 font-semibold">
                                                                {thing(id).name}
                                                            </span>
                                                            <span className="tabular-nums">
                                                                {pesos(
                                                                    n *
                                                                        thing(
                                                                            id,
                                                                        ).price,
                                                                )}
                                                            </span>
                                                        </p>
                                                    ))}
                                                <Button
                                                    type="button"
                                                    variant="outline"
                                                    className="gap-1.5 self-start px-2.5 text-sm"
                                                    onClick={() =>
                                                        setOpen({
                                                            what: 'addons',
                                                            line: l.key,
                                                            at,
                                                        })
                                                    }
                                                >
                                                    <Plus />
                                                    Add-ons
                                                </Button>
                                            </li>
                                        ))}
                                    </ul>
                                )}
                            </li>
                        );
                    })}
                </ul>
                <ToggleGroup
                    type="single"
                    variant="outline"
                    aria-label="Paid by"
                    value={payBy}
                    onValueChange={(v) => v && setPayBy(v)}
                    className="w-full"
                >
                    {['Cash', 'GCash', 'Pay later'].map((m) => (
                        <ToggleGroupItem
                            key={m}
                            value={m}
                            className="h-11 flex-1"
                        >
                            {m}
                        </ToggleGroupItem>
                    ))}
                </ToggleGroup>
                <Button
                    type="button"
                    disabled={lines.length === 0}
                    onClick={() => setLines([])}
                >
                    Record sale
                </Button>
            </div>
            {open?.what === 'variant' && (
                <VariantPicking
                    of={thing(open.of)}
                    picked={[line?.variant ?? '']}
                    onPick={(_, v) =>
                        line
                            ? (set(line, { variant: v }), close())
                            : add(thing(open.of), v)
                    }
                    onClose={close}
                />
            )}
            {open?.what === 'choice' && line && (
                <ChoicePicking
                    of={thing(line.of)}
                    name={
                        thing(line.of).parts!.filter((p) => p.name)[open.at]
                            .name!
                    }
                    items={
                        thing(line.of).parts!.filter((p) => p.name)[open.at]
                            .items
                    }
                    picked={line.picks[open.at]}
                    onPick={(id) => {
                        set(line, {
                            picks: line.picks.map((p, i) =>
                                i === open.at ? id : p,
                            ),
                        });
                        close();
                    }}
                    onClose={close}
                />
            )}
            {open?.what === 'addons' && line && (
                <AddOnPicking
                    of={thing(line.of)}
                    values={[line.variant!]}
                    ones={line.ones}
                    at={open.at}
                    onAt={(at) => at !== 'all' && setOpen({ ...open, at })}
                    onChange={(ones) => set(line, { ones })}
                    onClose={close}
                />
            )}
        </div>
    );
}
