import StillPicture from '@/components/StillPicture';
import type { PagePicture } from '@/components/StillPicture';
import queues from '@/lib/queues-picture.json';
import type { SetupPage } from '@/lib/setup';
import pictures from '../../pictures/setup.json';

const PICTURES = { ...pictures, queues } as Record<SetupPage, PagePicture>;

/** What stands for a page of Setup. */
export default function SetupPicture({ page }: { page: SetupPage }) {
    return <StillPicture of={PICTURES[page]} data-setup-picture={page} />;
}
