import { Head, Link, usePage } from '@inertiajs/react';
import AppLogoIcon from '@/components/AppLogoIcon';
import { Button } from '@/components/ui/button';
import { sessions } from '@/lib/routes';
import type { SharedProps } from '@/types';

// The Inertia error page (contracts/ui-pages.md), in the starter kit's simple auth layout. The
// server sends its own reason phrase; the owner gets these plain words instead (005 WebError).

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
              message: "Use the Wattlark app on the shop's phone.",
          }
        : (TEXTS[error.status] ?? (error.status >= 500 ? SERVER : OTHER));

    return (
        <div className="flex min-h-svh flex-col items-center justify-center bg-background p-6 md:p-10">
            <Head title={title} />
            <main className="flex w-full max-w-sm flex-col items-center gap-6 text-center">
                <div className="flex size-9 items-center justify-center rounded-md bg-primary text-primary-foreground">
                    <AppLogoIcon className="size-5" />
                </div>
                <div className="space-y-2">
                    <p className="text-sm text-muted-foreground tabular-nums">
                        {error.status}
                    </p>
                    <h1 className="text-xl font-medium">{title}</h1>
                    <p className="text-sm text-muted-foreground">{message}</p>
                </div>
                {attendant ? (
                    <Button asChild>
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
                        onClick={() => window.history.back()}
                    >
                        Go back
                    </Button>
                )}
            </main>
        </div>
    );
}
