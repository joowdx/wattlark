import { Button } from '@/components/ui/button';
import type { Priced, PriceListProps, PriceRow } from '@/lib/priceList';

/** Retires what is on sale, and puts back what is not. */
export default function RetireButton({
    of,
    row,
    busy,
    onEdit,
    onRetire,
    onPutBack,
}: {
    of: Priced;
    /** The row it is in: one that never had a price gets it in the form of its item. */
    row: PriceRow;
} & Pick<PriceListProps, 'busy' | 'onEdit' | 'onRetire' | 'onPutBack'>) {
    if (of.item?.active) {
        return (
            <Button
                variant="outline"
                aria-label={`Retire ${of.name}`}
                onClick={() => onRetire(of)}
            >
                Retire
            </Button>
        );
    }

    return (
        <Button
            variant="outline"
            aria-label={`Put back ${of.name}`}
            disabled={busy !== null}
            aria-busy={busy === of.id || undefined}
            onClick={() => (of.item ? onPutBack(of) : onEdit(row.item))}
        >
            {busy === of.id ? 'Restoring…' : 'Put back'}
        </Button>
    );
}
