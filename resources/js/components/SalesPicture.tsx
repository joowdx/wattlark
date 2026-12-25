import StillPicture from '@/components/StillPicture';
import type { PagePicture } from '@/components/StillPicture';
import pictures from '@/lib/sales-pictures.json';

const PICTURES = pictures as Record<'voids' | 'held' | 'counter', PagePicture>;

/** What stands for a page of Sales that has no items or machines to show instead. */
export default function SalesPicture({
    page,
}: {
    page: keyof typeof PICTURES;
}) {
    return <StillPicture of={PICTURES[page]} />;
}
