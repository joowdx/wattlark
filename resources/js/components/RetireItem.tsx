import ConfirmItem from '@/components/ConfirmItem';
import type { ConfirmAnswers } from '@/components/ConfirmItem';
import RetireText from '@/components/uses/RetireText';
import type { CatalogueItem } from '@/types';

/** Asks before an item is retired. */
export default function RetireItem({
    name,
    item,
    onRetire,
    onClose,
}: {
    name: string;
    /** What is known of it: a variant that was never on has nothing. */
    item?: Pick<CatalogueItem, 'used_by' | 'offered_by' | 'sold'>;
    onRetire: (answers: ConfirmAnswers) => void;
    onClose: () => void;
}) {
    return (
        <ConfirmItem
            title={`Retire ${name}?`}
            action="Retire"
            doing="Retiring…"
            refusedTitle={`${name} was not retired`}
            field="active"
            onConfirm={onRetire}
            onClose={onClose}
        >
            <RetireText item={item ?? {}} />
        </ConfirmItem>
    );
}
