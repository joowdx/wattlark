import SetupPicture from '@/components/SetupPicture';
import StillPicture from '@/components/StillPicture';
import type { PagePicture } from '@/components/StillPicture';
import type { SalesPage } from '@/lib/sales';
import pictures from '@/lib/sales-pictures.json';

type Drawn = Exclude<SalesPage, 'machines'> | 'shift';

const PICTURES = pictures as Record<Drawn, PagePicture>;

/** What stands for a page of Sales, or for the open shift. Machines are drawn as in Setup. */
export default function SalesPicture({ page }: { page: SalesPage | 'shift' }) {
    return page === 'machines' ? (
        <SetupPicture page="machines" />
    ) : (
        <StillPicture of={PICTURES[page]} />
    );
}
