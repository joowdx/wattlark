import { useState } from 'react';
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

/** Asks before an item is retired. It is open for as long as it is mounted. */
export default function RetireItem({
    name,
    onRetire,
    onClose,
}: {
    name: string;
    /** Sends it, and calls back when the answer is in. */
    onRetire: (settled: () => void) => void;
    onClose: () => void;
}) {
    const focusOpener = useOpener();
    const [busy, setBusy] = useState(false);

    return (
        <AlertDialog open onOpenChange={(open) => !open && !busy && onClose()}>
            <AlertDialogContent
                onCloseAutoFocus={(e) => {
                    e.preventDefault();
                    focusOpener();
                }}
            >
                <AlertDialogHeader>
                    <AlertDialogTitle>Retire {name}?</AlertDialogTitle>
                    <AlertDialogDescription>
                        The counter stops offering it. Past sales keep it, and
                        you can put it back on the list later.
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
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
                            setBusy(true);
                            onRetire(onClose);
                        }}
                    >
                        {busy ? 'Retiring…' : 'Retire'}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
