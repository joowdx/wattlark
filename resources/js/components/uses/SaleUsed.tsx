import { ChevronDownIcon } from 'lucide-react';
import Picture from '@/components/Picture';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Collapsible,
    CollapsibleContent,
    CollapsibleTrigger,
} from '@/components/ui/collapsible';
import { amountText } from '@/lib/packs';
import type { SaleUse } from '@/types';

/** What a sale used beside what it sold, closed at first (027 AS5-3). */
export default function SaleUsed({
    used,
    voided,
}: {
    used: SaleUse[];
    /** The sale is voided, which put it all back. */
    voided: boolean;
}) {
    return (
        <Collapsible>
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
                <ul aria-label="Used" className="flex flex-col gap-2 pb-1">
                    {used.map((use, i) => (
                        <li key={i} className="flex items-center gap-2.5">
                            <Picture
                                kind="product"
                                icon={use.icon}
                                colour={use.colour}
                                size={32}
                            />
                            <span className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
                                <span className="wrap-anywhere">
                                    <span className="font-semibold text-foreground">
                                        {amountText(use.units, use.unit)}{' '}
                                        {use.name}
                                    </span>
                                    , by {use.by}
                                </span>
                                {voided && (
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
