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

/** Asked over the open tiles before photos that nothing asks for any more are erased (024 AS4-4). */
export default function EraseQuestion({
    text,
    onGo,
    onKeep,
}: {
    /** Which photos; the question is closed without it. */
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
                    <AlertDialogTitle>Erase photos?</AlertDialogTitle>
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
