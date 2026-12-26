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

/** Asked over the open tiles before a change takes away photos or add-ons (024 AS4-4, AS2-19). */
export default function EraseQuestion({
    title,
    text,
    onGo,
    onKeep,
}: {
    title: string | undefined;
    /** What goes; the question is closed without it. */
    text: string | undefined;
    onGo: () => void;
    onKeep: () => void;
}) {
    return (
        <AlertDialog
            open={text !== undefined}
            onOpenChange={(open) => !open && onKeep()}
        >
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{title}</AlertDialogTitle>
                    <AlertDialogDescription className="wrap-anywhere">
                        {text}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Keep</AlertDialogCancel>
                    <AlertDialogAction variant="destructive" onClick={onGo}>
                        Go on
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
