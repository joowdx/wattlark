import { router } from '@inertiajs/react';
import { useState } from 'react';
import CodeKindTag from '@/components/CodeKindTag';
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
import type { MethodCode } from '@/types';

/**
 * Whether apps take an amount in the code of a method (015 US3): the owner scans it with ₱1.00 in
 * it and says what they saw.
 */
export default function CodeTrial({
    methodId,
    name,
    code,
    onClose,
}: {
    methodId: string;
    name: string;
    code: Pick<MethodCode, 'id' | 'kind'>;
    onClose: () => void;
}) {
    const [busy, setBusy] = useState(false);
    const [refusal, setRefusal] = useState<string>();
    const answer = (worked: '1' | '0') =>
        router.post(
            codeTrials.store.url(methodId),
            { code_id: code.id, worked },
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
                <div className="mx-auto flex flex-col items-center rounded-lg bg-white pt-4">
                    <CodeKindTag kind={code.kind} />
                    <img
                        // Named by its code, or a browser shows the one it replaced.
                        src={withFilters(codeTrials.show.url(methodId), {
                            code_id: code.id,
                        })}
                        alt={`Code for ₱1.00, ${name}`}
                        className="w-88 max-w-full"
                    />
                </div>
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
