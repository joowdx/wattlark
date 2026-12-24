import type { ComponentProps, ReactNode } from 'react';
import {
    Table,
    TableBody,
    TableCell,
    TableFooter,
    TableHead,
    TableHeader,
    TableRow,
} from '@/components/ui/table';
import { cn } from '@/lib/utils';

export type Column<R> = {
    key: string;
    label: string;
    align?: 'end';
    /** A long text: it takes the card's whole width on a phone. */
    long?: boolean;
    cell: (row: R) => ReactNode;
    /** The column's cell in the last row, the totals. */
    foot?: ReactNode;
};

/**
 * Rows of figures. On a phone each row is drawn as a card with the column's name in every cell;
 * a `display` other than a table's takes the table's meaning away, so each part says its role.
 */
export default function DataTable<R>({
    label,
    rows,
    rowKey,
    columns,
    rowProps,
}: {
    label: string;
    rows: R[];
    rowKey: (row: R) => string;
    columns: Column<R>[];
    /** Marks for a row, such as a `data-` attribute. */
    rowProps?: (row: R) => ComponentProps<'tr'>;
}) {
    const totals = columns.some((c) => c.foot !== undefined);

    return (
        <Table role="table" aria-label={label} className="phone:block">
            <TableHeader role="rowgroup" className="phone:sr-only">
                <TableRow role="row">
                    {columns.map((c) => (
                        <TableHead
                            key={c.key}
                            role="columnheader"
                            scope="col"
                            className={cn(
                                'whitespace-normal',
                                c.align === 'end' && 'text-right',
                            )}
                        >
                            {c.label}
                        </TableHead>
                    ))}
                </TableRow>
            </TableHeader>
            <TableBody
                role="rowgroup"
                className="phone:flex phone:flex-col phone:gap-2.5"
            >
                {rows.map((row) => (
                    <TableRow
                        key={rowKey(row)}
                        role="row"
                        {...rowProps?.(row)}
                        className={cn('group', CARD)}
                    >
                        {columns.map((c, i) => (
                            <Cell
                                key={c.key}
                                column={c}
                                first={i === 0}
                                className="group-hover:bg-muted phone:group-hover:bg-transparent"
                            >
                                {c.cell(row)}
                            </Cell>
                        ))}
                    </TableRow>
                ))}
            </TableBody>
            {totals && (
                <TableFooter
                    role="rowgroup"
                    className="bg-transparent phone:mt-2.5 phone:block phone:border-0"
                >
                    <TableRow role="row" className={CARD}>
                        {columns.map((c, i) => (
                            <Cell
                                key={c.key}
                                column={c}
                                first={i === 0}
                                className="font-bold"
                            >
                                {c.foot ?? ''}
                            </Cell>
                        ))}
                    </TableRow>
                </TableFooter>
            )}
        </Table>
    );
}

/** A row on a phone. */
const CARD =
    'hover:bg-transparent phone:hover:bg-[#1c1c1c] phone:grid phone:grid-cols-2 phone:gap-x-4 phone:gap-y-2 phone:rounded-lg phone:bg-[#1c1c1c] phone:p-3.5';

function Cell<R>({
    column,
    first,
    className,
    children,
}: {
    column: Column<R>;
    first: boolean;
    className: string;
    children: ReactNode;
}) {
    const nothing = children === '' || children === null;

    return (
        <TableCell
            role="cell"
            className={cn(
                'whitespace-normal first:rounded-l-md last:rounded-r-md phone:min-w-0 phone:p-0 tablet:px-2',
                column.align === 'end' && 'text-right phone:text-left',
                (first || column.long) && 'phone:col-span-2',
                first && 'phone:font-semibold',
                nothing && 'phone:hidden',
                className,
            )}
        >
            {!first && (
                <span
                    aria-hidden="true"
                    data-column
                    className="hidden text-sm font-normal text-muted-foreground phone:block"
                >
                    {column.label}
                </span>
            )}
            {children}
        </TableCell>
    );
}
