import Field from '@/components/Field';
import {
    Field as FieldRow,
    FieldDescription,
    FieldError,
    FieldLabel,
} from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { soldAs, waysOf } from '@/lib/soldAs';
import type { Way } from '@/lib/soldAs';
import { cn } from '@/lib/utils';
import type { ItemKind, SoldAs } from '@/types';

/** Where a product or a service is sold, and whether a single item can have it once only (024 US3). */
export default function SoldField({
    id,
    kind,
    way,
    onChange,
    errors,
}: {
    id: string;
    kind: ItemKind;
    way: Way;
    onChange: (way: Way) => void;
    errors: Partial<Record<string, string>>;
}) {
    const hint = `${id}-sold-hint`;
    const ways = waysOf(kind);
    // More than three are too wide for one line on a phone.
    const wraps = ways.length > 3;

    return (
        <>
            <Field
                id={`${id}-sold`}
                label="Sold"
                hint={soldAs(way.sold).hint}
                error={errors.sold}
            >
                <input type="hidden" name="sold" value={way.sold} />
                <ToggleGroup
                    id={`${id}-sold`}
                    type="single"
                    variant="outline"
                    spacing={wraps ? 1 : 0}
                    className={cn(
                        wraps && 'phone:grid phone:w-full phone:grid-cols-2',
                    )}
                    aria-label="Sold"
                    aria-describedby={
                        errors.sold ? `${id}-sold-error ${hint}` : hint
                    }
                    value={way.sold}
                    // Pressing the one that is on gives nothing: one is always on.
                    onValueChange={(sold) =>
                        sold && onChange({ ...way, sold: sold as SoldAs })
                    }
                >
                    {ways.map(({ value, label }) => (
                        <ToggleGroupItem
                            key={value}
                            value={value}
                            className="min-h-11 px-4 data-[state=on]:bg-primary data-[state=on]:text-primary-foreground phone:px-2.5"
                        >
                            {label}
                        </ToggleGroupItem>
                    ))}
                </ToggleGroup>
            </Field>
            {way.sold !== 'choice' && way.sold !== 'not_sold' && (
                <OneOnly
                    id={`${id}-one-only`}
                    on={way.one_only}
                    onSwitch={(one_only) => onChange({ ...way, one_only })}
                    error={errors.one_only}
                />
            )}
        </>
    );
}

function OneOnly({
    id,
    on,
    onSwitch,
    error,
}: {
    id: string;
    on: boolean;
    onSwitch: (on: boolean) => void;
    error?: string;
}) {
    return (
        <div>
            <input type="hidden" name="one_only" value={on ? '1' : '0'} />
            <FieldRow
                orientation="horizontal"
                data-invalid={error ? true : undefined}
            >
                <FieldLabel
                    htmlFor={id}
                    className="min-h-11 flex-1 items-center"
                >
                    One only
                </FieldLabel>
                <Switch
                    id={id}
                    checked={on}
                    onCheckedChange={onSwitch}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={
                        error ? `${id}-error ${id}-hint` : `${id}-hint`
                    }
                />
            </FieldRow>
            <FieldDescription id={`${id}-hint`}>
                A single item can have it once.
            </FieldDescription>
            <FieldError id={`${id}-error`} className="font-semibold">
                {error}
            </FieldError>
        </div>
    );
}
