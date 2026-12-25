import { useRef, useState } from 'react';
import Field from '@/components/Field';
import ShopMark from '@/components/ShopMark';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import type { ShopIcon } from '@/types';

type Background = ShopIcon['background'];

const BACKGROUNDS: { value: Background; label: string }[] = [
    { value: 'white', label: 'White' },
    { value: 'black', label: 'Black' },
    { value: 'transparent', label: 'Transparent' },
];

const KINDS = 'image/svg+xml,image/png,image/jpeg,image/webp,image/avif';

/** The largest file the server takes, and its words for a larger one. */
export type IconLimit = { bytes: number; message: string };

type IconDraft = ReturnType<typeof useIconDraft>;

/** What the owner does to the shop's icon before the settings are saved. */
export function useIconDraft(saved: ShopIcon | null) {
    // Undefined: as it is saved. Null: taken away.
    const [chosen, setChosen] = useState<{ file: File; url: string } | null>();
    const [picked, setPicked] = useState<Background>();
    const background = picked ?? saved?.background ?? 'white';
    const shown = chosen === undefined ? saved : chosen;
    const icon: ShopIcon | null = shown && { url: shown.url, background };

    const reset = () => {
        setChosen(undefined);
        setPicked(undefined);
    };

    return {
        icon,
        changed:
            chosen !== undefined ||
            (saved !== null && saved.background !== background),
        /** The fields of `PATCH /shops/{shop}` (020 contracts/routes.md). */
        fields: {
            ...(chosen && { icon: chosen.file }),
            ...(chosen === null && { icon_removed: '1' }),
            ...(icon && { icon_background: background }),
        },
        choose: (file: File) => {
            // It is the chosen one at once; its picture comes when it has been read.
            setChosen({ file, url: '' });
            // As `data:`: the content policy has no `blob:`.
            const reader = new FileReader();
            reader.onload = () =>
                setChosen((now) =>
                    now?.file === file
                        ? { file, url: reader.result as string }
                        : now,
                );
            reader.readAsDataURL(file);
        },
        /** One only chosen gives way to the saved one. */
        remove: () => (chosen ? reset() : setChosen(null)),
        pick: setPicked,
        reset,
    };
}

function stateOf({ icon, changed }: IconDraft): string {
    if (changed) {
        return 'Not saved yet.';
    }

    if (!icon) {
        return "No icon yet. Wattlark's is shown.";
    }

    return icon.background === 'transparent'
        ? 'As it is shown, large and small, and on the payment card.'
        : 'As it is shown, large and small.';
}

/** The shop's icon in its settings: seen as it will be shown before it is saved (020 US1). */
export default function IconField({
    draft,
    limit,
    error,
    onError,
}: {
    draft: IconDraft;
    limit: IconLimit;
    error?: string;
    /** A file refused before it is sent; null when an earlier refusal no longer counts. */
    onError: (message: string | null) => void;
}) {
    const input = useRef<HTMLInputElement>(null);
    const { icon } = draft;
    const act = icon ? 'Choose another' : 'Choose a picture';

    const choose = (file: File | undefined) => {
        if (!file) {
            return;
        }

        if (file.size > limit.bytes) {
            onError(limit.message);

            return;
        }

        onError(null);
        draft.choose(file);
    };

    return (
        <>
            <Field
                id="settings-icon"
                label="Icon"
                hint="SVG up to 200 KB, or PNG, JPEG, WebP or AVIF up to 10 MB."
                error={error}
                className="col-span-full"
            >
                <div className="flex flex-wrap items-center gap-x-5 gap-y-3 py-1">
                    <Preview icon={icon} />
                    <div className="flex flex-col gap-2">
                        <p aria-live="polite" className="text-sm">
                            {stateOf(draft)}
                        </p>
                        <div className="flex flex-wrap gap-2">
                            <Button
                                type="button"
                                variant="outline"
                                aria-label={`${act} for the icon`}
                                aria-describedby={
                                    error
                                        ? 'settings-icon-error settings-icon-hint'
                                        : 'settings-icon-hint'
                                }
                                onClick={() => input.current!.click()}
                            >
                                {act}
                            </Button>
                            {icon && (
                                <Button
                                    type="button"
                                    variant="ghost"
                                    aria-label="Remove the icon"
                                    onClick={() => {
                                        onError(null);
                                        draft.remove();
                                    }}
                                >
                                    Remove
                                </Button>
                            )}
                        </div>
                    </div>
                    {/* Without a name: the draft is what is sent, not what this holds. */}
                    <Input
                        ref={input}
                        id="settings-icon"
                        type="file"
                        accept={KINDS}
                        hidden
                        onChange={(e) => {
                            choose(e.target.files?.[0]);
                            // So that the same file, made smaller, can be chosen again.
                            e.target.value = '';
                        }}
                    />
                </div>
            </Field>
            {icon && (
                <BackgroundField value={icon.background} onPick={draft.pick} />
            )}
        </>
    );
}

/** At its largest and its smallest, and a transparent one on the payment card's white too. */
function Preview({ icon }: { icon: ShopIcon | null }) {
    return (
        <div className="flex items-end gap-3">
            <ShopMark icon={icon} size={96} />
            <ShopMark icon={icon} size={36} />
            {icon?.background === 'transparent' && (
                <span className="grid size-24 place-items-center rounded-lg bg-white">
                    <ShopMark icon={icon} size={56} />
                </span>
            )}
        </div>
    );
}

function BackgroundField({
    value,
    onPick,
}: {
    value: Background;
    onPick: (background: Background) => void;
}) {
    return (
        <Field
            id="settings-icon-background"
            label="Icon background"
            hint={
                value === 'transparent'
                    ? 'Nothing behind it: dark on the site, white on the payment card.'
                    : 'Seen where the picture is see-through, and beside one that is not square.'
            }
            className="col-span-full"
        >
            <ToggleGroup
                id="settings-icon-background"
                type="single"
                variant="outline"
                aria-label="Icon background"
                aria-describedby="settings-icon-background-hint"
                value={value}
                // Pressing the one that is on gives nothing: one is always on.
                onValueChange={(next) => next && onPick(next as Background)}
            >
                {BACKGROUNDS.map((b) => (
                    <ToggleGroupItem
                        key={b.value}
                        value={b.value}
                        className="min-h-11 px-4 data-[state=on]:bg-primary data-[state=on]:text-primary-foreground"
                    >
                        {b.label}
                    </ToggleGroupItem>
                ))}
            </ToggleGroup>
        </Field>
    );
}
