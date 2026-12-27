import { Button } from '@/components/ui/button';
import type { Priced, PriceListProps, PriceRow } from '@/lib/priceList';

/** Retires what is on sale, and puts back what is not. What was never sold is deleted instead (029). */
export default function RetireButton({
    of,
    row,
    busy,
    onEdit,
    onRetire,
    onPutBack,
    onDelete,
}: {
    of: Priced;
    /** The row it is in: one that never had a price gets it in the form of its item. */
    row: PriceRow;
} & Pick<
    PriceListProps,
    'busy' | 'onEdit' | 'onRetire' | 'onPutBack' | 'onDelete'
>) {
    const remove = of === row && row.deletable && (
        <Button
            variant="outline"
            aria-label={`Delete ${of.name}`}
            onClick={() => onDelete(row)}
        >
            Delete
        </Button>
    );

    if (of.item?.active) {
        return (
            remove || (
                <Button
                    variant="outline"
                    aria-label={`Retire ${of.name}`}
                    onClick={() => onRetire(of)}
                >
                    Retire
                </Button>
            )
        );
    }

    return (
        <>
            <Button
                variant="outline"
                aria-label={`Put back ${of.name}`}
                disabled={busy !== null}
                aria-busy={busy === of.id || undefined}
                onClick={() => (of.item ? onPutBack(of) : onEdit(row.item))}
            >
                {busy === of.id ? 'Restoring…' : 'Put back'}
            </Button>
            {remove}
        </>
    );
}
