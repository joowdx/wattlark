import Picture from '@/components/Picture';
import { Badge } from '@/components/ui/badge';
import { servicePhotosOf } from '@/lib/queue';
import { smallPhotos } from '@/lib/routes';
import type { OrderRow } from '@/types';

/** The first photo of what a customer left, with how many there are, or the service's own picture (021 AS4-5). */
export default function ServicePicture({ order }: { order: OrderRow }) {
    const photos = servicePhotosOf(order);
    const item = order.items.find(({ tracked }) => tracked);

    if (photos.length === 0) {
        return (
            item && (
                <Picture
                    kind={item.kind}
                    icon={item.icon}
                    colour={item.colour}
                    size={72}
                />
            )
        );
    }

    return (
        <span className="relative size-18 shrink-0 overflow-hidden rounded-md">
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
