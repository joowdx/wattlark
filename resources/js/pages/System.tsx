import { Form, Link, usePage } from '@inertiajs/react';
import Heading from '@/components/Heading';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import AppLayout from '@/layouts/AppLayout';
import { auditVerifications, system } from '@/lib/routes';
import { fmtInZone, zone } from '@/lib/time';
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
        <AppLayout title="System" section="system">
            <Heading
                title="System"
                description="Storage, the change-history check and every change made."
            />

            <div className="grid max-w-4xl gap-4 md:grid-cols-2">
                <Storage storage={storage} />
                <Verify auditOk={audit_ok} result={verify ?? null} />
            </div>

            <section aria-labelledby="history" className="space-y-4">
                <Heading
                    id="history"
                    variant="small"
                    title="Change history"
                    description="Newest first. Passwords are never shown."
                />

                {newest && (
                    <p className="text-sm">
                        <Link
                            href={system.show.url()}
                            className="font-medium underline underline-offset-4"
                        >
                            Newest changes
                        </Link>
                    </p>
                )}

                {history.length === 0 ? (
                    <p className="rounded-xl border border-dashed p-6 text-sm text-muted-foreground">
                        No changes recorded yet.
                    </p>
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
        </AppLayout>
    );
}

function Storage({ storage }: { storage: Props['storage'] }) {
    const rows: [string, string][] = [
        ['Free space', storage.free],
        ['Readings use', storage.per_day],
        ['Room left', storage.days_left],
    ];

    return (
        <Card className="gap-4">
            <CardHeader>
                <CardTitle className="flex items-center gap-2">
                    Storage
                    {storage.low && <Badge variant="destructive">Low</Badge>}
                </CardTitle>
                <CardDescription>
                    Estimated from the readings of the last day.
                </CardDescription>
            </CardHeader>
            <CardContent>
                <dl className="divide-y text-sm">
                    {rows.map(([label, value]) => (
                        <div
                            key={label}
                            className="flex justify-between gap-4 py-2 first:pt-0 last:pb-0"
                        >
                            <dt className="text-muted-foreground">{label}</dt>
                            <dd
                                className="text-right font-medium tabular-nums"
                                data-storage={label}
                            >
                                {value}
                            </dd>
                        </div>
                    ))}
                </dl>
            </CardContent>
        </Card>
    );
}

function Verify({
    auditOk,
    result,
}: {
    auditOk: boolean;
    result: VerifyResult | null;
}) {
    return (
        <Card className="gap-4">
            <CardHeader>
                <CardTitle className="flex items-center gap-2">
                    History check
                    <Badge variant={auditOk ? 'secondary' : 'destructive'}>
                        {auditOk ? 'Intact' : 'Broken'}
                    </Badge>
                </CardTitle>
                <CardDescription>
                    Every change is chained to the one before it. Checking walks
                    the whole chain.
                </CardDescription>
            </CardHeader>
            <CardContent className="flex flex-col gap-4">
                {result && (
                    <Alert
                        role="status"
                        variant={result.ok ? 'default' : 'destructive'}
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
            </CardContent>
        </Card>
    );
}

function History({ rows }: { rows: HistoryRow[] }) {
    return (
        <>
            <ul className="divide-y overflow-hidden rounded-xl border bg-card shadow-xs md:hidden">
                {rows.map((r) => (
                    <li key={r.id} data-id={r.id} className="space-y-1 p-4">
                        <p className="text-sm">{r.what}</p>
                        <p className="text-xs text-muted-foreground">
                            {fmtInZone(r.ts_ms, zone(r.time_zone))} · {r.who}
                        </p>
                    </li>
                ))}
            </ul>

            <div className="hidden overflow-hidden rounded-xl border bg-card shadow-xs md:block">
                <table className="w-full caption-bottom text-left text-sm">
                    <thead className="[&_tr]:border-b">
                        <tr className="text-muted-foreground">
                            <th scope="col" className="h-10 px-4 font-medium">
                                When
                            </th>
                            <th scope="col" className="h-10 px-4 font-medium">
                                Who
                            </th>
                            <th scope="col" className="h-10 px-4 font-medium">
                                What
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&_tr:last-child]:border-0">
                        {rows.map((r) => (
                            <tr
                                key={r.id}
                                data-id={r.id}
                                className="border-b align-top transition-colors hover:bg-muted/50"
                            >
                                <td className="p-4 whitespace-nowrap tabular-nums">
                                    {fmtInZone(r.ts_ms, zone(r.time_zone))}
                                </td>
                                <td className="p-4 whitespace-nowrap">
                                    {r.who}
                                </td>
                                <td className="p-4">{r.what}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </>
    );
}
