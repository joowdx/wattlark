import { CheckIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { itemShades } from '@/components/ItemPicture';
import type { ItemPictureKind } from '@/components/ItemPicture';
import Picture, { ground } from '@/components/Picture';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { cn } from '@/lib/utils';
import type { PictureChoices } from '@/types';

export type Chosen = { icon: string; colour: number };

/**
 * The icon and the colour of a service or product, sent with its form as `icon` and `colour`.
 * A package has a drawing of its own, so only a colour to choose.
 */
export default function PicturePicker({
    id,
    kind,
    choices,
    chosen,
    onChoose,
    errors,
}: {
    id: string;
    kind: ItemPictureKind;
    choices: PictureChoices;
    chosen: Chosen;
    onChoose: (chosen: Chosen) => void;
    errors: Partial<Record<string, string>>;
}) {
    const { colours } = choices;

    return (
        <>
            {kind !== 'package' && (
                <Pick
                    id={`${id}-icon`}
                    name="icon"
                    label="Icon"
                    value={chosen.icon}
                    says={
                        choices.icons[kind].find((i) => i.icon === chosen.icon)
                            ?.name
                    }
                    error={errors.icon}
                    onChange={(icon) => onChoose({ ...chosen, icon })}
                    className="grid grid-cols-[repeat(auto-fill,minmax(3.25rem,1fr))]"
                >
                    {choices.icons[kind].map(({ icon, name }) => (
                        <ToggleGroupItem
                            key={icon}
                            value={icon}
                            aria-label={name}
                            title={name}
                            className={cn('h-auto w-full p-0', CHOSEN)}
                        >
                            <Picture
                                kind={kind}
                                icon={icon}
                                colour={chosen.colour}
                            />
                        </ToggleGroupItem>
                    ))}
                </Pick>
            )}
            <Pick
                id={`${id}-colour`}
                name="colour"
                label="Color"
                value={String(chosen.colour)}
                says={colours.find((c) => c.colour === chosen.colour)?.name}
                error={errors.colour}
                onChange={(colour) =>
                    onChoose({ ...chosen, colour: Number(colour) })
                }
                className="flex-wrap"
            >
                {colours.map(({ colour, name }) => (
                    <ToggleGroupItem
                        key={colour}
                        value={String(colour)}
                        aria-label={name}
                        title={name}
                        style={ground(itemShades(kind, colour))}
                        className={cn(
                            'size-11 rounded-full p-0 text-white hover:text-white data-[state=on]:text-white',
                            CHOSEN,
                        )}
                    >
                        {colour === chosen.colour && (
                            <CheckIcon className="size-5 drop-shadow-[0_0_2px_#000]" />
                        )}
                    </ToggleGroupItem>
                ))}
            </Pick>
        </>
    );
}

const CHOSEN =
    'data-[state=on]:outline-3 data-[state=on]:outline-solid data-[state=on]:outline-offset-3 data-[state=on]:outline-foreground focus-visible:outline-3 focus-visible:outline-solid focus-visible:outline-offset-3 focus-visible:outline-ring';

/** One row of pictures of which one is always chosen, its name beside the label. */
function Pick({
    id,
    name,
    label,
    value,
    says,
    error,
    onChange,
    className,
    children,
}: {
    id: string;
    name: string;
    label: string;
    value: string;
    says?: string;
    error?: string;
    onChange: (value: string) => void;
    className: string;
    children: ReactNode;
}) {
    return (
        <Field
            data-invalid={error ? true : undefined}
            className="w-auto gap-1.5"
        >
            <div className="flex items-baseline gap-2">
                <FieldLabel id={`${id}-label`}>{label}</FieldLabel>
                <span className="text-sm text-muted-foreground">{says}</span>
            </div>
            <ToggleGroup
                type="single"
                spacing={3}
                data-choices={name}
                aria-labelledby={`${id}-label`}
                aria-describedby={error ? `${id}-error` : undefined}
                value={value}
                onValueChange={(next) => next && onChange(next)}
                className={cn('w-full p-1', className)}
            >
                {children}
            </ToggleGroup>
            <input type="hidden" name={name} value={value} />
            <FieldError id={`${id}-error`} className="font-semibold">
                {error}
            </FieldError>
        </Field>
    );
}
