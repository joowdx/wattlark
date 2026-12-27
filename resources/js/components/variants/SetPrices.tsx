import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';
import { minorOf } from '@/lib/variantDraft';
import type { DraftOption } from '@/lib/variantDraft';

const ALL = 'all';

/** One price for all variants that are on, or for those with one value (AS1-4). */
export default function SetPrices({
    id,
    options,
    onSet,
}: {
    id: string;
    options: DraftOption[];
    /** `value` is the key of the value they have; all when there is none. */
    onSet: (price: string, value?: string) => void;
}) {
    const [chosen, setChosen] = useState(ALL);
    const [price, setPrice] = useState('');
    const several = options.length > 1;
    const values = options.flatMap((o) => o.values);
    // The value may have been removed since it was chosen.
    const value =
        several && values.some((v) => v.key === chosen) ? chosen : undefined;
    const minor = minorOf(price);
    const set = () => {
        if (minor !== null) {
            onSet((minor / 100).toFixed(2), value);
            setPrice('');
        }
    };

    return (
        <div className="flex items-end gap-2">
            {several && (
                <Field
                    id={`${id}-set-for`}
                    label="Set price for"
                    className="min-w-0 flex-1"
                >
                    <Choice
                        id={`${id}-set-for`}
                        value={value ?? ALL}
                        onValueChange={setChosen}
                        options={[
                            { value: ALL, label: 'All variants' },
                            ...values.map(({ key, name }) => ({
                                value: key,
                                label: `All ${name}`,
                            })),
                        ]}
                    />
                </Field>
            )}
            <Field
                id={`${id}-set-price`}
                label={several ? 'Price' : 'Set price for all'}
                inputMode="decimal"
                autoComplete="off"
                value={price}
                onChange={(e) => setPrice(e.target.value)}
                onKeyDown={(e) => {
                    if (e.key === 'Enter') {
                        e.preventDefault();
                        set();
                    }
                }}
                className={several ? 'w-26' : 'w-44'}
            />
            <Button
                type="button"
                variant="outline"
                className="mb-0.5 min-h-11"
                disabled={minor === null}
                onClick={set}
            >
                Set
            </Button>
        </div>
    );
}
