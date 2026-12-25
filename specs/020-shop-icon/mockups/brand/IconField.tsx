import { useRef, useState } from 'react';
import Field from '@/components/Field';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { ShopMark, useLook } from './look';
import type { Background } from './look';

const MB = 1024 * 1024;
const KINDS = ['image/svg+xml', 'image/png', 'image/jpeg', 'image/webp', 'image/avif'];

const BACKGROUNDS: Record<Background, string> = { white: 'White', black: 'Black', transparent: 'Transparent' };

function refusal({ type, size }: File) {
    if (!KINDS.includes(type)) {
        return 'This kind of file cannot be used. Choose an SVG, PNG, JPEG, WebP or AVIF.';
    }

    if (type === KINDS[0] && size > 200 * 1024) {
        return 'This SVG is too heavy, usually because it has a photo in it. Export it as PNG instead.';
    }

    return size > 10 * MB ? 'This picture is over 10 MB. Export a smaller one.' : undefined;
}

/** The icon in the shop's settings: what is chosen is shown at its largest and smallest before it is saved. */
export default function IconField() {
    const { icons, currentId, draft, setDraft } = useLook();
    const [error, setError] = useState<string>();
    const file = useRef<HTMLInputElement>(null);
    const icon = draft === undefined ? icons[currentId] : draft;

    const choose = (chosen: File | undefined) => {
        if (!chosen) {
            return;
        }

        const why = refusal(chosen);
        setError(why);

        if (!why) {
            setDraft({ picture: URL.createObjectURL(chosen), background: icon?.background ?? 'white' });
        }
    };

    const pick = (background: Background | '') => {
        // A press on the one that is on gives nothing.
        if (icon && background) {
            setDraft({ ...icon, background });
        }
    };

    return (
        <>
            <Field
                id="settings-icon"
                label="Icon"
                className="col-span-full"
                hint="SVG up to 200 KB, or PNG, JPEG, WebP or AVIF up to 10 MB."
                error={error}
            >
                <div className="flex flex-wrap items-center gap-x-5 gap-y-3 py-1">
                    <div className="flex items-end gap-3">
                        <ShopMark icon={icon} className="size-24 rounded-2xl" />
                        <ShopMark icon={icon} className="size-9 rounded-lg" />
                        {icon?.background === 'transparent' && (
                            <span className="grid size-24 place-items-center rounded-lg bg-white">
                                <ShopMark icon={icon} className="size-14 rounded-xl" />
                            </span>
                        )}
                    </div>
                    <div className="flex flex-col gap-2">
                        <p className="text-sm">
                            {draft !== undefined
                                ? 'Not saved yet.'
                                : icon?.background === 'transparent'
                                  ? 'As it is shown, large and small, and on the payment card.'
                                  : icon
                                    ? 'As it is shown, large and small.'
                                    : 'No icon yet. Wattlark’s is shown.'}
                        </p>
                        <div className="flex flex-wrap gap-2">
                            <Button
                                id="settings-icon"
                                type="button"
                                variant="outline"
                                aria-describedby="settings-icon-hint"
                                onClick={() => file.current!.click()}
                            >
                                {icon ? 'Choose another' : 'Choose a picture'}
                            </Button>
                            {icon && (
                                <Button
                                    type="button"
                                    variant="ghost"
                                    onClick={() => {
                                        setError(undefined);
                                        setDraft(icons[currentId] ? null : undefined);
                                    }}
                                >
                                    Remove
                                </Button>
                            )}
                        </div>
                        <input
                            ref={file}
                            type="file"
                            hidden
                            accept={KINDS.join()}
                            onChange={(e) => {
                                choose(e.target.files?.[0]);
                                e.target.value = '';
                            }}
                        />
                    </div>
                </div>
            </Field>
            {icon && (
                <Field
                    id="settings-background"
                    label="Icon background"
                    className="col-span-full"
                    hint={
                        icon.background === 'transparent'
                            ? 'Nothing behind it: dark on the site, white on the payment card.'
                            : 'Seen where the picture is see-through, and beside one that is not square.'
                    }
                >
                    <ToggleGroup
                        id="settings-background"
                        type="single"
                        variant="outline"
                        aria-label="Icon background"
                        aria-describedby="settings-background-hint"
                        value={icon.background}
                        onValueChange={pick}
                    >
                        {(Object.keys(BACKGROUNDS) as Background[]).map((key) => (
                            <ToggleGroupItem key={key} value={key} className="min-h-11 px-4">
                                {BACKGROUNDS[key]}
                            </ToggleGroupItem>
                        ))}
                    </ToggleGroup>
                </Field>
            )}
        </>
    );
}
