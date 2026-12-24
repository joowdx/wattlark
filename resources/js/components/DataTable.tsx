import type { ReactNode } from 'react';
import { cn } from '@/lib/utils';

export type Column<R> = {
    key: string;
    label: string;
    align?: 'end';
    cell: (row: R) => ReactNode;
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
}: {
    label: string;
    rows: R[];
    rowKey: (row: R) => string;
    columns: Column<R>[];
}) {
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
                        className="group phone:grid phone:grid-cols-2 phone:gap-x-4 phone:gap-y-2 phone:rounded-lg phone:bg-[#1c1c1c] phone:p-3.5"
                    >
                        {columns.map((c, i) => {
                            const shown = c.cell(row);
                            const nothing = shown === '' || shown === null;

                            return (
                                <td
                                    key={c.key}
                                    role="cell"
                                    className={cn(
                                        'px-3 py-2.25 group-hover:bg-muted first:rounded-l-md last:rounded-r-md phone:min-w-0 phone:p-0 phone:group-hover:bg-transparent',
                                        c.align === 'end' &&
                                            'text-right phone:text-left',
                                        i === 0 &&
                                            'phone:col-span-2 phone:font-semibold',
                                        nothing && 'phone:hidden',
                                    )}
                                >
                                    <span
                                        aria-hidden="true"
                                        data-column
                                        className={cn(
                                            'hidden text-sm font-normal text-muted-foreground',
                                            i > 0 && 'phone:block',
                                        )}
                                    >
                                        {c.label}
                                    </span>
                                    {shown}
                                </td>
                            );
                        })}
                    </tr>
                ))}
            </tbody>
        </table>
    );
}
