import { Camera, LoaderCircle } from 'lucide-react';
import { useRef, useState } from 'react';
import type { ReactNode } from 'react';
import LargePhotos from '@/components/LargePhotos';
import PhotoFile from '@/components/PhotoFile';
import { Button } from '@/components/ui/button';
import { useFits } from '@/hooks/useFits';
import {
    arrived,
    isMissing,
    MOST_OF_ONE,
    sending,
    smallerPhoto,
} from '@/lib/linePhotos';
import type { Photo, PictureLimit, Taken } from '@/lib/linePhotos';
import { cn } from '@/lib/utils';
import type { Asks } from '@/types';

/** The side of a small photo (`size-14`) and the room between two (`gap-2`), in pixels. */
const SIDE = 56;
const GAP = 8;

/** The photos of one single item on one line (021 US2): add, look, replace, remove, or go on without. */
export default function LinePhotos({
    shopId,
    id,
    name,
    asks,
    taken,
    limit,
    onTake,
    children,
}: {
    shopId: string;
    id: string;
    /** The single item's. */
    name: string;
    asks: Asks;
    taken: Taken;
    limit: PictureLimit;
    /** Changes what is taken now, which may be more than this shows. */
    onTake: (change: (taken: Taken) => Taken) => void;
    /** What else can be done with the single item, beside its photos. */
    children?: ReactNode;
}) {
    const all = useRef<HTMLDivElement>(null);
    const input = useRef<HTMLInputElement>(null);
    const adder = useRef<HTMLButtonElement>(null);
    /** Where the keyboard goes when the large view closes. */
    const opener = useRef<HTMLButtonElement>(null);
    const [large, setLarge] = useState({ at: 0, open: false });
    const { ref: strip, fits } = useFits(SIDE, GAP);
    const { photos, skipped, adding, said } = taken;
    const missing = isMissing(asks, taken);
    /** Only what is beside the photos is shown: none is asked for, and there is none. */
    const alone =
        children !== undefined && asks === 'no' && photos.length === 0;
    const adds = asks !== 'no' && (adding > 0 || photos.length < MOST_OF_ONE);
    const shown = photos.slice(0, Math.max(1, adds ? fits - 1 : fits));
    const rest = photos.length - shown.length;
    const focusBack = () =>
        (
            opener.current ??
            adder.current ??
            all.current?.querySelector('button')
        )?.focus();
    const close = () => setLarge((now) => ({ ...now, open: false }));

    const choose = async (files: File[], instead?: Photo) => {
        const room = instead ? 1 : MOST_OF_ONE - photos.length;
        const chosen = files.slice(0, room);
        onTake((now) =>
            sending(now, chosen.length, files.length - chosen.length),
        );

        for (const file of chosen) {
            const answer = await smallerPhoto(shopId, file, limit);
            onTake((now) => arrived(now, file.name, answer, instead?.sha256));
        }
    };
    const remove = (photo: Photo) => {
        opener.current = null;
        close();
        onTake((now) => ({
            ...now,
            photos: now.photos.filter((p) => p.sha256 !== photo.sha256),
        }));
    };
    const messages = [
        ...said,
        ...new Set(photos.flatMap(({ refused }) => refused ?? [])),
    ];

    return (
        <div ref={all} className="flex min-w-0 flex-1 flex-col gap-1">
            <div
                ref={strip}
                className={cn(
                    'flex flex-wrap items-center gap-2',
                    (!children || photos.length > 0) && 'min-h-14',
                )}
            >
                {shown.map((photo, i) => {
                    const more = i === shown.length - 1 ? rest : 0;

                    return (
                        <Button
                            // By place, so that a replaced one keeps the keyboard.
                            key={i}
                            type="button"
                            variant="ghost"
                            className={cn(
                                'relative size-14 overflow-hidden rounded-md p-0',
                                photo.refused && 'ring-2 ring-destructive',
                            )}
                            aria-label={`Look at photo ${i + 1} of ${name}${more ? `, ${more} more` : ''}`}
                            onClick={(e) => {
                                opener.current = e.currentTarget;
                                setLarge({ at: i, open: true });
                            }}
                        >
                            <img
                                src={photo.url}
                                alt=""
                                className="size-full object-cover"
                            />
                            {more > 0 && (
                                <span className="absolute inset-0 grid place-items-center bg-black/62 text-lg">
                                    +{more}
                                </span>
                            )}
                        </Button>
                    );
                })}
                {adds && (
                    <Button
                        key="add"
                        ref={adder}
                        type="button"
                        variant="outline"
                        size="sm"
                        className={cn(
                            photos.length > 0
                                ? 'size-14 rounded-md p-0'
                                : 'px-3',
                            missing &&
                                'border-2 border-warning text-warning hover:border-warning',
                        )}
                        aria-label={`Add photo of ${name}`}
                        aria-describedby={
                            messages.length > 0 ? `${id}-said` : undefined
                        }
                        // Not `disabled`: it would lose the keyboard's place.
                        aria-busy={adding > 0 || undefined}
                        onClick={() => adding === 0 && input.current!.click()}
                    >
                        {adding > 0 ? (
                            <LoaderCircle className="motion-safe:animate-spin" />
                        ) : (
                            <Camera />
                        )}
                        {photos.length === 0 &&
                            (adding > 0 ? 'Adding…' : 'Add photo')}
                    </Button>
                )}
                {missing && adding === 0 && (
                    <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        className="-ml-1 px-1.5 text-muted-foreground"
                        aria-label={`Skip photo of ${name}`}
                        onClick={() => {
                            onTake((now) => ({ ...now, skipped: true }));
                            adder.current?.focus();
                        }}
                    >
                        Skip photo
                    </Button>
                )}
                {photos.length === 0 && !alone && (skipped || !adds) && (
                    <span className="text-sm text-muted-foreground">
                        {adds ? 'Photo skipped' : 'No photo'}
                    </span>
                )}
                {children}
            </div>
            {!alone && (
                <PhotoFile
                    ref={input}
                    label={`Photo of ${name}`}
                    multiple
                    onChoose={(files) => void choose(files)}
                />
            )}
            {messages.length > 0 && (
                <div
                    id={`${id}-said`}
                    role="alert"
                    className="text-sm font-semibold wrap-anywhere text-destructive"
                >
                    {messages.map((message, i) => (
                        <p key={i}>{message}</p>
                    ))}
                </div>
            )}
            <LargePhotos
                name={name}
                photos={photos}
                at={large.at}
                open={large.open}
                busy={adding > 0}
                onLook={(at) => setLarge({ at, open: true })}
                onClose={close}
                onClosed={focusBack}
                onReplace={
                    asks === 'no'
                        ? undefined
                        : (photo, file) => {
                              close();
                              void choose([file], photo);
                          }
                }
                onRemove={remove}
            />
        </div>
    );
}
