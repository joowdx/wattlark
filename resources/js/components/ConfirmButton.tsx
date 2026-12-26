import type { ComponentProps, ReactNode, Ref } from 'react';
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
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';

/**
 * A change that needs a second step (005 FR-009: disable meter, move meter, deactivate machine).
 * The trigger opens an AlertDialog; confirming calls `onConfirm`. While the form is processing
 * both buttons are disabled and the action says so (005 FR-022, research R23).
 */
export default function ConfirmButton({
    children,
    title,
    description,
    confirmLabel,
    busyLabel = 'Working…',
    cancelLabel = 'Cancel',
    destructive = true,
    processing = false,
    onConfirm,
    variant = 'default',
    size,
    className,
    ref,
}: {
    children: ReactNode;
    title: string;
    description: ReactNode;
    confirmLabel: string;
    busyLabel?: string;
    cancelLabel?: string;
    destructive?: boolean;
    processing?: boolean;
    onConfirm: () => void;
    variant?: ComponentProps<typeof Button>['variant'];
    size?: ComponentProps<typeof Button>['size'];
    className?: string;
    ref?: Ref<HTMLButtonElement>;
}) {
    const [open, setOpen] = useState(false);

    return (
        <AlertDialog open={open || processing} onOpenChange={setOpen}>
            <AlertDialogTrigger asChild>
                <Button
                    ref={ref}
                    type="button"
                    variant={variant}
                    size={size}
                    disabled={processing}
                    className={className}
                >
                    {children}
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{title}</AlertDialogTitle>
                    <AlertDialogDescription>
                        {description}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel disabled={processing}>
                        {cancelLabel}
                    </AlertDialogCancel>
                    <AlertDialogAction
                        variant={destructive ? 'destructive' : 'default'}
                        disabled={processing}
                        aria-busy={processing || undefined}
                        onClick={(e) => {
                            // Closing is left to `open || processing`, so the dialog stays up
                            // (with disabled buttons) until the request settles.
                            e.preventDefault();
                            onConfirm();
                            setOpen(false);
                        }}
                    >
                        {processing ? busyLabel : confirmLabel}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
