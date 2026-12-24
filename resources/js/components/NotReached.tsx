import { AlertCircle } from 'lucide-react';
import { Alert, AlertDescription } from '@/components/ui/alert';

/** What was sent did not arrive, so nothing changed. */
export default function NotReached({ className }: { className?: string }) {
    return (
        <Alert variant="destructive" className={className}>
            <AlertCircle />
            <AlertDescription>
                Not saved. The server could not be reached.
            </AlertDescription>
        </Alert>
    );
}
