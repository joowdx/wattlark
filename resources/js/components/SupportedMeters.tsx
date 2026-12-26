import { ChevronDown } from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Collapsible,
    CollapsibleContent,
    CollapsibleTrigger,
} from '@/components/ui/collapsible';
import { Item, ItemGroup } from '@/components/ui/item';
import { modelText } from '@/lib/meters';
import type { SupportedMeter } from '@/types';

/** The meters that can be added, by maker (022 AS2-15). */
export default function SupportedMeters({
    meters,
    open,
    onOpenChange,
}: {
    meters: SupportedMeter[];
    open: boolean;
    onOpenChange: (open: boolean) => void;
}) {
    return (
        <Collapsible open={open} onOpenChange={onOpenChange}>
            <CollapsibleTrigger asChild>
                <Button variant="ghost" className="-ml-4">
                    Which meters work?
                    <ChevronDown aria-hidden="true" />
                </Button>
            </CollapsibleTrigger>
            <CollapsibleContent>
                <ItemGroup aria-label="Meters that work">
                    {meters.map((meter) => (
                        <Item
                            key={modelText(meter)}
                            role="listitem"
                            size="sm"
                            className="px-0 py-1.5"
                        >
                            {modelText(meter)}
                            {!meter.tried && (
                                <Badge variant="secondary">Not tried yet</Badge>
                            )}
                        </Item>
                    ))}
                </ItemGroup>
            </CollapsibleContent>
        </Collapsible>
    );
}
