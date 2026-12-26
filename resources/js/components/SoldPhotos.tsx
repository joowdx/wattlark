import { Camera, LoaderCircle } from 'lucide-react';
import { useEffect, useRef } from 'react';
import type { ReactNode } from 'react';
import NotReached from '@/components/NotReached';
import PhotoFile from '@/components/PhotoFile';
import ServicePhotos from '@/components/ServicePhotos';
import { Button } from '@/components/ui/button';
import { SheetFooter } from '@/components/ui/sheet';
import type { ChangePhoto } from '@/hooks/useChangePhoto';
import { NO_PHOTO } from '@/lib/labels';
import { MOST_OF_ONE } from '@/lib/linePhotos';
import type { Single } from '@/lib/queue';
import { cn } from '@/lib/utils';
import type { ServicePhoto } from '@/types';

/** The photos of one single item that was sold; until its work starts they can change (021 AS4-13). */
export default function SoldPhotos({
    single,
    name,
    tz,
    changing,
    children,
}: {
    single: Single;
    /** The single item's. */
    name: string;
    tz: string;
    /** Missing where they are only to look at. */
    changing?: ChangePhoto;
    /** What else can be done with the single item, beside its photos. */
    children?: ReactNode;
}) {
    const row = useRef<HTMLDivElement>(null);
    const input = useRef<HTMLInputElement>(null);
    const { photos, asks, key } = single;
    const change = single.open ? changing : undefined;
    const sending = changing?.sending === key;
    const said = changing?.said?.key === key ? changing.said : null;
    const adds = change && (sending || photos.length < MOST_OF_ONE);
    const changed = useRef(false);

    // The button that was pressed can be gone with its photo, so the keyboard goes on in the row.
    useEffect(() => {
        if (sending) {
            changed.current = true;
        } else if (changed.current) {
            changed.current = false;

            if (document.activeElement === document.body) {
                const buttons = row.current!.querySelectorAll<HTMLElement>(
                    'button:not([data-add-ons])',
                );
                [...buttons].at(-1)?.focus();
            }
        }
    }, [sending]);

    return (
        <div ref={row} className="flex min-w-0 flex-1 flex-col gap-1">
            <div className="flex min-h-11 flex-wrap items-center gap-2">
                <ServicePhotos
                    photos={photos}
                    item={name}
                    tz={tz}
                    className="my-0"
                    footer={
                        change &&
                        ((photo, close) => (
                            <Changes
                                name={name}
                                photo={photo}
                                last={
                                    asks === 'required' && photos.length === 1
                                }
                                busy={change.busy}
                                onChange={(file) => {
                                    close();
                                    change.send(single, {
                                        removes: photo,
                                        file,
                                    });
                                }}
                            />
                        ))
                    }
                />
                {photos.length === 0 && (single.no_photo || !adds) && (
                    <span className="text-sm text-muted-foreground">
                        {single.no_photo
                            ? NO_PHOTO[single.no_photo]
                            : 'No photo'}
                    </span>
                )}
                {adds && (
                    <>
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            className={cn(
                                photos.length > 0
                                    ? 'size-16 rounded-[8px] p-0'
                                    : 'px-3',
                            )}
                            aria-label={`Add photo of ${name}`}
                            aria-describedby={said ? `${key}-said` : undefined}
                            // Not `disabled`: it would lose the keyboard's place.
                            aria-busy={sending || undefined}
                            onClick={() =>
                                change.busy || input.current!.click()
                            }
                        >
                            {sending ? (
                                <LoaderCircle className="motion-safe:animate-spin" />
                            ) : (
                                <Camera />
                            )}
                            {photos.length === 0 &&
                                (sending ? 'Adding…' : 'Add photo')}
                        </Button>
                        <PhotoFile
                            ref={input}
                            label={`Photo of ${name}`}
                            onChoose={([file]) => change.send(single, { file })}
                        />
                    </>
                )}
                {children}
            </div>
            {said && (
                <div id={`${key}-said`}>
                    {said.why === null ? (
                        <NotReached />
                    ) : (
                        <p
                            role="alert"
                            className="text-sm font-semibold wrap-anywhere text-destructive"
                        >
                            {said.why}
                        </p>
                    )}
                </div>
            )}
        </div>
    );
}

/** What can be done with a photo that is open large. */
function Changes({
    name,
    photo,
    last,
    busy,
    onChange,
}: {
    name: string;
    photo: ServicePhoto;
    /** The only one of an item that needs one. */
    last: boolean;
    busy: boolean;
    /** With the photo to put in its place, or none to remove it. */
    onChange: (file?: File) => void;
}) {
    const input = useRef<HTMLInputElement>(null);
    const why = `${photo.id}-last`;

    return (
        <SheetFooter>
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
                label={`Photo instead of this one of ${name}`}
                onChoose={([file]) => onChange(file)}
            />
            <Button
                type="button"
                variant="outline"
                disabled={busy || last}
                aria-describedby={last ? why : undefined}
                onClick={() => onChange()}
            >
                Remove photo
            </Button>
            {last && (
                <p
                    id={why}
                    className="text-center text-sm text-muted-foreground"
                >
                    This item needs a photo. Replace this one instead.
                </p>
            )}
        </SheetFooter>
    );
}
