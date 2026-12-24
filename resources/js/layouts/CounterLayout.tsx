import { AlertCircle } from 'lucide-react';
import type { ReactNode } from 'react';
import SalesNav from '@/components/SalesNav';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';

/** What stands above the counter: the sales pages, and a stop notice while sales cannot be recorded. */
export default function CounterLayout({
    recordingStopped,
    children,
}: {
    recordingStopped: boolean;
    children: ReactNode;
}) {
    return (
        <>
            <SalesNav current="counter" />
            {recordingStopped && (
                <Alert variant="destructive">
                    <AlertCircle />
                    <AlertTitle>Sales cannot be recorded right now</AlertTitle>
                    <AlertDescription>
                        The change history failed its check. Write sales down on
                        paper until it is fixed.
                    </AlertDescription>
                </Alert>
            )}
            {children}
        </>
    );
}
