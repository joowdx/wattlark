import Empty from '@/components/Empty';
import HeldRecordCard from '@/components/HeldRecordCard';
import SalesHeader from '@/components/SalesHeader';
import SalesPicture from '@/components/SalesPicture';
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
            <SalesHeader
                current="held"
                title="Held records"
                picture={<SalesPicture page="held" />}
                now={`${open.length || 'None'} waiting for your answer`}
                about="Records from a device to accept or refuse."
            />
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
