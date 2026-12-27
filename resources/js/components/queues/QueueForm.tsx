import { Plus, X } from 'lucide-react';
import { useState } from 'react';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import type { FormErrors } from '@/components/FormError';
import { OverlayForm } from '@/components/OverlayForm';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { FieldDescription, FieldLegend, FieldSet } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useFocusOnceDrawn } from '@/hooks/useFocusOnceDrawn';
import { useMove } from '@/hooks/useMove';
import { newStep, removedSteps, sentSteps } from '@/lib/queueDraft';
import type { DraftStep } from '@/lib/queueDraft';
import { stepsInUse } from '@/lib/queueParts';
import { shopQueues } from '@/lib/routes';
import type { QueueInUse } from '@/types';

const MOST_OWN = 5;
const LONGEST = 20;

/** Adds a queue, or changes the name and the steps of `queue`, over the page (028 US1). */
export default function QueueForm({
    shopId,
    queue,
    revision,
    onClose,
}: {
    shopId: string;
    queue?: QueueInUse;
    revision: number;
    onClose: () => void;
}) {
    // What was saved by others since then must not be written over unseen.
    const [openedAt] = useState(revision);
    const [saved] = useState(() => stepsInUse(queue));
    const [title] = useState(queue ? `Edit ${queue.name}` : 'Add queue');
    const [steps, setSteps] = useState<DraftStep[]>(() =>
        queue
            ? saved.map(({ id, name }) => ({ key: id, id, name }))
            : [newStep('To do'), newStep('In progress')],
    );
    const [refused, setRefused] = useState<DraftStep[]>([]);
    const removed = removedSteps(saved, steps, queue?.step_orders ?? {});

    return (
        <FormOverlay title={title} onClose={onClose}>
            <OverlayForm
                form={{
                    ...(queue
                        ? shopQueues.update.form(queue.id)
                        : shopQueues.store.form(shopId)),
                    transform: ({ name }) => ({
                        name,
                        steps: sentSteps(steps),
                        ...(queue && {
                            removed: removed.map(({ id, orders }) => ({
                                id,
                                orders,
                            })),
                            revision: openedAt,
                        }),
                    }),
                }}
                save="Save"
                saving="Saving…"
                onRefused={() => setRefused(steps)}
            >
                {({ errors }) => (
                    <>
                        <Field
                            id="queue-name"
                            name="name"
                            label="Name"
                            hint="The name of its tab in the Queue."
                            defaultValue={queue?.name}
                            maxLength={LONGEST}
                            autoComplete="off"
                            error={errors.name}
                        />
                        <StepFields
                            steps={steps}
                            onChange={setSteps}
                            sent={refused}
                            errors={errors}
                        />
                        {removed
                            .filter(({ orders }) => orders > 0)
                            .map(({ id, name, orders, to }) => (
                                <Alert key={id} role="status">
                                    <AlertDescription className="text-foreground">
                                        {orders === 1
                                            ? `1 order is in ${name}. It goes back to ${to}.`
                                            : `${orders} orders are in ${name}. They go back to ${to}.`}
                                    </AlertDescription>
                                </Alert>
                            ))}
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}

/** The first step, the owner's own in their order, and the two that every queue ends with. */
function StepFields({
    steps,
    onChange,
    sent,
    errors,
}: {
    steps: DraftStep[];
    onChange: (steps: DraftStep[]) => void;
    /** The steps that `errors` counts: they may have moved since they were sent. */
    sent: DraftStep[];
    errors: FormErrors;
}) {
    const [first, ...own] = steps;
    const focusOn = useFocusOnceDrawn();
    const { buttons, heard } = useMove(
        own,
        ({ key }) => key,
        nameOf,
        (moved) => onChange([first, ...moved]),
    );
    const isFull = own.length >= MOST_OWN;
    const add = () => {
        const step = newStep('');
        focusOn(step.key);
        onChange([...steps, step]);
    };
    const remove = (gone: DraftStep) => {
        focusOn('add-step');
        onChange(steps.filter((s) => s !== gone));
    };
    const nameField = (step: DraftStep, at: number) => (
        <Field
            id={step.key}
            name="steps"
            label={<span className="sr-only">Step {at + 1}</span>}
            className="min-w-0 flex-1"
            value={step.name}
            maxLength={LONGEST}
            autoComplete="off"
            onChange={(e) =>
                onChange(steps.with(at, { ...step, name: e.target.value }))
            }
            error={
                errors[
                    `steps.${sent.findIndex((s) => s.key === step.key)}.name`
                ]
            }
        />
    );

    return (
        <FieldSet className="gap-3">
            <FieldLegend variant="label">Steps</FieldLegend>
            <FieldDescription>
                An order starts at the first one. Each tap brings it to the
                next.
            </FieldDescription>
            {heard}
            <ol className="flex flex-col gap-2">
                <li className="flex items-start gap-2">
                    {nameField(first, 0)}
                </li>
                {own.map((step, i) => (
                    <li key={step.key} className="flex items-start gap-2">
                        {nameField(step, i + 1)}
                        <span className="flex gap-1.5 pt-1.5">
                            {buttons(i)}
                            <Button
                                type="button"
                                variant="outline"
                                size="icon"
                                aria-label={`Remove ${nameOf(step)}`}
                                onClick={() => remove(step)}
                            >
                                <X />
                            </Button>
                        </span>
                    </li>
                ))}
                <li>
                    <Button
                        id="add-step"
                        type="button"
                        variant="secondary"
                        size="sm"
                        disabled={isFull}
                        onClick={add}
                    >
                        <Plus /> Add step
                    </Button>
                    {isFull && (
                        <span className="ml-3 text-sm text-muted-foreground">
                            Five is the most.
                        </span>
                    )}
                </li>
                {['Ready', 'Released'].map((fixed) => (
                    <li key={fixed}>
                        <Input
                            aria-label={fixed}
                            value={fixed}
                            disabled
                            readOnly
                        />
                    </li>
                ))}
            </ol>
            <FieldDescription>
                Every queue ends with Ready and Released.
            </FieldDescription>
        </FieldSet>
    );
}

const nameOf = ({ name }: DraftStep) => name || 'the new step';
