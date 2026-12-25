import { useRef } from 'react';
import PhotoFile from '@/components/PhotoFile';
import { Button } from '@/components/ui/button';
import {
    Sheet,
    SheetContent,
    SheetDescription,
    SheetFooter,
    SheetHeader,
    SheetTitle,
} from '@/components/ui/sheet';
import type { Photo } from '@/lib/linePhotos';
import { cn } from '@/lib/utils';

/** The photos of one single item over the page: one large, the others small below it (021 AS2-12). */
export default function LargePhotos({
    name,
    photos,
    at,
    open,
    busy,
    onLook,
    onClose,
    onClosed,
    onReplace,
    onRemove,
}: {
    /** The single item's. */
    name: string;
    photos: Photo[];
    /** The place of the large one. */
    at: number;
    open: boolean;
    /** Another photo is on its way, so this one waits. */
    busy: boolean;
    onLook: (at: number) => void;
    onClose: () => void;
    /** Called when the keyboard needs a new place. */
    onClosed: () => void;
    /** Missing when the item takes no new photos. */
    onReplace?: (photo: Photo, file: File) => void;
    onRemove: (photo: Photo) => void;
}) {
    const input = useRef<HTMLInputElement>(null);
    const photo = photos.at(at);

    return (
        <Sheet open={open} onOpenChange={(to) => !to && onClose()}>
            <SheetContent
                className="w-full overflow-y-auto sm:max-w-lg"
                onCloseAutoFocus={(e) => {
                    e.preventDefault();
                    onClosed();
                }}
            >
                <SheetHeader>
                    <SheetTitle className="pr-11 wrap-anywhere">
                        {name}
                    </SheetTitle>
                    <SheetDescription>
                        {photo && `Photo ${at + 1} of ${photos.length}`}
                    </SheetDescription>
                    {photo?.refused && (
                        <p className="text-sm font-semibold text-destructive">
                            {photo.refused}
                        </p>
                    )}
                </SheetHeader>
                {photo && (
                    <img
                        src={photo.url}
                        alt={`Photo ${at + 1} of ${name}`}
                        className="w-full px-4"
                    />
                )}
                {photos.length > 1 && (
                    <div className="flex flex-wrap justify-center gap-2 px-4 py-1">
                        {photos.map(({ url }, i) => (
                            <Button
                                key={i}
                                type="button"
                                variant="ghost"
                                className={cn(
                                    'size-14 overflow-hidden rounded-md p-0',
                                    i === at && 'ring-3 ring-foreground',
                                )}
                                aria-label={`Photo ${i + 1}`}
                                aria-current={i === at || undefined}
                                onClick={() => onLook(i)}
                            >
                                <img
                                    src={url}
                                    alt=""
                                    className="size-full object-cover"
                                />
                            </Button>
                        ))}
                    </div>
                )}
                {photo && (
                    <SheetFooter>
                        {onReplace && (
                            <>
                                <Button
                                    type="button"
                                    variant="secondary"
                                    disabled={busy}
                                    onClick={() => input.current!.click()}
                                >
                                    Replace
                                </Button>
                                <PhotoFile
                                    ref={input}
                                    label={`Photo instead of photo ${at + 1} of ${name}`}
                                    onChoose={([file]) =>
                                        onReplace(photo, file)
                                    }
                                />
                            </>
                        )}
                        <Button
                            type="button"
                            variant="outline"
                            onClick={() => onRemove(photo)}
                        >
                            Remove photo
                        </Button>
                    </SheetFooter>
                )}
            </SheetContent>
        </Sheet>
    );
}
