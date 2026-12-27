import ConfirmItem from '@/components/ConfirmItem';
import type { ConfirmAnswers } from '@/components/ConfirmItem';
import { namesText } from '@/lib/meters';
import { amountText } from '@/lib/packs';
import { unitsOf } from '@/lib/priceList';
import type { PriceRow } from '@/lib/priceList';

/** Asks before an item that no sale has is deleted, and says what goes with it (029). */
export default function DeleteItem({
    of,
    onDelete,
    onClose,
}: {
    of: PriceRow;
    onDelete: (answers: ConfirmAnswers) => void;
    onClose: () => void;
}) {
    const { goes_from: from = [], unit } = of.item;
    const units = unitsOf(of);

    return (
        <ConfirmItem
            title={`Delete ${of.name}?`}
            action="Delete"
            doing="Deleting…"
            refusedTitle={`${of.name} was not deleted`}
            field="item"
            onConfirm={onDelete}
            onClose={onClose}
        >
            {from.length > 0 && (
                <strong className="mb-2 block font-semibold wrap-anywhere text-warning">
                    {namesText(from)}{' '}
                    {from.length === 1 ? 'offers or uses' : 'offer or use'} it,
                    and will no longer have it.
                </strong>
            )}
            {units > 0 &&
                `What is on hand, ${amountText(units, unit)}, leaves the stock list. `}
            This cannot be undone.
        </ConfirmItem>
    );
}
