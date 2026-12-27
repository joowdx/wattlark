import type { ReactNode } from 'react';
import Picture from '@/components/Picture';
import {
    Dialog,
    DialogContent,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import {
    Sheet,
    SheetContent,
    SheetHeader,
    SheetTitle,
    SheetTrigger,
} from '@/components/ui/sheet';
import { useWide } from '@/hooks/useWide';
import type { CounterItem } from '@/types';

/** From this width, in px, the tiles are in a dialog (024 AS7-9). */
const DIALOG_FROM = 768;
const TITLE = 'text-xl leading-tight font-bold wrap-anywhere';

/** What everything is picked in: a dialog, or in a narrow window a sheet from the bottom. */
export default function PickDialog({
    trigger,
    onFocusBack,
    open,
    onOpenChange,
    of,
    title,
    about,
    foot,
    children,
}: {
    /** The button that opens it, where the keyboard goes back to. */
    trigger?: ReactNode;
    /** Puts the keyboard back when there is no `trigger`. */
    onFocusBack?: () => void;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** What is picked for. */
    of: Pick<CounterItem, 'kind' | 'icon' | 'colour'>;
    title: string;
    about: string;
    /** Stays in sight while the rest scrolls. */
    foot?: ReactNode;
    children: ReactNode;
}) {
    const wide = useWide(DIALOG_FROM);
    const focus = onFocusBack && {
        onCloseAutoFocus: (e: Event) => {
            e.preventDefault();
            onFocusBack();
        },
    };
    const head = (heading: ReactNode) => (
        <div className="flex items-center gap-3.5 text-left">
            <Picture
                kind={of.kind}
                icon={of.icon}
                colour={of.colour}
                size={56}
            />
            <div className="min-w-0">
                {heading}
                <p className="text-sm wrap-anywhere text-muted-foreground">
                    {about}
                </p>
            </div>
        </div>
    );
    const body = (
        <>
            <div className="flex min-h-0 flex-col gap-5 overflow-auto px-6 pt-1.5 pb-6 phone:px-4">
                {children}
            </div>
            {foot && (
                <div className="flex items-center justify-between gap-4 border-t px-6 py-4 phone:px-4">
                    {foot}
                </div>
            )}
        </>
    );

    return wide ? (
        <Dialog open={open} onOpenChange={onOpenChange}>
            {trigger && <DialogTrigger asChild>{trigger}</DialogTrigger>}
            <DialogContent
                {...focus}
                aria-describedby={undefined}
                className="flex max-h-[90vh] flex-col gap-0 p-0 sm:max-w-2xl"
            >
                <DialogHeader className="p-6 pr-16 pb-4">
                    {head(<DialogTitle className={TITLE}>{title}</DialogTitle>)}
                </DialogHeader>
                {body}
            </DialogContent>
        </Dialog>
    ) : (
        <Sheet open={open} onOpenChange={onOpenChange}>
            {trigger && <SheetTrigger asChild>{trigger}</SheetTrigger>}
            <SheetContent
                {...focus}
                side="bottom"
                aria-describedby={undefined}
                className="max-h-[92vh] gap-0 rounded-t-2xl"
            >
                <SheetHeader className="p-4 pr-16">
                    {head(<SheetTitle className={TITLE}>{title}</SheetTitle>)}
                </SheetHeader>
                {body}
            </SheetContent>
        </Sheet>
    );
}
