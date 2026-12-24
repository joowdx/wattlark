import type { FormDataConvertible } from '@inertiajs/core';
import { Form } from '@inertiajs/react';
import { AlertCircle } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { ComponentProps, ReactNode, RefObject } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import FormError from '@/components/FormError';
import type { FormErrors } from '@/components/FormError';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { DialogFooter } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { SheetFooter } from '@/components/ui/sheet';
import { heldBy, useOverlay } from '@/hooks/useOverlay';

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
    onSaved?: SentTo['onSuccess'];
    children: (state: State) => ReactNode;
};
type Question = {
    title: string;
    description: string;
    yes: string;
};

/**
 * The only form of an overlay: its fields scroll, Save and Cancel stay, and saving closes it,
 * unless `onSaved` goes on in another way.
 */
export function OverlayForm({ onSaved, children, ...part }: Props) {
    const { busy, close } = useOverlay();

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
                    <Footer>
                        {save}
                        <Button
                            type="button"
                            variant="outline"
                            disabled={busy}
                            onClick={close}
                        >
                            Cancel
                        </Button>
                    </Footer>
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

/** The only button of an overlay with nothing left to send, or with parts saved by themselves. */
export function OverlayDone({ label = 'Done' }: { label?: string }) {
    const { busy, leave } = useOverlay();

    return (
        <Footer>
            <Button
                type="button"
                variant="outline"
                disabled={busy}
                onClick={leave}
            >
                {label}
            </Button>
        </Footer>
    );
}

function Footer({ children }: { children: ReactNode }) {
    const { wide } = useOverlay();
    const Parts = wide ? DialogFooter : SheetFooter;

    return (
        <Parts className="mt-0 shrink-0 flex-row justify-start gap-3 border-t px-6 py-4 sm:justify-start phone:px-3.5 phone:*:flex-1">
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
    onSaved,
    className,
    children,
}: Omit<Props, 'children'> & {
    className?: string;
    children: (state: State, trouble: ReactNode, save: ReactNode) => ReactNode;
}) {
    const { busy, setBusy, settle, forget } = useOverlay();
    const button = useRef<HTMLButtonElement>(null);
    const sent = useRef('');
    const [unreached, setUnreached] = useState(false);
    const notReached = () => {
        setUnreached(true);

        // The form says it, so Inertia need not.
        return false;
    };

    useEffect(() => {
        const element = button.current!.form!;
        settle(element);

        return () => forget(element);
        // What a form holds is noted once, when it appears.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    return (
        <Form
            {...form}
            noValidate
            disableWhileProcessing
            resetOnError={passwords}
            options={{ preserveScroll: true }}
            className={className}
            onStart={() => {
                sent.current = heldBy(button.current!.form!);
                setUnreached(false);
                setBusy(true);
            }}
            onFinish={() => setBusy(false)}
            onSuccess={(page) => {
                // What it was opened from may be gone with the answer, and the form with it.
                if (button.current) {
                    settle(button.current.form!, sent.current);
                }

                return onSaved?.(page);
            }}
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
                            <Alert variant="destructive" className="mb-4">
                                <AlertCircle />
                                <AlertDescription>
                                    Not saved. The server could not be reached.
                                </AlertDescription>
                            </Alert>
                        ) : (
                            <FormError errors={errors} className="mb-4" />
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
                                onConfirm={() =>
                                    button.current!.form!.requestSubmit()
                                }
                            >
                                {save}
                            </ConfirmButton>
                        ) : (
                            <Button
                                ref={button}
                                type="submit"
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
