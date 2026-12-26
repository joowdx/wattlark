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
import { useOpener } from '@/hooks/useOpener';
import { namesText } from '@/lib/meters';

export type RetireAnswers = {
    onSuccess: () => void;
    onError: (errors: FormErrors) => void;
    onFinish: () => void;
};

const stops = (offeredBy: string[]) =>
    offeredBy.length > 0
        ? `${namesText(offeredBy)} will no longer offer it. `
        : '';

/**
 * Asks before an item is retired, and says why when it was not. It is open for as long as it is
 * mounted.
 */
export default function RetireItem({
    name,
    offeredBy = [],
    onRetire,
    onClose,
}: {
    name: string;
    /** The names of the items that offer it as an add-on. */
    offeredBy?: string[];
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
                        {refused ??
                            `${stops(offeredBy)}The counter stops offering it. Past sales keep it, and you can put it back on the list later.`}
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
