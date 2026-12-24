import { router } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import {
    Sheet,
    SheetContent,
    SheetDescription,
    SheetFooter,
    SheetHeader,
    SheetTitle,
} from '@/components/ui/sheet';
import { codeTrials, withFilters } from '@/lib/routes';

/**
 * Whether apps take an amount in the code of a method (015 US3): the owner scans it with ₱1.00 in
 * it and says what they saw.
 */
export default function CodeTrial({
    methodId,
    name,
    codeId,
    onClose,
}: {
    methodId: string;
    name: string;
    codeId: string;
    onClose: () => void;
}) {
    const [busy, setBusy] = useState(false);
    const [refusal, setRefusal] = useState<string>();
    const answer = (worked: '1' | '0') =>
        router.post(
            codeTrials.store.url(methodId),
            { code_id: codeId, worked },
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
                onSuccess: onClose,
                onError: (errors) => setRefusal(errors.worked ?? errors._form),
            },
        );

    return (
        <Sheet open onOpenChange={(open) => !open && onClose()}>
            <SheetContent className="w-full overflow-y-auto sm:max-w-md">
                <SheetHeader>
                    <SheetTitle>Try the code of {name}</SheetTitle>
                    <SheetDescription>
                        Scan this with an app of another account. Does it show
                        ₱1.00 and your name? You do not need to pay.
                    </SheetDescription>
                </SheetHeader>
                <img
                    // Named by its code, or a browser shows the one it replaced.
                    src={withFilters(codeTrials.show.url(methodId), {
                        code_id: codeId,
                    })}
                    alt={`Code for ₱1.00, ${name}`}
                    className="mx-auto w-80 max-w-full rounded-lg"
                />
                <SheetFooter className="mt-0">
                    {refusal && (
                        <p role="alert" className="text-sm text-destructive">
                            {refusal}
                        </p>
                    )}
                    <Button disabled={busy} onClick={() => answer('1')}>
                        Yes, it shows ₱1.00
                    </Button>
                    <Button
                        variant="outline"
                        disabled={busy}
                        onClick={() => answer('0')}
                    >
                        No
                    </Button>
                    <Button variant="ghost" onClick={onClose}>
                        Later
                    </Button>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    );
}
