import type { FormDataConvertible } from '@inertiajs/core';
import { Form } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type { ComponentProps, ReactNode, RefObject } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import FormError from '@/components/FormError';
import type { FormErrors } from '@/components/FormError';
import NotReached from '@/components/NotReached';
import { Button } from '@/components/ui/button';
import { DialogFooter } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { SheetFooter } from '@/components/ui/sheet';
import { heldBy, useKept, useOverlay } from '@/hooks/useOverlay';

const CONTROL = ':is(input:not([type=hidden]), button)';

type State = { errors: FormErrors; processing: boolean };
type SentTo = ComponentProps<typeof Form<Record<string, FormDataConvertible>>>;
type Props = {
    /** Where it is sent: `routes.….form(…)`. */
    form: Pick<SentTo, 'action' | 'method' | 'transform'>;
    /** What the save button says, and what it says while it saves. */
    save: string;
    saving: string;
    destructive?: boolean;
    /** The fields of its passwords, which are emptied when it is refused. */
    passwords?: string[];
    /** Asked before it is sent, over the form. */
    ask?: Question;
    /** There is nothing to save. */
    unchanged?: boolean;
    /** Counts the times the page itself changed what is chosen, as when a choice is gone. */
    replaced?: number;
    /** Nothing is left to fill in: the save button has the focus when the form appears. */
    ready?: boolean;
    /** The props that the page is sent again; all when not given. */
    only?: string[];
    onSaved?: SentTo['onSuccess'];
    /** Told why the server refused it, for a refusal that asks for more than a message. */
    onRefused?: (errors: FormErrors) => void;
    /** Told when a try is over: after it was saved or refused, or when it did not arrive. */
    onFinished?: () => void;
    children: (state: State) => ReactNode;
};
type Question = {
    title: string;
    description: string;
    yes: string;
};

/**
 * The only form of an overlay: its fields scroll, Save and Cancel stay, and saving closes it,
 * unless `onSaved` goes on in another way. `back` stands in place of Cancel in a form of several steps.
 */
export function OverlayForm({
    onSaved,
    back,
    children,
    ...part
}: Props & { back?: { label: string; onClick: () => void } }) {
    const { busy, close, leave } = useOverlay();

    return (
        <SentForm
            {...part}
            className="flex min-h-0 flex-col"
            onSaved={onSaved ?? close}
        >
            {(state, trouble, save) => (
                <>
                    <OverlayBody>{children(state)}</OverlayBody>
                    <div className="shrink-0 px-6 empty:hidden phone:px-3.5">
                        {trouble}
                    </div>
                    <OverlayFooter>
                        {save}
                        <Button
                            type="button"
                            variant="outline"
                            disabled={busy}
                            onClick={back ? () => leave(back.onClick) : close}
                        >
                            {back?.label ?? 'Cancel'}
                        </Button>
                    </OverlayFooter>
                </>
            )}
        </SentForm>
    );
}

/** One of several forms in an overlay, saved by itself; the overlay stays open. */
export function OverlayPart({ children, ...part }: Props) {
    return (
        <SentForm {...part}>
            {(state, trouble, save) => (
                <FieldGroup className="gap-5">
                    {children(state)}
                    {trouble}
                    <div>{save}</div>
                </FieldGroup>
            )}
        </SentForm>
    );
}

/** What scrolls between the title and the buttons. */
export function OverlayBody({ children }: { children: ReactNode }) {
    return (
        <FieldGroup
            data-overlay-body
            className="min-h-0 flex-1 gap-5 overflow-y-auto overscroll-contain px-6 py-5 phone:px-3.5"
        >
            {children}
        </FieldGroup>
    );
}

/** Closes an overlay with nothing left to send, or with parts saved by themselves. */
export function OverlayDone({
    label = 'Done',
    children,
}: {
    label?: string;
    /** Other buttons, before it. */
    children?: ReactNode;
}) {
    const { busy, leave } = useOverlay();

    return (
        <OverlayFooter>
            {children}
            <Button
                type="button"
                variant="outline"
                disabled={busy}
                onClick={() => leave()}
            >
                {label}
            </Button>
        </OverlayFooter>
    );
}

/** The buttons under an overlay's body, always in sight. */
export function OverlayFooter({ children }: { children: ReactNode }) {
    const { wide } = useOverlay();
    const Parts = wide ? DialogFooter : SheetFooter;

    return (
        <Parts className="mt-0 shrink-0 flex-row flex-wrap justify-start gap-3 border-t px-6 py-4 sm:justify-start phone:px-3.5 phone:*:flex-1">
            {children}
        </Parts>
    );
}

/**
 * An Inertia form in an overlay: sent once, kept with everything typed when it is refused or does
 * not arrive, and compared with what was last saved when the overlay is asked to close.
 */
function SentForm({
    form,
    save,
    saving,
    destructive = false,
    passwords = [],
    ask,
    unchanged = false,
    replaced,
    ready = false,
    only,
    onSaved,
    onRefused,
    onFinished,
    className,
    children,
}: Omit<Props, 'children'> & {
    className?: string;
    children: (state: State, trouble: ReactNode, save: ReactNode) => ReactNode;
}) {
    const { busy, setBusy, settle } = useOverlay();
    const button = useRef<HTMLButtonElement>(null);
    const sent = useRef('');
    const confirmed = useRef(false);
    const [unreached, setUnreached] = useState(false);
    const notReached = () => {
        setUnreached(true);

        // The form says it, so Inertia need not.
        return false;
    };

    useKept(() => button.current!.form!, replaced);

    return (
        <Form
            {...form}
            noValidate
            disableWhileProcessing
            resetOnError={passwords}
            options={{ preserveScroll: true, only }}
            className={className}
            onBefore={() => {
                // Enter in a field submits past the button that asks.
                if (ask && !confirmed.current) {
                    button.current!.click();

                    return false;
                }

                confirmed.current = false;
            }}
            onStart={() => {
                sent.current = heldBy(button.current!.form!);
                setUnreached(false);
                setBusy(true);
            }}
            onFinish={() => {
                setBusy(false);
                onFinished?.();
            }}
            onSuccess={(page) => {
                // It is answered, so what `onSaved` shows next can be used at once.
                setBusy(false);

                // What it was opened from may be gone with the answer, and the form with it.
                if (button.current) {
                    settle(button.current.form!, sent.current);
                }

                return onSaved?.(page);
            }}
            onError={onRefused}
            onNetworkError={notReached}
            onHttpException={({ status }) =>
                status >= 500 ? notReached() : undefined
            }
        >
            {({ errors, processing }) => (
                <>
                    <FocusAfterSending
                        processing={processing}
                        unchanged={unchanged}
                        save={button}
                    />
                    {children(
                        { errors, processing },
                        unreached ? (
                            <NotReached className="mb-4" />
                        ) : (
                            <Refusal errors={errors} save={button} />
                        ),
                        ask ? (
                            <ConfirmButton
                                ref={button}
                                title={ask.title}
                                description={ask.description}
                                confirmLabel={ask.yes}
                                busyLabel={saving}
                                destructive={destructive}
                                processing={processing}
                                onConfirm={() => {
                                    confirmed.current = true;
                                    button.current!.form!.requestSubmit();
                                }}
                            >
                                {save}
                            </ConfirmButton>
                        ) : (
                            <Button
                                ref={button}
                                type="submit"
                                autoFocus={ready}
                                variant={
                                    destructive ? 'destructive' : 'default'
                                }
                                disabled={busy || unchanged}
                                aria-busy={processing || undefined}
                            >
                                {processing ? saving : save}
                            </Button>
                        ),
                    )}
                </>
            )}
        </Form>
    );
}

/** A refusal of the whole form, or of a field that the form does not show. */
function Refusal({
    errors,
    save,
}: {
    errors: FormErrors;
    save: RefObject<HTMLButtonElement | null>;
}) {
    const [unsaid, setUnsaid] = useState<string>();

    useEffect(() => {
        const said = [
            ...(save.current?.form?.querySelectorAll(
                '[data-slot=field-error]',
            ) ?? []),
        ].map((error) => error.textContent);

        // What the fields say is known once they are drawn.
        // eslint-disable-next-line react-hooks/set-state-in-effect
        setUnsaid(
            Object.entries(errors).find(
                ([field, message]) =>
                    !field.startsWith('_') && !said.includes(message ?? ''),
            )?.[1],
        );
    }, [errors, save]);

    return (
        <FormError
            errors={
                unsaid
                    ? { _code: errors._code ?? 'refused', _form: unsaid }
                    : errors
            }
            className="mb-4"
        />
    );
}

/**
 * A form that is being sent loses the focus: it comes back on the first mistake, or on Save, or on
 * the first field when Save has nothing left to do.
 */
function FocusAfterSending({
    processing,
    unchanged,
    save,
}: {
    processing: boolean;
    unchanged: boolean;
    save: RefObject<HTMLButtonElement | null>;
}) {
    const sending = useRef(false);

    useEffect(() => {
        if (!processing && sending.current) {
            const field = (which: string) =>
                save.current?.form?.querySelector<HTMLElement>(
                    `[data-slot=field] ${which}`,
                );
            const next = unchanged ? field(CONTROL) : save.current;
            (field('[aria-invalid=true]') ?? next)?.focus();
        }

        sending.current = processing;
    }, [processing, unchanged, save]);

    return null;
}
