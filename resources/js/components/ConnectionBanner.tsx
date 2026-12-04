import { cn } from '@/lib/utils';

/**
 * Says when the live connection drops (005 FR-012, research R21). The region is always in the
 * page, so screen readers announce the text when it appears; it is empty while connected.
 */
export default function ConnectionBanner({
    connected,
    className,
}: {
    connected: boolean;
    className?: string;
}) {
    return (
        <p
            role="status"
            aria-live="polite"
            className={cn(
                connected
                    ? 'sr-only'
                    : 'rounded-md border border-border bg-muted px-3 py-2 text-sm text-foreground',
                className,
            )}
        >
            {connected ? '' : 'Disconnected from the server — reconnecting…'}
        </p>
    );
}
