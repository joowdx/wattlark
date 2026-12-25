import { useId } from 'react';
import ArrivedLater from '@/components/ArrivedLater';
import ServicePhotos from '@/components/ServicePhotos';
import { DayTime } from '@/components/ShopTime';
import { withDevice } from '@/lib/labels';
import type { Sale } from '@/types';

/** The photos of a sale that changed after it, the last change first, each with the old one (021 AS5-5). */
export default function PhotoChanges({
    sale: { photo_changes: changes, time_certain },
    tz,
}: {
    sale: Pick<Sale, 'photo_changes' | 'time_certain'>;
    tz: string;
}) {
    const heading = useId();

    if (changes.length === 0) {
        return null;
    }

    return (
        <div className="mt-3 text-foreground">
            <p id={heading} className="font-semibold">
                Changed after the sale
            </p>
            <ul aria-labelledby={heading} className="flex flex-col">
                {changes.map((of) => (
                    <li key={of.id} className="flex items-start gap-3 py-2">
                        <ServicePhotos
                            photos={[of.photo]}
                            item={of.item}
                            called={`${of.change} photo`}
                            certain={
                                of.change === 'added'
                                    ? of.time_certain
                                    : time_certain
                            }
                            tz={tz}
                            className="my-0 max-w-32 shrink-0"
                        />
                        <div className="flex min-w-0 flex-col text-sm wrap-anywhere">
                            <span className="font-semibold">
                                Photo {of.change}
                            </span>
                            <span>{of.item}</span>
                            <span className="text-muted-foreground">
                                {withDevice(of.by, of.phone)},{' '}
                                <DayTime ms={of.ts_ms} tz={tz} />
                            </span>
                            <ArrivedLater of={of} tz={tz} />
                            {!of.time_certain && (
                                <span className="text-muted-foreground">
                                    Time not certain
                                </span>
                            )}
                            {of.after_start && (
                                <span className="text-warning">
                                    The work had already started.
                                </span>
                            )}
                        </div>
                    </li>
                ))}
            </ul>
        </div>
    );
}
