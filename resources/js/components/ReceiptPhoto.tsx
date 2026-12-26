import { Button } from '@/components/ui/button';
import {
    Sheet,
    SheetContent,
    SheetDescription,
    SheetHeader,
    SheetTitle,
    SheetTrigger,
} from '@/components/ui/sheet';
import type { PhotoState } from '@/types';

/** Why there is no photo to open, for a sale that was recorded with one. */
const ABSENT: Partial<Record<PhotoState, string>> = {
    waiting: 'Photo not arrived yet',
    missing: 'Photo missing',
    erased: 'Photo erased after 90 days',
};

export function ReceiptPicture(img: { src: string; className: string }) {
    return <img {...img} alt="The customer's receipt" />;
}

/** The photo of a held sale's receipt, opened over the page, or why it cannot be (015 AS8-8). */
export default function ReceiptPhoto({
    state,
    src,
}: {
    state: PhotoState;
    /** Where it is; null while its sale is held. */
    src: string | null;
}) {
    if (state !== 'here' || !src) {
        return (
            <span className="text-xs text-muted-foreground">
                {ABSENT[state]}
            </span>
        );
    }

    return (
        <Sheet>
            <SheetTrigger asChild>
                <Button variant="outline" size="sm">
                    Photo
                </Button>
            </SheetTrigger>
            <SheetContent className="w-full overflow-y-auto sm:max-w-lg">
                <SheetHeader>
                    <SheetTitle>Receipt</SheetTitle>
                    <SheetDescription>
                        The photo taken when it was paid.
                    </SheetDescription>
                </SheetHeader>
                <ReceiptPicture src={src} className="w-full px-4 pb-4" />
            </SheetContent>
        </Sheet>
    );
}
