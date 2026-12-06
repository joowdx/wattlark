import { AlertCircle } from 'lucide-react';
import type { ReactNode } from 'react';
import SalesNav from '@/components/SalesNav';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import AppLayout from '@/layouts/AppLayout';

/** The counter's frame: the app frame on the Sales section, and a stop notice while sales cannot be recorded. */
export default function CounterLayout({
    recordingStopped,
    children,
}: {
    recordingStopped: boolean;
    children: ReactNode;
}) {
    return (
        <AppLayout title="Counter" section="sales">
            <SalesNav current="counter" />
            {recordingStopped && (
                <Alert variant="destructive">
                    <AlertCircle />
                    <AlertTitle>Sales cannot be recorded right now</AlertTitle>
                    <AlertDescription>
                        The change history failed its check. Write sales down on
                        paper and tell the owner.
                    </AlertDescription>
                </Alert>
            )}
            {children}
        </AppLayout>
    );
}
