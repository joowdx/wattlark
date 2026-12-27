import { ChevronDownIcon } from 'lucide-react';
import Row from '@/components/Row';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Collapsible,
    CollapsibleContent,
    CollapsibleTrigger,
} from '@/components/ui/collapsible';
import { ThingPicture, pesos, thing, units } from './data';

type Used = { product: string; units: number; by: string };
type Sale = {
    order: string;
    total: number;
    time: string;
    paid: string;
    of: string;
    lines: string[];
    used: Used[];
    voided?: string;
};

const SALES: Sale[] = [
    {
        order: '34',
        total: 15200,
        time: 'Today, 9:12 AM',
        paid: 'Cash',
        of: 'wash',
        lines: [`2 × Wash, ${pesos(14000)}`, `1 × Ariel, ${pesos(1200)}`],
        used: [{ product: 'ariel', units: 2, by: 'Wash' }],
    },
    {
        order: '33',
        total: 83800,
        time: 'Today, 9:02 AM',
        paid: 'GCash',
        of: 'shoes',
        lines: [
            `2 × Shoe Cleaning, Deep, ${pesos(59800)}`,
            `2 × Water Repellent, ${pesos(24000)}`,
        ],
        used: [
            { product: 'cleaner', units: 60, by: 'Shoe Cleaning, Deep' },
            { product: 'repellent', units: 30, by: 'Water Repellent' },
        ],
    },
    {
        order: '32',
        total: 7000,
        time: 'Today, 8:55 AM',
        paid: 'Cash',
        of: 'dry',
        lines: [`1 × Dry, ${pesos(7000)}`],
        used: [],
    },
    {
        order: '31',
        total: 7000,
        time: 'Today, 8:41 AM',
        paid: 'Cash',
        of: 'wash',
        lines: [`1 × Wash, ${pesos(7000)}`],
        used: [{ product: 'ariel', units: 1, by: 'Wash' }],
        voided: 'Voided today, 8:50 AM. Wrong order.',
    },
];

/** The sales, each with what it used (AS5-3). */
export default function Sales({ id }: { id?: string }) {
    return (
        <ul className="flex flex-col gap-3">
            {SALES.map((sale) => (
                <Row
                    key={sale.order}
                    className="[&>div]:items-start"
                    picture={<ThingPicture of={thing(sale.of)} size={64} />}
                    title={
                        <span className="flex flex-wrap items-center gap-2">
                            {pesos(sale.total)}
                            <Badge variant="outline">Order {sale.order}</Badge>
                            <Badge variant="outline">{sale.paid}</Badge>
                            {sale.voided && (
                                <Badge variant="destructive">Voided</Badge>
                            )}
                        </span>
                    }
                    actions={
                        <span className="text-sm text-muted-foreground">
                            {sale.time}
                        </span>
                    }
                >
                    <ul className="text-foreground">
                        {sale.lines.map((line) => (
                            <li key={line}>{line}</li>
                        ))}
                    </ul>
                    {sale.voided && <p>{sale.voided}</p>}
                    {sale.used.length > 0 && (
                        <UsedInSale sale={sale} open={sale.order === id} />
                    )}
                </Row>
            ))}
        </ul>
    );
}

function UsedInSale({ sale, open }: { sale: Sale; open: boolean }) {
    return (
        <Collapsible defaultOpen={open}>
            <CollapsibleTrigger asChild>
                <Button
                    type="button"
                    variant="ghost"
                    className="group -ml-2.5 gap-1 px-2.5 text-sm font-normal text-foreground"
                >
                    Used
                    <ChevronDownIcon className="group-data-[state=open]:rotate-180" />
                </Button>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <ul className="flex flex-col gap-2 pb-1">
                    {sale.used.map((u) => (
                        <li
                            key={u.product + u.by}
                            className="flex items-center gap-2.5"
                        >
                            <ThingPicture of={thing(u.product)} size={32} />
                            <span className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
                                <span className="wrap-anywhere">
                                    <span className="font-semibold text-foreground">
                                        {units(u.units, thing(u.product))}{' '}
                                        {thing(u.product).name}
                                    </span>
                                    , by {u.by}
                                </span>
                                {sale.voided && (
                                    <Badge variant="secondary">Put back</Badge>
                                )}
                            </span>
                        </li>
                    ))}
                </ul>
            </CollapsibleContent>
        </Collapsible>
    );
}
