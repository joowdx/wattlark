import { Link } from '@inertiajs/react';
import { Fragment } from 'react';
import { shifts as routes } from '@/lib/routes';
import type { TogetherShift } from '@/types';

/** The shifts open at the same time, whose sales and cycles the figures hold too (013 AS6-7). */
export default function CountedTogether({
    shifts,
}: {
    shifts: TogetherShift[];
}) {
    if (shifts.length === 0) {
        return null;
    }

    return (
        <p className="text-sm">
            Counted together with{' '}
            {shifts.map((s, i) => (
                <Fragment key={s.id}>
                    {i > 0 && ', '}
                    <Link
                        href={routes.show.url(s.id)}
                        className="underline underline-offset-4"
                    >
                        {s.attendant}'s shift
                    </Link>
                </Fragment>
            ))}
        </p>
    );
}
