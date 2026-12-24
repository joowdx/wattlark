import type { ComponentProps, ReactNode } from 'react';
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
        <table
            role="table"
            aria-label={label}
            className="w-full border-collapse text-left phone:block"
        >
            <thead role="rowgroup" className="phone:sr-only">
                <tr role="row">
                    {columns.map((c) => (
                        <th
                            key={c.key}
                            role="columnheader"
                            scope="col"
                            className={cn(
                                'border-b px-3 py-2 text-sm font-semibold text-muted-foreground',
                                c.align === 'end' && 'text-right',
                            )}
                        >
                            {c.label}
                        </th>
                    ))}
                </tr>
            </thead>
            <tbody
                role="rowgroup"
                className="phone:flex phone:flex-col phone:gap-2.5"
            >
                {rows.map((row) => (
                    <tr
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
                    </tr>
                ))}
            </tbody>
            {totals && (
                <tfoot role="rowgroup" className="phone:mt-2.5 phone:block">
                    <tr role="row" className={CARD}>
                        {columns.map((c, i) => (
                            <Cell
                                key={c.key}
                                column={c}
                                first={i === 0}
                                className="border-t font-bold phone:border-0"
                            >
                                {c.foot ?? ''}
                            </Cell>
                        ))}
                    </tr>
                </tfoot>
            )}
        </table>
    );
}

/** A row on a phone. */
const CARD =
    'phone:grid phone:grid-cols-2 phone:gap-x-4 phone:gap-y-2 phone:rounded-lg phone:bg-[#1c1c1c] phone:p-3.5';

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
        <td
            role="cell"
            className={cn(
                'px-3 py-2.25 first:rounded-l-md last:rounded-r-md phone:min-w-0 phone:p-0 tablet:px-2',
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
        </td>
    );
}
