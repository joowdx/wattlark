import Picture from '@/components/Picture';
import { Badge } from '@/components/ui/badge';
import { photosOf } from '@/lib/orderThings';
import type { OrderThing } from '@/lib/orderThings';
import { smallPhotos } from '@/lib/routes';

/** The first photo of these things, with how many there are, or else the picture of the first (021 AS4-5). */
export default function ThingPicture({
    things,
    size = 72,
}: {
    things: OrderThing[];
    size?: number;
}) {
    const photos = photosOf(things);

    if (photos.length === 0) {
        return things[0] && <Picture {...things[0].picture} size={size} />;
    }

    return (
        <span
            className="relative shrink-0 overflow-hidden rounded-md"
            style={{ width: size, height: size }}
        >
            <img
                src={smallPhotos.show.url(photos[0].id)}
                alt=""
                loading="lazy"
                className="size-full object-cover"
            />
            {photos.length > 1 && (
                <Badge className="absolute right-1 bottom-1 bg-black/75 px-1.5 py-0 text-white">
                    {photos.length}
                </Badge>
            )}
        </span>
    );
}
