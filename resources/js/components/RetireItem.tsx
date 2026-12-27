import { useState } from 'react';
import type { FormErrors } from '@/components/FormError';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import RetireText from '@/components/uses/RetireText';
import { useOpener } from '@/hooks/useOpener';
import type { CatalogueItem } from '@/types';

export type RetireAnswers = {
    onSuccess: () => void;
    onError: (errors: FormErrors) => void;
    onFinish: () => void;
};

/**
 * Asks before an item is retired, and says why when it was not. It is open for as long as it is
 * mounted.
 */
export default function RetireItem({
    name,
    item,
    onRetire,
    onClose,
}: {
    name: string;
    /** What is known of it: a variant that was never on has nothing. */
    item?: Pick<CatalogueItem, 'used_by' | 'offered_by' | 'sold'>;
    /** Sends it, and calls back with the answer. */
    onRetire: (answers: RetireAnswers) => void;
    onClose: () => void;
}) {
    const focusOpener = useOpener();
    const [busy, setBusy] = useState(false);
    const [refused, setRefused] = useState<string>();
    const retire = () => {
        setBusy(true);
        onRetire({
            onSuccess: onClose,
            onError: (errors) => setRefused(errors.active ?? errors._form),
            onFinish: () => setBusy(false),
        });
    };

    return (
        <AlertDialog open onOpenChange={(open) => !open && !busy && onClose()}>
            <AlertDialogContent
                onCloseAutoFocus={(e) => {
                    e.preventDefault();
                    focusOpener();
                }}
            >
                <AlertDialogHeader>
                    <AlertDialogTitle>
                        {refused
                            ? `${name} was not retired`
                            : `Retire ${name}?`}
                    </AlertDialogTitle>
                    <AlertDialogDescription role={refused && 'alert'}>
                        {refused ?? <RetireText item={item ?? {}} />}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    {refused ? (
                        <AlertDialogCancel key="close" autoFocus>
                            Close
                        </AlertDialogCancel>
                    ) : (
                        <>
                            <AlertDialogCancel disabled={busy}>
                                Cancel
                            </AlertDialogCancel>
                            <AlertDialogAction
                                variant="destructive"
                                disabled={busy}
                                aria-busy={busy || undefined}
                                onClick={(e) => {
                                    // The question stays up until the answer is in.
                                    e.preventDefault();
                                    retire();
                                }}
                            >
                                {busy ? 'Retiring…' : 'Retire'}
                            </AlertDialogAction>
                        </>
                    )}
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
