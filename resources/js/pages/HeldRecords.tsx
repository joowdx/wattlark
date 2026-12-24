import Heading from '@/components/Heading';
import HeldRecordCard from '@/components/HeldRecordCard';
import SalesNav from '@/components/SalesNav';
import AppLayout from '@/layouts/AppLayout';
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
        <AppLayout title="Held records" section="sales">
            <SalesNav current="held" />
            <Heading
                title="Held records"
                description="A device sent these, and the server could not count them by itself. Accept one to store it, or refuse it."
            />
            {open.length === 0 ? (
                <p className="text-sm text-muted-foreground">
                    No records are waiting for you.
                </p>
            ) : (
                <ul className="flex max-w-2xl flex-col gap-4">
                    {open.map((r) => (
                        <HeldRecordCard key={r.id} record={r} />
                    ))}
                </ul>
            )}
            {decided.length > 0 && (
                <section
                    aria-labelledby="held-decided"
                    className="flex flex-col gap-4"
                >
                    <Heading
                        id="held-decided"
                        variant="small"
                        title="Decided"
                    />
                    <ul className="flex max-w-2xl flex-col gap-4">
                        {decided.map((r) => (
                            <HeldRecordCard key={r.id} record={r} />
                        ))}
                    </ul>
                </section>
            )}
        </AppLayout>
    );
}
