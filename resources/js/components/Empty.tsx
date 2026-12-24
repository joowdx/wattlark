import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import {
    Empty as EmptyFrame,
    EmptyContent,
    EmptyDescription,
    EmptyHeader,
} from '@/components/ui/empty';

type Action = { label: string } & ({ href: string } | { onClick: () => void });

/** What a list says when there is nothing in it, and the way to add the first one. */
export default function Empty({
    children,
    action,
}: {
    children: ReactNode;
    action?: Action;
}) {
    return (
        <EmptyFrame className="flex-none items-start justify-start gap-4 bg-[#1c1c1c] text-left text-wrap md:p-6">
            <EmptyHeader className="max-w-none items-start text-left">
                <EmptyDescription className="text-base">
                    {children}
                </EmptyDescription>
            </EmptyHeader>
            {action && (
                <EmptyContent className="max-w-none items-start">
                    {'href' in action ? (
                        <Button asChild>
                            <Link href={action.href}>{action.label}</Link>
                        </Button>
                    ) : (
                        <Button type="button" onClick={action.onClick}>
                            {action.label}
                        </Button>
                    )}
                </EmptyContent>
            )}
        </EmptyFrame>
    );
}
