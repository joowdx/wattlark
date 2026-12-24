import { useForm } from '@inertiajs/react';
import { useState } from 'react';
import Field from '@/components/Field';
import LateTimes from '@/components/LateTimes';
import { Button } from '@/components/ui/button';
import {
    Collapsible,
    CollapsibleContent,
    CollapsibleTrigger,
} from '@/components/ui/collapsible';
import { VOID_OUTCOMES, withDevice } from '@/lib/labels';
import { voidRequests } from '@/lib/routes';
import type { Sale, VoidInfo } from '@/types';

/** Who asked for the sale's latest void and why, and the owner's answer (003 AS3-1 to AS3-3). */
export function VoidNote({ info }: { info: VoidInfo }) {
    const decision = info.decision;

    return (
        <div className="text-sm text-muted-foreground">
            <p>
                {withDevice(info.requested_by, info.device)} asked to void it: “
                {info.reason}”
            </p>
            <LateTimes
                verb="Asked"
                ms={info.requested_ms}
                arrivedMs={info.arrived_ms}
                certain={info.time_certain}
            />
            {decision && (
                <p>
                    {VOID_OUTCOMES[decision.outcome]} by {decision.by}
                    {decision.note && `: “${decision.note}”`}
                    {decision.outcome === 'approve' &&
                        info.after_close &&
                        ', after the shift closed'}
                </p>
            )}
        </div>
    );
}

/** Asking for a void, with the reason the owner will read; the owner's own request voids at once. */
export function RequestVoid({ sale, owner }: { sale: Sale; owner: boolean }) {
    const [open, setOpen] = useState(false);
    const form = useForm({ reason: '' });
    const id = `void-reason-${sale.id}`;
    const submit = () =>
        form.post(voidRequests.store.url(sale.id), {
            preserveScroll: true,
            onSuccess: () => {
                form.reset();
                setOpen(false);
            },
        });

    return (
        <Collapsible open={open} onOpenChange={setOpen}>
            <CollapsibleTrigger asChild>
                <Button variant="ghost" size="sm" className="self-start">
                    {owner ? 'Void sale' : 'Request void'}
                </Button>
            </CollapsibleTrigger>
            <CollapsibleContent className="flex flex-col gap-3 pt-2">
                <Field
                    id={id}
                    label="Reason"
                    hint={
                        owner
                            ? 'The sale leaves the totals once you void it.'
                            : 'The owner reads this before answering.'
                    }
                    autoComplete="off"
                    value={form.data.reason}
                    onChange={(e) => form.setData('reason', e.target.value)}
                    error={form.errors.reason}
                />
                <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    className="self-start"
                    disabled={form.processing}
                    onClick={submit}
                >
                    {form.processing
                        ? 'Sending…'
                        : owner
                          ? 'Void sale'
                          : 'Send request'}
                </Button>
            </CollapsibleContent>
        </Collapsible>
    );
}
