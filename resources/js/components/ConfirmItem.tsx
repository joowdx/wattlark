import { useState } from 'react';
import type { ReactNode } from 'react';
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

export type ConfirmAnswers = {
    onSuccess: () => void;
    onError: (errors: FormErrors) => void;
    onFinish: () => void;
};

/**
 * Asks before something is done to an item, and says why when it was not. It is open for as long
 * as it is mounted.
 */
export default function ConfirmItem({
    title,
    action,
    doing,
    refusedTitle,
    field,
    children,
    onConfirm,
    onClose,
}: {
    title: string;
    action: string;
    /** What the button says while it waits for the answer. */
    doing: string;
    refusedTitle: string;
    /** The field that a refusal is about. */
    field: string;
    children: ReactNode;
    /** Sends it, and calls back with the answer. */
    onConfirm: (answers: ConfirmAnswers) => void;
    onClose: () => void;
}) {
    const focusOpener = useOpener();
    const [busy, setBusy] = useState(false);
    const [refused, setRefused] = useState<string>();
    const confirm = () => {
        setBusy(true);
        onConfirm({
            onSuccess: onClose,
            onError: (errors) => setRefused(errors[field] ?? errors._form),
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
                        {refused ? refusedTitle : title}
                    </AlertDialogTitle>
                    <AlertDialogDescription role={refused && 'alert'}>
                        {refused ?? children}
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
                                    confirm();
                                }}
                            >
                                {busy ? doing : action}
                            </AlertDialogAction>
                        </>
                    )}
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
