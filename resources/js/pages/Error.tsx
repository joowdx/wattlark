import { Head, Link, usePage } from '@inertiajs/react';
import AppLogoIcon from '@/components/AppLogoIcon';
import { Button } from '@/components/ui/button';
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
    const { role, currentShop } = usePage<SharedProps>().props;
    // An owner screen refused to an attendant (spec 003 R12): send them back to their counter.
    const counter =
        error.status === 403 && role === 'attendant' && currentShop
            ? `/shops/${currentShop.id}/counter`
            : null;
    const { title, message } = counter
        ? {
              title: 'Not available',
              message: 'Not available for attendant accounts.',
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
                {counter ? (
                    <Button asChild>
                        <Link href={counter}>Go to the counter</Link>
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
