import NoMore from '@/components/uses/NoMore';
import { namesText } from '@/lib/meters';
import type { CatalogueItem } from '@/types';

/** What retiring an item does; one that is used first names the items that use it (027 AS1-6). */
export default function RetireText({
    item: { used_by = [], offered_by = [], sold },
}: {
    item: Pick<CatalogueItem, 'used_by' | 'offered_by' | 'sold'>;
}) {
    return (
        <>
            <NoMore of={used_by} className="mb-2" />
            {offered_by.length > 0 &&
                `${namesText(offered_by)} will no longer offer it. `}
            {sold === 'not_sold'
                ? 'You can put it back on the list later.'
                : 'The counter stops offering it. Past sales keep it, and you can put it back on the list later.'}
        </>
    );
}
