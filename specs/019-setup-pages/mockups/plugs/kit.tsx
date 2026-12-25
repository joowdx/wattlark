import { Plug as PlugIcon } from 'lucide-react';
import { useRef, useState } from 'react';
import type { FormEvent, ReactNode } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import { OverlayBody, OverlayFooter } from '@/components/OverlayForm';
import Picture, { ground } from '@/components/Picture';
import { Alert, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { heldBy, useKept, useOverlay } from '@/hooks/useOverlay';
import drawings from '../setup-icons/pages.json';
import type { Machine } from './data';

type Piece = { d: string; fill?: string; stroke?: string; width?: number; opacity?: number; evenOdd?: boolean };

export function PlugsPicture() {
    const { light, deep, pieces } = drawings.plugs;
    const shades: Record<string, string> = { light, deep, white: '#fff' };

    return (
        <div aria-hidden="true" style={ground({ light, deep })} className="relative aspect-square w-full shrink-0 overflow-hidden rounded-md">
            <svg viewBox="0 0 100 100" className="absolute inset-0 size-full">
                {(pieces as Piece[]).map(({ d, fill, stroke, width, opacity, evenOdd }, i) => (
                    <path
                        key={i}
                        d={d}
                        fill={fill ? shades[fill] : 'none'}
                        stroke={stroke && shades[stroke]}
                        strokeWidth={width}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        opacity={opacity}
                        fillRule={evenOdd ? 'evenodd' : undefined}
                    />
                ))}
            </svg>
        </div>
    );
}

export function PlugPicture({ machine }: { machine?: Machine }) {
    return machine ? (
        <Picture kind={machine.kind} size={64} />
    ) : (
        <span aria-hidden="true" className="grid size-16 shrink-0 place-items-center rounded-md bg-accent">
            <PlugIcon className="size-7" />
        </span>
    );
}

type Sent = {
    save: string;
    saving: string;
    /** How long the pretended server takes. */
    takes?: number;
    /** What the server says: mistakes by field, or nothing. */
    send: (form: FormData) => Record<string, string> | void;
    children: (errors: Record<string, string>) => ReactNode;
};

/** Stands for the site's own form in an overlay, which needs a server. */
function useSent({ takes = 500, send }: { takes?: Sent['takes']; send: Sent['send'] }) {
    const { setBusy, settle } = useOverlay();
    const form = useRef<HTMLFormElement>(null);
    const [sending, setSending] = useState(false);
    const [errors, setErrors] = useState<Record<string, string>>({});
    useKept(() => form.current!);

    const onSubmit = (e: FormEvent) => {
        e.preventDefault();
        const typed = new FormData(form.current!);
        const held = heldBy(form.current!);
        setSending(true);
        setBusy(true);
        setTimeout(() => {
            setBusy(false);
            setSending(false);
            const mistakes = send(typed) ?? {};
            setErrors(mistakes);

            if (Object.keys(mistakes).length === 0 && form.current) {
                settle(form.current, held);
            }
        }, takes);
    };

    return { props: { ref: form, onSubmit, noValidate: true }, sending, errors };
}

/** The only form of an overlay. */
export function OnlyForm({ save, saving, children, ...sent }: Sent) {
    const { busy, close } = useOverlay();
    const { props, sending, errors } = useSent(sent);

    return (
        <form {...props} inert={sending} className="flex min-h-0 flex-col">
            <OverlayBody>{children(errors)}</OverlayBody>
            {errors._form && (
                <Alert role="alert" variant="destructive" className="mx-6 mb-4 w-auto phone:mx-3.5">
                    <AlertTitle className="line-clamp-none">{errors._form}</AlertTitle>
                </Alert>
            )}
            <OverlayFooter>
                <Button type="submit" disabled={busy} aria-busy={sending || undefined}>
                    {sending ? saving : save}
                </Button>
                <Button type="button" variant="outline" disabled={busy} onClick={close}>
                    Cancel
                </Button>
            </OverlayFooter>
        </form>
    );
}

/** One of several forms in an overlay, saved by itself. */
export function PartForm({ save, saving, children, ...sent }: Sent) {
    const { busy } = useOverlay();
    const { props, sending, errors } = useSent(sent);

    return (
        <form {...props} inert={sending}>
            <FieldGroup className="gap-3">
                {children(errors)}
                <div>
                    <Button type="submit" disabled={busy} aria-busy={sending || undefined}>
                        {sending ? saving : save}
                    </Button>
                </div>
            </FieldGroup>
        </form>
    );
}

export function MachineField({
    id,
    machines,
    value,
    onChange,
}: {
    id: string;
    machines: Machine[];
    value: string;
    onChange: (machine: string) => void;
}) {
    return (
        <Field id={id} label="Machine">
            <Choice
                id={id}
                name="machine"
                value={value}
                onValueChange={onChange}
                options={[{ value: '', label: 'No machine yet' }, ...machines.map((m) => ({ value: m.id, label: m.name }))]}
            />
        </Field>
    );
}

/** A switch of the mock-up itself. */
export function Pick<K extends string>({ label, names, value, onPick }: { label: string; names: Record<K, string>; value: K; onPick: (key: K) => void }) {
    return (
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
            <span className="w-24 text-sm text-muted-foreground">{label}</span>
            <ToggleGroup type="single" variant="outline" aria-label={label} className="flex-wrap" value={value} onValueChange={(key) => key && onPick(key as K)}>
                {(Object.keys(names) as K[]).map((key) => (
                    <ToggleGroupItem key={key} value={key} className="min-h-11 px-3">
                        {names[key]}
                    </ToggleGroupItem>
                ))}
            </ToggleGroup>
        </div>
    );
}
