import { Badge } from '@/components/ui/badge';
import { asksSigns } from '@/lib/asks';
import type { Asked } from '@/types';

/** What an item asks for and whether the queue follows it, after its name (021 AS1-5). */
export default function AsksSigns({ item }: { item: Asked }) {
    return asksSigns(item).map((sign) => (
        <Badge key={sign} variant="outline">
            {sign}
        </Badge>
    ));
}
