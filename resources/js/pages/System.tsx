import { Form, Link, usePage } from '@inertiajs/react';
import type { ComponentProps } from 'react';
import DataTable from '@/components/DataTable';
import Empty from '@/components/Empty';
import Initial from '@/components/Initial';
import Named from '@/components/Named';
import PageHeader from '@/components/PageHeader';
import SectionHeading from '@/components/SectionHeading';
import StatTile from '@/components/StatTile';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { PANEL } from '@/lib/look';
import { auditVerifications, system } from '@/lib/routes';
import { fmtInZone, zone } from '@/lib/time';
import { cn } from '@/lib/utils';
import type { VerifyResult } from '@/types';

type HistoryRow = {
    id: string;
    ts_ms: number;
    time_zone: string;
    who: string;
    what: string;
};

type Props = {
    storage: { free: string; per_day: string; days_left: string; low: boolean };
    audit_ok: boolean;
    history: HistoryRow[];
    older_before: string | null;
    newest: boolean;
};

/**
 * 005 US5: how long the disk lasts, the change-history check and the history itself, newest
 * first. "Older" carries `before`, the oldest shown entry's id; a check's result arrives once, as flash.
 */
export default function System({
    storage,
    audit_ok,
    history,
    older_before,
    newest,
}: Props) {
    const { verify } = usePage().flash;

    return (
        <>
            <PageHeader label="System" title="System">
                Storage, the change-history check and every change made.
            </PageHeader>

            <Figures storage={storage} auditOk={audit_ok} />
            <Verify result={verify ?? null} />

            <section
                aria-labelledby="history"
                className="mt-2 flex flex-col gap-4"
            >
                <SectionHeading
                    id="history"
                    note="Newest first. Passwords are never shown."
                >
                    Change history
                </SectionHeading>

                {newest && (
                    <Link
                        href={system.show.url()}
                        className="inline-flex min-h-11 items-center self-start font-semibold underline underline-offset-4"
                    >
                        Newest changes
                    </Link>
                )}

                {history.length === 0 ? (
                    <Empty>No changes recorded yet.</Empty>
                ) : (
                    <History rows={history} />
                )}

                {older_before !== null && (
                    <div className="flex items-center justify-between gap-3">
                        <span className="text-sm text-muted-foreground">
                            {history.length} changes on this page
                        </span>
                        <Button variant="outline" asChild>
                            <Link
                                href={`${system.show.url()}?before=${older_before}`}
                                preserveScroll={false}
                            >
                                Older changes
                            </Link>
                        </Button>
                    </div>
                )}
            </section>
        </>
    );
}

System.layout = { title: 'System', section: 'system', tint: '#0D5A4D' };

function Figures({
    storage,
    auditOk,
}: {
    storage: Props['storage'];
    auditOk: boolean;
}) {
    const rows: [string, string][] = [
        ['Free space', storage.free],
        ['Readings use', storage.per_day],
        ['Room left', storage.days_left],
    ];

    return (
        <section aria-labelledby="storage" className="flex flex-col gap-4">
            <SectionHeading
                id="storage"
                note="Estimated from the readings of the last day."
            >
                <span className="flex items-center gap-2">
                    Storage
                    {storage.low && <Badge variant="destructive">Low</Badge>}
                </span>
            </SectionHeading>
            <dl className="grid grid-cols-2 gap-3 wide:grid-cols-4">
                {rows.map(([label, value]) => (
                    <StatTile
                        key={label}
                        label={label}
                        value={<span data-storage={label}>{value}</span>}
                    />
                ))}
                <StatTile
                    label="History check"
                    value={
                        <span
                            className={
                                auditOk ? 'text-good' : 'text-destructive'
                            }
                        >
                            {auditOk ? 'Intact' : 'Broken'}
                        </span>
                    }
                />
            </dl>
        </section>
    );
}

function Verify({ result }: { result: VerifyResult | null }) {
    return (
        <section
            aria-label="History check"
            className={cn(PANEL, 'flex flex-col gap-4')}
        >
            {result && (
                <Alert
                    role="status"
                    variant={result.ok ? 'default' : 'destructive'}
                    className={cn(result.ok && 'bg-muted')}
                    data-verify={result.ok ? 'intact' : 'broken'}
                >
                    <AlertTitle className="line-clamp-none">
                        {result.ok ? 'Intact' : 'Broken'}
                    </AlertTitle>
                    <AlertDescription>
                        {result.ok
                            ? `All ${result.entries} entries check out.`
                            : result.unrecorded
                              ? `A ${result.unrecorded.what} (${result.unrecorded.id.slice(-8)}) is stored with no history entry. Changes are refused until it is repaired.`
                              : `The chain breaks at entry ${result.first_bad_id?.slice(-8)}. Changes are refused until it is repaired.`}
                    </AlertDescription>
                </Alert>
            )}
            <div className="flex flex-wrap items-center gap-4">
                <p className="min-w-50 flex-1 text-muted-foreground">
                    Every change is chained to the one before it. Checking walks
                    the whole chain.
                </p>
                <Form
                    {...auditVerifications.store.form()}
                    disableWhileProcessing
                >
                    {({ processing }) => (
                        <Button
                            type="submit"
                            variant="outline"
                            disabled={processing}
                            aria-busy={processing || undefined}
                        >
                            {processing ? 'Checking…' : 'Check the history now'}
                        </Button>
                    )}
                </Form>
            </div>
        </section>
    );
}

function History({ rows }: { rows: HistoryRow[] }) {
    return (
        <DataTable
            label="Change history"
            rows={rows}
            rowKey={(r) => r.id}
            rowProps={(r) => ({ 'data-id': r.id }) as ComponentProps<'tr'>}
            columns={[
                {
                    key: 'who',
                    label: 'Who',
                    cell: (r) => (
                        <Named picture={<Initial name={r.who} />}>
                            {r.who}
                        </Named>
                    ),
                },
                {
                    key: 'what',
                    label: 'Change',
                    long: true,
                    cell: (r) => (
                        <span className="wrap-anywhere">{r.what}</span>
                    ),
                },
                {
                    key: 'when',
                    label: 'When',
                    cell: (r) => (
                        <span className="whitespace-nowrap tabular-nums phone:whitespace-normal">
                            {fmtInZone(r.ts_ms, zone(r.time_zone))}
                        </span>
                    ),
                },
            ]}
        />
    );
}
