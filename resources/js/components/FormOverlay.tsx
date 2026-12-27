import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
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
import {
    Dialog,
    DialogContent,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import {
    Sheet,
    SheetContent,
    SheetHeader,
    SheetTitle,
} from '@/components/ui/sheet';
import { useOpener } from '@/hooks/useOpener';
import { heldBy, OverlayContext } from '@/hooks/useOverlay';
import { useVisibleArea } from '@/hooks/useVisibleArea';
import { useWide } from '@/hooks/useWide';

const headerClass =
    'shrink-0 gap-0 border-b px-6 py-5 pr-16 text-left phone:px-3.5 phone:py-4 phone:pr-16';
const titleClass = 'text-xl leading-tight font-bold wrap-anywhere';

/**
 * One of the owner's forms, over the page it was opened from: a dialog, or a sheet from the bottom
 * when the window is narrow. It is open for as long as it is mounted. Its parts are in
 * OverlayForm.tsx: `OverlayForm` for one form, or `OverlayBody` with several `OverlayPart`s and
 * `OverlayDone`.
 */
export default function FormOverlay({
    title,
    onClose,
    onFocusBack,
    dismissable = true,
    children,
}: {
    title: string;
    onClose: () => void;
    /** Puts the focus somewhere else than on what had it when this opened. */
    onFocusBack?: () => void;
    /** Whether Escape and a press beside it close it too. */
    dismissable?: boolean;
    children: ReactNode;
}) {
    // Another shape would mount the form again and lose what was typed.
    const windowIsWide = useWide();
    const [wide] = useState(windowIsWide);
    const area = useVisibleArea();
    const focusOpener = useOpener();
    const [busy, setBusy] = useState(false);
    const [asking, setAsking] = useState(false);
    const next = useRef(onClose);
    const settled = useRef(new Map<HTMLFormElement, string>());
    const askedFrom = useRef<HTMLElement>(null);

    // A keyboard that opens leaves less of the form; the field in use stays in what is left.
    useEffect(() => {
        document.activeElement
            ?.closest('[data-overlay-body] *')
            ?.scrollIntoView({ block: 'nearest' });
    }, [area.height]);

    const leave = (then = onClose) => {
        if (busy) {
            return;
        }

        const changed = [...settled.current].some(
            ([form, held]) => heldBy(form) !== held,
        );

        if (!changed) {
            then();

            return;
        }

        next.current = then;
        askedFrom.current = document.activeElement as HTMLElement | null;
        setAsking(true);
    };
    const stayUnlessDismissable = (e: Event) => {
        if (!dismissable) {
            e.preventDefault();
        }
    };
    const onOpenChange = (open: boolean) => {
        if (!open) {
            leave();
        }
    };
    const content = {
        'aria-describedby': undefined,
        onEscapeKeyDown: stayUnlessDismissable,
        onInteractOutside: stayUnlessDismissable,
        onCloseAutoFocus: (e: Event) => {
            e.preventDefault();
            (onFocusBack ?? focusOpener)();
        },
    };

    return (
        <OverlayContext
            value={{
                wide,
                busy,
                setBusy,
                close: onClose,
                leave,
                settle: (form, held = heldBy(form)) =>
                    settled.current.set(form, held),
                forget: (form) => settled.current.delete(form),
            }}
        >
            {wide ? (
                <Dialog open onOpenChange={onOpenChange}>
                    <DialogContent
                        {...content}
                        className="flex flex-col gap-0 p-0 transition-none sm:max-w-xl"
                        style={{
                            top: area.top + area.height / 2,
                            maxHeight: area.height - 48,
                        }}
                    >
                        <DialogHeader className={headerClass}>
                            <DialogTitle className={titleClass}>
                                {title}
                            </DialogTitle>
                        </DialogHeader>
                        {children}
                    </DialogContent>
                </Dialog>
            ) : (
                <Sheet open onOpenChange={onOpenChange}>
                    <SheetContent
                        {...content}
                        side="bottom"
                        className="gap-0 rounded-t-2xl outline-none"
                        style={{
                            bottom: area.bottom,
                            maxHeight: area.height * 0.92,
                        }}
                    >
                        <SheetHeader className={headerClass}>
                            <SheetTitle className={titleClass}>
                                {title}
                            </SheetTitle>
                        </SheetHeader>
                        {children}
                    </SheetContent>
                </Sheet>
            )}
            <AlertDialog open={asking} onOpenChange={setAsking}>
                <AlertDialogContent
                    onCloseAutoFocus={(e) => {
                        e.preventDefault();
                        // Throwing away can lead to another form in place of the one that asked.
                        const back = askedFrom.current?.isConnected
                            ? askedFrom.current
                            : document.querySelector<HTMLElement>(
                                  '[data-overlay-body] input:not([type=hidden])',
                              );
                        back?.focus();
                    }}
                >
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            Throw away your changes?
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            What you changed in this form is not saved.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Keep editing</AlertDialogCancel>
                        <AlertDialogAction
                            variant="destructive"
                            onClick={() => next.current()}
                        >
                            Throw away
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </OverlayContext>
    );
}
