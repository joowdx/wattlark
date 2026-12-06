import { Link } from '@inertiajs/react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from '@/components/ui/table';
import StretchList from '@/components/StretchList';
import VerdictBadge from '@/components/VerdictBadge';
import type { MachineRow } from '@/types';

/** What else a row should say: voids left out or pending, the grace window, unrecognised use. */
export function rowNotes(row: MachineRow): string[] {
    return [
        row.voided > 0 &&
            `${row.voided} voided, left out${row.voided_after_close ? ' (voided after the close)' : ''}`,
        row.pending > 0 && `${row.pending} void pending, still counted`,
        row.in_grace > 0 &&
            `${row.in_grace} started after the close, counted in this shift`,
        row.uncertain_cycles > 0 &&
            `${row.uncertain_cycles} cycle${row.uncertain_cycles === 1 ? '' : 's'} with an uncertain end`,
        row.unrecognised > 0 &&
            `${row.unrecognised} unrecognised use${row.unrecognised === 1 ? '' : 's'}, not counted`,
    ].filter((n): n is string => Boolean(n));
}

function Notes({ row, tz }: { row: MachineRow; tz: string }) {
    const notes = rowNotes(row);

    return (
        <div className="flex flex-col gap-1">
            <StretchList stretches={row.stretches} tz={tz} />
            {notes.length > 0 && (
                <ul className="flex flex-col gap-0.5 text-sm text-muted-foreground">
                    {notes.map((n) => (
                        <li key={n}>{n}</li>
                    ))}
                </ul>
            )}
        </div>
    );
}

function MachineLink({ row }: { row: MachineRow }) {
    return (
        <Link
            href={row.href}
            className="inline-flex min-h-11 items-center font-medium underline-offset-4 hover:underline"
        >
            {row.machine.name}
        </Link>
    );
}

/**
 * One row per machine, sold against counted (004 US1): a table on wide screens, cards on a phone or tablet.
 */
export default function ReconciliationRows({
    rows,
    tz,
}: {
    rows: MachineRow[];
    tz: string;
}) {
    return (
        <>
            <div className="hidden rounded-xl border bg-card lg:block">
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead>Machine</TableHead>
                            <TableHead className="text-right">Sold</TableHead>
                            <TableHead>Counted</TableHead>
                            <TableHead>Verdict</TableHead>
                            <TableHead>Notes</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {rows.map((row) => (
                            <TableRow key={row.machine.id}>
                                <TableCell>
                                    <MachineLink row={row} />
                                </TableCell>
                                <TableCell className="text-right tabular-nums">
                                    {row.sold}
                                </TableCell>
                                <TableCell className="tabular-nums">
                                    {row.counted_label}
                                </TableCell>
                                <TableCell className="max-w-64 whitespace-normal">
                                    <VerdictBadge row={row} />
                                </TableCell>
                                <TableCell className="min-w-56 whitespace-normal">
                                    <Notes row={row} tz={tz} />
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            </div>
            <ul className="flex flex-col gap-3 lg:hidden">
                {rows.map((row) => (
                    <li key={row.machine.id}>
                        <Card className="gap-3 py-4">
                            <CardHeader className="px-4">
                                <CardTitle>
                                    <MachineLink row={row} />
                                </CardTitle>
                            </CardHeader>
                            <CardContent className="flex flex-col gap-2 px-4">
                                <p className="tabular-nums">
                                    {row.sold} sold, {row.counted_label}
                                </p>
                                <VerdictBadge row={row} />
                                <Notes row={row} tz={tz} />
                            </CardContent>
                        </Card>
                    </li>
                ))}
            </ul>
        </>
    );
}
