import { useState } from 'react';
import type { ReactNode } from 'react';
import { ShopTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import {
    Sheet,
    SheetContent,
    SheetDescription,
    SheetHeader,
    SheetTitle,
    SheetTrigger,
} from '@/components/ui/sheet';
import { counted, servicePhotoText, useLabels } from '@/lib/labels';
import { smallPhotos } from '@/lib/routes';
import { largePhoto } from '@/lib/servicePhotos';
import type { LargePhoto } from '@/lib/servicePhotos';
import { longDayText, zone } from '@/lib/time';
import { cn } from '@/lib/utils';
import type { ServicePhoto, ServicePhotoState } from '@/types';

/** States with a file to open. */
const OPENS: ServicePhotoState[] = ['here', 'changed'];

type Of = {
    /** The item that the photos show. */
    item: string;
    /** Whether the time of the sale, and so of its photos, is sure. */
    certain: boolean;
    tz: string;
    /** What to call the only one, instead of "photo 1 of 1". */
    called?: string;
    /** What can be done with a photo that is open large. */
    footer?: (photo: ServicePhoto, close: () => void) => ReactNode;
};

/** The photos taken of one sold item, small, and what became of those that cannot be opened (021 US5). */
export default function ServicePhotos({
    photos,
    className,
    ...of
}: Of & { photos: ServicePhoto[]; className?: string }) {
    if (photos.length === 0) {
        return null;
    }

    return (
        <span
            className={cn(
                'mt-1 mb-2 flex flex-wrap items-center gap-2',
                className,
            )}
        >
            {photos.map(
                (photo, i) =>
                    OPENS.includes(photo.state) && (
                        <OnePhoto
                            key={photo.id}
                            photo={photo}
                            place={
                                of.called ??
                                `photo ${i + 1} of ${photos.length}`
                            }
                            {...of}
                        />
                    ),
            )}
            <States photos={photos} tz={of.tz} />
        </span>
    );
}

/** "2 photos, erased on 24 January", for each state that needs a word. */
function States({ photos, tz }: { photos: ServicePhoto[]; tz: string }) {
    const labels = useLabels();
    const word = ({ state, erased_ms, with_change }: ServicePhoto) => {
        const text = servicePhotoText(labels, state, with_change);

        return erased_ms === null
            ? text
            : `${text} on ${longDayText(erased_ms, zone(tz))}`;
    };
    const words = photos.filter((p) => p.state !== 'here').map(word);

    return [...new Set(words)].map((text) => (
        <span key={text} className="text-sm text-muted-foreground">
            {counted(words.filter((w) => w === text).length, 'photo')},{' '}
            {text[0].toLowerCase() + text.slice(1)}
        </span>
    ));
}

/** One photo, small; it opens large with its day and time and whether it is still the same file. */
function OnePhoto({
    photo,
    place,
    item,
    certain,
    tz,
    footer,
}: Of & { photo: ServicePhoto; place: string }) {
    const labels = useLabels();
    const [opened, setOpened] = useState(false);
    const [large, setLarge] = useState<LargePhoto | null>(null);
    const open = async (opened: boolean) => {
        setOpened(opened);
        setLarge(null);

        if (opened) {
            setLarge(await largePhoto(photo.id));
        }
    };

    return (
        <Sheet open={opened} onOpenChange={(opened) => void open(opened)}>
            <SheetTrigger asChild>
                <Button
                    variant="ghost"
                    className="size-16 overflow-hidden rounded-[8px] p-0"
                    aria-label={`Open ${place}, ${item}`}
                >
                    <img
                        src={smallPhotos.show.url(photo.id)}
                        alt=""
                        loading="lazy"
                        className="size-full object-cover"
                    />
                </Button>
            </SheetTrigger>
            <SheetContent className="w-full overflow-y-auto sm:max-w-lg">
                <SheetHeader>
                    <SheetTitle>
                        {item}, {place}
                    </SheetTitle>
                    <SheetDescription>
                        Taken{' '}
                        <ShopTime
                            ms={photo.taken_ms}
                            tz={tz}
                            seconds={false}
                            showZone={false}
                            nowMs={0}
                        />
                    </SheetDescription>
                    {!certain && (
                        <p className="text-sm text-muted-foreground">
                            Time not certain
                        </p>
                    )}
                    <p role="status" className="text-sm">
                        {large === null
                            ? 'Loading…'
                            : large.state === null
                              ? 'It could not be loaded. Open it again.'
                              : servicePhotoText(
                                    labels,
                                    large.state,
                                    photo.with_change,
                                )}
                    </p>
                </SheetHeader>
                {large?.url && (
                    <img
                        src={large.url}
                        alt={`${item}, ${place}`}
                        className="w-full px-4 pb-4"
                    />
                )}
                {footer?.(photo, () => void open(false))}
            </SheetContent>
        </Sheet>
    );
}
