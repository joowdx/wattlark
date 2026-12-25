import SetupPicture from '@/components/SetupPicture';
import SetupTabs from '@/components/SetupTabs';
import TabbedHeader from '@/components/TabbedHeader';
import { SETUP } from '@/lib/setup';
import type { SetupPage } from '@/lib/setup';

/** The top of every page of Setup. A page gives only what it has now. */
export default function SetupHeader({
    page,
    shopId,
    now,
}: {
    page: SetupPage;
    shopId: string;
    /** Its parts, joined by a dot; one that is false is left out. */
    now: (string | false)[];
}) {
    const { name, about } = SETUP[page];

    return (
        <TabbedHeader
            label="Setup"
            title={name}
            picture={<SetupPicture page={page} />}
            now={now.filter(Boolean).join(' · ')}
            about={about}
        >
            <SetupTabs shopId={shopId} current={page} />
        </TabbedHeader>
    );
}
