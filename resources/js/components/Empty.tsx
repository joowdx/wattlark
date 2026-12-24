import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Button } from '@/components/ui/button';

/** What a list says when there is nothing in it, and the way to add the first one. */
export default function Empty({
    children,
    action,
}: {
    children: ReactNode;
    action?: { href: string; label: string };
}) {
    return (
        <div className="flex flex-col items-start gap-4 rounded-lg bg-[#1c1c1c] p-6">
            <p className="text-muted-foreground">{children}</p>
            {action && (
                <Button asChild>
                    <Link href={action.href}>{action.label}</Link>
                </Button>
            )}
        </div>
    );
}
