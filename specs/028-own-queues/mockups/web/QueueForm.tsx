import { Plus, X } from 'lucide-react';
import { useRef, useState } from 'react';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import { OverlayBody, OverlayFooter } from '@/components/OverlayForm';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { FieldDescription, FieldLegend, FieldSet } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useKept, useOverlay } from '@/hooks/useOverlay';
import { useMove } from './parts';
import type { Queue, Step } from './shop';

const MOST = 5;
type Props = {
    queue?: Queue;
    taken: string[];
    ordersIn: (step: string) => number;
    onSave: (queue: Queue) => void;
    onClose: () => void;
};

export default function QueueForm({ onClose, ...form }: Props) {
    return (
        <FormOverlay title={form.queue ? `Edit ${form.queue.name}` : 'Add queue'} onClose={onClose}>
            <Fields {...form} />
        </FormOverlay>
    );
}

function Fields({ queue, taken, ordersIn, onSave }: Omit<Props, 'onClose'>) {
    const { leave } = useOverlay();
    const form = useRef<HTMLFormElement>(null);
    const made = useRef(0);
    const fresh = (name: string): Step => ({ id: `new-${Date.now()}-${made.current++}`, name });
    const [name, setName] = useState(queue?.name ?? '');
    const [[first, ...own], setSteps] = useState<Step[]>(() => queue?.steps ?? [fresh('To do'), fresh('In progress')]);
    const [tried, setTried] = useState(false);
    const { buttons, heard } = useMove(own, (s) => s.id, (s) => s.name || 'the new step', (own) => setSteps([first, ...own]));
    useKept(() => form.current!);
    const steps = [first, ...own];
    const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
    const nameError = !name.trim() ? 'A name is needed.' : taken.some((t) => same(t, name)) ? `There is already a queue named ${name.trim()}.` : undefined;
    const stepError = (s: Step) =>
        !s.name.trim() ? 'A name is needed.' : ['Ready', 'Released', ...steps.filter((o) => o !== s).map((o) => o.name)].some((o) => same(o, s.name)) ? 'This queue has that step already.' : undefined;
    const rename = (id: string, name: string) => setSteps(steps.map((s) => (s.id === id ? { ...s, name } : s)));
    const gone = (queue?.steps ?? []).flatMap((s, i, all) => {
        const orders = ordersIn(s.id);
        const back = all.slice(0, i).filter((b) => steps.some((k) => k.id === b.id)).at(-1);

        return orders > 0 && back && !steps.some((k) => k.id === s.id) ? [{ ...s, orders, to: steps.find((k) => k.id === back.id)!.name }] : [];
    });
    const nameOf = (s: Step, label: string) => (
        <Field id={s.id} label={<span className="sr-only">{label}</span>} name="steps" value={s.name} maxLength={20} autoComplete="off" className="min-w-0 flex-1" error={tried ? stepError(s) : undefined} onChange={(e) => rename(s.id, e.target.value)} />
    );

    return (
        <form
            ref={form}
            noValidate
            className="flex min-h-0 flex-col"
            onSubmit={(e) => {
                e.preventDefault();
                setTried(true);
                const wrong = nameError ? 'queue-name' : steps.find(stepError)?.id;

                if (wrong) {
                    document.getElementById(wrong)?.focus();
                } else {
                    onSave({ id: queue?.id ?? `queue-${Date.now()}`, name: name.trim(), steps: steps.map((s) => ({ ...s, name: s.name.trim() })) });
                }
            }}
        >
            <OverlayBody>
                <Field id="queue-name" name="name" label="Name" hint="The name of its tab in the Queue." value={name} maxLength={20} autoComplete="off" error={tried ? nameError : undefined} onChange={(e) => setName(e.target.value)} />
                <FieldSet className="gap-3">
                    <FieldLegend variant="label">Steps</FieldLegend>
                    <FieldDescription>An order starts at the first one. Each tap brings it to the next.</FieldDescription>
                    {heard}
                    <ol className="flex flex-col gap-2">
                        <li className="flex items-start gap-2">{nameOf(first, 'Step 1')}</li>
                        {own.map((s, i) => (
                            <li key={s.id} className="flex items-start gap-2">
                                {nameOf(s, `Step ${i + 2}`)}
                                <span className="flex gap-1.5 pt-1.5">
                                    {buttons(i)}
                                    <Button type="button" variant="outline" size="icon" aria-label={`Remove ${s.name || 'the new step'}`} onClick={() => setSteps(steps.filter((k) => k !== s))}><X /></Button>
                                </span>
                            </li>
                        ))}
                        <li>
                            <Button
                                type="button"
                                variant="secondary"
                                size="sm"
                                disabled={own.length >= MOST}
                                onClick={() => {
                                    const step = fresh('');
                                    setSteps([...steps, step]);
                                    setTimeout(() => document.getElementById(step.id)?.focus());
                                }}
                            >
                                <Plus /> Add step
                            </Button>
                            {own.length >= MOST && <span className="ml-3 text-sm text-muted-foreground">Five is the most.</span>}
                        </li>
                        {['Ready', 'Released'].map((fixed) => (
                            <li key={fixed}><Input aria-label={fixed} value={fixed} disabled readOnly /></li>
                        ))}
                    </ol>
                    <FieldDescription>Every queue ends with Ready and Released.</FieldDescription>
                </FieldSet>
                {gone.map((s) => (
                    <Alert key={s.id} role="status">
                        <AlertDescription className="text-foreground">{`${s.orders} ${s.orders > 1 ? 'orders are' : 'order is'} in ${s.name}. ${s.orders > 1 ? 'They go' : 'It goes'} back to ${s.to}.`}</AlertDescription>
                    </Alert>
                ))}
            </OverlayBody>
            <OverlayFooter>
                <Button type="submit">Save</Button>
                <Button type="button" variant="outline" onClick={() => leave()}>Cancel</Button>
            </OverlayFooter>
        </form>
    );
}
