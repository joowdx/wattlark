import { Link } from '@inertiajs/react';
import DataTable from '@/components/DataTable';
import Named from '@/components/Named';
import Picture from '@/components/Picture';
import StretchList from '@/components/StretchList';
import VerdictBadge from '@/components/VerdictBadge';
import type { MachineRow } from '@/types';

/** What else a row should say: voids left out or pending, the grace window, unrecognised use. */
function rowNotes(row: MachineRow): string[] {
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

/** A row's blind stretches and notes; null when it has neither, so a phone leaves the cell out. */
export function notesOf(row: MachineRow, tz: string) {
    const notes = rowNotes(row);

    return row.stretches.length + notes.length === 0 ? null : (
        <div className="flex flex-col gap-1 text-sm text-muted-foreground">
            <StretchList stretches={row.stretches} tz={tz} />
            {notes.length > 0 && (
                <ul className="flex flex-col gap-0.5">
                    {notes.map((n) => (
                        <li key={n}>{n}</li>
                    ))}
                </ul>
            )}
        </div>
    );
}

/** How many of the sold runs are not paid yet, said beside their count (014 AS4-9). */
export function NotPaidYet({ row }: { row: MachineRow }) {
    return row.owed > 0 ? (
        <span className="block text-sm font-normal text-warning">
            {row.owed} not paid yet
        </span>
    ) : null;
}

/** One row per machine, sold against counted (004 US1). */
export default function ReconciliationRows({
    label,
    rows,
    tz,
}: {
    label: string;
    rows: MachineRow[];
    tz: string;
}) {
    return (
        <DataTable
            label={label}
            rows={rows}
            rowKey={(row) => row.machine.id}
            columns={[
                {
                    key: 'machine',
                    label: 'Machine',
                    cell: ({ machine, href }) => (
                        <Named
                            picture={<Picture kind={machine.kind} size={42} />}
                        >
                            <Link
                                href={href}
                                className="inline-flex min-h-11 items-center underline-offset-4 hover:underline"
                            >
                                {machine.name}
                            </Link>
                        </Named>
                    ),
                },
                {
                    key: 'sold',
                    label: 'Sold',
                    align: 'end',
                    cell: (row) => (
                        <>
                            {row.sold}
                            <NotPaidYet row={row} />
                        </>
                    ),
                },
                {
                    key: 'counted',
                    label: 'Counted',
                    align: 'end',
                    cell: (row) => row.counted_label,
                },
                {
                    key: 'verdict',
                    label: 'Verdict',
                    cell: (row) => <VerdictBadge row={row} />,
                },
                {
                    key: 'notes',
                    label: 'Notes',
                    cell: (row) => notesOf(row, tz),
                },
            ]}
        />
    );
}
