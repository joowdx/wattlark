import ReceiptPhoto from '@/components/ReceiptPhoto';
import { Badge } from '@/components/ui/badge';
import { NO_PHOTO } from '@/lib/labels';
import { receiptPhotos } from '@/lib/routes';
import type { NoPhoto, SalePayment } from '@/types';

/**
 * What the owner should know about a sale's payment and its receipt (015 AS7-2, AS8-4, AS8-5, AS8-8,
 * AS9-8).
 * `brief` leaves out what only helps with one sale in view.
 */
export default function SaleMarks({
    sale,
    id,
    brief = false,
    photos = receiptPhotos,
}: {
    sale: SalePayment;
    /** The stored sale or payment; null while it is held. */
    id: string | null;
    brief?: boolean;
    /** Where the photo of it is. */
    photos?: Pick<typeof receiptPhotos, 'show'>;
}) {
    const marks = [
        sale.ref_source === 'typed' && 'Typed',
        !brief &&
            sale.ref_source === 'corrected' &&
            `Corrected, read ${sale.ref_read}`,
        sale.receipt_amount && `Receipt says ${sale.receipt_amount.text}`,
        sale.old_details && 'Made with old details',
        sale.deleted_method && 'Made with a deleted method',
    ].filter((mark) => typeof mark === 'string');
    const photo = brief ? sale.photo === 'here' : sale.photo !== 'none';

    if (marks.length === 0 && !photo) {
        return null;
    }

    return (
        <div className="flex flex-wrap items-center gap-2">
            {marks.map((mark) => (
                <Badge key={mark} variant="outline">
                    {mark}
                </Badge>
            ))}
            {photo && (
                <ReceiptPhoto
                    state={sale.photo}
                    src={id && photos.show.url(id)}
                />
            )}
        </div>
    );
}

type WithoutPhoto = { no_photo: NoPhoto | null };

/** Why a line, or something in its package, has no photo although one was required (021). */
export function LineMarks({
    line,
}: {
    line: WithoutPhoto & { parts: WithoutPhoto[] };
}) {
    const reasons = [line, ...line.parts].flatMap((l) => l.no_photo ?? []);

    return [...new Set(reasons)].map((reason) => (
        <Badge key={reason} variant="outline" className="ml-2">
            {NO_PHOTO[reason]}
        </Badge>
    ));
}
