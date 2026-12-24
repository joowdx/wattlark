import Empty from '@/components/Empty';
import HeldRecordCard from '@/components/HeldRecordCard';
import PageHeader from '@/components/PageHeader';
import SalesTabs from '@/components/SalesTabs';
import SectionHeading from '@/components/SectionHeading';
import type { HeldRecordRow } from '@/types';

/** What the shop's tablets sent that needs the owner's word, oldest first, then the last ones decided (013 AS6-4). */
export default function HeldRecords({
    open,
    decided,
}: {
    open: HeldRecordRow[];
    decided: HeldRecordRow[];
}) {
    return (
        <>
            <PageHeader label="Sales" title="Held records">
                <p>{open.length || 'None'} waiting for your answer</p>
                <p className="mt-1 max-w-2xl text-sm">
                    A device sent these, and the server could not count them by
                    itself. Accept one to store it, or refuse it.
                </p>
            </PageHeader>
            <SalesTabs current="held" />
            {open.length === 0 ? (
                <Empty>No records are waiting for you.</Empty>
            ) : (
                <Records of={open} />
            )}
            {decided.length > 0 && (
                <section
                    aria-labelledby="held-decided"
                    className="flex flex-col gap-4"
                >
                    <SectionHeading id="held-decided">Decided</SectionHeading>
                    <Records of={decided} />
                </section>
            )}
        </>
    );
}

HeldRecords.layout = {
    title: 'Held records',
    section: 'sales',
    tint: '#6B4A08',
};

function Records({ of }: { of: HeldRecordRow[] }) {
    return (
        <ul className="flex flex-col gap-3">
            {of.map((r) => (
                <HeldRecordCard key={r.id} record={r} />
            ))}
        </ul>
    );
}
