import { Head } from '@inertiajs/react';
import AppLogoIcon from '@/components/AppLogoIcon';
import { Button } from '@/components/ui/button';

// The Inertia error page for 403, 404 and 500 (contracts/ui-pages.md), in the starter kit's
// simple auth layout.

const TITLES: Record<number, string> = {
    403: 'Refused',
    404: 'Not found',
    500: 'Something went wrong',
};

export default function ErrorPage({
    status,
    message,
}: {
    status: number;
    message: string;
}) {
    const title = TITLES[status] ?? 'Error';

    return (
        <div className="flex min-h-svh flex-col items-center justify-center bg-background p-6 md:p-10">
            <Head title={title} />
            <main className="flex w-full max-w-sm flex-col items-center gap-6 text-center">
                <div className="flex size-9 items-center justify-center rounded-md bg-primary text-primary-foreground">
                    <AppLogoIcon className="size-5" />
                </div>
                <div className="space-y-2">
                    <p className="text-sm text-muted-foreground tabular-nums">
                        {status}
                    </p>
                    <h1 className="text-xl font-medium">{title}</h1>
                    <p className="text-sm text-muted-foreground">{message}</p>
                </div>
                <Button
                    type="button"
                    variant="outline"
                    onClick={() => window.history.back()}
                >
                    Go back
                </Button>
            </main>
        </div>
    );
}
