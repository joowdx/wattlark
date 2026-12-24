import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
} from '@testing-library/react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import {
    OverlayBody,
    OverlayDone,
    OverlayForm,
    OverlayPart,
} from '@/components/OverlayForm';

// The owner's forms over the page (016 contracts/web-ui.md "FormOverlay"). Inertia's `<Form>` is
// stood in for, so a test can hold, refuse or fail what was sent.

type Sent = {
    onStart: () => void;
    onFinish: () => void;
    onSuccess: () => void;
    onNetworkError: (e: Error) => boolean | void;
    onHttpException: (r: { status: number }) => boolean | void;
};
const wire = vi.hoisted(() => ({
    sent: [] as { data: Record<string, unknown>; on: Sent }[],
    finish: (() => {}) as (errors?: Record<string, string>) => void,
}));

vi.mock('@inertiajs/react', async () => {
    const react = await import('react');

    return {
        Form: ({
            children,
            onStart,
            onFinish,
            onSuccess,
            onNetworkError,
            onHttpException,
            disableWhileProcessing,
            action,
            method,
            options,
            resetOnSuccess,
            ...rest
        }: Sent & Record<string, unknown>) => {
            const [processing, setProcessing] = react.useState(false);
            const [errors, setErrors] = react.useState({});
            void [disableWhileProcessing, action, method, options];
            void resetOnSuccess;

            return react.createElement(
                'form',
                {
                    ...rest,
                    onSubmit: (e: React.FormEvent<HTMLFormElement>) => {
                        e.preventDefault();
                        const data = Object.fromEntries(
                            new FormData(e.currentTarget),
                        );
                        const on = {
                            onStart,
                            onFinish,
                            onSuccess,
                            onNetworkError,
                            onHttpException,
                        };
                        wire.sent.push({ data, on });
                        wire.finish = (refused) => {
                            setErrors(refused ?? {});
                            setProcessing(false);
                            onFinish();
                        };
                        onStart();
                        setProcessing(true);
                    },
                },
                (children as (s: object) => ReactNode)({
                    errors,
                    processing,
                }),
            );
        },
    };
});

let wide = true;
let widthChanged: (() => void)[] = [];

beforeEach(() => {
    wide = true;
    widthChanged = [];
    wire.sent.length = 0;
    vi.stubGlobal('matchMedia', (media: string) => ({
        media,
        get matches() {
            return wide;
        },
        addEventListener: (_: string, f: () => void) => widthChanged.push(f),
        removeEventListener: () => {},
    }));
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const send = { action: '/items', method: 'post' as const };

function Page({
    children,
    dismissable,
}: {
    children?: ReactNode;
    dismissable?: boolean;
}) {
    const [open, setOpen] = useState(false);

    return (
        <>
            <button data-add onClick={() => setOpen(true)}>
                Add item
            </button>
            {open && (
                <FormOverlay
                    title="Add item"
                    onClose={() => setOpen(false)}
                    dismissable={dismissable}
                >
                    {children ?? (
                        <OverlayForm
                            form={send}
                            save="Add the item"
                            saving="Adding…"
                        >
                            {({ errors }) => (
                                <>
                                    <Field
                                        id="name"
                                        name="name"
                                        label="Name"
                                        error={errors.name}
                                    />
                                    <Field
                                        id="price"
                                        name="price"
                                        label="Price"
                                        error={errors.price}
                                    />
                                    <Icon />
                                </>
                            )}
                        </OverlayForm>
                    )}
                </FormOverlay>
            )}
        </>
    );
}

/** A choice kept in a hidden field that React sets, which sends no event. */
function Icon() {
    const [icon, setIcon] = useState('stars');

    return (
        <>
            <input type="hidden" name="icon" value={icon} />
            <button type="button" onClick={() => setIcon('shoe')}>
                Shoe
            </button>
        </>
    );
}

function openForm(page = <Page />) {
    render(page);
    const add = screen.getByText('Add item');
    add.focus();
    fireEvent.click(add);
}

const shape = () =>
    document.querySelector('[data-slot=dialog-content]')
        ? 'dialog'
        : document.querySelector('[data-slot=sheet-content]')
          ? 'sheet'
          : 'none';
const press = (name: string) =>
    fireEvent.click(screen.getByRole('button', { name }));
const type = (label: string, value: string) =>
    fireEvent.change(screen.getByLabelText(label), { target: { value } });
const escape = () =>
    fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
const asked = () => screen.queryByText('Throw away your changes?') !== null;
const closed = () => waitFor(() => expect(shape()).toBe('none'));

async function pressBeside() {
    // Radix starts listening a moment after it opens.
    await act(() => new Promise((done) => setTimeout(done, 0)));
    const beside = document.querySelector('[data-slot$=-overlay]')!;
    fireEvent.pointerDown(beside, { button: 0, pointerType: 'mouse' });
    fireEvent.click(beside);
}

describe('FormOverlay', () => {
    it('f016 AS1-2 is a dialog when wide and a sheet when narrow', async () => {
        openForm();
        expect(shape()).toBe('dialog');
        press('Cancel');
        await closed();

        wide = false;
        fireEvent.click(screen.getByText('Add item'));
        expect(shape()).toBe('sheet');
        expect(screen.getByRole('dialog', { name: 'Add item' })).toBeTruthy();
    });

    it('keeps its shape and what was typed when the window changes', () => {
        openForm();
        type('Name', 'Wash');
        act(() => {
            wide = false;
            widthChanged.forEach((f) => f());
        });

        expect(shape()).toBe('dialog');
        expect(screen.getByLabelText<HTMLInputElement>('Name').value).toBe(
            'Wash',
        );
    });

    it('f016 AS1-4 closes at once when nothing changed', async () => {
        for (const leave of [escape, () => press('Close'), pressBeside]) {
            cleanup();
            openForm();
            await leave();
            expect(asked()).toBe(false);
            await closed();
        }
    });

    it('f016 AS1-5 asks before throwing away what was typed', async () => {
        for (const leave of [escape, () => press('Close'), pressBeside]) {
            cleanup();
            openForm();
            type('Name', 'Wash');
            await leave();
            expect(asked()).toBe(true);
            press('Keep editing');
            await waitFor(() => expect(asked()).toBe(false));
            expect(screen.getByLabelText<HTMLInputElement>('Name').value).toBe(
                'Wash',
            );
        }

        press('Close');
        press('Throw away');
        await closed();
    });

    it('asks when only a hidden field that React set has changed', () => {
        openForm();
        press('Shoe');
        press('Close');

        expect(asked()).toBe(true);
    });

    it('closes on Cancel without asking', async () => {
        openForm();
        type('Name', 'Wash');
        press('Cancel');

        expect(asked()).toBe(false);
        await closed();
    });

    it('stays open while it is saving, then closes when saved', async () => {
        openForm();
        type('Name', 'Wash');
        press('Add the item');
        expect(wire.sent[0].data).toMatchObject({ name: 'Wash' });
        expect(
            screen.getByRole<HTMLButtonElement>('button', { name: 'Adding…' })
                .disabled,
        ).toBe(true);

        for (const leave of [
            escape,
            () => press('Close'),
            () => press('Cancel'),
            pressBeside,
        ]) {
            await leave();
            expect(asked()).toBe(false);
            expect(shape()).toBe('dialog');
        }

        act(() => {
            wire.sent[0].on.onSuccess();
            wire.finish();
        });
        await closed();
    });

    it('f016 AS1-6 keeps what was typed and goes to the first mistake', () => {
        openForm();
        type('Price', 'abc');
        press('Add the item');
        act(() =>
            wire.finish({
                price: 'Enter a price, like 60 or 12.50.',
                name: 'Give the item a name.',
            }),
        );

        const name = screen.getByLabelText('Name');
        expect(document.activeElement).toBe(name);
        expect(name.closest('[data-invalid]')).toBeTruthy();
        expect(screen.getByLabelText<HTMLInputElement>('Price').value).toBe(
            'abc',
        );
    });

    it('says so when the server cannot be reached or has a fault', () => {
        const words = 'Not saved. The server could not be reached.';
        openForm();
        type('Name', 'Wash');
        press('Add the item');
        act(() => {
            expect(wire.sent[0].on.onNetworkError(new Error('gone'))).toBe(
                false,
            );
            wire.finish();
        });
        expect(screen.getByRole('alert').textContent).toContain(words);
        expect(screen.getByLabelText<HTMLInputElement>('Name').value).toBe(
            'Wash',
        );

        press('Add the item');
        expect(screen.queryByText(words)).toBeNull();
        act(() => {
            const { onHttpException } = wire.sent[1].on;
            expect(onHttpException({ status: 503 })).toBe(false);
            wire.finish();
        });
        expect(screen.getByText(words)).toBeTruthy();
    });

    it('leaves a refusal that is not a fault to the site', () => {
        openForm();
        press('Add the item');

        expect(wire.sent[0].on.onHttpException({ status: 404 })).not.toBe(
            false,
        );
    });

    it('can leave out Escape and a press beside it', async () => {
        openForm(<Page dismissable={false} />);
        escape();
        await pressBeside();
        expect(shape()).toBe('dialog');

        press('Close');
        await closed();
    });

    it('puts the focus back on what opened it', async () => {
        openForm();
        await waitFor(() =>
            expect(document.activeElement).toBe(screen.getByLabelText('Name')),
        );
        press('Cancel');
        await waitFor(() =>
            expect(document.activeElement).toBe(screen.getByText('Add item')),
        );
    });
});

describe('FormOverlay with two parts', () => {
    const parts = (
        <Page>
            <OverlayBody>
                <OverlayPart form={send} save="Save details" saving="Saving…">
                    {() => <Field id="name" name="name" label="Name" />}
                </OverlayPart>
                <OverlayPart form={send} save="Save the plug" saving="Saving…">
                    {() => (
                        <Choice
                            id="plug"
                            name="plug"
                            options={[{ value: 1, label: 'Plug 1' }]}
                        />
                    )}
                </OverlayPart>
            </OverlayBody>
            <OverlayDone />
        </Page>
    );

    it('stays open when one part is saved, and Done closes it', async () => {
        openForm(parts);
        type('Name', 'Washer 2');
        press('Save details');
        act(() => {
            wire.sent[0].on.onSuccess();
            wire.finish();
        });
        expect(shape()).toBe('dialog');

        press('Done');
        expect(asked()).toBe(false);
        await closed();
    });

    it('asks on Done when a part has changes that are not saved', () => {
        openForm(parts);
        press('Save the plug');
        type('Name', 'Washer 2');
        act(() => {
            wire.sent[0].on.onSuccess();
            wire.finish();
        });
        press('Done');

        expect(asked()).toBe(true);
    });
});
