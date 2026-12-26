import { ChevronDownIcon, ChevronRightIcon, XIcon } from 'lucide-react';
import { useState } from 'react';
import DataTable from '@/components/DataTable';
import StatTile from '@/components/StatTile';
import { Button } from '@/components/ui/button';
import {
    Collapsible,
    CollapsibleContent,
    CollapsibleTrigger,
} from '@/components/ui/collapsible';
import {
    Item,
    ItemActions,
    ItemContent,
    ItemDescription,
    ItemGroup,
    ItemMedia,
    ItemTitle,
} from '@/components/ui/item';
import {
    ThingPicture,
    inPacks,
    isSold,
    number,
    pesos,
    thing,
    units,
} from './data';

type Report = {
    tiles: [label: string, units: number][];
    used: { by: string; units: number; back?: number }[];
    after: [label: string, units: number][];
    missing: number;
    surplus: number;
    closing: number;
};
type Entry = {
    type: string;
    about?: string;
    by?: string;
    sale?: string;
    time: string;
    change: number;
};

const REPORTS: Record<string, Report> = {
    ariel: {
        tiles: [
            ['Opening', 37],
            ['Stock in', 420],
            ['Sold', -140],
        ],
        used: [
            { by: 'wash', units: 252, back: 3 },
            { by: 'hot', units: 58 },
        ],
        after: [
            ['Written off', 0],
            ['Count corrections', -6],
        ],
        missing: 6,
        surplus: 0,
        closing: 1,
    },
    cleaner: {
        tiles: [
            ['Opening', 1240],
            ['Stock in', 8000],
        ],
        used: [{ by: 'shoes', units: 3440 }],
        after: [
            ['Written off', 0],
            ['Count corrections', -300],
        ],
        missing: 300,
        surplus: 0,
        closing: 5500,
    },
    repellent: {
        tiles: [
            ['Opening', 405],
            ['Stock in', 0],
        ],
        used: [
            { by: 'repel', units: 330 },
            { by: 'shoes', units: 105 },
        ],
        after: [['Written off', 0]],
        missing: 0,
        surplus: 0,
        closing: -30,
    },
};
const ENTRIES: Record<string, Entry[]> = {
    ariel: [
        {
            type: 'Used',
            by: 'wash',
            sale: '34',
            time: 'Today, 9:12 AM',
            change: -2,
        },
        {
            type: 'Sold',
            about: 'Sale',
            sale: '34',
            time: 'Today, 9:12 AM',
            change: -1,
        },
        {
            type: 'Put back',
            about: 'Void',
            by: 'wash',
            sale: '31',
            time: 'Today, 8:50 AM',
            change: 1,
        },
        {
            type: 'Used',
            by: 'wash',
            sale: '31',
            time: 'Today, 8:41 AM',
            change: -1,
        },
        {
            type: 'Used',
            by: 'hot',
            sale: '30',
            time: 'Yesterday, 6:20 PM',
            change: -2,
        },
        {
            type: 'Count corrections',
            about: 'counted 48 of 54 expected',
            time: 'Dec 20, 8:05 PM',
            change: -6,
        },
    ],
    cleaner: [
        {
            type: 'Count corrections',
            about: 'counted 1 jug and 1,500 ml, 5,800 ml expected',
            time: 'Today, 9:30 AM',
            change: -300,
        },
        {
            type: 'Used',
            by: 'shoes',
            about: 'Deep',
            sale: '33',
            time: 'Today, 9:02 AM',
            change: -30,
        },
        {
            type: 'Used',
            by: 'shoes',
            about: 'Premium',
            sale: '29',
            time: 'Yesterday, 5:11 PM',
            change: -40,
        },
        {
            type: 'Stock in',
            about: '2 jugs',
            time: 'Dec 15, 10:30 AM',
            change: 8000,
        },
    ],
    repellent: [
        {
            type: 'Used',
            by: 'repel',
            sale: '33',
            time: 'Today, 9:02 AM',
            change: -30,
        },
        {
            type: 'Used',
            by: 'shoes',
            about: 'Premium',
            sale: '29',
            time: 'Yesterday, 5:11 PM',
            change: -15,
        },
    ],
};
const signed = (n: number) => (n > 0 ? `+${number(n)}` : number(n));

/** One product in the stock, with what was used and by which service (027 US5). */
export default function Product({ id = 'ariel' }: { id?: string }) {
    const of = thing(REPORTS[id] ? id : 'ariel');
    const report = REPORTS[of.id];
    const [open, setOpen] = useState(false);
    const [by, setBy] = useState<string>();
    const used = report.used.reduce((sum, u) => sum + u.units, 0);
    const worth = (n: number) => (
        <dd className="mt-1 text-sm text-muted-foreground">
            {isSold(of) ? pesos(n * of.price) : '–'}
        </dd>
    );
    const packs = (n: number) =>
        inPacks(n, of) && (
            <dd className="mt-1 text-sm text-muted-foreground">
                {inPacks(n, of)}
            </dd>
        );
    const tile = ([label, n]: [string, number]) => (
        <StatTile
            key={label}
            label={label}
            value={label === 'Opening' || n === 0 ? number(n) : signed(n)}
        />
    );

    return (
        <div className="flex flex-col gap-6">
            <a
                href="#Stock"
                className="inline-flex min-h-11 items-center self-start underline-offset-4 hover:underline"
            >
                ← All products
            </a>
            <section aria-labelledby="summary" className="flex flex-col gap-4">
                <div>
                    <h2
                        id="summary"
                        className="text-2xl font-bold tracking-tight"
                    >
                        Summary
                    </h2>
                    <p className="text-sm text-muted-foreground">
                        December 1 to 27, in {of.unit}
                        {of.pack &&
                            `. Comes in: ${of.pack.name} of ${units(of.pack.units, of)}`}
                    </p>
                </div>
                <Collapsible
                    open={open}
                    onOpenChange={setOpen}
                    className="flex flex-col gap-3"
                >
                    <dl className="grid [grid-auto-flow:dense] grid-cols-[repeat(auto-fit,minmax(8.75rem,1fr))] gap-3 phone:grid-cols-2">
                        {report.tiles.map(tile)}
                        <StatTile label="Used" value={signed(-used)}>
                            <dd>
                                <CollapsibleTrigger asChild>
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        className="group -mb-2 -ml-2.5 gap-1 px-2.5 text-sm font-normal"
                                    >
                                        By service
                                        <ChevronDownIcon className="group-data-[state=open]:rotate-180" />
                                    </Button>
                                </CollapsibleTrigger>
                            </dd>
                        </StatTile>
                        <CollapsibleContent className="col-span-full min-[821px]:order-last">
                            <dt className="sr-only">Used by service</dt>
                            <dd>
                                <ItemGroup
                                    aria-label="Used by service"
                                    className="gap-0 rounded-lg bg-muted px-4 py-2"
                                >
                                    {report.used.map((u) => (
                                        <Item
                                            key={u.by}
                                            role="listitem"
                                            size="sm"
                                            className="flex-nowrap gap-3 px-0 py-2"
                                        >
                                            <ItemMedia className="translate-y-0! self-center!">
                                                <ThingPicture
                                                    of={thing(u.by)}
                                                    size={44}
                                                />
                                            </ItemMedia>
                                            <ItemContent className="min-w-0 gap-0.5">
                                                <ItemTitle className="wrap-anywhere">
                                                    {thing(u.by).name}
                                                </ItemTitle>
                                                <ItemDescription>
                                                    {units(u.units, of)}
                                                    {u.back &&
                                                        `, ${number(u.back)} put back`}
                                                </ItemDescription>
                                            </ItemContent>
                                            <ItemActions>
                                                <Button
                                                    type="button"
                                                    variant="outline"
                                                    aria-pressed={by === u.by}
                                                    aria-label={`Entries of ${thing(u.by).name}`}
                                                    onClick={() => setBy(u.by)}
                                                >
                                                    Entries
                                                </Button>
                                            </ItemActions>
                                        </Item>
                                    ))}
                                </ItemGroup>
                            </dd>
                        </CollapsibleContent>
                        {report.after.map(tile)}
                        <StatTile
                            label="Missing"
                            value={number(report.missing)}
                        >
                            {worth(report.missing)}
                        </StatTile>
                        <StatTile
                            label="Surplus"
                            value={number(report.surplus)}
                        >
                            {worth(report.surplus)}
                        </StatTile>
                        <StatTile
                            label="Closing"
                            value={
                                <span
                                    className={
                                        report.closing < 0
                                            ? 'text-destructive'
                                            : ''
                                    }
                                >
                                    {number(report.closing)}
                                </span>
                            }
                        >
                            {report.closing < 0 ? (
                                <dd className="mt-1 text-sm font-semibold text-destructive">
                                    Below zero
                                </dd>
                            ) : (
                                packs(report.closing)
                            )}
                        </StatTile>
                    </dl>
                </Collapsible>
            </section>
            <section aria-labelledby="entries" className="flex flex-col gap-4">
                <div className="flex flex-wrap items-end justify-between gap-3">
                    <div>
                        <h2
                            id="entries"
                            className="text-2xl font-bold tracking-tight"
                        >
                            Entries
                        </h2>
                        <p className="text-sm text-muted-foreground">
                            {by
                                ? `Used by ${thing(by).name}. Newest first.`
                                : 'Newest first.'}
                        </p>
                    </div>
                    {by && (
                        <Button
                            type="button"
                            variant="outline"
                            onClick={() => setBy(undefined)}
                        >
                            <XIcon data-icon="inline-start" />
                            Show all
                        </Button>
                    )}
                </div>
                <DataTable
                    label="Entries"
                    rows={ENTRIES[of.id].filter((e) => !by || e.by === by)}
                    rowKey={(e) => `${e.type} ${e.by} ${e.time} ${e.change}`}
                    columns={[
                        {
                            key: 'entry',
                            label: 'Entry',
                            cell: (e) => (
                                <>
                                    <span className="font-semibold">
                                        {e.type}
                                    </span>
                                    <span className="block text-sm font-normal text-muted-foreground">
                                        {[
                                            e.type === 'Used'
                                                ? `By ${thing(e.by!).name}`
                                                : e.about,
                                            e.type === 'Used'
                                                ? e.about
                                                : e.by &&
                                                  `used by ${thing(e.by).name}`,
                                        ]
                                            .filter(Boolean)
                                            .join(', ')}
                                    </span>
                                </>
                            ),
                        },
                        { key: 'time', label: 'Time', cell: (e) => e.time },
                        {
                            key: 'change',
                            label: 'Change',
                            align: 'end',
                            cell: (e) => (
                                <span className="text-xl font-bold">
                                    {signed(e.change)}
                                </span>
                            ),
                        },
                        {
                            key: 'sale',
                            label: 'Sale',
                            align: 'end',
                            cell: (e) =>
                                e.sale && (
                                    <Button
                                        asChild
                                        variant="ghost"
                                        className="-mr-2.5 gap-1 px-2.5 phone:mr-0 phone:-ml-2.5"
                                    >
                                        <a
                                            href={`#Sales/${e.sale}`}
                                            aria-label={`Sale of order ${e.sale}`}
                                        >
                                            Order {e.sale}
                                            <ChevronRightIcon />
                                        </a>
                                    </Button>
                                ),
                        },
                    ]}
                />
            </section>
        </div>
    );
}
