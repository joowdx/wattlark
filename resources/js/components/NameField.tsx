import Field from '@/components/Field';
import { Button } from '@/components/ui/button';
import type { Asks } from '@/types';

const MOST = 5;
const LABELS = {
    optional: 'Name on the bag (optional)',
    required: 'Name on the bag',
};

/**
 * The customer's name for the bag (014 AS1-3), where the sale asks for one (021 US3). While one is typed, the names of orders in the queue
 * that contain it can be tapped, so a second order of a customer is named the same.
 */
export default function NameField({
    asks,
    value,
    names,
    onChange,
    error,
}: {
    asks: Exclude<Asks, 'no'>;
    value: string;
    /** Of the orders in the queue. */
    names: string[];
    onChange: (value: string) => void;
    error?: string;
}) {
    const typed = value.trim().toLowerCase();
    const offered = names
        .filter((name) => {
            const known = name.toLowerCase();

            return typed !== '' && known !== typed && known.includes(typed);
        })
        .slice(0, MOST);

    return (
        <div className="flex flex-col gap-2">
            <Field
                id="name-on-bag"
                name="name"
                label={LABELS[asks]}
                required={asks === 'required'}
                autoComplete="off"
                maxLength={40}
                value={value}
                onChange={(e) => onChange(e.target.value)}
                error={error}
            />
            {offered.length > 0 && (
                <div
                    role="group"
                    aria-label="Names in the queue"
                    className="flex flex-wrap gap-2"
                >
                    {offered.map((name) => (
                        <Button
                            key={name}
                            type="button"
                            variant="secondary"
                            size="sm"
                            className="h-auto min-h-11 max-w-full wrap-anywhere whitespace-normal"
                            onClick={() => {
                                onChange(name);
                                document.getElementById('name-on-bag')?.focus();
                            }}
                        >
                            {name}
                        </Button>
                    ))}
                </div>
            )}
        </div>
    );
}
