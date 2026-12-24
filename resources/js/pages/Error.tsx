import { Link, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import AuthLayout from '@/layouts/AuthLayout';
import { sessions } from '@/lib/routes';
import type { SharedProps } from '@/types';

// The Inertia error page (contracts/ui-pages.md). The server sends its own reason phrase; the owner gets these plain words instead (005 WebError).

const TEXTS: Record<number, { title: string; message: string }> = {
    403: { title: 'Refused', message: 'That action was refused.' },
    404: { title: 'Not found', message: 'That page does not exist.' },
    405: { title: 'Not allowed', message: 'That action is not allowed.' },
    // The request-forgery check: a form posted from another site.
    419: {
        title: 'Refused',
        message: 'This form was sent from another site, so it was refused.',
    },
    429: {
        title: 'Too many attempts',
        message: 'Too many attempts — wait a minute and try again.',
    },
};

const SERVER = {
    title: 'Something went wrong',
    message: 'Something went wrong on the server.',
};

const OTHER = { title: 'Refused', message: 'The server refused the request.' };

export default function ErrorPage({
    error,
}: {
    error: { status: number; message: string };
}) {
    const { role } = usePage<SharedProps>().props;
    // An owner screen refused to an attendant: they use the app now (010 FR-023).
    const attendant = error.status === 403 && role === 'attendant';
    const { title, message } = attendant
        ? {
              title: 'Not available',
              message: "Use the Wattlark app on the shop's device.",
          }
        : (TEXTS[error.status] ?? (error.status >= 500 ? SERVER : OTHER));

    return (
        <AuthLayout title={title} label={error.status} description={message}>
            {attendant ? (
                <Button asChild className="self-start">
                    <Link
                        href={sessions.destroy.url()}
                        method="post"
                        as="button"
                    >
                        Sign out
                    </Link>
                </Button>
            ) : (
                <Button
                    type="button"
                    variant="outline"
                    className="self-start"
                    onClick={() => window.history.back()}
                >
                    Go back
                </Button>
            )}
        </AuthLayout>
    );
}
