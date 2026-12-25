import { Camera } from 'lucide-react';
import { useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import {
    Sheet,
    SheetClose,
    SheetContent,
    SheetDescription,
    SheetFooter,
    SheetHeader,
    SheetTitle,
    SheetTrigger,
} from '@/components/ui/sheet';
import { isMissing, MOST_ON_A_LINE, smallerPhoto } from '@/lib/linePhotos';
import type { Photo, PictureLimit, Taken } from '@/lib/linePhotos';
import type { Asks } from '@/types';

const KINDS = 'image/jpeg,image/png,image/webp,image/avif';

/** The photos of one item of a line (021 US2): add, look, remove, or go on without. */
export default function LinePhotos({
    shopId,
    id,
    name,
    asks,
    taken,
    limit,
    full,
    error,
    onTake,
}: {
    shopId: string;
    id: string;
    /** The item's. */
    name: string;
    asks: Asks;
    taken: Taken;
    limit: PictureLimit;
    /** The sale has as many as it can hold. */
    full: boolean;
    /** What the server said when the sale was sent. */
    error?: string;
    /** Changes what is taken now, which may be more than this shows. */
    onTake: (change: (taken: Taken) => Taken) => void;
}) {
    const input = useRef<HTMLInputElement>(null);
    const adder = useRef<HTMLButtonElement>(null);
    const [refused, setRefused] = useState<string>();
    const { photos, skipped, adding } = taken;
    const missing = isMissing(asks, taken);
    const room = adding || (photos.length < MOST_ON_A_LINE && !full);

    const choose = async (file: File | undefined) => {
        if (!file) {
            return;
        }

        if (file.size > limit.bytes) {
            setRefused(`${file.name}: ${limit.message}`);

            return;
        }

        setRefused(undefined);
        onTake((now) => ({ ...now, adding: true }));
        const photo = await smallerPhoto(shopId, file);

        if (typeof photo === 'string') {
            setRefused(`${file.name}: ${photo}`);
            onTake((now) => ({ ...now, adding: false }));

            return;
        }

        onTake((now) => ({
            photos: [...now.photos, photo],
            skipped: false,
            adding: false,
        }));
    };

    return (
        <div
            role="group"
            aria-label={`Photos of ${name}`}
            className="flex flex-col gap-2 pl-13.5 phone:pl-0 tablet:pl-0"
        >
            {missing && <p className="text-sm">This asks for a photo</p>}
            {skipped && photos.length === 0 && asks === 'required' && (
                <p className="text-sm text-muted-foreground">Photo skipped</p>
            )}
            <div className="flex flex-wrap items-center gap-2">
                {photos.map((photo, i) => (
                    <Look
                        key={photo.url}
                        photo={photo}
                        name={name}
                        place={i + 1}
                        onRemove={() =>
                            onTake((now) => ({
                                ...now,
                                photos: now.photos.filter((p) => p !== photo),
                            }))
                        }
                        onRemoved={() => adder.current?.focus()}
                    />
                ))}
                {asks !== 'no' && room && (
                    <Button
                        ref={adder}
                        type="button"
                        variant="outline"
                        size="sm"
                        className="min-h-11"
                        aria-label={`Add photo of ${name}`}
                        aria-describedby={refused ? `${id}-refused` : undefined}
                        // Not `disabled`: it would lose the keyboard's place.
                        aria-busy={adding || undefined}
                        onClick={() => !adding && input.current!.click()}
                    >
                        <Camera />
                        {adding ? 'Adding…' : 'Add photo'}
                    </Button>
                )}
                {missing && !adding && (
                    <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        className="min-h-11"
                        aria-label={`Skip photo of ${name}`}
                        onClick={() => {
                            onTake((now) => ({ ...now, skipped: true }));
                            adder.current?.focus();
                        }}
                    >
                        Skip photo
                    </Button>
                )}
            </div>
            {/* Without a name: what is sent are the smaller ones. */}
            <Input
                ref={input}
                type="file"
                accept={KINDS}
                capture="environment"
                aria-label={`Photo of ${name}`}
                hidden
                onChange={(e) => {
                    void choose(e.target.files?.[0]);
                    // So that the same file can be chosen again.
                    e.target.value = '';
                }}
            />
            {[refused, error].map(
                (message, i) =>
                    message && (
                        <p
                            key={i}
                            id={i === 0 ? `${id}-refused` : undefined}
                            role="alert"
                            className="text-sm font-semibold wrap-anywhere text-destructive"
                        >
                            {message}
                        </p>
                    ),
            )}
        </div>
    );
}

/** A small photo that opens large over the page, where it can be removed. */
function Look({
    photo,
    name,
    place,
    onRemove,
    onRemoved,
}: {
    photo: Photo;
    name: string;
    place: number;
    onRemove: () => void;
    /** Called once it is gone, and with it the button the keyboard would go back to. */
    onRemoved: () => void;
}) {
    const removed = useRef(false);
    const title = `Photo ${place} of ${name}`;

    return (
        <Sheet>
            <SheetTrigger asChild>
                <Button
                    type="button"
                    variant="ghost"
                    className="size-14 overflow-hidden rounded-md p-0"
                    aria-label={`Look at photo ${place} of ${name}`}
                >
                    <img
                        src={photo.url}
                        alt=""
                        className="size-full object-cover"
                    />
                </Button>
            </SheetTrigger>
            <SheetContent
                className="w-full overflow-y-auto sm:max-w-lg"
                onCloseAutoFocus={(e) => {
                    if (removed.current) {
                        e.preventDefault();
                        onRemoved();
                    }
                }}
            >
                <SheetHeader>
                    <SheetTitle>{title}</SheetTitle>
                    <SheetDescription>
                        It is kept when the sale is recorded.
                    </SheetDescription>
                </SheetHeader>
                <img src={photo.url} alt={title} className="w-full px-4" />
                <SheetFooter>
                    <SheetClose asChild>
                        <Button
                            type="button"
                            variant="outline"
                            onClick={() => {
                                removed.current = true;
                                onRemove();
                            }}
                        >
                            Remove photo
                        </Button>
                    </SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    );
}
