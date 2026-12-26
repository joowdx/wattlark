import { noMoreText } from '@/lib/usesText';
import type { CatalogueItem } from '@/types';

/** What retiring an item does; one that is used first names the items that use it (027 AS1-6). */
export default function RetireText({
    item: { used_by = [], sold },
}: {
    item: Pick<CatalogueItem, 'used_by' | 'sold'>;
}) {
    return (
        <>
            {used_by.length > 0 && (
                <strong className="mb-2 block font-semibold text-warning">
                    {noMoreText(used_by.map(({ name }) => name))}
                </strong>
            )}
            {sold === 'not_sold'
                ? 'You can put it back on the list later.'
                : 'The counter stops offering it. Past sales keep it, and you can put it back on the list later.'}
        </>
    );
}
