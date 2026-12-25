import PageHeader from '@/components/PageHeader';
import SetupPicture from '@/components/SetupPicture';
import SetupTabs from '@/components/SetupTabs';
import { SETUP } from '@/lib/setup';
import type { SetupPage } from '@/lib/setup';

/**
 * The top of every page of Setup. A page gives only what it has now, in one line: with nothing
 * else to decide, the tabs stand at the same height on all of them (019 FR-003).
 */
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
        <>
            <PageHeader
                label="Setup"
                title={name}
                picture={<SetupPicture page={page} />}
            >
                <p className="truncate">{now.filter(Boolean).join(' · ')}</p>
                <p className="mt-1 truncate text-sm">{about}</p>
            </PageHeader>
            <SetupTabs shopId={shopId} current={page} />
        </>
    );
}
