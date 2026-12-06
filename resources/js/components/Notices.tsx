import { Link } from '@inertiajs/react';
import { Alert, AlertTitle } from '@/components/ui/alert';
import type { Banner, Flash } from '@/types';

/**
 * Banners (005 FR-015) and the one-time flash. A broken change history is the one destructive
 * notice; the others are default alerts. A banner with no link (a server outage) is plain text.
 */
export default function Notices({
    banners,
    flash,
}: {
    banners: Banner[];
    flash: Flash;
}) {
    if (banners.length === 0 && !flash.success && !flash.error) {
        return null;
    }

    return (
        <div className="flex flex-col gap-2">
            {banners.map((b) => (
                <Alert
                    key={b.kind}
                    role={b.kind === 'audit_broken' ? 'alert' : 'note'}
                    data-banner={b.kind}
                    variant={
                        b.kind === 'audit_broken' ? 'destructive' : 'default'
                    }
                >
                    <AlertTitle className="line-clamp-none">
                        {b.href ? (
                            <Link
                                href={b.href}
                                className="underline underline-offset-4"
                            >
                                {b.text}
                            </Link>
                        ) : (
                            b.text
                        )}
                    </AlertTitle>
                </Alert>
            ))}
            {flash.success && (
                <Alert role="status">
                    <AlertTitle className="line-clamp-none">
                        {flash.success}
                    </AlertTitle>
                </Alert>
            )}
            {flash.error && (
                <Alert role="alert" variant="destructive">
                    <AlertTitle className="line-clamp-none">
                        {flash.error}
                    </AlertTitle>
                </Alert>
            )}
        </div>
    );
}
